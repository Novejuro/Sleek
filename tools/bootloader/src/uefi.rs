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
    pub reset: unsafe extern "efiapi" fn(*mut SimpleTextOutputProtocol, u8) -> usize,

    pub output_string:
        unsafe extern "efiapi" fn(*mut SimpleTextOutputProtocol, *const u16) -> usize,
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
    _tpl: [usize; 2],
    pub allocate_pages: unsafe extern "efiapi" fn(u32, u32, usize, *mut u64) -> usize,
    _free_pages: usize,
    pub get_memory_map:
        unsafe extern "efiapi" fn(*mut usize, *mut u8, *mut usize, *mut usize, *mut u32) -> usize,
    _unused: [usize; 11],

    pub handle_protocol:
        unsafe extern "efiapi" fn(*mut c_void, *const Guid, *mut *mut c_void) -> usize,
    _before_exit: [usize; 9],
    pub exit_boot_services: unsafe extern "efiapi" fn(*mut c_void, usize) -> usize,
}

/// Initial fields of the UEFI loaded image protocol.
#[repr(C)]
pub struct LoadedImageProtocol {
    pub revision: u32,
    pub parent_handle: *mut c_void,
    pub system_table: *mut SystemTable,
    pub device_handle: *mut c_void,
}

/// Identifies the UEFI Simple File System Protocol.
pub const SIMPLE_FILE_SYSTEM_PROTOCOL_GUID: Guid = Guid {
    data1: 0x964E5B22,
    data2: 0x6459,
    data3: 0x11D2,
    data4: [0x8E, 0x39, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

/// Provides access to a UEFI file system.
#[repr(C)]
pub struct SimpleFileSystemProtocol {
    pub revision: u64,
    pub open_volume:
        unsafe extern "efiapi" fn(*mut SimpleFileSystemProtocol, *mut *mut FileProtocol) -> usize,
}

/// Initial fields of the UEFI file protocol.
#[repr(C)]
pub struct FileProtocol {
    pub revision: u64,

    pub open: unsafe extern "efiapi" fn(
        *mut FileProtocol,
        *mut *mut FileProtocol,
        *const u16,
        u64,
        u64,
    ) -> usize,

    pub close: unsafe extern "efiapi" fn(*mut FileProtocol) -> usize,
    _delete: usize,
    pub read: unsafe extern "efiapi" fn(*mut FileProtocol, *mut usize, *mut u8) -> usize,
    _write: usize,
    pub get_position: unsafe extern "efiapi" fn(*mut FileProtocol, *mut u64) -> usize,
    pub set_position: unsafe extern "efiapi" fn(*mut FileProtocol, u64) -> usize,
}

impl FileProtocol {
    pub const MODE_READ: u64 = 0x0000000000000001;
}

const _: () = {
    assert!(core::mem::offset_of!(BootServices, exit_boot_services) == 0xe8);
    assert!(core::mem::offset_of!(FileProtocol, read) == 0x20);
    assert!(core::mem::offset_of!(FileProtocol, set_position) == 0x38);
    assert!(core::mem::size_of::<Guid>() == 16);
    assert!(core::mem::offset_of!(BootServices, handle_protocol) == 0x98);
    assert!(core::mem::offset_of!(LoadedImageProtocol, device_handle) == 0x18);
    assert!(core::mem::offset_of!(SystemTable, boot_services) == 0x60);
    assert!(core::mem::offset_of!(FileProtocol, open) == 0x08);
    assert!(core::mem::offset_of!(FileProtocol, close) == 0x10);
};
