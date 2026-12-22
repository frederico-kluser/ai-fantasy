//! Export only the reviewed probe ABI. No host fallback or driver imports.

/// Load-only entry. Its existence and target are checked without dispatch.
#[allow(
    unsafe_code,
    reason = "The manifest owns the unique external PTX symbol"
)]
// SAFETY: no arguments or pointer access. The loader rejects duplicate exports.
#[unsafe(no_mangle)]
pub extern "ptx-kernel" fn hc_probe_v1() {}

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
