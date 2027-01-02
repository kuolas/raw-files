// SPDX-License-Identifier: GPL-3.0-or-later

//! A record of Canon's MakerNote: a run of numbers of one type, where the place
//! of a number says what it is.
//!
//! The CR3 notes list the records (`docs/formats/cr3/makernote-and-metadata.md`,
//! section 8). As there, a place counts from 0, and number 0 is the length of the
//! record in bytes.

use std::io::{Read, Seek};

use crate::containers::tiff::{Ifd, Rule};
use crate::error::Result;
use crate::io::Source;

/// The numbers of a record, whose length was checked where it has one.
#[derive(Debug)]
pub(super) struct Record(Vec<u32>);

impl Record {
    /// The record that `rule` names in `ifd`, all of whose numbers have the one
    /// type of the rule.
    ///
    /// `None` when the tag is missing or breaks its rule, and when number 0 is not
    /// the record's length in bytes. It is on every measured file whose MakerNote
    /// is as the camera wrote it, so other bytes are then in the record's place.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(
        src: &mut Source<R>,
        ifd: &Ifd,
        rule: Rule<Vec<u32>>,
    ) -> Result<Option<Self>> {
        let Some(numbers) = ifd.get(src, rule)? else {
            return Ok(None);
        };
        let recorded = numbers.first().map(|&len| u64::from(len));
        let len = ifd.entry(rule.tag()).map(|entry| entry.value_len());
        Ok((recorded.is_some() && recorded == len).then_some(Self(numbers)))
    }

    /// The numbers of the tag that `rule` names in `ifd`, which has no length in front.
    /// So nothing says that they are where the camera wrote them.
    ///
    /// `None` when the tag is missing or breaks its rule.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn without_length<R: Read + Seek>(
        src: &mut Source<R>,
        ifd: &Ifd,
        rule: Rule<Vec<u32>>,
    ) -> Result<Option<Self>> {
        Ok(ifd.get(src, rule)?.map(Self))
    }

    /// The number at `place`, as stored. `None` past the record's end: a newer body
    /// writes more numbers there than an older one.
    pub(super) fn number(&self, place: usize) -> Option<u32> {
        self.0.get(place).copied()
    }

    /// The number at `place` of a record of SHORTs, read as signed: the type says
    /// unsigned, and Canon stores negative numbers in it. `None` past the record's end.
    pub(super) fn signed_short(&self, place: usize) -> Option<i32> {
        let number = u16::try_from(self.number(place)?).ok()?;
        Some(i32::from(number.cast_signed()))
    }

    /// The number at `place` of a record of LONGs, read as signed, for the same reason.
    /// `None` past the record's end.
    pub(super) fn signed_long(&self, place: usize) -> Option<i32> {
        self.number(place).map(u32::cast_signed)
    }
}

#[cfg(test)]
mod tests;
