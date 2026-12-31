// SPDX-License-Identifier: GPL-3.0-or-later

//! The record in which Canon's MakerNote says how and where the camera focused: the
//! AF-area mode, and the areas in focus.
//!
//! The CR3 notes say how the record is laid out, which way its axes point, which areas
//! count and which codes files hold (`docs/formats/cr3/makernote-and-metadata.md`,
//! sections 10 and 13). The places and the codes are ExifTool's, read in its published
//! tag documentation. The direction of Y is measured on pictures, and differs from that
//! documentation on the PowerShots that write a CR3.

use std::io::{Read, Seek};

use super::record::Record;
use super::{AF_INFO_2, AF_INFO_3, rules};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::geometry::{Point, Size};
use crate::io::Source;
use crate::metadata::camera_settings::focusing::FocusAreaMode;
use crate::metadata::focus::{FocusOrigin, FocusPoint, FocusPoints, check_point};

/// The place in AFInfo2 and in AFInfo3 of the AF-area mode.
const AREA_MODE: usize = 1;

/// The place in ShotInfo of the kind of camera.
const CAMERA_TYPE: usize = 26;

/// The kind of camera, from ShotInfo, as far as the focus record depends on it. The
/// camera's name does not tell it: a PowerShot of 2018 or later is no compact here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CameraKind {
    /// Code 250: the PowerShots up to about 2017, and some EOS M bodies. Y points
    /// down, and the record names a primary area.
    Compact,
    /// Codes 248 and 252: every other camera. Y points up.
    Other,
}

impl CameraKind {
    /// The kind that number 26 of `shot_info` names. `None` for a code that no
    /// measured file holds, and where the record ends before it.
    fn of(shot_info: &Record) -> Option<Self> {
        match shot_info.number(CAMERA_TYPE)? {
            250 => Some(Self::Compact),
            248 | 252 => Some(Self::Other),
            _ => None,
        }
    }
}

/// The focus record of a file, one of three.
#[derive(Debug)]
pub(super) enum FocusRecord {
    /// AFInfo2, or on a few bodies AFInfo3, which is laid out the same.
    Areas(Record),
    /// AFInfo, of the oldest bodies. It has no length in front and no AF-area mode,
    /// and one size for all areas.
    OldAreas(Record),
}

/// Where the parts of a focus record lie, as places in it.
struct Layout {
    /// How many areas the record has room for. The number of valid areas follows, then
    /// the width and the height of a picture, and those of the frame.
    count: usize,
    /// The width of the first area, or of all.
    widths: usize,
    /// The height of the first area, or of all.
    heights: usize,
    /// How far the width of one area lies from that of the next: 0 where all have one.
    size_step: usize,
    /// X of the first area's center.
    xs: usize,
    /// Y of the first area's center.
    ys: usize,
    /// The first number of the areas in focus, one bit an area.
    in_focus: usize,
    /// The number of the primary area.
    primary: usize,
}

impl FocusRecord {
    /// The focus record of the MakerNote's directory `ifd`: AFInfo2, AFInfo3 or AFInfo,
    /// the first of them whose tag is there. No measured file has two.
    ///
    /// `None` when there is none, or it is not sound ([`Record::read`]). AFInfo has no
    /// length to check. [`metadata`](super::metadata) reads nothing of a MakerNote whose
    /// CameraSettings is not sound, so AFInfo is not read where a program moved it.
    ///
    /// # Errors
    ///
    /// `Io` when the reader fails.
    pub(super) fn read<R: Read + Seek>(src: &mut Source<R>, ifd: &Ifd) -> Result<Option<Self>> {
        for (tag, rule) in [(AF_INFO_2, rules::AF_INFO_2), (AF_INFO_3, rules::AF_INFO_3)] {
            if ifd.entry(tag).is_some() {
                return Ok(Record::read(src, ifd, rule)?.map(Self::Areas));
            }
        }
        let old = Record::without_length(src, ifd, rules::AF_INFO)?;
        Ok(old.map(Self::OldAreas))
    }

    /// The AF-area mode that the record names ([`area_mode`]). `None` in AFInfo.
    pub(super) fn area_mode(&self) -> Option<FocusAreaMode> {
        match self {
            Self::Areas(record) => record.number(AREA_MODE).and_then(area_mode),
            Self::OldAreas(_) => None,
        }
    }

