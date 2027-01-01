// SPDX-License-Identifier: GPL-3.0-or-later

//! The Canon MakerNote's IFD, read once, into a [`MakerNote`]. It holds the
//! Canon reader's side of the MakerNote readers' trait ([`Reader`]).
//!
//! The CR3 notes say where a MakerNote lies
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 7).

use std::io::{Read, Seek};

use crate::containers::tiff::Ifd;
use crate::entries::{Directory, Entries, Lookup};
use crate::error::Result;
use crate::formats::makernote::{Cipher, MakerNoteBlock, Picture, Reader};
use crate::formats::standard_tags::Standard;
use crate::io::Source;
use crate::limits::Limits;
use crate::metadata::Metadata;

/// A Canon MakerNote that an entry of the file leads to, its IFD read. A CR3's is
/// not read into one: a box holds it, and its reader keeps the directory itself.
#[derive(Debug)]
pub(in crate::formats) struct MakerNote {
    /// The IFD, which starts at the block's first byte. It was read inside the
    /// block, so every value read from it lies inside the block.
    ifd: Ifd,
}

impl MakerNote {
    /// The IFD, for the readers of a record that only one format asks for.
    pub(super) fn ifd(&self) -> &Ifd {
        &self.ifd
    }
}

/// The Canon reader's MakerNote. It keeps the default
/// [`preview_candidate`](Reader::preview_candidate), none.
impl Reader for MakerNote {
    /// `Canon`, the whole Make of every measured file.
    const MAKE: &'static [u8] = b"Canon";

    /// The Canon MakerNote of the file in `src` whose bytes are `block`, read
    /// within `limits`: the IFD at its start.
    ///
    /// No first byte tells Canon's MakerNote from another's. So one that is no
    /// directory, such as a Nikon one with its header, is [`Lookup::Skipped`],
    /// and never [`Lookup::Absent`]. One that is another maker's directory is
    /// listed as found, and gives no value ([`metadata`](fn@super::metadata)).
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn lookup<R: Read + Seek>(
        src: &mut Source<R>,
        block: &MakerNoteBlock,
        limits: &Limits,
    ) -> Result<Lookup<MakerNote>> {
        let ifd = block.makernote_ifd_at(src, 0, limits)?;
        Ok(ifd.map(|ifd| MakerNote { ifd }))
    }

    /// The metadata of the file: what the standard tags gave, with what the
    /// MakerNote records, as [`metadata`](fn@super::metadata) reads it for
    /// `picture`.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    fn metadata<R: Read + Seek>(
        &self,
        src: &mut Source<R>,
        standard: Standard,
        picture: Picture,
        _: Cipher,
    ) -> Result<Metadata> {
        super::metadata(src, &self.ifd, standard, picture)
    }

    /// Adds the MakerNote IFD to `entries`, as the directory `MakerNote`. Its
    /// next-IFD pointer is never followed: four measured files hold a number there
    /// that leads nowhere.
    fn add_entries(&self, entries: &mut Entries) {
        entries.push(Directory::MakerNote, &self.ifd);
    }

    /// No cipher: Canon's records are plain.
    fn cipher<R: Read + Seek>(&self, _: &mut Source<R>, _: &Metadata) -> Result<Cipher> {
        Ok(Cipher::None)
    }
}

#[cfg(test)]
mod tests;
