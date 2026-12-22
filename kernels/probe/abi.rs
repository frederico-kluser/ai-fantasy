//! A single block, at most 33 live lanes. Each lane writes only its own fields.

use core::arch::nvptx::{_block_dim_x, _thread_idx_x};
use core::ptr::{read_volatile, write_volatile};
use hermeneutic_schema::probe::{CAPACITY, Frame, LAYOUT, Record};

/// Read the submitted fields and report the device compiler's layout.
///
/// # Safety
///
/// Exactly one 1D block. `frame` is the exclusive, aligned device allocation
/// of `size_of::<Frame>()` initialized bytes. No concurrent copies or reuse.
// SAFETY: unique name. The driver verifies both argument widths and offsets.
#[unsafe(no_mangle)]
pub unsafe extern "ptx-kernel" fn hc_abi_v1(frame: *mut Frame, count: u32) {
    // SAFETY: this entry is compiled only for an NVPTX launch.
    let lane = unsafe { _thread_idx_x() };
    if lane >= count || count > CAPACITY as u32 {
        return;
    }
    // SAFETY: the count check bounds both arrays. Input and output are
    // disjoint. Only lane zero may write the non-overlapping layout field.
    unsafe {
        if lane == 0 {
            write_volatile(&raw mut (*frame).layout, LAYOUT);
        }
        let src = (&raw const (*frame).input)
            .cast::<Record>()
            .add(lane as usize);
        let dst = (&raw mut (*frame).output)
            .cast::<Record>()
            .add(lane as usize);
        // Ownership includes physical geometry, independent of host logs.
        let owner = (_block_dim_x() << 6) | lane;
        echo(src, dst, owner as u16);
    }
}

unsafe fn echo(input: *const Record, output: *mut Record, owner: u16) {
    // SAFETY: disjoint, aligned and initialized rows. Keep scalar loads
    // and stores observable. Never touch the initialized gap canaries.
    unsafe {
        write_volatile(
            &raw mut (*output).tag,
            read_volatile(&raw const (*input).tag),
        );
        write_volatile(
            &raw mut (*output).level,
            read_volatile(&raw const (*input).level),
        );
        write_volatile(
            &raw mut (*output).value,
            read_volatile(&raw const (*input).value),
        );
        write_volatile(
            &raw mut (*output).epoch,
            read_volatile(&raw const (*input).epoch),
        );
        echo_tail(input, output);
        write_volatile(&raw mut (*output).owner, owner);
    }
}

unsafe fn echo_tail(input: *const Record, output: *mut Record) {
    // SAFETY: same two bounded records as in echo. Use the nested type's
    // actual field offsets, not a byte copy of the container.
    unsafe {
        write_volatile(
            &raw mut (*output).capability.major,
            read_volatile(&raw const (*input).capability.major),
        );
        write_volatile(
            &raw mut (*output).capability.minor,
            read_volatile(&raw const (*input).capability.minor),
        );
        write_volatile(
            &raw mut (*output).delta,
            read_volatile(&raw const (*input).delta),
        );
        write_volatile(
            &raw mut (*output).index,
            read_volatile(&raw const (*input).index),
        );
    }
}
