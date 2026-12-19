#![no_std]
#![no_main]

mod uefi;

use core::ffi::c_void;
use core::panic::PanicInfo;
use uefi::SystemTable;

/// UEFI application entry point.
///
/// # Safety
/// The firmware must provide a valid UEFI system table
/// and a valid console output protocol.
#[unsafe(no_mangle)]
pub unsafe extern "efiapi" fn efi_main(
    _image_handle: *mut c_void,
    system_table: *mut SystemTable,
) -> usize {
    let message = *b"Hello, UEFI! This is Sleek!\r\n\0";
    let message = message.map(u16::from);

    unsafe {
        let console = (*system_table).con_out;
        ((*console).output_string)(console, message.as_ptr())
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}