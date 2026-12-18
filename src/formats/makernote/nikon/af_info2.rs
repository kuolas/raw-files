// SPDX-License-Identifier: GPL-3.0-or-later

//! The Nikon MakerNote's AFInfo2, read at each version's offsets, and the
//! points a shot through a DSLR's viewfinder names by number.
//!
//! AFInfo2 records where the camera's autofocus aimed, which no standard
//! tag records ([`AF_INFO2`](super::AF_INFO2)), and the AF-area mode the
//! camera was set to, a camera setting ([`area_mode_of`]). It records the
//! focus point in one of two ways:
//!
//! - **A position in pixels**, on mirrorless bodies and on DSLRs in live
//!   view. It is the size of a frame, the center of the focus area in that
//!   frame, and the area's width and height. The frame is the camera's
//!   full-size output, not the stored raw, and the point is reported in it
//!   as recorded.
//! - **Points named by number**, on a DSLR shot through the viewfinder,
//!   with a zero frame and area ([`NamedPoints`]). Only a table of the
//!   body's points places them, which [`crop`](super::crop) does.
//!
//! [`af_info2_record`] reads a value at its version's offsets ([`layout`])
//! into a [`FocusRecord`]. It checks nothing more: [`crop`](super::crop)
//! checks a record before it places it. [`area_mode_of`] reads the area
//! mode of the same value, whether or not the record gives a point.
//!
//! This reader does not give the layout of the body's points
//! ([`Metadata::focus_layout`](crate::Metadata::focus_layout)). Detection
//! gives it, from the Model alone, to every file of a body whose table is
//! in raw-files ([`points`]). So a file has its layout whatever the shot,
//! and even when its MakerNote cannot be read.
//!
//! The NEF notes give each version's offsets, the bodies that write it and
//! the samples that confirm it (`docs/formats/nef/makernote-and-metadata.md`,
//! section 8.6).

use crate::formats::makernote::points;
use crate::geometry::{Point, Size};
use crate::io::ByteOrder;
use crate::metadata::camera_settings::focusing::FocusAreaMode;
use crate::metadata::focus::{Focus, FocusOrigin};

/// What one AFInfo2 version holds and where: the shortest value that
/// version writes, the list of area-mode codes it takes, and where it
/// keeps the focus point, on the versions that record one.
///
/// The area mode is at the same offsets on every version, bytes 4 and 5,
/// so only the list of codes it takes is here. The offsets are those of
/// ExifTool's published tag documentation, read as documentation and
/// confirmed on the samples whose fields hold values.
#[derive(Clone, Copy, Debug)]
pub(super) struct Layout {
    /// How long a value of this version is, at least.
    min_len: usize,
    /// The list of area-mode codes the version takes ([`area_mode`]).
    codes: Codes,
    /// Where the version keeps the focus point; `None` on the Nikon 1
    /// versions, which record no position.
    position: Option<Position>,
}

/// Where one AFInfo2 version keeps the focus point: the byte offsets, from
/// the start of the value, of the fields read. Each of the frame, the
/// center and the area is two SHORTs in the MakerNote's byte order, the
/// width or x first.
#[derive(Clone, Copy, Debug)]
struct Position {
    /// The frame's width, then its height.
    frame: usize,
    /// The center's x, then its y.
    center: usize,
    /// The area's width, then its height.
    area: usize,
    /// The byte that says whether focus was confirmed, on the versions
    /// that have one.
    in_focus: Option<usize>,
    /// The layout code, followed by the primary point's number and the
    /// mask of the points used ([`NamedPoints`]), on version 0100 alone.
    named: Option<usize>,
}

