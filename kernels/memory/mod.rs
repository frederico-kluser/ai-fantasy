//! Memory probe. HCVM uses indirect columns. HCPR (publication) and HCQ6
//! (queue) keep a single writer and a fence per command in the root allocation.

use core::arch::nvptx::{_block_dim_x, _block_idx_x, _grid_dim_x, _thread_idx_x};
use core::ptr::{read_volatile, with_exposed_provenance_mut, write_volatile};
use hermeneutic_schema::memory::{
    HEADER, INDEX, MAGIC, NEXT, Operation, PUBLISHED, QUEUE, SCRATCH, VERSION,
};

/// Run one operation of the probe over `count` rows.
///
/// # Safety
///
/// The driver exclusively owns an initialized, u32-aligned root. For HCVM
/// the 28 words are immutable and the operation's columns are live and
/// aligned for `count` elements. For HCPR and HCQ6 the root is writable,
/// `count` is one and the format requires 64 or 128 words respectively.
/// Wait for completion before reading or submitting a new command. The
/// driver may then change only word 2 and, for HCPR, words 5..8. For HCQ6
/// retain the counts and capacity, and reserve the full output before EMIT.
/// A failed launch invalidates the session.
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
    if count == 1 && lane.single() {
        return;
    }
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
    fn single(self) -> bool {
        const HCPR: u32 = u32::from_le_bytes(*b"HCPR");
        const HCQ6: u32 = u32::from_le_bytes(*b"HCQ6");
        let kind = self.word(0);
        if !matches!(kind, HCPR | HCQ6) {
            return false;
        }
        if self.word(1) == 1 && self.word(3) == 1 && self.word(4) == (self.owner >> 48) as u32 {
            if kind == HCPR {
                Publication(self.root.cast_mut()).run();
            } else {
                Queue(self.root.cast_mut()).run();
            }
        }
        true
    }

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

// HCPR words 0..8 are the command. 8..16 contain status, serial, the two
// page selectors, dirty mask, validation, kernel error and candidate token.
// 16..18 are shared immutable data. 18..24 pair reader revisions and tokens.
// Each of the three pages at 24..48 has revision, count, two A, two B and
// two index words. READ alone writes 48..59. 59..64 are never writable.
const NONE: usize = 3;
const ACTIVE: usize = 10;
const PRIVATE: usize = 11;
const DIRTY: usize = 12;
const VALID: usize = 13;
const FAILED: usize = 14;
const TOKEN: usize = 15;

#[derive(Clone, Copy)]
struct Publication(*mut u32);

#[derive(Clone, Copy)]
struct Command {
    op: u32,
    a: u32,
    b: u32,
    token: u32,
}

impl Publication {
    #[inline(always)]
    fn read(self, word: usize) -> u32 {
        // SAFETY: the HCPR launch owns 64 initialized words. Every variable
        // offset is derived from a checked slot or a bounded page loop.
        unsafe { read_volatile(self.0.add(word)) }
    }

    #[inline(always)]
    fn put(self, word: usize, value: u32) {
        // SAFETY: the sole active lane owns mutable state. All destinations
        // are in 8..59, apart from the shared column which is read-only.
        unsafe { write_volatile(self.0.add(word), value) }
    }

    #[inline(always)]
    fn run(self) {
        let Some(serial) = self.read(9).checked_add(1) else {
            self.put(8, 12);
            return;
        };
        let cmd = Command {
            op: self.read(2),
            a: self.read(5),
            b: self.read(6),
            token: self.read(7),
        };
        let active = self.read(ACTIVE) as usize;
        let private = self.read(PRIVATE) as usize;
        self.put(9, serial);
        let status = if self.valid_state(active, private) {
            self.execute(cmd, active, private)
        } else {
            13
        };
        self.put(8, status);
    }

    // A selector must be in range before computing a page address. No
    // private page may also be owned by a reader or by the published root.
    #[inline(always)]
    fn valid_state(self, active: usize, private: usize) -> bool {
        if active >= NONE || private > NONE || active == private {
            return false;
        }
        let revision = self.read(24 + active * 8);
        if revision == 0 {
            return false;
        }
        if private == NONE {
            return self.read(TOKEN) == 0;
        }
        let candidate = self.read(24 + private * 8);
        self.read(TOKEN) != 0 && revision.checked_add(1) == Some(candidate) && !self.held(candidate)
    }

