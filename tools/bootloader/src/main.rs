#![no_std]
#![no_main]

mod uefi;

use core::ffi::c_void;
use core::panic::PanicInfo;
use uefi::{
    LoadedImageProtocol,
    FileProtocol,
    SimpleFileSystemProtocol,
    SystemTable,
    LOADED_IMAGE_PROTOCOL_GUID,
    SIMPLE_FILE_SYSTEM_PROTOCOL_GUID,
};

/// UEFI application entry point.
///
/// # Safety
/// The firmware must provide a valid UEFI system table
/// and a valid console output protocol.
#[unsafe(no_mangle)]
pub unsafe extern "efiapi" fn efi_main(
    image_handle: *mut c_void,
    system_table: *mut SystemTable,
) -> usize {
    let boot_services = unsafe {
        (*system_table).boot_services
    };

    let mut interface: *mut c_void = core::ptr::null_mut();

    let status = unsafe {
        ((*boot_services).handle_protocol)(
            image_handle,
            &LOADED_IMAGE_PROTOCOL_GUID,
            &mut interface,
        )
    };

    if status != 0 {
        return status;
    }

    let loaded_image = interface.cast::<LoadedImageProtocol>();
    let device_handle = unsafe {
        (*loaded_image).device_handle
    };

    let mut interface: *mut c_void = core::ptr::null_mut();

    let status = unsafe {
        ((*boot_services).handle_protocol)(
            device_handle,
            &SIMPLE_FILE_SYSTEM_PROTOCOL_GUID,
            &mut interface,
        )
    };

    if status != 0 {
        return status;
    }

    let filesystem = interface.cast::<SimpleFileSystemProtocol>();

    let mut root: *mut FileProtocol = core::ptr::null_mut();

    let status = unsafe {
        ((*filesystem).open_volume)(filesystem, &mut root)
    };

    if status != 0 {
        return status;
    }

    let filename = (*b"\\sleek.elf\0").map(u16::from);
    let mut kernel_file: *mut FileProtocol = core::ptr::null_mut();

    let status = unsafe {
        ((*root).open)(
            root,
            &mut kernel_file,
            filename.as_ptr(),
            FileProtocol::MODE_READ,
            0,
        )
    };

    unsafe {
        ((*root).close)(root);
    }

    if status != 0 {
        return status;
    }

    unsafe {
        ((*kernel_file).close)(kernel_file);
    }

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