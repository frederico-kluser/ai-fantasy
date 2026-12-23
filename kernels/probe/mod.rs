//! Export only the reviewed probe ABI. No host fallback or driver imports.

#[allow(unsafe_code, reason = "Audited, bounded device ABI primitives")]
mod abi;

#[allow(unsafe_code, reason = "Audited, disjoint diagnostic word accesses")]
mod dispatch;

#[panic_handler]
#[allow(
    unsafe_code,
    reason = "Abort a failed device operation without spinning"
)]
fn abort(_: &core::panic::PanicInfo<'_>) -> ! {
    // SAFETY: this no_std handler exists only on NVPTX. The trap touches
    // no data, terminates the faulting execution and cannot return.
    unsafe { core::arch::nvptx::trap() }
}
