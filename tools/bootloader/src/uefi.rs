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