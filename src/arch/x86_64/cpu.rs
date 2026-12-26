use core::arch::asm;

/// Halts the current CPU until a wake-up event occurs.
pub fn halt() {
    unsafe {
        asm!(
            "hlt",
            options(nostack, preserves_flags)
        );
    }
}

/// Disables maskable interrupts on the current CPU.
pub fn disable_interrupts() {
    unsafe {
        asm!(
            "cli",
            options(nostack),
        );
    }
}

/// Enables maskable interrupts on the current CPU.
///
/// # Safety
/// Interrupt handlers must be properly initialized.
/// The caller must ensure interrupts can be enabled safely.
pub unsafe fn enable_interrupts() {
    unsafe {
        asm!(
            "sti",
            options(nostack),
        )
    }
}

/// Disables interrupts and halts the current CPU indefinitely.
pub fn halt_loop() -> ! {
    disable_interrupts();

    loop {
        halt();
    }
}