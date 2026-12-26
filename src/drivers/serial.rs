use crate::arch::x86_64::io::{
    inb, outb
};

/// Represents a UART serial port.
pub struct SerialPort {
    base: u16,
}

impl SerialPort {
    const THR: u16 = 0;
    const IER: u16 = 1;
    const FCR: u16 = 2;
    const LCR: u16 = 3;
    const MCR: u16 = 4;
    const LSR: u16 = 5;

    const DLL: u16 = 0;
    const DLM: u16 = 1;

    /// Creates a serial port at the specified base address.
    pub const fn new(base: u16) -> Self {
        Self {
            base: base
        }
    }

    /// Reads a UART register.
    unsafe fn read(&self, offset: u16) -> u8 {
        unsafe {
            inb(self.base + offset)
        }
    }

    /// Writes a UART register.
    unsafe fn write(&self, offset: u16, value: u8) {
        unsafe {
            outb(self.base + offset, value)
        }
    }

    /// Initializes the UART with 115200 baud and 8N1.
    ///
    /// # Safety
    /// The caller must ensure that the port refers to a valid
    /// UART device and that access is exclusive.
    pub unsafe fn init(&mut self) {
        unsafe {
            // Disable interrupts.
            self.write(Self::LCR, 0x03);
            self.write(Self::IER, 0x00);

            // Enable DLAB and set the baud rate.
            self.write(Self::LCR, 0x80);
            self.write(Self::DLL, 0x01);
            self.write(Self::DLM, 0x00);

            // Configure 8N1 and disable DLAB.
            self.write(Self::LCR, 0x03);

            // Enable and clear FIFO buffers.
            self.write(Self::FCR, 0x07);

            // Assert DTR and RTS.
            self.write(Self::MCR, 0x03);
        }
    }

    /// Writes a byte to the serial port.
    ///
    /// # Safety
    /// The UART must be initialized and exclusively accessible.
    pub unsafe fn write_byte(&mut self, byte: u8) {
        unsafe {
            while self.read(Self::LSR) & 0x20 == 0 {
                core::hint::spin_loop();
            }

            self.write(Self::THR, byte);
        }
    }
}