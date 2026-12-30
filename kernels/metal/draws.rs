//! Batch adapter for the existing History counter generator.
#![no_std]
#[path = "../src/draws.rs"]
#[allow(dead_code, reason = "This export requests complete Philox blocks")]
mod draws;

use core::ptr::{read_volatile, write_volatile};

/// Evaluate one eleven-word record per active thread.
///
/// # Safety
///
/// `frame` is aligned and contains an initialized prefix of 16 words,
/// `count` records of eleven words and a suffix of 16 words. Launch a 1-D
/// grid of complete groups. No other writer owns this buffer until completion.
// SAFETY: a single, versioned symbol with a fixed argument layout.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hc_draws_v1(
    frame: *mut u32,
    count: u32,
    grid: u32,
    width: u32,
    group: u32,
    lane: u32,
) {
    if count == 0 || count > 1025 || !matches!(width, 64 | 128 | 256) {
        return;
    }
    if grid != count.div_ceil(width) || group >= grid || lane >= width {
        return;
    }
    let index = group * width + lane;
    if index >= count {
        return;
    }
    // SAFETY: at most 1025 disjoint records, each with 6 inputs and 5
    // outputs. Only this thread accesses this record during the launch.
    unsafe {
        let row = frame.add(16 + 11 * index as usize);
        let get = |i| read_volatile(row.add(i));
        let key = draws::Key(get(0), get(1));
        let counter = [get(2), get(3), get(4), get(5)];
        for (i, word) in draws::philox(counter, key).into_iter().enumerate() {
            write_volatile(row.add(6 + i), word);
        }
        write_volatile(row.add(10), 0x8000_0000 | (index << 16) | width);
    }
}