/// The layout of AFInfo2 version `version`, its first four bytes. `None`
/// for any version but the exact ones read, 0100, 0101, 0200, 0201, 0300,
/// 0301, 0400, 0401 and 0402. A version that shares its first two digits
/// with these, such as a future 0403, may have moved its fields, and is
/// not read at its neighbors' offsets (ADR012).
///
/// The Nikon 1 versions, 0200 and 0201, record the area mode and no
/// position: their point fields hold a number, which needs a table of the
/// body's points. 0200 writes 42 bytes and 0201 52, on every file
/// measured.
pub(super) fn layout(version: &[u8]) -> Option<Layout> {
    let position = |frame, in_focus, named| {
        Some(Position {
            frame,
            center: frame + 4,
            area: frame + 8,
            in_focus,
            named,
        })
    };
    let (min_len, codes, position) = match version {
        b"0100" => (30, Codes::TwoLists, position(16, Some(28), Some(6))),
        b"0101" => (84, Codes::TwoLists, position(70, Some(82), None)),
        b"0200" => (42, Codes::Nikon1, None),
        b"0201" => (52, Codes::Nikon1, None),
        b"0300" | b"0301" => (60, Codes::TwoLists, position(42, None, None)),
        b"0400" | b"0401" | b"0402" => (80, Codes::Mirrorless, position(62, Some(74), None)),
        _ => return None,
    };
    Some(Layout {
        min_len,
        codes,
        position,
    })
}

/// What an AFInfo2 value records of the focus point, read but not yet
/// checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FocusRecord {
    /// The frame the center and the area are measured in.
    pub(super) frame: Size,
    /// The center of the focus area.
    pub(super) center: Point,
    /// The focus area's width and height.
    pub(super) area: Size,
    /// Whether focus was confirmed: `None` when the version has no byte
    /// for it, or the byte is neither 1 nor 0.
    pub(super) in_focus: Option<bool>,
    /// The points the record names, read on version 0100 alone.
    pub(super) named: Option<NamedPoints>,
}

impl FocusRecord {
    /// Whether the record records a position: whether its frame and its
    /// area have no zero side. A record with no position names its points
    /// instead ([`NamedPoints`]).
    pub(super) fn records_position(self) -> bool {
        let Self { frame, area, .. } = self;
        frame.width != 0 && frame.height != 0 && area.width != 0 && area.height != 0
    }

    /// The focus point this record describes, with whether focus was
    /// confirmed. `None` when [`Focus::new`] or [`Focus::with_size`] refuses
    /// it: a frame or an area with a zero side, a center outside the frame,
    /// or an area that does not fit inside the frame around its center.
    pub(super) fn focus(self) -> Option<Focus> {
        // An area that `with_size` refuses costs the whole focus, not only
        // the area. Such a record cannot be used, and gives no focus on
        // every format (ADR012).
        let focus = Focus::new(self.frame, self.center, FocusOrigin::Recorded)
            .and_then(|focus| focus.with_size(self.area))
            .ok()?;
        Some(match self.in_focus {
            Some(in_focus) => focus.with_in_focus(in_focus),
            None => focus,
        })
    }
}

/// What the AFInfo2 value `value` records, its SHORTs in byte order
/// `order`, at its version's [`layout`]. The in-focus byte, when the layout
/// has one, is `true` for 1 and `false` for 0, and says nothing otherwise.
/// The points the record names are read where the layout keeps them
/// ([`named_points`]).
///
/// `None` when the version is not one read or records no position, as
/// the Nikon 1 versions do, or the value is shorter than its layout. The
/// values are not checked here.
pub(super) fn af_info2_record(value: &[u8], order: ByteOrder) -> Option<FocusRecord> {
    let layout = layout(value.get(..4)?)?;
    if value.len() < layout.min_len {
        return None;
    }
    let layout = layout.position?;
    let (width, height) = shorts_at(value, layout.frame, order)?;
    let frame = Size { width, height };
    let (x, y) = shorts_at(value, layout.center, order)?;
    let (width, height) = shorts_at(value, layout.area, order)?;
    let area = Size { width, height };
    let in_focus = layout
        .in_focus
        .and_then(|at| value.get(at))
        .and_then(|&byte| match byte {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        });
    let named = layout.named.and_then(|at| named_points(value, at));
    Some(FocusRecord {
        frame,
        center: Point { x, y },
        area,
        in_focus,
        named,
    })
}

