#![no_std]
#![no_main]

mod arch;
mod boot;
mod panic;
mod drivers;

use boot::BootInfo;
use drivers::serial::SerialPort;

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

    let mut serial = SerialPort::new(0x3F8);

    unsafe {
        serial.init();
        serial.write_byte(b'S');
    }

    loop {
        core::hint::spin_loop();
    }
}
