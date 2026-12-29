// SPDX-License-Identifier: GPL-3.0-or-later

//! A file in the 64-bit form of TIFF whose directories, values and images all lie
//! past 4 GiB, without the memory or the disk that it would take: [`FarFile`].

use std::io::{self, Read, Seek, SeekFrom};

/// The bytes of the header of the 64-bit form, which alone lie before the hole.
const HEADER: u64 = 16;

/// The file that a builder wrote with a hole after its header
/// ([`TiffBuilder::hole`](super::tiff_builder::TiffBuilder::hole)). The bytes of the
/// hole read as 0xA5, which starts no sound directory and no image.
pub struct FarFile {
    bytes: Vec<u8>,
    hole: u64,
    at: u64,
}

impl FarFile {
    pub fn new(bytes: Vec<u8>, hole: u64) -> Self {
        Self { bytes, hole, at: 0 }
    }

    fn len(&self) -> u64 {
        self.bytes.len() as u64 + self.hole
    }

    /// The byte at `at`, which is inside the file.
    fn byte(&self, at: u64) -> u8 {
        let place = match at {
            _ if at < HEADER => at,
            _ if at < HEADER + self.hole => return 0xA5,
            _ => at - self.hole,
        };
        self.bytes[usize::try_from(place).unwrap()]
    }
}

impl Read for FarFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.len().saturating_sub(self.at);
        let count = usize::try_from(left).unwrap_or(usize::MAX).min(buf.len());
        for byte in &mut buf[..count] {
            *byte = self.byte(self.at);
            self.at += 1;
        }
        Ok(count)
    }
}

impl Seek for FarFile {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.at = match to {
            SeekFrom::Start(at) => at,
            SeekFrom::End(by) => self.len().strict_add_signed(by),
            SeekFrom::Current(by) => self.at.strict_add_signed(by),
        };
        Ok(self.at)
    }
}