/// The AF-area mode that the AFInfo2 value `value` records: the mode
/// [`area_mode`] names for the code at byte 5, under the detection method
/// at byte 4, in the list of codes of the value's version. It is read at
/// every version [`layout`] reads, from a value
/// at least as long as its layout, whatever the record holds besides: a
/// record of no usable position gives its area mode too.
///
/// `None` when the version is not one read, or the value is shorter than
/// its layout.
pub(super) fn area_mode_of(value: &[u8]) -> Option<FocusAreaMode> {
    let layout = layout(value.get(..4)?)?;
    if value.len() < layout.min_len {
        return None;
    }
    // Every layout is longer than six bytes, so both bytes are there.
    let &[detection, code] = value.get(4..6)?.first_chunk::<2>()?;
    area_mode(layout.codes, detection, code)
}

/// What a record with no position names of the points the camera used:
/// the layout of points the numbers belong to, the primary point's number
/// and a mask of the points used. Only a table of the body's points places
/// them ([`placed`]). Read on version 0100 alone ([`Position::named`]), where
/// the D600's frames checked them.
///
/// [`placed`]: super::crop::placed
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct NamedPoints {
    /// The layout code, AFInfo2's FocusPointSchema, byte 6. It is 0, no
    /// layout, on a live-view or manual-focus shot.
    pub(super) layout_code: u8,
    /// The primary point's number, byte 7: the point the camera focused
    /// on, and 0 for none.
    pub(super) primary: u8,
    /// The mask of the points used, bytes 8 to 14. The table's bit order
    /// ties its bits to the table's points ([`PointTable::bit`]).
    ///
    /// [`PointTable::bit`]: points::PointTable::bit
    pub(super) mask: [u8; points::MASK_LEN],
}

impl NamedPoints {
    /// Whether the mask sets bit `bit`, counted from the least significant
    /// bit of its first byte: bit `bit % 8` of byte `bit / 8`. `false` for
    /// a bit past the mask.
    pub(super) fn marks(self, bit: usize) -> bool {
        self.mask
            .get(bit / 8)
            .is_some_and(|&byte| (byte >> (bit % 8)) & 1 == 1)
    }
}

/// The points that the AFInfo2 value `value` names at `at`, where its
/// layout keeps them ([`Position::named`]): the layout code, then the primary
/// point's number, then the mask of the points used. `None` when they do
/// not all lie inside the value.
fn named_points(value: &[u8], at: usize) -> Option<NamedPoints> {
    let (&[layout_code, primary], rest) = value.get(at..)?.split_first_chunk::<2>()?;
    Some(NamedPoints {
        layout_code,
        primary,
        mask: *rest.first_chunk()?,
    })
}

/// The list of area-mode codes an AFInfo2 version takes at byte 5, as
/// ExifTool's published tag documentation, read as documentation, gives
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Codes {
    /// Versions 0100, 0101, 0300 and 0301: two lists, the first for phase
    /// detection, the second for contrast detection, each with the DSLR
    /// codes, the Nikon 1 codes and the mirrorless ones; hybrid detection
    /// takes what they share and the mirrorless codes of the second.
    TwoLists,
    /// Versions 0400 to 0402: one list of mirrorless codes, whatever the
    /// detection method.
    Mirrorless,
    /// The Nikon 1 versions, 0200 and 0201: a list of their own, with no
    /// detection method at byte 4.
    Nikon1,
}

/// The area mode, how the camera chose its points, that AFInfo2's byte 5
/// names with `code` in the list `codes`, under the detection method that
/// byte 4 records as `detection`: 0 phase detection, through a DSLR's
/// viewfinder; 1 contrast detection, in a DSLR's live view and in my
/// Z 9's pinpoint AF; 2 both, on the mirrorless bodies.
///
/// Each list is read whole, as ExifTool's published tag documentation
/// gives it: files hold part of every one, so every code it names is
/// named, those no measured file holds among them (ADR011). The NEF notes
/// (`docs/formats/nef/makernote-and-metadata.md`, section 8.6) list
/// every code with its variant and mark it confirmed by a frame, observed
/// on files, or documented only. Each maker's finer kind folds into a
/// variant:
///
/// - versions 0100 to 0301 under phase detection take the first list
///   ([`phase_detection_area_mode`]), under contrast detection the second
///   ([`contrast_detection_area_mode`]); under hybrid detection, which the
///   documentation gives neither, a code takes the meaning both lists
///   share, or the second list's for a mirrorless code it alone gives
///   ([`hybrid_area_mode`]);
/// - versions 0400 to 0402 have one list, whatever byte 4 holds
///   ([`mirrorless_area_mode`]);
/// - the Nikon 1 versions have a list of their own, with no detection
///   method at byte 4 ([`nikon_1_area_mode`]).
///
/// `None` for any other pair: a code its list does not hold, a detection
/// method the documentation does not name, the DSLR codes 0 to 18 under
/// hybrid detection, and the codes no neutral word fits (face priority,
/// and plain contrast detection, which names no area).
pub(super) fn area_mode(codes: Codes, detection: u8, code: u8) -> Option<FocusAreaMode> {
    match codes {
        Codes::TwoLists => match detection {
            0 => phase_detection_area_mode(code),
            1 => contrast_detection_area_mode(code),
            2 => hybrid_area_mode(code),
            _ => None,
        },
        Codes::Mirrorless => mirrorless_area_mode(code),
        Codes::Nikon1 => nikon_1_area_mode(code),
    }
}

