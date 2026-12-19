/// Describes a contiguous region of physical memory.
#[repr(C)]
pub struct MemoryRegion {
    pub base: u64,
    pub length: u64,
    pub kind: u32,
    pub reserved: u32,
}

impl MemoryRegion {
    pub const RESERVED: u32 = 0;
    pub const USABLE: u32 = 1;
    pub const KERNEL: u32 = 2;
    pub const BOOTLOADER: u32 = 3;
    pub const ACPI: u32 = 4;
    pub const MMIO: u32 = 5;

    /// Returns whether this region is marked as usable.
    pub fn is_usable(&self) -> bool {
        self.kind == Self::USABLE
    }
}

/// Describes the physical memory map provided by the bootloader.
#[repr(C)]
pub struct MemoryMap {
    pub regions: *const MemoryRegion,
    pub count: u64,
}

impl MemoryMap {
    /// Returns the memory regions as a slice.
    ///
    /// # Safety
    /// The caller must ensure that `regions` points to a single
    /// valid, aligned allocation containing `count` initialized
    /// regions. The memory must remain readable and unmodified
    /// for the lifetime of the returned slice. The total size must
    /// not exceed `isize::MAX` or wrap the address space.
    pub unsafe fn as_slice(&self) -> &[MemoryRegion] {
        if self.count == 0 {
            return &[];
        }

        unsafe {
            core::slice::from_raw_parts(
                self.regions,
                self.count as usize
            )
        }
    }
}

const _: () = {
    assert!(core::mem::size_of::<MemoryRegion>() == 24);
    assert!(core::mem::size_of::<MemoryMap>() == 16);
};