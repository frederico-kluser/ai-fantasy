//! Fixed diagnostic transform. Every active thread reads one immutable word
//! and writes two other words in its own row. No barriers, atomics or I/O.

use core::arch::nvptx::{_block_dim_x, _block_idx_x, _grid_dim_x, _thread_idx_x};
use core::ptr::{read_volatile, write_volatile};

/// Transform an initialized, guarded vector and record physical ownership.
///
/// # Safety
///
/// One-dimensional grid of `ceil(count / width)` blocks, width 64, 128 or
/// 256. For 1..=1025 rows, `frame` is the exclusive, 4-byte aligned base of
/// `32 + 4 * count` initialized device words until completion. No other writer.
// SAFETY: unique symbol. The loader binds the selected function and parameter layout.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn hc_dispatch_v1(frame: *mut u32, count: u32) {
    // SAFETY: these registers exist only on the targeted NVPTX device.
    let (grid, width, block, lane) = unsafe {
        (
            _grid_dim_x(),
            _block_dim_x(),
            _block_idx_x(),
            _thread_idx_x(),
        )
    };
    if grid > 17 || !matches!(width, 64 | 128 | 256) {
        return;
    }
    let i = block.wrapping_mul(width).wrapping_add(lane);
    if count > 1025 || i >= count {
        return;
    }
    let owner = (grid << 24) | (width << 13) | (block << 8) | lane;
    // SAFETY: i <= 1024. Skip the 16-word prefix. Access offsets 0, 1 and 2
    // of the selected 4-word row only. Distinct lanes have distinct indices.
    unsafe {
        let row = frame.add(16 + 4 * i as usize);
        let x = read_volatile(row);
        write_volatile(row.add(1), transform(x, i));
        write_volatile(row.add(2), owner);
    }
}

fn transform(x: u32, i: u32) -> u32 {
    x.wrapping_mul(3)
        .wrapping_add(i)
        .wrapping_add(0x1357_9bdf)
        .rotate_left(7)
        ^ 0xa5a5_5a5a
}