    /// Where the camera focused: the areas that the record marks as in focus, each with
    /// its center and its size. `shot_info` says which kind of camera it is, and
    /// `picture` is the size of the file's picture.
    ///
    /// - **Which areas count.** The first ones, up to the number of valid areas. Where
    ///   that number is 0, on the PowerShots that write a CR3, all those with a size. On a
    ///   compact 0 means none: its other places can hold leftovers.
    /// - **A center** is stored from the middle of the frame, X to the right. Y points
    ///   down on a [`Compact`](CameraKind::Compact) and up on any other camera.
    /// - **An area that does not lie inside the frame** is left out, and the others stay.
    ///   Two public files have three such areas each, whose centers are off the frame.
    /// - **The primary** is the only area in focus. Where several are, it is the one that a
    ///   compact names, and the list of another camera has none.
    /// - **The frame** is the record's or its picture's ([`in_shape`](Self::in_shape)).
    ///
    /// `None` where no area is in focus, as in manual focus. The record does not say then
    /// whether the camera missed or did not focus at all. `None` too:
    ///
    /// - where `shot_info` names no kind of camera, since nothing else says which way Y
    ///   points;
    /// - for an AFInfo of a camera that is no compact, unless all its areas are valid. On
    ///   the two bodies where they are not, the record is laid out in another way;
    /// - where the record ends too early, or its frame does not fit the picture.
    pub(super) fn focus_points(
        &self,
        shot_info: Option<&Record>,
        picture: Option<Size>,
    ) -> Option<FocusPoints> {
        let kind = CameraKind::of(shot_info?)?;
        let layout = self.layout()?;
        let valid = self.place(layout.count + 1)?;
        let count = self.place(layout.count)?;
        if matches!(self, Self::OldAreas(_)) && kind == CameraKind::Other && valid != count {
            return None;
        }
        let counted = if valid == 0 && kind == CameraKind::Other {
            count
        } else {
            valid.min(count)
        };
        let mut in_focus = Vec::new();
        for area in 0..counted {
            let size = self.area_size(&layout, area)?;
            if self.bit(layout.in_focus, area)? && size.width != 0 && size.height != 0 {
                in_focus.push(area);
            }
        }
        let primary = match (&in_focus[..], kind) {
            (&[only], _) => Some(only),
            (_, CameraKind::Compact) => self.place(layout.primary),
            (_, CameraKind::Other) => None,
        };
        let frame = self.size(layout.count + 4)?;
        let mut points = FocusPoints::new(frame, FocusOrigin::Recorded).ok()?;
        for area in in_focus {
            let Some(point) = self.point(&layout, area, frame, kind) else {
                continue;
            };
            let index = points.points().len();
            // `point` has checked it by the rule of `with_point`, so neither `?` returns.
            points = points.with_point(point).ok()?;
            if primary == Some(area) {
                points = points.with_primary_index(index).ok()?;
            }
        }
        if points.points().is_empty() {
            return None;
        }
        Self::in_shape(points, self.size(layout.count + 2)?, picture?)
    }

    /// `points`, measured in the record's frame, in a frame that has the shape of
    /// `picture`, the size of the file's picture ([`Size::same_shape`]). `recorded` is the
    /// size of a picture that the record gives beside its frame.
    ///
    /// - **The record's frame** is mostly the full size of the picture, in pixels. It is
    ///   kept where it has the picture's shape.
    /// - **Many compacts have a frame of another shape**, such as 100 by 100 or 100 by
    ///   1,000, where each axis has a unit of its own. The points are then scaled onto
    ///   `recorded`, whose shape is the picture's on every such file.
    ///
    /// `None` where neither has the picture's shape, as in a picture that a program cut.
    fn in_shape(points: FocusPoints, recorded: Size, picture: Size) -> Option<FocusPoints> {
        if points.frame().same_shape(picture) {
            Some(points)
        } else if recorded.same_shape(picture) {
            points.scaled_to(recorded).ok()
        } else {
            None
        }
    }

