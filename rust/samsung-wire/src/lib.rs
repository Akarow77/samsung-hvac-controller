#![deny(unsafe_op_in_unsafe_fn)]
#![cfg_attr(target_os = "none", no_std)]

mod nasa;
mod non_nasa;

#[cfg(target_os = "none")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    unsafe extern "C" {
        fn abort() -> !;
    }
    // ESP-IDF provides abort(), which records the panic and follows its reset policy.
    unsafe { abort() }
}
