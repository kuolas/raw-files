// SPDX-License-Identifier: GPL-3.0-or-later

//! The Nikon MakerNote's CropHiSpeed, and placing a focus point on a crop:
//! a recorded position on the cropped picture, and the points a record
//! names, placed from the body's table, as the table's whole layout is.
//!
//! On a crop mode, DX, 1:1 or 16:9, the frame AFInfo2 records stays the
//! camera's full output, while the picture is cut from it. CropHiSpeed
//! tells a crop apart: its cropped size differs from its original size.
//! The parts, in the order a point is placed:
//!
//! - [`crop_hi_speed`] reads CropHiSpeed;
//! - [`in_crop`] places a recorded position on the cropped picture: on
//!   CropArea in a raw file, on the JPEG's own pixels in a JPEG;
//! - [`placed`] places the points a record names from the body's table, in
//!   the frame or the window [`placed_frame`] gives;
//! - [`placed_layout`] places every point of the table there, whatever
//!   the record names.
//!
//! What a crop's values mean depends on what it cut ([`Cut`]). A DX crop,
//! which cuts both sides, records fractions of the cropped picture, and
//! its point is scaled onto it. A 1:1 or 16:9 crop, which keeps one side,
//! records positions in the full frame, and its center moves back by the
//! origin of the picture's window.
//!
//! A record is checked first as recorded, in the full frame, as on any
//! file. One that does not hold there gives no focus point on a crop
//! either. Nothing the block holds is an error: a CropHiSpeed that is
//! missing or breaks its rule reads as no crop (ADR012).
//!
//! The NEF notes give what each crop records, with the shots that showed
//! it (`docs/formats/nef/makernote-and-metadata.md`, section 8.6). The
//! D600's windows are in its record (`docs/formats/nef/autofocus-points.md`,
//! sections 2.6 and 2.9). A sample cited here by number is the file of
//! that number on raw.pixls.us.

use std::cmp::Ordering;
use std::io::{Read, Seek};

use super::af_info2::{FocusRecord, NamedPoints};
use super::block::MakerNote;
use super::metadata::CropArea;
use super::rules;
use crate::error::Result;
use crate::formats::makernote::points::PointTable;
use crate::geometry::{Point, Size};
use crate::io::Source;
use crate::metadata::focus::{
    Focus, FocusLayoutPoint, FocusOrigin, FocusPoint, FocusPoints, PlacedFocusLayout, check_point,
    scale,
};

/// What CropHiSpeed records of a crop
/// ([`CROP_HI_SPEED`](super::CROP_HI_SPEED)). Its two sizes count the
/// sensor's pixels, so they are only compared with each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CropHiSpeed {
    /// The crop setting, its first value, such as 11 for FX uncropped.
    pub(super) mode: u32,
    /// The original width and height, those of the uncropped picture.
    original: Size,
    /// The cropped width and height.
    cropped: Size,
    /// The crop's left column and top row, its sixth and seventh values,
    /// in the sensor's pixels: (0, 0) uncropped. A point placed from a
    /// table requires it to be the origin of the crop's window
    /// ([`placed_frame`]).
    origin: Point,
}

impl CropHiSpeed {
    /// Whether the crop kept the whole picture: its cropped size equals its
    /// original size.
    pub(super) fn is_uncropped(self) -> bool {
        self.cropped == self.original
    }

    /// What this crop cut, by its cropped size against its original size on
    /// each side. `None` for no crop, the two sizes equal, and for a crop
    /// that fits neither shape, such as one with a cropped side larger than
    /// its original.
    fn cut(self) -> Option<Cut> {
        let (original, cropped) = (self.original, self.cropped);
        match (
            cropped.width.cmp(&original.width),
            cropped.height.cmp(&original.height),
        ) {
            (Ordering::Less, Ordering::Less) => Some(Cut::Both),
            (Ordering::Less, Ordering::Equal) => Some(Cut::Width),
            (Ordering::Equal, Ordering::Less) => Some(Cut::Height),
            _ => None,
        }
    }
}

/// What a crop cut from the camera's full output, as CropHiSpeed tells it
/// ([`CropHiSpeed::cut`]), which decides what its recorded focus point
/// means on the cropped picture ([`in_crop`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cut {
    /// Both sides, as a DX crop does: the point records fractions of the
    /// cropped picture.
    Both,
    /// The width, keeping the height, as a 1:1 crop of a landscape frame
    /// does: the point records a position in the full frame.
    Width,
    /// The height, keeping the width, as a 16:9 crop of a 3:2 frame does:
    /// the point records a position in the full frame.
    Height,
}