    /// The area numbered `area` as a point in focus, in `frame`, of a camera of `kind`.
    /// `None` where it does not lie inside the frame.
    fn point(
        &self,
        layout: &Layout,
        area: usize,
        frame: Size,
        kind: CameraKind,
    ) -> Option<FocusPoint> {
        let x = self.record().signed_short(layout.xs + area)?;
        let y = self.record().signed_short(layout.ys + area)?;
        let down = match kind {
            CameraKind::Compact => y,
            CameraKind::Other => -y,
        };
        let center = Point {
            x: (frame.width / 2).checked_add_signed(x)?,
            y: (frame.height / 2).checked_add_signed(down)?,
        };
        let size = self.area_size(layout, area)?;
        check_point(frame, center, Some(size)).ok()?;
        Some(FocusPoint::new(center).with_size(size).with_in_focus(true))
    }

    /// The size of the area numbered `area`, in the units of the frame.
    fn area_size(&self, layout: &Layout, area: usize) -> Option<Size> {
        let step = area * layout.size_step;
        Some(Size {
            width: self.record().number(layout.widths + step)?,
            height: self.record().number(layout.heights + step)?,
        })
    }

    /// The record's numbers.
    fn record(&self) -> &Record {
        match self {
            Self::Areas(record) | Self::OldAreas(record) => record,
        }
    }

    /// Where the parts of the record lie, by how many areas it has room for. `None`
    /// where it ends before that number.
    fn layout(&self) -> Option<Layout> {
        match self {
            Self::Areas(_) => {
                let areas = self.place(2)?;
                let words = areas.div_ceil(16);
                let in_focus = 8 + 4 * areas;
                Some(Layout {
                    count: 2,
                    widths: 8,
                    heights: 8 + areas,
                    size_step: 1,
                    xs: 8 + 2 * areas,
                    ys: 8 + 3 * areas,
                    in_focus,
                    primary: in_focus + 3 * words,
                })
            }
            Self::OldAreas(_) => {
                let areas = self.place(0)?;
                let in_focus = 8 + 2 * areas;
                Some(Layout {
                    count: 0,
                    widths: 6,
                    heights: 7,
                    size_step: 0,
                    xs: 8,
                    ys: 8 + areas,
                    in_focus,
                    primary: in_focus + areas.div_ceil(16),
                })
            }
        }
    }

    /// The number at `place`, as a count of areas or the number of one.
    fn place(&self, place: usize) -> Option<usize> {
        usize::try_from(self.record().number(place)?).ok()
    }

    /// The width at `place` and the height after it.
    fn size(&self, place: usize) -> Option<Size> {
        Some(Size {
            width: self.record().number(place)?,
            height: self.record().number(place + 1)?,
        })
    }

    /// Whether the bit of `area` is set in the run of numbers from `place` on. Bit 0 of
    /// the first is area 0.
    fn bit(&self, place: usize, area: usize) -> Option<bool> {
        Some(self.record().number(place + area / 16)? >> (area % 16) & 1 == 1)
    }
}

/// The AF-area mode that a `code` of AFInfo2 or AFInfo3 names:
///
/// - 2, one point, and 13, one point in live view, [`Single`](FocusAreaMode::Single);
/// - 9, spot AF, a point smaller than one point, [`Pinpoint`](FocusAreaMode::Pinpoint);
/// - 1, 8 and 10, a point expanded to those around it,
///   [`Dynamic`](FocusAreaMode::Dynamic);
/// - 4, automatic, 22, the whole area, and 11, live view's 49 points, among which the
///   camera chooses, [`Auto`](FocusAreaMode::Auto). So is 6, face and tracking: where
///   the camera finds no face, it chooses in the whole area;
/// - 7, zone, 12, the 9 zones of live view, 14, 16 and 17, the large zones, and 19 to
///   21, the flexible zones, [`Zone`](FocusAreaMode::Zone).
///
/// 1, 12, 16, 17 and 19 to 21 are documented only. `None` for 0, which the camera
/// writes under manual focus, and 5, face detection, which no neutral word fits, as
/// Nikon's face priority. `None` too for 15 and 18, which nothing names, and for every
/// other code.
fn area_mode(code: u32) -> Option<FocusAreaMode> {
    Some(match code {
        2 | 13 => FocusAreaMode::Single,
        9 => FocusAreaMode::Pinpoint,
        1 | 8 | 10 => FocusAreaMode::Dynamic,
        4 | 6 | 11 | 22 => FocusAreaMode::Auto,
        7 | 12 | 14 | 16 | 17 | 19..=21 => FocusAreaMode::Zone,
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
