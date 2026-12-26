use core::arch::asm;


/// Writes a byte to the specified I/O port.
///
/// # Safety
/// The caller must ensure that writing to this port
/// is permitted and safe for the device.
pub unsafe fn outb(port: u16, value: u8) {
    unsafe {
        asm!(
            "out dx, al",
            in("dx") port,
            in("al") value,
            options(nostack, preserves_flags),
        );
    }
}

/// Reads a byte from the specified I/O port.
///
/// # Safety
/// The caller must ensure that reading from this port
/// is permitted and safe for the device.
pub unsafe fn inb(port: u16) -> u8 {
    let value: u8;

    unsafe {
        asm!(
            "in al, dx",
            in("dx") port,
            out("al") value,
            options(nostack, preserves_flags),
        );
    }

    return value;
}