// SPDX-License-Identifier: GPL-3.0-or-later

//! The lens the picture was taken with, from the Exif IFD: its make, its
//! model, its serial number and its range (ADR011).
//!
//! What the cameras write in these tags is in the format notes:
//! `docs/formats/nef/makernote-and-metadata.md`, section 8.5, and
//! `docs/formats/arw/makernote-and-metadata.md`, section 9.5.

use std::io::{Read, Seek};

use super::{rules, text};
use crate::containers::tiff::{Ifd, Rule, Text};
use crate::error::Result;
use crate::io::Source;
use crate::metadata::lens::Lens;
use crate::rational::Rational;

/// The lens the picture was taken with, from the Exif IFD `exif`: its
/// LensMake and LensSerialNumber, each read by [`text`], its LensModel
/// ([`lens_model`]), and its range ([`lens_specification`]). A file with none of these tags, or none
/// that can be read, gives a lens with every value `None`.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn lens<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Lens> {
    let recorded_make = text(src, exif, rules::LENS_MAKE)?;
    let recorded_model = lens_model(src, exif, rules::LENS_MODEL)?;
    let serial_number = text(src, exif, rules::LENS_SERIAL_NUMBER)?;
    let mut lens = Lens {
        recorded_make,
        recorded_model,
        serial_number,
        ..Lens::default()
    };
    lens.set_range(lens_specification(src, exif)?);
    Ok(lens)
}

/// The lens's model that the tag `rule` names in `ifd`, read by [`text`]: Exif's
/// LensModel, or a MakerNote's.
///
/// One made only of `-` characters is `None`: Sony writes `----`
/// for a manual lens, as the ILCE-7S does (sample 1582), and that names no
/// lens. Only the model is read this way; a model with dashes among other
/// characters, such as `FE 24-70mm F2.8 GM`, is kept.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(crate) fn lens_model<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<Text>,
) -> Result<Option<String>> {
    Ok(text(src, ifd, rule)?.filter(|model| !model.chars().all(|c| c == '-')))
}

/// The lens's range, from the Exif IFD `exif`'s LensSpecification: its
/// shortest and longest focal length, then the f-number at each, in the
/// order the tag stores them.
///
/// The tag must be of type RATIONAL and hold exactly four values. With any
/// other count it describes no range the reader can trust, and all four
/// are `None`, without a read. Each value is `None` when its numerator or
/// its denominator is zero ([`Rational::known`]). Exif writes 0/0 for a
/// value the camera did not know, such as the apertures of a lens that does
/// not report them.
///
/// # Errors
///
/// `Io` when the reader fails.
fn lens_specification<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
) -> Result<[Option<Rational>; 4]> {
    let values = exif.get(src, rules::LENS_SPECIFICATION)?;
    Ok(values.map_or([None; 4], |values| values.map(Rational::known)))
}

#[cfg(test)]
mod tests;
