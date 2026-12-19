use core::ffi::c_void;

/// Common header for UEFI tables.
#[repr(C)]
pub struct TableHeader {
    pub signature: u64,
    pub revision: u32,
    pub header_size: u32,
    pub crc32: u32,
    pub reserved: u32,
}

/// Initial fields of the UEFI system table.
#[repr(C)]
pub struct SystemTable {
    pub header: TableHeader,
    pub firmware_vendor: *const u16,
    pub firmware_revision: u32,
    pub console_in_handle: *mut c_void,
    pub con_in: *mut c_void,
    pub console_out_handle: *mut c_void,
    pub con_out: *mut SimpleTextOutputProtocol,
    pub standard_error_handle: *mut c_void,
    pub std_err: *mut SimpleTextOutputProtocol,
    pub runtime_services: *mut c_void,
    pub boot_services: *mut BootServices,
}

/// Initial fields of the UEFI text output protocol.
#[repr(C)]
pub struct SimpleTextOutputProtocol {
    pub reset: unsafe extern "efiapi" fn(
        *mut SimpleTextOutputProtocol,
        u8,
    ) -> usize,

    pub output_string: unsafe extern "efiapi" fn(
        *mut SimpleTextOutputProtocol,
        *const u16,
    ) -> usize,
}

/// Globally unique identifier defined by UEFI.
#[repr(C)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

/// Identifies the UEFI Loaded Image Protocol.
pub const LOADED_IMAGE_PROTOCOL_GUID: Guid = Guid {
    data1: 0x5B1B31A1,
    data2: 0x9562,
    data3: 0x11D2,
    data4: [0x8E, 0x3F, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

/// Initial fields of the UEFI boot services table.
#[repr(C)]
pub struct BootServices {
    pub header: TableHeader,

    // Services preceding HandleProtocol.
    _unused: [usize; 16],

    pub handle_protocol: unsafe extern "efiapi" fn(
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> usize,
}

/// Initial fields of the UEFI loaded image protocol.
#[repr(C)]
pub struct LoadedImageProtocol {
    pub revision: u32,
    pub parent_handle: *mut c_void,
    pub system_table: *mut SystemTable,
    pub device_handle: *mut c_void,
}

const _: () = {
    assert!(core::mem::size_of::<Guid>() == 16);
    assert!(core::mem::offset_of!(BootServices, handle_protocol) == 0x98);
    assert!(core::mem::offset_of!(LoadedImageProtocol, device_handle) == 0x18);
    assert!(core::mem::offset_of!(SystemTable, boot_services) == 0x60);
};