/// What [`in_crop`] places a crop's focus point on: the picture, in the
/// pixels it is measured in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Onto {
    /// CropArea's size: the visible rectangle of the stored raw data, in
    /// a file whose MakerNote holds a CropArea that gave one.
    CropArea(Size),
    /// The size of a JPEG's own pixels, as its frame header gives it, in a
    /// file whose MakerNote holds no CropArea: the `pixels` [`metadata`]
    /// gives [`in_crop`] for a JPEG's picture (ADR015).
    ///
    /// [`metadata`]: fn@super::metadata
    Pixels(Size),
}

/// What `makernote`'s CropHiSpeed records of the crop. `None` when the tag
/// is missing, breaks its rule or stores its values outside the block: the
/// file is then read as no crop. Its image area is then none, or, for a
/// missing tag, the body's sensor format from raw-files' table
/// ([`camera_settings`](super::settings::camera_settings)).
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn crop_hi_speed<R: Read + Seek>(
    src: &mut Source<R>,
    makernote: &MakerNote,
) -> Result<Option<CropHiSpeed>> {
    let Some(ifd) = makernote.tagged() else {
        return Ok(None);
    };
    let Some(
        [
            mode,
            original_width,
            original_height,
            cropped_width,
            cropped_height,
            left,
            top,
        ],
    ) = ifd.get(src, rules::CROP_HI_SPEED)?
    else {
        return Ok(None);
    };
    Ok(Some(CropHiSpeed {
        mode,
        original: Size {
            width: original_width,
            height: original_height,
        },
        cropped: Size {
            width: cropped_width,
            height: cropped_height,
        },
        origin: Point { x: left, y: top },
    }))
}

/// The focus point `record` describes, placed on the cropped picture when
/// the file is a crop, and as recorded otherwise. `None` when the record
/// is refused as recorded, or when the file is a crop it cannot be placed
/// on.
///
/// The record is checked first, as recorded, in its own frame
/// ([`FocusRecord::focus`]). A center outside that frame, or an area that
/// does not fit around it there, gives none, even where placing it on the
/// cropped picture would make it fit.
///
/// A file is a crop when `crop` records a cropped size that differs from
/// its original size. The picture the point is placed on ([`Onto`]) is
/// CropArea, when `crop_area` gives one, or else `pixels`, a JPEG's own
/// pixels (ADR015). A crop with neither, as in a raw file without a
/// CropArea, is read as recorded. The D810 is why: it writes a cropped
/// width four pixels short on an uncropped file, and no CropArea (sample
/// 2036). A CropArea that cannot be used, as in any JPEG, gives none.
/// Then, by what the crop cut ([`CropHiSpeed::cut`]):
///
/// - **A crop that cuts both sides** (DX) records fractions of the cropped
///   picture. The point is scaled onto the picture by [`Focus::scaled_to`],
///   and the frame becomes the picture's size.
/// - **A crop that keeps one side** (1:1, 16:9) records positions in the
///   full frame, of which the picture is the centered window. On a JPEG's
///   pixels, the window has the JPEG's shape ([`window_of_shape`]). The
///   center moves back by the window's origin ([`shifted`]), the area is
///   kept, and the frame becomes the window. The window's kept side must
///   equal the frame's: on a small raw, CropArea counts stored pixels and
///   the frame the full output, so the file gives none. The moved record is
///   checked again, in the window.
///
/// A CropHiSpeed that fits neither shape gives none, except in a file with
/// neither a CropArea nor `pixels`, which is read as recorded.
pub(super) fn in_crop(
    record: FocusRecord,
    crop: Option<CropHiSpeed>,
    crop_area: CropArea,
    pixels: Option<Size>,
) -> Option<Focus> {
    // `Focus::new` refuses a frame with a zero side here, so the old frame
    // whose sides `scaled_to` divides by below has no zero side.
    let focus = record.focus()?;
    let Some(crop) = crop else {
        return Some(focus);
    };
    if crop.cropped == crop.original {
        return Some(focus);
    }
    let onto = match (crop_area, pixels) {
        (CropArea::Rectangle(window), _) => Onto::CropArea(window.size),
        (CropArea::Unusable, _) => return None,
        (CropArea::Absent, None) => return Some(focus),
        (CropArea::Absent, Some(pixels)) => Onto::Pixels(pixels),
    };
    let cut = crop.cut()?;
    let FocusRecord { frame, center, .. } = record;
    let window = match (cut, onto) {
        (Cut::Both, Onto::CropArea(size) | Onto::Pixels(size)) => {
            return focus.scaled_to(size).ok();
        }
        (_, Onto::CropArea(window)) => window,
        (_, Onto::Pixels(pixels)) => window_of_shape(frame, cut, pixels)?,
    };
    if (cut == Cut::Height && window.width != frame.width)
        || (cut == Cut::Width && window.height != frame.height)
    {
        return None;
    }
    // `Focus` cannot move its center, so the moved point is built anew,
    // with the area and the in-focus byte as recorded.
    FocusRecord {
        frame: window,
        center: Point {
            x: shifted(center.x, frame.width, window.width)?,
            y: shifted(center.y, frame.height, window.height)?,
        },
        ..record
    }
    .focus()
}

