// SPDX-License-Identifier: GPL-3.0-or-later

//! The exposure the picture was taken with, from the Exif IFD: the ISO, the
//! exposure time, the f-number, the focal length, also in 35 mm terms, the
//! exposure bias and the subject distance. Each fraction is kept as stored
//! (ADR011).
//!
//! What the cameras write in these tags is in the format notes:
//! `docs/formats/nef/makernote-and-metadata.md`, sections 8.5 and 8.7, and
//! `docs/formats/arw/makernote-and-metadata.md`, section 9.7.

use std::io::{Read, Seek};

use super::rules;
use crate::containers::tiff::{First, Ifd, Rule};
use crate::error::Result;
use crate::io::Source;
use crate::metadata::exposure::{Exposure, SubjectDistance};
use crate::rational::{Rational, SignedRational};

/// The PhotographicSensitivity that Exif writes for a sensitivity of 65535
/// or more. It is a least value, which a RecommendedExposureIndex or an
/// ISOSpeed replaces when the file records one.
const ISO_65535_OR_MORE: u32 = 65535;

/// The exposure the picture was taken with, from the Exif IFD `exif`:
///
/// - the ISO, as [`iso`] reads it;
/// - the exposure time, the f-number and the focal length, as [`rational`]
///   reads them, and the exposure bias, as [`signed_rational`] reads it;
/// - the focal length in 35 mm terms, as [`focal_length_in_35mm_film`]
///   reads it;
/// - the subject distance, as [`subject_distance`] reads it.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn exposure<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Exposure> {
    Ok(Exposure {
        iso: iso(src, exif)?,
        exposure_time: rational(src, exif, rules::EXPOSURE_TIME)?,
        f_number: rational(src, exif, rules::F_NUMBER)?,
        focal_length: rational(src, exif, rules::FOCAL_LENGTH)?,
        focal_length_in_35mm_film: focal_length_in_35mm_film(exif),
        exposure_bias: signed_rational(src, exif, rules::EXPOSURE_BIAS_VALUE)?,
        subject_distance: subject_distance(src, exif)?,
    })
}

/// How far away the subject was, from the Exif IFD `exif`'s
/// SubjectDistance, of type RATIONAL, its first fraction read whatever
/// the count, as the exposure's other fractions are
/// ([`SubjectDistance::from_exif`]). Its numerator alone says infinity,
/// so it is not read through [`rational`], which drops a zero
/// denominator first.
///
/// # Errors
///
/// `Io` when the reader fails.
fn subject_distance<R: Read + Seek>(
    src: &mut Source<R>,
    exif: &Ifd,
) -> Result<Option<SubjectDistance>> {
    let recorded = exif.get(src, rules::SUBJECT_DISTANCE)?;
    Ok(recorded.and_then(SubjectDistance::from_exif))
}

/// The focal length in 35 mm terms, in whole millimeters, from the Exif
/// IFD `exif`'s FocalLengthIn35mmFilm. The tag must be exactly one SHORT,
/// the type and count the standard gives it. `None` when the value is
/// zero, which Exif writes for a focal length the camera did not know, as
/// the ILCE-7S does with a manual lens (sample 1582).
fn focal_length_in_35mm_film(exif: &Ifd) -> Option<u32> {
    let [millimeters] = exif.held(rules::FOCAL_LENGTH_IN_35MM_FILM)?;
    (millimeters > 0).then_some(millimeters)
}

/// The ISO the picture was taken at, from the Exif IFD `exif`.
///
/// It is the first value of the PhotographicSensitivity, of type SHORT,
/// LONG or IFD, read alone whatever the count ([`First`]). Exif gives two
/// of its values a meaning of their own: zero, a sensitivity the camera did
/// not know, and 65535 ([`ISO_65535_OR_MORE`]), one of 65535 or more. For
/// those, and when the tag is missing or cannot be read, the ISO is the
/// first value of the RecommendedExposureIndex, or else of the ISOSpeed.
/// Each is read the same way, and taken only when above zero. The two are
/// read only then. When neither gives one, a 65535 stands, since the
/// sensitivity was at least that, and anything else is `None`.
///
/// # Errors
///
/// `Io` when the reader fails.
fn iso<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Option<u32>> {
    let sensitivity = exif.get(src, rules::PHOTOGRAPHIC_SENSITIVITY)?;
    if let Some(iso) = sensitivity.filter(|&iso| iso != 0 && iso != ISO_65535_OR_MORE) {
        return Ok(Some(iso));
    }
    for rule in [rules::RECOMMENDED_EXPOSURE_INDEX, rules::ISO_SPEED] {
        if let Some(iso) = exif.get(src, rule)?.filter(|&iso| iso > 0) {
            return Ok(Some(iso));
        }
    }
    Ok(sensitivity.filter(|&iso| iso == ISO_65535_OR_MORE))
}

/// The first fraction of the tag `rule` names in `ifd`, which must be of
/// type RATIONAL, as stored, read alone whatever the count. `None` when its
/// numerator or its denominator is zero ([`Rational::known`]): Exif writes
/// a zero for a value the camera did not know.
///
/// # Errors
///
/// `Io` when the reader fails.
fn rational<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<First<Rational>>,
) -> Result<Option<Rational>> {
    let first = ifd.get(src, rule)?;
    Ok(first.and_then(|first| Rational::known(first.numerator, first.denominator)))
}

/// The first fraction of the tag `rule` names in `ifd`, which must be of
/// type SRATIONAL, as stored, read alone whatever the count. `None` only
/// when its denominator is zero ([`SignedRational::new`]): a zero bias,
/// such as 0/6, is a real value, no compensation.
///
/// # Errors
///
/// `Io` when the reader fails.
fn signed_rational<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    rule: Rule<First<SignedRational>>,
) -> Result<Option<SignedRational>> {
    let first = ifd.get(src, rule)?;
    Ok(first.and_then(|first| SignedRational::new(first.numerator, first.denominator).ok()))
}

#[cfg(test)]
mod tests;
