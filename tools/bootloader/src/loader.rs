use crate::{
    elf::{Image, PAGE, WINDOW},
    uefi::{BootServices, FileProtocol},
};

pub const LOAD_ERROR: usize = (1 << 63) | 1;
pub fn check(status: usize) -> Result<(), usize> {
    if status == 0 { Ok(()) } else { Err(status) }
}

// QEMU test contract: OVMF identity maps allocated RAM below 4 GiB.
// LoaderData stays reserved in the handoff map until the kernel takes ownership.
pub fn pages(bs: &BootServices, count: usize) -> Result<*mut u8, usize> {
    let mut address = 0xffff_ffffu64;
    unsafe {
        check((bs.allocate_pages)(1, 2, count, &mut address))?;
        if address == 0 {
            return Err(LOAD_ERROR);
        }
        let ptr = address as *mut u8;
        ptr.write_bytes(0, count * PAGE);
        Ok(ptr)
    }
}

/// Read the entire test executable before closing its handle.
pub unsafe fn read_kernel(
    bs: &BootServices,
    file: *mut FileProtocol,
) -> Result<Image<'static>, usize> {
    let mut len = 0;
    unsafe {
        check(((*file).set_position)(file, u64::MAX))?;
        check(((*file).get_position)(file, &mut len))?;
        check(((*file).set_position)(file, 0))?;
        let len = len as usize;
        if !(64..=WINDOW).contains(&len) {
            return Err(LOAD_ERROR);
        }
        let ptr = pages(bs, len.div_ceil(PAGE))?;
        let mut read = len;
        check(((*file).read)(file, &mut read, ptr))?;
        if read != len {
            return Err(LOAD_ERROR);
        }
        Image::parse(core::slice::from_raw_parts(ptr, len)).ok_or(LOAD_ERROR)
    }
}