/// The area mode a Nikon 1 code `code` names, whatever byte 4 holds: 128,
/// single, [`Single`](FocusAreaMode::Single); 129, auto, the camera
/// choosing among its 41 points, [`Auto`](FocusAreaMode::Auto); 130,
/// subject tracking, [`Tracking`](FocusAreaMode::Tracking). Files hold
/// 128 on both versions, 129 on 0200 and 130 on 0201. `None` for 131,
/// face priority, which no neutral word fits, and for every code the
/// list does not hold, such as the 0 that two 0201 files write.
fn nikon_1_area_mode(code: u8) -> Option<FocusAreaMode> {
    match code {
        128 => Some(FocusAreaMode::Single),
        129 => Some(FocusAreaMode::Auto),
        130 => Some(FocusAreaMode::Tracking),
        _ => None,
    }
}

/// The area mode that `code` names in the first list of versions 0100 to
/// 0301, the one phase detection takes, with the DSLR codes, the Nikon 1
/// codes and the mirrorless ones:
///
/// - [`Single`](FocusAreaMode::Single): 0 single area, 10 single area
///   with the wide focus frame, 128 and 193 single;
/// - [`Dynamic`](FocusAreaMode::Dynamic): 1 dynamic area, 4, 5, 6, 14,
///   15 and 18 its sizes of 9 to 72 points, 11 with the wide focus frame,
///   194 dynamic;
/// - [`Auto`](FocusAreaMode::Auto): 2 dynamic area with the closest
///   subject, the camera picking the point; 8 auto-area; 129, 197 and 199
///   auto;
/// - [`Tracking`](FocusAreaMode::Tracking): 7, 9 and 12 dynamic area with
///   3D-tracking, 130 subject tracking;
/// - [`Zone`](FocusAreaMode::Zone): 3 group dynamic, 13, 16 and 17 group
///   area, 195 and 196 wide area;
/// - [`Pinpoint`](FocusAreaMode::Pinpoint): 192.
///
/// Frames I shot in a known mode confirm 0, 5, 8 and 9; files hold 1, 4,
/// 6 and 7 too; the rest are documented only. `None` for 131, face
/// priority, and for every code the list does not hold.
fn phase_detection_area_mode(code: u8) -> Option<FocusAreaMode> {
    use FocusAreaMode::{Auto, Dynamic, Pinpoint, Single, Tracking, Zone};
    Some(match code {
        0 | 10 | 128 | 193 => Single,
        1 | 4..=6 | 11 | 14 | 15 | 18 | 194 => Dynamic,
        2 | 8 | 129 | 197 | 199 => Auto,
        7 | 9 | 12 | 130 => Tracking,
        3 | 13 | 16 | 17 | 195 | 196 => Zone,
        192 => Pinpoint,
        _ => return None,
    })
}