/// The centered window of the recorded frame `frame` that a crop which cut
/// one side, `cut`, shows on a JPEG of `pixels`, in the frame's pixels.
/// Its kept side is the frame's length, and its cut side that length times
/// the JPEG's cut side over its kept side, rounded as [`scale`] rounds
/// (ADR015). So the window has the JPEG's shape.
///
/// The window may be longer than the frame on the cut side, which
/// [`shifted`] then refuses. A side too long for a `u32` saturates, as in
/// [`scale`], and is refused the same way, though the frame's sides are
/// read from SHORTs, so no frame is that long.
///
/// `None` for a crop that cut both sides, which has no window, and for a
/// JPEG side of zero.
fn window_of_shape(frame: Size, cut: Cut, pixels: Size) -> Option<Size> {
    if pixels.width == 0 || pixels.height == 0 {
        return None;
    }
    match cut {
        Cut::Both => None,
        Cut::Width => Some(Size {
            width: scale(frame.height, pixels.height, pixels.width),
            height: frame.height,
        }),
        Cut::Height => Some(Size {
            width: frame.width,
            height: scale(frame.width, pixels.width, pixels.height),
        }),
    }
}

/// `value`, a position on an axis `frame` pixels long, as a position in
/// the centered window `window` pixels long on it: less the window's
/// origin, half of `frame - window`, rounded down. `None` when the window
/// is longer than the frame, or the position lies before the window's
/// start.
fn shifted(value: u32, frame: u32, window: u32) -> Option<u32> {
    value.checked_sub(centered_origin(frame, window)?)
}

/// Where a window `window` pixels long starts when centered on a side
/// `frame` pixels long: half of `frame - window`, rounded down. `None`
/// when the window is longer than the frame.
fn centered_origin(frame: u32, window: u32) -> Option<u32> {
    Some(frame.checked_sub(window)? / 2)
}

/// Places the points that `named` names from `table`, by the decision to
/// place a point the camera names by number from the body's table
/// (ADR018). `named` is what a record with no position names, and `table`
/// is the table of the body that the file's Model names. `None` when the
/// points cannot be placed.
///
/// The record names points of the table only under the table's layout
/// code. Any other, such as 0 on a manual-focus or live-view shot, names
/// none. The list holds, in number order, the primary, whose number is
/// `named`'s, and every point whose bit the mask sets ([`PointTable::bit`]).
/// So a set bit the table lacks is skipped, and an empty mask gives the
/// primary alone. Each point has its number, the table's center and box,
/// and the origin [`FocusOrigin::Table`]. Nothing is said of whether focus
/// was confirmed: version 0100's in-focus byte is the contrast-detect
/// result. The primary is marked, and a primary number the table lacks,
/// such as 0, gives `None`.
///
/// The frame, and the origin every center moves back by, are
/// [`placed_frame`]'s. A point that no longer lies on the frame by the rule
/// of every focus point is dropped ([`in_window`]). The primary dropped
/// costs the whole list.
pub(super) fn placed(
    named: NamedPoints,
    table: &PointTable,
    crop: Option<CropHiSpeed>,
    pixels: Option<Size>,
) -> Option<FocusPoints> {
    if named.layout_code != table.layout_code() {
        return None;
    }
    let (frame, origin) = placed_frame(table, crop, pixels)?;
    let mut points = FocusPoints::new(frame, FocusOrigin::Table).ok()?;
    let mut primary = None;
    for point in table.points() {
        let number = point.number();
        let is_primary = number == u16::from(named.primary);
        if !is_primary && !table.bit(number).is_some_and(|bit| named.marks(bit)) {
            continue;
        }
        let size = point.size();
        let Some(center) = in_window(point, frame, origin) else {
            continue;
        };
        if is_primary {
            primary = Some(points.points().len());
        }
        // `check_point` is the rule `with_point` checks, so it refuses none
        // here: the `?` never returns.
        points = points
            .with_point(FocusPoint::new(center).with_number(number).with_size(size))
            .ok()?;
    }
    points.with_primary_index(primary?).ok()
}

