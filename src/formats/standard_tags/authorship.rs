// SPDX-License-Identifier: GPL-3.0-or-later

//! Who made the picture and what they wrote about it, from IFD0 and the
//! Exif IFD. IFD0's texts are read from IFD0 alone, and nothing is read
//! from a MakerNote (ADR011).
//!
//! What the cameras write in these tags is in the format notes:
//! `docs/formats/nef/makernote-and-metadata.md`, section 8.8, and
//! `docs/formats/arw/makernote-and-metadata.md`, section 9.8.

use std::borrow::Cow;
use std::io::{Read, Seek};

use super::{rules, text};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::authorship::Authorship;
use crate::text::clean_lossy;

/// The texts that cameras write in ImageDescription by themselves, whatever
/// the picture shows, each as the whole text once cleaned: none is a
/// description.
///
/// Only a text measured files show a camera writes joins the list. Older
/// Sony bodies write `SONY DSC`, in ARW files and in JPEGs
/// (`docs/formats/arw/makernote-and-metadata.md`, section 9.8, and
/// `docs/formats/jpeg/container-and-metadata.md`, section 4).
const PLACEHOLDER_DESCRIPTIONS: [&str; 1] = ["SONY DSC"];

/// The 8 bytes that start a UserComment whose text is ASCII: the code
/// `ASCII` and three NULs (Exif 3.1, 4.6.4 and Table 4).
const ASCII_CODE: &[u8; 8] = b"ASCII\0\0\0";

/// Who made the picture and what they wrote about it. The artist, the
/// copyright notice and the description are IFD0's, from `ifd0`, and the
/// photographer, the editor, the title and the comment the Exif IFD's, from
/// `exif`.
///
/// IFD0's texts are read from IFD0 alone: the copies Sony writes in IFD1
/// and IFD2 are not read. The description ([`description`]) and the comment
/// ([`comment`]) are free text, and the others are read by [`text`]. A file
/// without one of the two directories gives none of its texts.
/// Nothing is read from a MakerNote.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn authorship<R: Read + Seek>(
    src: &mut Source<R>,
    ifd0: Option<&Ifd>,
    exif: Option<&Ifd>,
) -> Result<Authorship> {
    let mut authorship = Authorship::default();
    if let Some(ifd0) = ifd0 {
        authorship.artist = text(src, ifd0, rules::ARTIST)?;
        authorship.copyright = text(src, ifd0, rules::COPYRIGHT)?;
        authorship.description = description(src, ifd0)?;
    }
    if let Some(exif) = exif {
        authorship.photographer = text(src, exif, rules::PHOTOGRAPHER)?;
        authorship.editor = text(src, exif, rules::IMAGE_EDITOR)?;
        authorship.title = text(src, exif, rules::IMAGE_TITLE)?;
        authorship.comment = comment(src, exif)?;
    }
    Ok(authorship)
}

/// What the picture shows, from IFD0 `ifd0`'s ImageDescription, of type
/// ASCII or UTF-8. It is free text, cut at its first NUL and cleaned as
/// every text is, with its line breaks kept. It has no limit of 255 bytes,
/// only the cap on any one value.
///
/// `None` when the cleaned text is one of [`PLACEHOLDER_DESCRIPTIONS`],
/// whole, whatever the camera's Make: a text a camera writes by itself is
/// no description. A longer text that holds one, such as `SONY DSC` and a
/// caption, is a description.
///
/// # Errors
///
/// `Io` when the reader fails.
fn description<R: Read + Seek>(src: &mut Source<R>, ifd0: &Ifd) -> Result<Option<String>> {
    let Some(bytes) = ifd0.get(src, rules::IMAGE_DESCRIPTION)? else {
        return Ok(None);
    };
    Ok(clean_lossy(&bytes)
        .filter(|text| !PLACEHOLDER_DESCRIPTIONS.contains(&text.as_ref()))
        .map(Cow::into_owned))
}

/// A comment on the picture, from the Exif IFD `exif`'s UserComment, of
/// type UNDEFINED: the text after its 8-byte code, when the code is
/// [`ASCII_CODE`]. It is cut at its first NUL and cleaned as every text is,
/// with its line breaks kept. It has no limit of 255 bytes, only the cap on
/// any one value.
///
/// `None` under any other code: the undefined code of eight NULs, `JIS`,
/// `UNICODE`, which Exif defines as UTF-8, or a code Exif does not list.
/// `None` too when the value is no longer than its code, or of another
/// type.
///
/// # Errors
///
/// `Io` when the reader fails.
fn comment<R: Read + Seek>(src: &mut Source<R>, exif: &Ifd) -> Result<Option<String>> {
    let Some(bytes) = exif.get(src, rules::USER_COMMENT)? else {
        return Ok(None);
    };
    Ok(bytes
        .strip_prefix(ASCII_CODE)
        .and_then(clean_lossy)
        .map(Cow::into_owned))
}

#[cfg(test)]
mod tests;