    #[inline(always)]
    fn execute(self, cmd: Command, active: usize, private: usize) -> u32 {
        match cmd.op {
            1 if private == NONE => self.begin(cmd, active),
            1..=6 if private == NONE || cmd.op == 1 => 1,
            2..=6 if cmd.token != self.read(TOKEN) => 10,
            2..=6 => self.update(cmd, private),
            7..=9 => self.reader(cmd, active),
            _ => 11,
        }
    }

    #[inline(always)]
    fn held(self, revision: u32) -> bool {
        revision != 0
            && (self.read(18) == revision || self.read(19) == revision || self.read(20) == revision)
    }

    #[inline(always)]
    fn begin(self, cmd: Command, active: usize) -> u32 {
        let Some(next) = self.read(24 + active * 8).checked_add(1) else {
            return 12;
        };
        for page in 0..NONE {
            let at = 24 + page * 8;
            if page == active || self.held(self.read(at)) {
                continue;
            }
            self.put(at, next);
            self.put(at + 1, cmd.a);
            for i in 2..6 {
                self.put(at + i, 0);
            }
            self.put(at + 6, cmd.b);
            self.put(at + 7, cmd.token);
            self.reset();
            self.put(PRIVATE, page as u32);
            self.put(TOKEN, self.read(9));
            return 0;
        }
        2
    }

    #[inline(always)]
    fn reset(self) {
        self.put(PRIVATE, NONE as u32);
        self.put(DIRTY, 0);
        self.put(VALID, 0);
        self.put(FAILED, 0);
        self.put(TOKEN, 0);
    }

    #[inline(always)]
    fn reject(self, at: usize, reason: u32) -> u32 {
        for i in 0..8 {
            self.put(at + i, 0);
        }
        self.reset();
        reason
    }

    #[inline(always)]
    fn update(self, cmd: Command, page: usize) -> u32 {
        let at = 24 + page * 8;
        if cmd.op == 6 {
            return self.commit(cmd, page);
        }
        if self.read(VALID) != 0 {
            return self.reject(at, 8);
        }
        match cmd.op {
            2 | 3 => {
                let column = if cmd.op == 2 { 2 } else { 4 };
                self.put(at + column, cmd.a);
                self.put(at + column + 1, cmd.b);
                self.put(DIRTY, self.read(DIRTY) | (column / 2) as u32);
            }
            4 if cmd.a == 0 && cmd.b == 0 => self.put(FAILED, 1),
            5 if cmd.a == 0 && cmd.b == 0 => {
                let reason = self.check(at);
                if reason != 0 {
                    return self.reject(at, reason);
                }
                self.put(VALID, 1);
            }
            _ => return 11,
        }
        0
    }

    #[inline(always)]
    fn check(self, at: usize) -> u32 {
        if self.read(DIRTY) != 3 {
            return 3;
        }
        if self.read(at + 1) != 2 {
            return 4;
        }
        for i in 2..6 {
            if self.read(at + i) > 65535 {
                return 5;
            }
        }
        let pair = (self.read(at + 6), self.read(at + 7));
        if !matches!(pair, (0, 1) | (1, 0)) {
            return 6;
        }
        if self.read(FAILED) != 0 {
            return 7;
        }
        0
    }

    // Validation is a separate launch. The driver fence precedes this
    // command and its sole write to ACTIVE. An error never publishes.
    #[inline(always)]
    fn commit(self, cmd: Command, page: usize) -> u32 {
        let at = 24 + page * 8;
        if cmd.b != 0 || cmd.a > 1 {
            return 11;
        }
        if self.read(VALID) != 1 {
            return self.reject(at, 8);
        }
        let reason = self.check(at);
        if reason != 0 {
            return self.reject(at, reason);
        }
        if cmd.a != 0 {
            return self.reject(at, 9);
        }
        self.reset();
        self.put(ACTIVE, page as u32);
        0
    }

    #[inline(always)]
    fn reader(self, cmd: Command, active: usize) -> u32 {
        if cmd.token != 0 {
            return 11;
        }
        let slot = cmd.a as usize;
        if cmd.op == 9 && slot == NONE && cmd.b == 0 {
            return self.observe(active);
        }
        if slot >= NONE {
            return 10;
        }
        if cmd.op == 7 {
            return self.hold(slot, cmd.b, active);
        }
        if cmd.b == 0 || self.read(21 + slot) != cmd.b {
            return 10;
        }
        if cmd.op == 8 {
            self.put(18 + slot, 0);
            self.put(21 + slot, 0);
            return 0;
        }
        let revision = self.read(18 + slot);
        for page in 0..NONE {
            if revision != 0 && self.read(24 + 8 * page) == revision {
                return self.observe(page);
            }
        }
        10
    }

