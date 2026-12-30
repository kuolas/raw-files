// SPDX-License-Identifier: GPL-3.0-or-later

//! The JPEG pictures of a CR3, up to three: the thumbnail, the preview and the
//! full-size picture.
//!
//! [`candidates`] says where each may lie. The shared finder then checks that a
//! JPEG is there, and measures it from its own frame header
//! ([`preview_finder::check`](crate::formats::preview_finder::check)). So the
//! sizes that the boxes state are not read.
//!
//! A file with HDR PQ on holds its pictures as HEVC. Such a picture needs the
//! decoder's configuration, which lies in another box, so its bytes alone are no
//! picture. It is no candidate (ADR009).
//!
//! Where the pictures lie is in the CR3 notes
//! (`docs/formats/cr3/container-and-previews.md`, sections 5 and 6).

use std::io::{Read, Seek};

use super::canon_box;
use super::tracks::{description, first_sample, place, tracks, u8_in, u32_in};
use crate::box_types::{canon, extended};
use crate::error::Result;
use crate::file_box::FileBox;
use crate::formats::preview_finder::Candidate;
use crate::io::Source;

/// Where the JPEG starts in the payload of `THMB` and of `PRVW`.
const JPEG_AT: u64 = 16;

/// Where the payload of `THMB` gives the length of its JPEG.
const THUMBNAIL_LENGTH_AT: u64 = 8;

/// Where the payload of `PRVW` gives it.
const PREVIEW_LENGTH_AT: u64 = 12;

/// Where the pictures of the file whose boxes are `boxes` may lie: the
/// thumbnail, the preview, then the full-size picture. Damage to one costs that
/// one alone.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn candidates<R: Read + Seek>(
    src: &mut Source<R>,
    boxes: &[FileBox],
) -> Result<Vec<Candidate>> {
    let thumbnail = canon_box(boxes).and_then(|canon| canon.child(canon::THMB));
    let preview = boxes
        .iter()
        .find(|file_box| file_box.extended_type() == Some(extended::CANON_PREVIEW))
        .and_then(|holder| holder.child(canon::PRVW));
    let mut candidates = Vec::new();
    for (picture, length_at) in [
        (thumbnail, THUMBNAIL_LENGTH_AT),
        (preview, PREVIEW_LENGTH_AT),
    ] {
        if let Some(picture) = picture {
            candidates.extend(in_box(src, picture, length_at)?);
        }
    }
    candidates.extend(full_size(src, boxes)?);
    Ok(candidates)
}

/// The JPEG that `picture`, a `THMB` or a `PRVW` box, holds, with its length
/// `length_at` bytes into the payload.
///
/// `None` for a box of another version than 0, which holds no JPEG, and for a
/// JPEG that would go past the end of the box.
///
/// # Errors
///
/// `Io` when the reader fails.
fn in_box<R: Read + Seek>(
    src: &mut Source<R>,
    picture: &FileBox,
    length_at: u64,
) -> Result<Option<Candidate>> {
    if u8_in(src, picture, 0)? != Some(0) {
        return Ok(None);
    }
    let Some(length) = u32_in(src, picture, length_at)?.map(u64::from) else {
        return Ok(None);
    };
    Ok(place(picture, JPEG_AT, length).map(|offset| Candidate { offset, length }))
}

/// The full-size picture: the first sample of the first track, where the track's
/// description is a `CRAW` box that holds a `JPEG` one.
///
/// # Errors
///
/// `Io` when the reader fails.
fn full_size<R: Read + Seek>(src: &mut Source<R>, boxes: &[FileBox]) -> Result<Option<Candidate>> {
    let Some(track) = tracks(boxes).next() else {
        return Ok(None);
    };
    let is_jpeg = description(track)
        .is_some_and(|coded| coded.box_type() == canon::CRAW && coded.child(canon::JPEG).is_some());
    if !is_jpeg {
        return Ok(None);
    }
    Ok(first_sample(src, track)?.map(|sample| Candidate {
        offset: sample.start,
        length: sample.end - sample.start,
    }))
}

#[cfg(test)]
mod tests;
