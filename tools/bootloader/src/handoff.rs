use crate::{
    boot::{
        BOOT_MAGIC, BOOT_VERSION, BootInfo, BootInfoHeader,
        framebuffer::FramebufferInfo,
        memory::{MemoryMap, MemoryRegion},
    },
    elf::{Image, PAGE},
    loader::{LOAD_ERROR, check, pages},
    uefi::BootServices,
};
use core::{arch::asm, ffi::c_void, mem::size_of};

const NX: u64 = 1 << 63;
type Table = [u64; 512];

fn table(bs: &BootServices) -> Result<&'static mut Table, usize> {
    // Each allocation is a distinct zeroed page, reserved for the test run.
    Ok(unsafe { &mut *pages(bs, 1)?.cast() })
}

fn load(bs: &BootServices, image: &Image) -> Result<u64, usize> {
    let root = table(bs)?;
    // Keep the test VM's low 4 GiB identity mapped during the transition.
    // The kernel must replace these temporary supervisor mappings.
    let low = table(bs)?;
    root[0] = low.as_ptr() as u64 | 3;
    for (i, slot) in low[..4].iter_mut().enumerate() {
        let dir = table(bs)?;
        *slot = dir.as_ptr() as u64 | 3;
        for (j, entry) in dir.iter_mut().enumerate() {
            *entry = (((i * 512 + j) as u64) << 21) | 0x83;
        }
    }
    let high = table(bs)?;
    root[511] = high.as_ptr() as u64 | 3;
    let dir = table(bs)?;
    high[510] = dir.as_ptr() as u64 | 3;
    for seg in image.segments() {
        let dest = pages(bs, seg.pages)?;
        // Allocation was zeroed, including the BSS tail.
        unsafe {
            dest.copy_from_nonoverlapping(seg.data.as_ptr(), seg.data.len());
        }
        for i in 0..seg.pages {
            let addr = seg.address as usize + i * PAGE;
            let parent = &mut dir[(addr >> 21) & 511];
            if *parent == 0 {
                *parent = pages(bs, 1)? as u64 | 3;
            }
            // Every nonzero parent was allocated here, and only one entry is borrowed.
            let pt = unsafe { &mut *((*parent & !4095) as *mut Table) };
            let flags = match seg.flags {
                5 => 1,
                6 => NX | 3,
                _ => NX | 1,
            };
            pt[(addr >> 12) & 511] = (dest as u64 + (i * PAGE) as u64) | flags;
        }
    }
    Ok(root.as_ptr() as u64)
}

const MAP_BYTES: usize = 32 * PAGE;

pub unsafe fn start(bs: &BootServices, handle: *mut c_void, image: Image) -> Result<(), usize> {
    let cr3 = load(bs, &image)?;
    let stack = pages(bs, 16)? as u64 + 16 * PAGE as u64;
    let raw = pages(bs, MAP_BYTES / PAGE)?;
    let regions = pages(bs, MAP_BYTES / PAGE)?.cast::<MemoryRegion>();
    let info = pages(bs, 1)?.cast::<BootInfo>();
    let mut stride = 0;
    let mut version = 0;
    let mut key = 0;
    for _ in 0..3 {
        let mut len = MAP_BYTES;
        unsafe {
            check((bs.get_memory_map)(
                &mut len,
                raw,
                &mut key,
                &mut stride,
                &mut version,
            ))?;
        }
        if stride < 40 || len > MAP_BYTES || len % stride != 0 || len == 0 {
            return Err(LOAD_ERROR);
        }
        // EFI descriptors can be padded. Only conventional RAM is free, so
        // the image, loader, stack, boot data and tables cannot be reused.
        let count = len / stride;
        for i in 0..count {
            unsafe {
                let p = raw.add(i * stride);
                let kind = match p.cast::<u32>().read_unaligned() {
                    7 => MemoryRegion::USABLE,
                    1 | 2 => MemoryRegion::BOOTLOADER,
                    9 | 10 => MemoryRegion::ACPI,
                    11 | 12 => MemoryRegion::MMIO,
                    _ => MemoryRegion::RESERVED,
                };
                regions.add(i).write(MemoryRegion {
                    base: p.add(8).cast::<u64>().read_unaligned(),
                    length: p.add(24).cast::<u64>().read_unaligned() * 4096,
                    kind,
                    reserved: 0,
                });
            }
        }
        unsafe {
            info.write(BootInfo {
                header: BootInfoHeader {
                    magic: BOOT_MAGIC,
                    version: BOOT_VERSION,
                    size: size_of::<BootInfo>() as u32,
                },
                memory_map: MemoryMap {
                    regions,
                    count: count as u64,
                },
                framebuffer: FramebufferInfo {
                    base: 0,
                    size: 0,
                    width: 0,
                    height: 0,
                    stride: 0,
                    format: FramebufferInfo::NONE,
                },
            });
            let status = (bs.exit_boot_services)(handle, key);
            if status == (1usize << 63) | 2 {
                continue;
            }
            check(status)?;
            // QEMU x86_64 with NX and four-level paging. No firmware calls after exit.
            asm!(
                "cli","cld","mov ecx, 0xc0000080","rdmsr","bts eax, 11","wrmsr",
                "mov cr3, r8","mov rsp, r9","xor ebp, ebp","call r10","ud2",
                in("r8") cr3,in("r9") stack,in("r10") image.entry,in("rdi") info,
                options(noreturn)
            )
        }
    }
    Err(LOAD_ERROR)
}
