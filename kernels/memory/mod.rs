//! Memory probe. Columns are reached only through the addresses of one root
//! record. One thread per row and one writer per address. No barriers, atomics,
//! reductions or I/O. An invalid record or geometry leaves every output as it was.

use core::arch::nvptx::{_block_dim_x, _block_idx_x, _grid_dim_x, _thread_idx_x};
use core::ptr::{read_volatile, with_exposed_provenance_mut, write_volatile};
use hermeneutic_schema::memory::{
    HEADER, INDEX, MAGIC, NEXT, Operation, PUBLISHED, QUEUE, SCRATCH, VERSION,
};

/// Run one operation of the probe over `count` rows.
///
/// # Safety
///
/// `root` is the aligned base of an initialized, immutable record in device
/// memory. The columns used by its operation are live, aligned allocations of
/// `count` elements, exclusive to this launch until completion.
// SAFETY: unique versioned name. The loader checks both parameters.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn hc_memory_v1(root: *const u32, count: u32) {
    let Some((row, owner)) = position(count) else {
        return;
    };
    let lane = Lane {
        root,
        rows: count,
        row,
        owner,
    };
    if !lane.accepts() {
        return;
    }
    match lane.word(2) {
        op if op == Operation::Index as u32 => lane.store(INDEX, count - 1 - row),
        op if op == Operation::Step as u32 => lane.step(),
        op if op == Operation::Read as u32 => lane.record(QUEUE, lane.fact(PUBLISHED, row)),
        _ => (),
    }
}

/// Row and physical owner of this thread, from the launch geometry alone.
fn position(rows: u32) -> Option<(u32, u64)> {
    // SAFETY: hardware registers of this one-dimensional launch.
    let (grid, width, block, lane) = unsafe {
        (
            _grid_dim_x(),
            _block_dim_x(),
            _block_idx_x(),
            _thread_idx_x(),
        )
    };
    if !matches!(width, 64 | 128 | 256) || grid != rows.div_ceil(width) {
        return None;
    }
    let row = block.checked_mul(width)?.checked_add(lane)?;
    let owner = (u64::from(width) << 48) | (u64::from(block) << 16) | u64::from(lane);
    (row < rows).then_some((row, owner))
}

type Fact = (u8, u64, u16);

#[derive(Clone, Copy)]
struct Lane {
    root: *const u32,
    rows: u32,
    row: u32,
    owner: u64,
}

impl Lane {
    fn accepts(self) -> bool {
        let width = (self.owner >> 48) as u32;
        [self.word(0), self.word(1), self.word(3), self.word(4)]
            == [MAGIC, VERSION, self.rows, width]
    }

    fn word(self, at: usize) -> u32 {
        assert!(at < hermeneutic_schema::memory::WORDS);
        // SAFETY: the entry requires a whole, aligned and immutable record.
        unsafe { read_volatile(self.root.add(at)) }
    }

    fn column<T>(self, column: usize) -> *mut T {
        let at = HEADER + 2 * column;
        let address = u64::from(self.word(at)) | (u64::from(self.word(at + 1)) << 32);
        with_exposed_provenance_mut(address as usize)
    }

    fn load<T: Copy>(self, column: usize, row: u32) -> T {
        assert!(row < self.rows);
        // SAFETY: the operation's columns are live, aligned and `rows` long.
        // No thread writes a row that another one reads in the same launch.
        unsafe { read_volatile(self.column::<T>(column).add(row as usize)) }
    }

    fn store<T: Copy>(self, column: usize, value: T) {
        // SAFETY: same extent. Each thread writes only the row it owns.
        unsafe { write_volatile(self.column::<T>(column).add(self.row as usize), value) }
    }

    fn fact(self, base: usize, row: u32) -> Fact {
        (
            self.load(base, row),
            self.load(base + 1, row),
            self.load(base + 2, row),
        )
    }

    fn record(self, base: usize, (tag, epoch, level): Fact) {
        self.store(base, tag);
        self.store(base + 1, epoch);
        self.store(base + 2, level);
    }

    // A damaged index leaves the fill pattern in place for the host to find.
    fn step(self) {
        let source: u32 = self.load(INDEX, self.row);
        if source >= self.rows {
            return;
        }
        let (tag, epoch, level) = self.fact(PUBLISHED, source);
        let mixed = epoch.rotate_left(13).wrapping_add(u64::from(source));
        self.store(SCRATCH, mixed ^ self.owner);
        let kept: u64 = self.load(SCRATCH, self.row);
        let next = (
            tag ^ (self.row as u8 & 0x7f),
            kept,
            level.wrapping_add(u16::from(tag)),
        );
        self.record(NEXT, next);
    }
}
