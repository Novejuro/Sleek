const BASE: u64 = 0xffff_ffff_8000_0000;
pub const PAGE: usize = 4096;
pub const WINDOW: usize = 32 * 1024 * 1024;

pub struct Segment<'a> {
    pub address: u64,
    pub data: &'a [u8],
    pub pages: usize,
    pub flags: u32,
}

pub struct Image<'a> {
    pub entry: u64,
    headers: &'a [u8],
    bytes: &'a [u8],
}

fn word(bytes: &[u8], index: usize) -> u64 {
    u64::from_le_bytes(bytes[index..index + 8].try_into().unwrap())
}

impl<'a> Image<'a> {
    // Only fixed-address, little-endian x86-64 executables from Sleek's linker.
    pub fn parse(bytes: &'a [u8]) -> Option<Self> {
        let header = bytes.get(..64)?;
        if &header[..7] != b"\x7fELF\x02\x01\x01"
            || word(header, 16) != 0x00000001_003e_0002
            || header[52..56] != [64, 0, 56, 0]
        {
            return None;
        }
        let offset = word(header, 32) as usize;
        let count = u16::from_le_bytes([header[56], header[57]]) as usize;
        let headers = bytes.get(offset..)?.get(..count * 56)?;
        let image = Self {
            entry: word(header, 24),
            headers,
            bytes,
        };
        let mut executable_entry = false;
        let mut next = BASE;
        for ph in headers.chunks_exact(56) {
            match word(ph, 0) as u32 {
                2 | 3 => return None, // dynamic loader or interpreter
                1 => {}
                _ => continue,
            }
            let start = word(ph, 16);
            let len = word(ph, 40);
            let end = start.checked_add(len)?;
            let flags = word(ph, 0) >> 32;
            if start < next
                || start % PAGE as u64 != 0
                || end > BASE + WINDOW as u64
                || len == 0
                || word(ph, 32) > len
                || !matches!(flags, 4 | 5 | 6)
            {
                return None;
            }
            let segment = image.segment(ph)?;
            if flags == 5 && (start..start + segment.data.len() as u64).contains(&image.entry) {
                executable_entry = true;
            }
            next = end;
        }
        executable_entry.then_some(image)
    }

    fn segment(&self, ph: &[u8]) -> Option<Segment<'a>> {
        let data = self
            .bytes
            .get(word(ph, 8) as usize..)?
            .get(..word(ph, 32) as usize)?;
        Some(Segment {
            address: word(ph, 16),
            data,
            pages: (word(ph, 40) as usize).div_ceil(PAGE),
            flags: (word(ph, 0) >> 32) as u32,
        })
    }

    pub fn segments(&self) -> impl Iterator<Item = Segment<'a>> + '_ {
        self.headers
            .chunks_exact(56)
            .filter(|ph| word(ph, 0) as u32 == 1)
            .map(|ph| self.segment(ph).unwrap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_load_bounds_entry_and_permissions() {
        let mut elf = [0u8; 120];
        elf[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
        elf[52..58].copy_from_slice(&[64, 0, 56, 0, 1, 0]);
        for (i, v) in [
            (16, 0x1003e0002u64),
            (24, BASE),
            (32, 64),
            (64, 0x500000001),
            (80, BASE),
            (96, 120),
            (104, 4097),
        ] {
            elf[i..i + 8].copy_from_slice(&v.to_le_bytes());
        }
        let segment = Image::parse(&elf).unwrap().segments().next().unwrap();
        assert_eq!(
            (segment.address, segment.pages, segment.flags),
            (BASE, 2, 5)
        );
        for n in 0..elf.len() {
            assert!(Image::parse(&elf[..n]).is_none())
        }
        for (i, v) in [
            (24, BASE + 120),
            (32, u64::MAX),
            (68, 7),
            (72, u64::MAX),
            (104, u64::MAX),
        ] {
            let mut bad = elf;
            bad[i..i + 8].copy_from_slice(&v.to_le_bytes());
            assert!(Image::parse(&bad).is_none());
        }
    }
}
