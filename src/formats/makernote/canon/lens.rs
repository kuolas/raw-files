// SPDX-License-Identifier: GPL-3.0-or-later

//! The lens's identifier and its focal lengths, from Canon's MakerNote.
//!
//! A Canon body names its lens by a number, which
//! [`Lens::identifier`](crate::Lens::identifier) gives. CameraSettings holds it for
//! every lens but an RF one. For an RF lens it holds one number, whatever the lens
//! is, and FileInfo has the lens's own.
//!
//! The CR3 notes give the places and what the files hold
//! (`docs/formats/cr3/makernote-and-metadata.md`, section 9).

use super::record::Record;
use crate::metadata::lens::LensIdentifier;
use crate::rational::Rational;

/// The place in CameraSettings of the lens's number.
const LENS_NUMBER: usize = 22;

/// The place in CameraSettings of the longest focal length.
const LONGEST_FOCAL_LENGTH: usize = 23;

/// The place in CameraSettings of the shortest focal length.
const SHORTEST_FOCAL_LENGTH: usize = 24;

/// The place in CameraSettings of how many units of the two focal lengths make a
/// millimeter: 1, 100 or 1,000 on the measured files.
const UNITS_PER_MILLIMETER: usize = 25;

/// The place in FileInfo of an RF lens's number.
const RF_LENS_NUMBER: usize = 61;

/// The lens's number in CameraSettings for every RF lens.
const RF_LENS: u16 = 61182;

/// The lens's number in CameraSettings where there is none, as on a compact, whose
/// lens is fixed.
const NO_LENS_NUMBER: u16 = 65535;

/// The longest focal length in CameraSettings where the camera does not know the lens's
/// range. One of the 138 public CR2 files holds it, with 1 as the shortest, for a picture
/// taken at 50 mm.
const NO_RANGE: u32 = 65535;

/// The lens's identifier, from CameraSettings, `settings`, and FileInfo,
/// `file_info`:
///
/// - [`LensIdentifier::CanonRf`] from FileInfo, where CameraSettings names an RF
///   lens;
/// - [`LensIdentifier::CanonEf`] from CameraSettings otherwise.
///
/// `None` for a number of 0, in either record, and for [`NO_LENS_NUMBER`]. `None`
/// too for an RF lens whose number FileInfo does not hold.
pub(super) fn identifier(settings: &Record, file_info: Option<&Record>) -> Option<LensIdentifier> {
    let known = |number: &u16| *number != 0;
    let number = settings.number(LENS_NUMBER)?;
    match u16::try_from(number).ok().filter(known)? {
        RF_LENS => {
            let number = file_info?.number(RF_LENS_NUMBER)?;
            let number = u16::try_from(number).ok().filter(known)?;
            Some(LensIdentifier::CanonRf(number))
        }
        NO_LENS_NUMBER => None,
        number => Some(LensIdentifier::CanonEf(number)),
    }
}

/// The lens's range that CameraSettings, `settings`, records, as
/// [`Lens::set_range`](crate::metadata::lens::Lens::set_range) takes it: the
/// shortest and the longest focal length, as fractions of a millimeter, and no
/// f-numbers.
///
/// A focal length is `None` when it is 0, or when the units are, as in the Exif tag
/// ([`Rational::known`]). Both are where the longest is [`NO_RANGE`].
pub(super) fn range(settings: &Record) -> [Option<Rational>; 4] {
    if settings.number(LONGEST_FOCAL_LENGTH) == Some(NO_RANGE) {
        return [None; 4];
    }
    let focal_length = |place| {
        Rational {
            numerator: settings.number(place)?,
            denominator: settings.number(UNITS_PER_MILLIMETER)?,
        }
        .known()
    };
    [
        focal_length(SHORTEST_FOCAL_LENGTH),
        focal_length(LONGEST_FOCAL_LENGTH),
        None,
        None,
    ]
}

#[cfg(test)]
mod tests;