/// The layout of `table`'s points placed on the file's picture, as
/// [`Metadata::placed_focus_layout`](crate::Metadata::placed_focus_layout)
/// gives it: every point of the table, in number order, with its number
/// and box, its center moved by [`placed_frame`]'s origin into its frame,
/// as [`placed`] places a named point. A point whose box the frame does
/// not hold whole is left out ([`in_window`]), so the layout may hold
/// none.
///
/// It depends on the picture alone, never on the shot: not on the layout
/// code, the point numbers or the focus mode, so a manual-focus or
/// live-view shot has it too. So its frame is the one [`placed`] gives the
/// same file.
///
/// `None` where [`placed_frame`] gives no frame: on a crop the record does
/// not confirm, or whose origin is not the window's, and on a crop in a
/// JPEG whose size is not the window's.
pub(super) fn placed_layout(
    table: &PointTable,
    crop: Option<CropHiSpeed>,
    pixels: Option<Size>,
) -> Option<PlacedFocusLayout> {
    let (frame, origin) = placed_frame(table, crop, pixels)?;
    let points = table
        .points()
        .iter()
        .filter_map(|point| {
            let center = in_window(point, frame, origin)?;
            Some(FocusLayoutPoint::new(point.number(), center, point.size()))
        })
        .collect();
    // The table's numbers rise from 1, and `in_window` keeps a point only
    // when it lies on the frame by `check_point`, so `new` refuses none.
    PlacedFocusLayout::new(frame, points).ok()
}

/// The center of the table's `point`, moved back by `origin` into the
/// window `frame`, or `None` when the point is not on the window: its
/// center lies left of or above the window, or past its right or bottom
/// edge, or its box crosses an edge. That is the rule of every focus point
/// ([`check_point`]), by which [`placed`] drops a point the window leaves
/// out and [`placed_layout`] leaves one out of the layout.
fn in_window(point: &FocusLayoutPoint, frame: Size, origin: Point) -> Option<Point> {
    let center = point.center();
    let center = Point {
        x: center.x.checked_sub(origin.x)?,
        y: center.y.checked_sub(origin.y)?,
    };
    check_point(frame, center, Some(point.size()))
        .is_ok()
        .then_some(center)
}

/// The frame of the points placed from `table`, and the origin their
/// centers move back by:
///
/// - **on a file that is no crop**, whose `crop` is missing or records a
///   cropped size equal to its original size, the table's frame, the
///   body's full-size output, and no move. A JPEG whose size, `pixels`,
///   the table lists takes the window that size shows
///   ([`PointTable::jpeg_window`]), centered in the frame, by the decision
///   to keep a JPEG size's window in the table (ADR018).
/// - **on a crop**, the window the table's record confirms for the crop's
///   setting ([`PointTable::crop_window`]), centered in the frame. These
///   are the decisions to measure a placed point on a crop in the crop's
///   window and to keep each crop's window in the table (ADR018).
///   CropHiSpeed's origin must be the window's: one that is not records the
///   crop elsewhere in the frame. In a JPEG, the window must be the JPEG's
///   own size, so a crop at a smaller image size gives none.
///
/// `None` on a crop the record does not confirm, or whose origin is not
/// the window's, and for a window that does not fit the frame. `None` too
/// on a crop in a JPEG whose size is not the window's.
fn placed_frame(
    table: &PointTable,
    crop: Option<CropHiSpeed>,
    pixels: Option<Size>,
) -> Option<(Size, Point)> {
    let frame = table.frame();
    let centered = |window: Size| {
        Some(Point {
            x: centered_origin(frame.width, window.width)?,
            y: centered_origin(frame.height, window.height)?,
        })
    };
    match crop.filter(|crop| crop.cropped != crop.original) {
        Some(crop) => {
            let window = table.crop_window(crop.mode)?;
            let origin = centered(window)?;
            let confirmed = crop.origin == origin && pixels.is_none_or(|pixels| pixels == window);
            confirmed.then_some((window, origin))
        }
        None => match pixels.and_then(|pixels| table.jpeg_window(pixels)) {
            Some(window) => Some((window, centered(window)?)),
            None => Some((frame, Point { x: 0, y: 0 })),
        },
    }
}

#[cfg(test)]
mod tests;
