use core::panic::PanicInfo;
use crate::arch::x86_64::cpu;

/// Kernel panic handler.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    cpu::halt_loop()
}