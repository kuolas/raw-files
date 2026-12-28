// SPDX-License-Identifier: GPL-3.0-or-later

//! A DNG's LinearizationTable, which turns the numbers a file stores into
//! samples on a linear scale (`docs/formats/dng/raw-data.md`, section 5).

use std::io::{Read, Seek};

use crate::containers::tiff::Ifd;
use crate::containers::tiff::tags::LINEARIZATION_TABLE;
use crate::error::{Error, Result};
use crate::io::Source;

/// The sample that each stored number stands for. It has one entry at least.
#[derive(Debug)]
pub(in crate::formats) struct Curve {
    entries: Vec<u16>,
}

impl Curve {
    /// The table of `ifd`, the directory of raw data. `None` when it has none,
    /// and the stored numbers are the samples.
    ///
    /// # Errors
    ///
    /// - `Malformed`, at the directory's offset, when the tag holds anything
    ///   but 16-bit numbers, or none, and when it cannot be read. Without the table, the stored numbers would be
    ///   on a scale that nothing names;
    /// - `LimitExceeded` when it is longer than the cap on one value;
    /// - `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Self>> {
        if !ifd.records(LINEARIZATION_TABLE) {
            return Ok(None);
        }
        let entries: Option<Vec<u16>> = ifd
            .u32s(src, LINEARIZATION_TABLE)?
            .and_then(|entries| entries.into_iter().map(|n| n.try_into().ok()).collect());
        match entries {
            Some(entries) if !entries.is_empty() => Ok(Some(Self { entries })),
            _ => Err(Error::malformed(
                "the raw data's linearization table is no list of 16-bit numbers",
                ifd.offset(),
            )),
        }
    }

    /// The sample that `stored` stands for. A number past the table's end
    /// stands for its last entry (DNG 1.7.1.0, p. 99).
    #[inline]
    pub(super) fn sample(&self, stored: u16) -> u16 {
        match self.entries.get(usize::from(stored)) {
            Some(&sample) => sample,
            None => self.entries[self.entries.len() - 1],
        }
    }

    /// The table without the entries that no stored number of `bits` bits
    /// reaches, which are no samples. `bits` is 1 to 16.
    pub(super) fn within(mut self, bits: u32) -> Self {
        self.entries.truncate(1 << bits);
        self
    }

    /// The largest sample of the table.
    fn largest(&self) -> u16 {
        self.entries.iter().max().copied().unwrap_or_default()
    }

    /// The bits of the largest sample of the table, and 1 when that is zero.
    pub(super) fn bit_depth(&self) -> u32 {
        (u16::BITS - self.largest().leading_zeros()).max(1)
    }

    /// The largest sample of the table that is not above `level`. `None` when
    /// every one is.
    pub(in crate::formats) fn at_or_below(&self, level: f32) -> Option<u16> {
        // The specification does not say that a table never falls.
        let samples = self.entries.iter().copied();
        samples.filter(|&sample| f32::from(sample) <= level).max()
    }
}

#[cfg(test)]
mod tests;
