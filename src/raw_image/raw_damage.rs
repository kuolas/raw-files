// SPDX-License-Identifier: GPL-3.0-or-later

//! The damage that decoding a raw image met.

use crate::ValueError;

/// The damage that decoding a raw image met, on an image that is still worth
/// having.
///
/// A damaged file may lose a few samples or half a picture. The image keeps
/// the others, and this says how many the decoder knows to be lost. A program
/// can then warn, or refuse the picture by its own measure. An image whose
/// decoding met no damage has no `RawDamage` at all.
///
/// **Not all damage can be told.** A wrong value inside the range looks like
/// any other. A DNG can record a checksum of its raw data, which raw-files does not
/// check, and none is known in a NEF or an ARW file.
/// Compressed samples build on earlier ones, so one wrong bit can change
/// thousands of them and leave each inside the range. So an image with no
/// `RawDamage` is not proof that its file is whole.
///
/// The samples counted are of two kinds:
///
/// - [`out_of_range_samples`](Self::out_of_range_samples): decoded to a
///   value the file's layout cannot hold, and given the nearest value it
///   can;
/// - [`missing_samples`](Self::missing_samples): not decoded, and left
///   zero, such as those a camera left out at the end of its data.
///
/// It is `Clone` and not `Copy`, since it may gain a list of the places.
/// There is no `Default`: damage to no sample is none, and
/// [`new`](Self::new) refuses it.
///
/// # Examples
///
/// A program that refuses a picture that lost more than one sample in a
/// hundred, tested without a damaged file:
///
/// ```
/// use raw_files::{RawDamage, Size};
///
/// fn is_usable(size: Size, damage: Option<&RawDamage>) -> bool {
///     damage.is_none_or(|damage| damage.missing_samples() <= size.area() / 100)
/// }
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let size = Size { width: 6000, height: 4000 };
/// let cut_short = RawDamage::new(0, 12_000_000)?.with_offset(31_457_280);
/// assert!(!is_usable(size, Some(&cut_short)));
/// assert!(is_usable(size, None));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RawDamage {
    out_of_range_samples: u64,
    missing_samples: u64,
    offset: Option<u64>,
}

impl RawDamage {
    /// Damage to `out_of_range_samples` samples that were given the nearest
    /// value they can have, and to `missing_samples` that were left zero.
    ///
    /// # Errors
    ///
    /// [`ValueError::NoDamagedSamples`]: both numbers are zero.
    pub fn new(out_of_range_samples: u64, missing_samples: u64) -> Result<Self, ValueError> {
        if out_of_range_samples == 0 && missing_samples == 0 {
            return Err(ValueError::NoDamagedSamples);
        }
        Ok(Self {
            out_of_range_samples,
            missing_samples,
            offset: None,
        })
    }

    /// The damage, first met at byte `offset` of the file.
    #[must_use]
    pub fn with_offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    /// How many samples decoded to a value out of range, and were given the
    /// nearest value in it.
    #[must_use]
    pub fn out_of_range_samples(&self) -> u64 {
        self.out_of_range_samples
    }

    /// How many samples could not be decoded, and were left zero.
    #[must_use]
    pub fn missing_samples(&self) -> u64 {
        self.missing_samples
    }

    /// Where the first damage was met, in bytes from the start of the file.
    /// It is a place in the file and not in the picture, since some files
    /// store their samples by columns or in tiles. `None` when it was not
    /// set.
    #[must_use]
    pub fn offset(&self) -> Option<u64> {
        self.offset
    }

    /// Checks that an image of `held` samples can have this damage.
    ///
    /// # Errors
    ///
    /// [`DamagedSamplesOutOfRange`](ValueError::DamagedSamplesOutOfRange).
    pub(super) fn check_samples(&self, held: u64) -> Result<(), ValueError> {
        let damaged = self.out_of_range_samples.checked_add(self.missing_samples);
        if damaged.is_none_or(|damaged| damaged > held) {
            return Err(ValueError::DamagedSamplesOutOfRange);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
