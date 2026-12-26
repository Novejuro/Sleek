#![no_std]
#![no_main]

mod arch;
mod boot;
mod panic;

use boot::BootInfo;

/// Kernel entry point.
#[unsafe(no_mangle)]
pub unsafe extern "sysv64" fn kernel_entry(boot_info: *const BootInfo) -> ! {
    if boot_info.is_null() || !boot_info.is_aligned() {
        panic!("Invalid boot information pointer");
    }

    let boot_info = unsafe {
        &*boot_info
    };

    if !boot_info.is_valid() {
        panic!("Invalid boot information");
    }

    loop {
        core::hint::spin_loop();
    }
}
