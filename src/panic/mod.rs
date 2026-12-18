use core::panic::PanicInfo;

/// Kernel panic handler.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}