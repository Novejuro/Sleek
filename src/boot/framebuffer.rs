/// Describes the framebuffer provided by the bootloader.
#[repr(C)]
pub struct FramebufferInfo {
    pub base: u64,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub format: u32,
}

impl FramebufferInfo {
    pub const NONE: u32 = 0;
    pub const RGBX: u32 = 1;
    pub const BGRX: u32 = 2;

    /// Returns whether the pixel format is supported.
    pub fn is_supported(&self) -> bool {
        matches!(self.format, Self::RGBX | Self::BGRX)
    }

    /// Checks whether the framebuffer description is valid.
    pub fn is_valid(&self) -> bool {
        if !self.is_supported() {
            return false;
        }

        if self.width == 0 || self.height == 0 {
            return false;
        }

        if self.stride < self.width {
            return false;
        }

        let pixels = self.stride as u64 * self.height as u64;

        let Some(required_size) = pixels.checked_mul(4) else {
            return false;
        };

        self.size >= required_size
            && self.base.checked_add(self.size).is_some()
    }
}

const _: () = {
    assert!(core::mem::size_of::<FramebufferInfo>() == 32);
};