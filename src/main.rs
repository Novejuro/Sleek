#![no_std]
#![no_main]

mod boot;
mod panic;

/// Kernel entry point.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_entry() -> ! {
    loop {
        core::hint::spin_loop();
    }
}
