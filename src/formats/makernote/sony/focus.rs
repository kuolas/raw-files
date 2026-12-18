// SPDX-License-Identifier: GPL-3.0-or-later

//! The focus point the Sony MakerNote records: the frame and the center
//! from FocusLocation, and the area's size from FocusFrameSize. A shot in
//! manual focus gives none.
//!
//! The ARW notes say what each focus tag records
//! (`docs/formats/arw/makernote-and-metadata.md`, section 9.6).

use std::io::{Read, Seek};

use super::block::MakerNote;
use super::rules;
use crate::containers::tiff::Rule;
use crate::error::Result;
use crate::geometry::{Point, Size};
use crate::io::Source;
use crate::metadata::focus::{Focus, FocusOrigin};

/// Where the camera focused, as `makernote` records it: the frame and the
/// center of the focus area from FocusLocation ([`location`]), and the
/// area's size from FocusFrameSize when it records one ([`area`]).
///
/// The point is given as recorded, in the frame as the camera framed it,
/// which is not always the image size raw-files reports. Whether focus
/// was confirmed is never set: no plain tag records it.
///
/// FocusLocation2 is read only when FocusLocation gives no location,
/// missing or of another shape. No sample has FocusLocation2 alone, so
/// such a file is unchecked.
///
/// `None` when `manual` says that the shot is in manual focus, or when
/// neither tag gives a location. A shot in manual focus still records a
/// location, the frame's exact center, with FocusMode 0 (samples 1310 and
/// 1311). The camera did not focus on that point, so manual focus gives
/// none, whatever FocusLocation holds (ADR012). Nothing else in the plain
/// tags says that no autofocus took place, so any other focus mode, or
/// none, keeps the point. `None` too when [`Focus::new`] refuses the
/// location, for a frame with a zero side or a center off the frame, or
/// when [`Focus::with_size`] refuses an area that does not fit inside the
/// frame around the center.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn focus<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    manual: bool,
) -> Result<Option<Focus>> {
    if manual {
        return Ok(None);
    }
    let mut found = location(src, makernote, rules::FOCUS_LOCATION)?;
    if found.is_none() {
        found = location(src, makernote, rules::FOCUS_LOCATION2)?;
    }
    let Some(focus) =
        found.and_then(|(frame, center)| Focus::new(frame, center, FocusOrigin::Recorded).ok())
    else {
        return Ok(None);
    };
    // An area that `with_size` refuses costs the whole point. Such a
    // record cannot be used, and gives no focus on every format (ADR012).
    Ok(match area(src, makernote)? {
        Some(size) => focus.with_size(size).ok(),
        None => Some(focus),
    })
}

/// The frame and the center that `makernote`'s tag `tag`, FocusLocation or
/// FocusLocation2, records: its four SHORTs, the frame's width and height,
/// then the center's x and y. `None` when the tag is missing or breaks its
/// rule. The values are checked by [`Focus::new`].
///
/// # Errors
///
/// `Io` when the reader fails.
fn location<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
    rule: Rule<[u32; 4]>,
) -> Result<Option<(Size, Point)>> {
    let Some([width, height, x, y]) = makernote.ifd.get(src, rule)? else {
        return Ok(None);
    };
    Ok(Some((Size { width, height }, Point { x, y })))
}

/// The size of the focus area that `makernote`'s FocusFrameSize records:
/// the first two of its three 16-bit numbers, the area's width and height,
/// in the MakerNote's byte order. The third is not read.
///
/// `None` when the tag is missing or breaks its rule, and when it records a
/// width or a height of zero, which on Sony says only that no size is
/// recorded (ADR012). The point is then kept without a size.
///
/// # Errors
///
/// `Io` when the reader fails.
fn area<R: Read + Seek>(src: &mut Source<R>, makernote: &MakerNote) -> Result<Option<Size>> {
    let Some([width0, width1, height0, height1, ..]) =
        makernote.ifd.get(src, rules::FOCUS_FRAME_SIZE)?
    else {
        return Ok(None);
    };
    let order = makernote.ifd.order();
    let width = u32::from(order.u16([width0, width1]));
    let height = u32::from(order.u16([height0, height1]));
    Ok((width != 0 && height != 0).then_some(Size { width, height }))
}

#[cfg(test)]
mod tests;
