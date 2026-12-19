pub mod framebuffer;
pub mod memory;

use framebuffer::FramebufferInfo;
use memory::MemoryMap;

/// Magic number identifying the Sleek boot protocol
pub const BOOT_MAGIC: u64 = u64::from_le_bytes(*b"SLEEKABI");

/// Current boot protocol version
pub const BOOT_VERSION: u32 = 1;

/// Common header of the Sleek boot protocol
#[repr(C)]
pub struct BootInfoHeader {
    pub magic: u64,
    pub version: u32,
    pub size: u32,
}

/// Boot information provided by the bootloader
#[repr(C)]
pub struct BootInfo {
    pub header: BootInfoHeader,
    pub memory_map: MemoryMap,
    pub framebuffer: FramebufferInfo,
}

impl BootInfo {
    /// Check whether the boot information header is supported
    pub fn is_valid(&self) -> bool {
        self.header.magic == BOOT_MAGIC
            && self.header.version == BOOT_VERSION
            && self.header.size as usize >= core::mem::size_of::<Self>()
    }
}

const _: () = {
    assert!(core::mem::size_of::<BootInfoHeader>() == 16);
    assert!(core::mem::size_of::<BootInfo>() == 64);
};