    #[inline(always)]
    fn hold(self, slot: usize, revision: u32, active: usize) -> u32 {
        if self.read(21 + slot) != 0 || self.read(24 + active * 8) != revision {
            return 10;
        }
        self.put(18 + slot, revision);
        self.put(21 + slot, self.read(9));
        0
    }

    #[inline(always)]
    fn observe(self, page: usize) -> u32 {
        for i in 0..8 {
            self.put(48 + i, self.read(24 + 8 * page + i));
        }
        self.put(56, self.read(16));
        self.put(57, self.read(17));
        self.put(58, page as u32);
        0
    }
}

// HCQ6 holds four lengths in 8..12. COUNT publishes the result in 12..16
// and the four exclusive starts in 24..28. Only EMIT can write 32..97.
#[derive(Clone, Copy)]
struct Queue(*mut u32);

#[derive(Clone, Copy)]
struct Ends {
    a: u32,
    b: u32,
    c: u32,
    total: u32,
}

impl Ends {
    fn first_excess(self, capacity: u32) -> u32 {
        if self.a > capacity {
            0
        } else if self.b > capacity {
            1
        } else if self.c > capacity {
            2
        } else if self.total > capacity {
            3
        } else {
            u32::MAX
        }
    }

    fn item(self, position: u32) -> u32 {
        if position < self.a {
            position
        } else if position < self.b {
            (1 << 16) | (position - self.a)
        } else if position < self.c {
            (2 << 16) | (position - self.b)
        } else {
            (3 << 16) | (position - self.c)
        }
    }
}

impl Queue {
    #[inline(always)]
    fn read(self, word: usize) -> u32 {
        // SAFETY: all reads use constant fields or ranges within the
        // driver's initialized 128-word HCQ6 record.
        unsafe { read_volatile(self.0.add(word)) }
    }

    #[inline(always)]
    fn put(self, word: usize, value: u32) {
        // SAFETY: one writer. Destinations are fixed metadata or indices
        // bounded by the checked total and the maximum capacity of 65.
        unsafe { write_volatile(self.0.add(word), value) }
    }

    #[inline(always)]
    fn run(self) {
        let capacity = self.read(5);
        if !matches!(capacity, 64 | 65) || self.read(6) != 4 || self.read(7) != 0 {
            return;
        }
        let Some(ends) = self.scan() else {
            return;
        };
        let excess = ends.first_excess(capacity);
        match self.read(2) {
            1 if self.clear(12..16) && self.clear(24..28) => self.count(ends, excess),
            2 if excess == u32::MAX && self.matches(ends) => self.emit(ends),
            _ => (),
        }
    }

    // Compute the complete scan before publishing any prefix. Overflow of
    // the wire format leaves the uninitialized result markers untouched.
    #[inline(always)]
    fn scan(self) -> Option<Ends> {
        let a = self.read(8);
        let b = a.checked_add(self.read(9))?;
        let c = b.checked_add(self.read(10))?;
        let total = c.checked_add(self.read(11))?;
        Some(Ends { a, b, c, total })
    }

    #[inline(always)]
    fn clear(self, range: core::ops::Range<usize>) -> bool {
        for i in range {
            if self.read(i) != 0xd3d3_d3d3 {
                return false;
            }
        }
        true
    }

    #[inline(always)]
    fn count(self, ends: Ends, excess: u32) {
        self.put(24, 0);
        self.put(25, ends.a);
        self.put(26, ends.b);
        self.put(27, ends.c);
        self.put(13, ends.total);
        self.put(14, excess);
        self.put(15, 0);
        self.put(12, u32::from(excess != u32::MAX));
    }

    #[inline(always)]
    fn matches(self, ends: Ends) -> bool {
        self.read(12) == 0
            && self.read(13) == ends.total
            && self.read(14) == u32::MAX
            && self.read(15) == 0
            && self.read(24) == 0
            && self.read(25) == ends.a
            && self.read(26) == ends.b
            && self.read(27) == ends.c
    }

    #[inline(always)]
    fn emit(self, ends: Ends) {
        if !self.clear(16..24) || !self.clear(28..128) {
            return;
        }
        for i in 0..ends.total {
            self.put(32 + i as usize, ends.item(i));
        }
        self.put(15, ends.total);
    }
}
