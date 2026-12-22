// SPDX-License-Identifier: GPL-3.0-or-later

//! Sony's encrypted directory, the SR2SubIFD: where it is, and how it is
//! read once decrypted.
//!
//! It is a TIFF directory with its values behind it, encrypted as one block
//! ([`keystream`]). Three tags of Sony's private directory, SR2Private, give
//! the block's offset, its length and its key. Every value offset inside the
//! block counts from the start of the file, not of the block.
//!
//! - [`EncryptedIfd::locate`] takes the three numbers when the file is
//!   opened. Their entries hold them, so that reads nothing.
//! - [`EncryptedIfd::read`] reads and decrypts the block, when the raw data
//!   is read and never at open (ADR026).
//! - [`DecryptedIfd`] gives its values by tag rule. It keeps the decrypted
//!   bytes with the directory, so that no value can be looked up in the file
//!   itself, where the bytes are still encrypted.
//!
//! The directory holds what develops the raw data, and `raw_levels` reads
//! it. `CameraFile::entries` does not list it (ADR025).
//!
//! The ARW notes say what it holds and which files showed it
//! (`docs/formats/arw/makernote-and-metadata.md`, section 5).

use std::io::{self, Read, Seek, SeekFrom};

use super::keystream;
use crate::containers::tiff::{Block, Ifd, Rule, Shape, ifd_in};
use crate::error::{Result, skip_damage};
use crate::io::{ByteOrder, Source};
use crate::limits::Limits;

/// The rules of the three tags of SR2Private that locate the block.
mod rules {
    use crate::containers::tiff::{FieldType, Held};

    pub(super) const OFFSET: Held<[u32; 1]> = Held::new(0x7200, &[FieldType::Long]);
    pub(super) const LENGTH: Held<[u32; 1]> = Held::new(0x7201, &[FieldType::Long]);
    pub(super) const KEY: Held<[u8; 4]> = Held::new(0x7221, &[FieldType::Undefined]);
}

/// Where a file's encrypted directory is, as SR2Private says. Nothing of it
/// is checked against the file until it is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::formats) struct EncryptedIfd {
    offset: u32,
    len: u32,
    key: u32,
    /// The byte order of the file, which is the directory's too.
    order: ByteOrder,
}

impl EncryptedIfd {
    /// The encrypted directory that `private`, a file's SR2Private, points
    /// at. `None` when one of the three tags is missing or breaks its rule.
    pub(in crate::formats) fn locate(private: &Ifd) -> Option<Self> {
        let [offset] = private.held(rules::OFFSET)?;
        let [len] = private.held(rules::LENGTH)?;
        let order = private.order();
        let key = order.u32(private.held(rules::KEY)?);
        Some(Self {
            offset,
            len,
            key,
            order,
        })
    }

    /// The directory, read from `src` and decrypted, within `limits`. The
    /// block is one value to them, so [`Limits::max_value_bytes`] caps it.
    ///
    /// `None` when the block is damaged or over a cap: when it does not lie
    /// inside the file, or does not decrypt into a directory whose every
    /// entry can be read and has its value inside the block. All 207 files
    /// measured give such a directory, so one that does not was decrypted
    /// with a wrong key, or is no directory.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(
        self,
        src: &mut Source<R>,
        limits: &Limits,
    ) -> Result<Option<DecryptedIfd>> {
        let len = u64::from(self.len);
        if len > limits.max_value_bytes() {
            return Ok(None);
        }
        let start = u64::from(self.offset);
        let Some(mut bytes) = skip_damage(src.bytes(start, len))? else {
            return Ok(None);
        };
        keystream::apply(self.key, &mut bytes);
        let block = Block::new(0, start..start + len);
        let mut decrypted = Source::new(Placed::new(start, bytes))?;
        let ifd = ifd_in(&mut decrypted, &block, self.offset, self.order, limits)?;
        Ok(ifd
            .ok()
            .filter(|ifd| ifd.invalid_entries() == 0)
            .map(|ifd| DecryptedIfd {
                ifd,
                src: decrypted,
            }))
    }
}

/// A decrypted directory, with the bytes its values are read from.
pub(super) struct DecryptedIfd {
    ifd: Ifd,
    src: Source<Placed>,
}

impl DecryptedIfd {
    /// The value of the tag `rule` names, as [`Ifd::get`] gives it.
    ///
    /// # Errors
    ///
    /// None that a file can cause: the bytes are in memory.
    pub(super) fn get<S: Shape>(&mut self, rule: Rule<S>) -> Result<Option<S::Output>> {
        self.ifd.get(&mut self.src, rule)
    }
}

/// Decrypted bytes at the place in the file they were read from, so that the
/// offsets inside them can be followed as written. What lies before them
/// reads as zeros, and the file ends with them.
struct Placed {
    start: u64,
    bytes: Vec<u8>,
    position: u64,
}

impl Placed {
    /// `bytes` as the end of a file, from its byte `start` on.
    fn new(start: u64, bytes: Vec<u8>) -> Self {
        Self {
            start,
            bytes,
            position: 0,
        }
    }
}

impl Read for Placed {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = match self.position.checked_sub(self.start) {
            None => {
                let before = usize::try_from(self.start - self.position).unwrap_or(usize::MAX);
                let len = before.min(buf.len());
                buf[..len].fill(0);
                len
            }
            Some(at) => {
                let rest = usize::try_from(at).ok().and_then(|at| self.bytes.get(at..));
                rest.unwrap_or_default().read(buf)?
            }
        };
        self.position += read as u64;
        Ok(read)
    }
}

impl Seek for Placed {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let position = match to {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(by) => (self.start + self.bytes.len() as u64).checked_add_signed(by),
            SeekFrom::Current(by) => self.position.checked_add_signed(by),
        };
        self.position = position.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.position)
    }
}

#[cfg(test)]
mod tests;