/// The area mode that `code` names in the second list of versions 0100
/// to 0301, the one contrast detection takes:
///
/// - [`Single`](FocusAreaMode::Single): 1 normal area, 128 and 193
///   single, 200 normal-area AF;
/// - [`Dynamic`](FocusAreaMode::Dynamic): 194 dynamic, 204, 205 and 206
///   dynamic area S, M and L;
/// - [`Auto`](FocusAreaMode::Auto): 129 and 197 auto, 198 auto with
///   people, 199 auto with animals;
/// - [`Tracking`](FocusAreaMode::Tracking): 4 subject tracking, 130 and
///   203 subject tracking, 207 3D-tracking;
/// - [`Zone`](FocusAreaMode::Zone): 2 wide area, 195 and 196 wide area S
///   and L, 201 wide-area AF, 208 wide area C1 and C2;
/// - [`Pinpoint`](FocusAreaMode::Pinpoint): 192.
///
/// Files hold 0 to 4; the rest are documented only. `None` for 0, plain
/// contrast detection, which names no area; for 3, 131 and 202, face
/// priority; and for every code the list does not hold.
fn contrast_detection_area_mode(code: u8) -> Option<FocusAreaMode> {
    use FocusAreaMode::{Auto, Dynamic, Pinpoint, Single, Tracking, Zone};
    Some(match code {
        1 | 128 | 193 | 200 => Single,
        194 | 204..=206 => Dynamic,
        129 | 197..=199 => Auto,
        4 | 130 | 203 | 207 => Tracking,
        2 | 195 | 196 | 201 | 208 => Zone,
        192 => Pinpoint,
        _ => return None,
    })
}

/// The area mode that `code` names under hybrid detection in versions
/// 0100 to 0301, for which the documentation gives neither list:
///
/// - the meaning both lists share for 128 to 130 and 192 to 197, and for
///   199, which folds auto and auto with animals into
///   [`Auto`](FocusAreaMode::Auto);
/// - the second list's for 198 and 200 to 208, the mirrorless codes it
///   alone gives: version 0400's list holds 204 to 208, which my Z 9's
///   frames write under hybrid detection, and 198 and 200 to 203 are
///   named with them, though no file shows them.
///
/// Files hold 193, 195, 197 and 199. `None` for the DSLR codes 0 to 18:
/// 0 to 4, which the two lists name differently (0 is a single area in the
/// first and plain contrast detection in the second), and 5 to 18,
/// viewfinder modes of the first list alone, which no file shows under
/// hybrid detection; and for every code neither list holds.
fn hybrid_area_mode(code: u8) -> Option<FocusAreaMode> {
    match code {
        0..=18 => None,
        _ => contrast_detection_area_mode(code),
    }
}

/// The area mode that `code` names in the one list of versions 0400 to
/// 0402, whatever byte 4 holds:
///
/// - 192, pinpoint, [`Pinpoint`](FocusAreaMode::Pinpoint);
/// - 193, single point, [`Single`](FocusAreaMode::Single);
/// - 195 and 196, wide area S and L, and 208, wide area C1 and C2,
///   [`Zone`](FocusAreaMode::Zone);
/// - 197, auto, [`Auto`](FocusAreaMode::Auto);
/// - 204, 205 and 206, dynamic area S, M and L,
///   [`Dynamic`](FocusAreaMode::Dynamic);
/// - 207, 3D-tracking, [`Tracking`](FocusAreaMode::Tracking).
///
/// Frames I shot with my Z 9 in each of its eleven modes confirm every
/// code. `None` for every code the list does not hold, the DSLR codes
/// among them.
fn mirrorless_area_mode(code: u8) -> Option<FocusAreaMode> {
    use FocusAreaMode::{Auto, Dynamic, Pinpoint, Single, Tracking, Zone};
    Some(match code {
        192 => Pinpoint,
        193 => Single,
        195 | 196 | 208 => Zone,
        197 => Auto,
        204..=206 => Dynamic,
        207 => Tracking,
        _ => return None,
    })
}

/// The two SHORTs at `at` in `value`, in byte order `order`. `None` when
/// they do not lie inside it.
fn shorts_at(value: &[u8], at: usize, order: ByteOrder) -> Option<(u32, u32)> {
    let &[first0, first1, second0, second1] = value.get(at..)?.first_chunk::<4>()?;
    Some((
        u32::from(order.u16([first0, first1])),
        u32::from(order.u16([second0, second1])),
    ))
}

#[cfg(test)]
mod tests;
