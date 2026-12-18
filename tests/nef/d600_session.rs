// SPDX-License-Identifier: GPL-3.0-or-later

//! What the reader must give of each frame of the session on which my own
//! D600's autofocus points were measured.
//! `every_frame_of_the_d600_session_gives_what_its_bytes_record` checks it.

use raw_files::{FocusAreaMode, ImageArea, Orientation};

// Real files, committed: the frames of the session on which the
// autofocus points of my own D600 were measured, numbered from 1 in the
// order they were shot, stripped of their pixels and personal fields with
// their structure and values kept (`tests/fixtures/nikon-d600/README.md`),
// so that what the NEF notes' record of the session reads from the files'
// bytes can be checked on them (`docs/formats/nef/autofocus-points.md`,
// section 2). Every frame gives the layout of the D600's points from the
// table raw-files holds, written from that record, and every frame shot
// through the viewfinder in autofocus the points it names, placed from it.

/// What the reader gives of a D600 frame's focus.
#[derive(Clone, Copy, Debug)]
pub(crate) enum D600Focus {
    /// No focus point and no list: a manual-focus frame, whose AFInfo2
    /// names no point, with the AF-area mode it records still given, code
    /// 0 under phase detection, single point.
    ManualFocus,
    /// The points a viewfinder frame names, placed from the table: the
    /// frame they are measured in, the primary's number, the AF-area mode,
    /// a camera setting,
    /// and every point's number and center, in number order, each with the
    /// box of 164 by 164, from a table and with nothing said of focus.
    Placed((u32, u32), u16, FocusAreaMode, &'static [(u16, (u32, u32))]),
    /// The position a live-view frame records: the center of its area in
    /// the 6016 by 4016 frame and whether the camera confirmed focus there.
    LiveView((u32, u32), bool),
}

use D600Focus::{LiveView, ManualFocus, Placed};

/// One frame of the D600 session, as the reader gives it: its number in
/// the session; the orientation IFD0 records; the image area that the crop
/// setting of the MakerNote's CropHiSpeed names; and its focus.
type D600Frame = (u8, Orientation, Option<ImageArea>, D600Focus);

/// A D600 frame shot in landscape orientation: Orientation 1.
pub(crate) const D600_LANDSCAPE: Orientation = Orientation::NoTransforms;

/// A D600 frame shot with the camera turned, its picture stored as the
/// sensor saw it: Orientation 8.
const D600_PORTRAIT: Orientation = Orientation::Rotate270;

/// CropHiSpeed's crop setting 0, the crop off, which names no image area,
/// since FX and DX bodies both write it: the area is the D600's sensor
/// format, from raw-files' table of bodies.
pub(crate) const D600_FX: Option<ImageArea> = Some(ImageArea::FullFrame);

/// CropHiSpeed's crop setting 2, the DX crop.
pub(crate) const D600_DX: Option<ImageArea> = Some(ImageArea::ApsC);

/// The frame of the points placed on an FX frame: the D600's full-size
/// output, the table's frame.
pub(crate) const D600_FULL: (u32, u32) = (6016, 4016);

/// The frame of the points placed on a DX frame: the crop's window, the
/// size of frames 49 to 51's previews and JPEGs, centered in the table's
/// frame at CropHiSpeed's origin, (1040, 696).
pub(crate) const D600_WINDOW: (u32, u32) = (3936, 2624);

/// The frames of the D600 session, in order. The point numbers, the
/// layout code, the area mode, the mask's bits, FocusMode and CropHiSpeed
/// were read from each file's bytes with a script written from the notes,
/// and each point's center is the record's, from the table of the NEF
/// notes (`docs/formats/nef/autofocus-points.md`, section 2.4), less
/// CropHiSpeed's origin on a DX frame: none of it is read from the
/// reader.
pub(crate) const D600_SESSION: [D600Frame; 56] = [
    // Frames 1 to 39: single-point AF through the viewfinder, one frame
    // per point, in landscape and FX. AFInfo2 names the point by its
    // number, with layout code 3, one bit of the mask set, the point's,
    // and a zero frame and area: the point, placed from the table.
    (
        1,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 13, FocusAreaMode::Single, &[(13, (2768, 1503))]),
    ),
    (
        2,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 3, FocusAreaMode::Single, &[(3, (3008, 1503))]),
    ),
    (
        3,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 8, FocusAreaMode::Single, &[(8, (3247, 1503))]),
    ),
    (
        4,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 38, FocusAreaMode::Single, &[(38, (1812, 1705))]),
    ),
    (
        5,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 35, FocusAreaMode::Single, &[(35, (2050, 1705))]),
    ),
    (
        6,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 32, FocusAreaMode::Single, &[(32, (2289, 1705))]),
    ),
    (
        7,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 29, FocusAreaMode::Single, &[(29, (2529, 1705))]),
    ),
    (
        8,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 12, FocusAreaMode::Single, &[(12, (2768, 1755))]),
    ),
    (
        9,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 2, FocusAreaMode::Single, &[(2, (3008, 1755))]),
    ),
    (
        10,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 7, FocusAreaMode::Single, &[(7, (3247, 1755))]),
    ),
    (
        11,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 17, FocusAreaMode::Single, &[(17, (3486, 1705))]),
    ),
    (
        12,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 20, FocusAreaMode::Single, &[(20, (3724, 1705))]),
    ),
    (
        13,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 23, FocusAreaMode::Single, &[(23, (3963, 1705))]),
    ),
    (
        14,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 26, FocusAreaMode::Single, &[(26, (4203, 1705))]),
    ),
    (
        15,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 37, FocusAreaMode::Single, &[(37, (1812, 2007))]),
    ),
    (
        16,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 34, FocusAreaMode::Single, &[(34, (2050, 2007))]),
    ),
    (
        17,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 31, FocusAreaMode::Single, &[(31, (2289, 2007))]),
    ),
    (
        18,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 28, FocusAreaMode::Single, &[(28, (2529, 2007))]),
    ),
    (
        19,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 11, FocusAreaMode::Single, &[(11, (2768, 2007))]),
    ),
    (
        20,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 1, FocusAreaMode::Single, &[(1, (3008, 2007))]),
    ),
    (
        21,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 6, FocusAreaMode::Single, &[(6, (3247, 2007))]),
    ),
    (
        22,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 16, FocusAreaMode::Single, &[(16, (3486, 2007))]),
    ),
    (
        23,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 19, FocusAreaMode::Single, &[(19, (3724, 2007))]),
    ),
    (
        24,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 22, FocusAreaMode::Single, &[(22, (3963, 2007))]),
    ),
    (
        25,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 25, FocusAreaMode::Single, &[(25, (4203, 2007))]),
    ),
    (
        26,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 39, FocusAreaMode::Single, &[(39, (1812, 2308))]),
    ),
    (
        27,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 36, FocusAreaMode::Single, &[(36, (2050, 2308))]),
    ),
    (
        28,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 33, FocusAreaMode::Single, &[(33, (2289, 2308))]),
    ),
    (
        29,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 30, FocusAreaMode::Single, &[(30, (2529, 2308))]),
    ),
    (
        30,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 14, FocusAreaMode::Single, &[(14, (2768, 2258))]),
    ),
    (
        31,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 4, FocusAreaMode::Single, &[(4, (3008, 2258))]),
    ),
    (
        32,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 9, FocusAreaMode::Single, &[(9, (3247, 2258))]),
    ),
    (
        33,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 18, FocusAreaMode::Single, &[(18, (3486, 2308))]),
    ),
    (
        34,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 21, FocusAreaMode::Single, &[(21, (3724, 2308))]),
    ),
    (
        35,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 24, FocusAreaMode::Single, &[(24, (3963, 2308))]),
    ),
    (
        36,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 27, FocusAreaMode::Single, &[(27, (4203, 2308))]),
    ),
    (
        37,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 15, FocusAreaMode::Single, &[(15, (2768, 2510))]),
    ),
    (
        38,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 5, FocusAreaMode::Single, &[(5, (3008, 2510))]),
    ),
    (
        39,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 10, FocusAreaMode::Single, &[(10, (3247, 2510))]),
    ),
    // Frames 40 and 41: points 1 and 13 shot again, the same as the
    // single-point frames.
    (
        40,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 1, FocusAreaMode::Single, &[(1, (3008, 2007))]),
    ),
    (
        41,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 13, FocusAreaMode::Single, &[(13, (2768, 1503))]),
    ),
    // Frames 42 to 44: auto-area AF, area mode 8, whose AFInfo2 names a
    // primary point by its number and marks the points used in its mask,
    // 12, 13 and 9 of them, the primary among them: every point the mask
    // names, placed.
    (
        42,
        D600_LANDSCAPE,
        D600_FX,
        Placed(
            D600_FULL,
            22,
            FocusAreaMode::Auto,
            &[
                (6, (3247, 2007)),
                (7, (3247, 1755)),
                (17, (3486, 1705)),
                (19, (3724, 2007)),
                (20, (3724, 1705)),
                (22, (3963, 2007)),
                (23, (3963, 1705)),
                (25, (4203, 2007)),
                (29, (2529, 1705)),
                (32, (2289, 1705)),
                (35, (2050, 1705)),
                (38, (1812, 1705)),
            ],
        ),
    ),
    (
        43,
        D600_LANDSCAPE,
        D600_FX,
        Placed(
            D600_FULL,
            22,
            FocusAreaMode::Auto,
            &[
                (1, (3008, 2007)),
                (2, (3008, 1755)),
                (12, (2768, 1755)),
                (17, (3486, 1705)),
                (19, (3724, 2007)),
                (20, (3724, 1705)),
                (22, (3963, 2007)),
                (23, (3963, 1705)),
                (29, (2529, 1705)),
                (32, (2289, 1705)),
                (35, (2050, 1705)),
                (37, (1812, 2007)),
                (38, (1812, 1705)),
            ],
        ),
    ),
    (
        44,
        D600_LANDSCAPE,
        D600_FX,
        Placed(
            D600_FULL,
            4,
            FocusAreaMode::Auto,
            &[
                (4, (3008, 2258)),
                (9, (3247, 2258)),
                (14, (2768, 2258)),
                (18, (3486, 2308)),
                (21, (3724, 2308)),
                (24, (3963, 2308)),
                (27, (4203, 2308)),
                (30, (2529, 2308)),
                (39, (1812, 2308)),
            ],
        ),
    ),
    // Frames 45 and 46: manual focus. FocusMode reads `MANUAL`, and
    // AFInfo2 names no point, layout code 0 and number 0, and records a
    // zero frame: no point.
    (45, D600_LANDSCAPE, D600_FX, ManualFocus),
    (46, D600_LANDSCAPE, D600_FX, ManualFocus),
    // Frames 47 and 48: points 13 and 38 with the camera turned, which
    // IFD0 records as Orientation 8; AFInfo2 holds the same bytes as in
    // landscape, and the point is placed in the stored orientation.
    (
        47,
        D600_PORTRAIT,
        D600_FX,
        Placed(D600_FULL, 13, FocusAreaMode::Single, &[(13, (2768, 1503))]),
    ),
    (
        48,
        D600_PORTRAIT,
        D600_FX,
        Placed(D600_FULL, 38, FocusAreaMode::Single, &[(38, (1812, 1705))]),
    ),
    // Frames 49 and 50: points 38 and 27 in the DX crop, which
    // CropHiSpeed records as `[2, 6080, 4028, 3968, 2636, 1040, 696]`:
    // placed in the crop's window, 3936 by 2624, each center moved back by
    // the origin, (1040, 696).
    (
        49,
        D600_LANDSCAPE,
        D600_DX,
        Placed(D600_WINDOW, 38, FocusAreaMode::Single, &[(38, (772, 1009))]),
    ),
    (
        50,
        D600_LANDSCAPE,
        D600_DX,
        Placed(
            D600_WINDOW,
            27,
            FocusAreaMode::Single,
            &[(27, (3163, 1612))],
        ),
    ),
    // Frames 51 and 52: dynamic-area AF over 21 points, in AF-C, area mode
    // 5, whose AFInfo2 names the point chosen by its number and sets its
    // bit; 51 in the DX crop.
    (
        51,
        D600_LANDSCAPE,
        D600_DX,
        Placed(D600_WINDOW, 1, FocusAreaMode::Dynamic, &[(1, (1968, 1311))]),
    ),
    (
        52,
        D600_LANDSCAPE,
        D600_FX,
        Placed(D600_FULL, 1, FocusAreaMode::Dynamic, &[(1, (3008, 2007))]),
    ),
    // Frames 53 to 56: live view, the focus area moved to the four limits
    // of its travel: bottom left, top left, top right and bottom right.
    // AFInfo2 records the area as a position, which the reader gives as
    // recorded: a 6016 by 4016 frame, an area of 540 by 540 and these
    // centers, with the in-focus byte 1.
    (53, D600_LANDSCAPE, D600_FX, LiveView((343, 3673), true)),
    (54, D600_LANDSCAPE, D600_FX, LiveView((343, 343), true)),
    (55, D600_LANDSCAPE, D600_FX, LiveView((5671, 343), true)),
    (56, D600_LANDSCAPE, D600_FX, LiveView((5671, 3673), true)),
];
