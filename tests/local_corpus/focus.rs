// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the focus: the focus point, the points used and the layout
//! of the body's points. It checks that they agree.

use std::collections::{BTreeMap, BTreeSet};

use raw_files::{
    Camera, FocusLayout, FocusOrigin, FocusPoints, Metadata, PlacedFocusLayout, Point, Size,
};

/// What the files say about where the camera focused, in counts: the
/// focus point, the list of the points the camera used and the layout of
/// the body's points. No center, no area size and no point number is
/// printed: the area sizes are kept only to count how many different ones
/// there are.
#[derive(Default)]
pub(crate) struct FocusTally {
    pub(crate) with_point: usize,
    pub(crate) without_point: usize,
    /// Focus points by where they came from, by the name the library gives
    /// the origin, such as "Placed from a table".
    pub(crate) origins: BTreeMap<&'static str, usize>,
    /// Files with a list of the points the camera used, of which
    /// `with_primary` mark a primary; `list_sizes` counts the files with
    /// each number of points in their list.
    pub(crate) with_list: usize,
    pub(crate) with_primary: usize,
    pub(crate) list_sizes: BTreeMap<usize, usize>,
    /// Points over every list, of which `numbered_points` have a number.
    pub(crate) list_points: usize,
    pub(crate) numbered_points: usize,
    /// Lists placed from a table that hold one point: a shot whose mask
    /// names no point beside the primary, or a single-point shot. The
    /// library gives both the same list, so they are counted together.
    pub(crate) single_placed: usize,
    /// Files with a layout of the body's points; `layout_sizes` counts the
    /// files whose layout has each number of points.
    pub(crate) with_layout: usize,
    pub(crate) layout_sizes: BTreeMap<usize, usize>,
    /// Files with a layout and no focus point: a body with a table whose
    /// file names no point the library places, which a manual-focus shot,
    /// a point number of 0, a crop the table does not confirm, a
    /// crop-mode JPEG smaller than the crop's window, a JPEG cut to
    /// another shape than the frame's, which the JPEG shape rule refuses,
    /// and a file whose MakerNote is missing or cannot be read all give
    /// alike, so they are counted together.
    pub(crate) layout_without_point: usize,
    /// Files whose list and focus point disagree: a focus point that is not
    /// the list's primary, in its frame and with its origin, or a list that
    /// lacks a primary where the library always gives one. Only the list of
    /// a Canon camera with several areas in focus may have none. This must
    /// stay zero.
    pub(crate) list_not_focus: usize,
    /// Files whose recorded points are not as the library gives them: none
    /// with a number, and one alone but for a Canon camera, whose several
    /// areas are each in focus. This must stay zero.
    pub(crate) recorded_not_as_given: usize,
    /// Files whose points are placed from a table and have no layout: the
    /// list and the layout come from the same table, so this must stay
    /// zero.
    pub(crate) placed_without_layout: usize,
    /// Files whose layout is not for the Model they name: the library
    /// finds the table by the Model, so this must stay zero.
    pub(crate) layout_not_for_model: usize,
    /// Files whose points placed from a table are not the layout's, as
    /// [`placed_from`] checks them: this must stay zero.
    pub(crate) placed_not_from_layout: usize,
    /// Files with a layout placed on the picture; `placed_layout_sizes`
    /// counts the files whose placed layout holds each number of points,
    /// and `placed_layout_frames` those whose placed layout has each
    /// frame.
    pub(crate) with_placed_layout: usize,
    pub(crate) placed_layout_sizes: BTreeMap<usize, usize>,
    pub(crate) placed_layout_frames: BTreeMap<(u32, u32), usize>,
    /// Files with a layout and no placed layout: a crop the table does
    /// not confirm, a crop-mode JPEG smaller than the crop's window, a
    /// JPEG cut to another shape than the frame's and a file whose
    /// MakerNote is missing or cannot be read all give it alike, so they
    /// are counted together.
    pub(crate) layout_without_placed: usize,
    /// Files with a placed layout and no layout: both come from the same
    /// table, so this must stay zero.
    pub(crate) placed_layout_without_layout: usize,
    /// Files whose placed layout is not the layout placed in its frame, as
    /// [`placed_layout_from`] checks it: this must stay zero.
    pub(crate) placed_layout_not_from_layout: usize,
    /// Files whose points placed from a table are not on their placed
    /// layout, as [`list_on_placed_layout`] checks them: this must stay
    /// zero.
    pub(crate) list_not_on_placed_layout: usize,
    /// Files whose placed layout, scaled onto their largest preview, has
    /// a point outside it, box included: as for `scaled_outside_frame`,
    /// this must stay zero.
    pub(crate) placed_layout_scaled_outside_frame: usize,
    /// Files with a point of their list outside the list's frame, area
    /// included, checked by hand as for `outside_frame`: this must stay
    /// zero.
    pub(crate) list_outside_frame: usize,
    /// Files whose list could not be placed on their largest preview, or
    /// has a point outside it once placed, area included: as for
    /// `not_scaled` and `scaled_outside_frame`, this must stay zero.
    pub(crate) list_scaled_outside_frame: usize,
    /// Files whose camera confirmed focus; `missed` and `unknown` count
    /// the ones that record a miss and the ones that do not say.
    pub(crate) confirmed: usize,
    pub(crate) missed: usize,
    pub(crate) unknown: usize,
    /// How many points are measured in each frame size.
    pub(crate) frames: BTreeMap<(u32, u32), usize>,
    /// The different sizes of the focus areas, kept to count them.
    pub(crate) area_sizes: BTreeSet<(u32, u32)>,
    /// Files whose point, checked by hand here rather than trusted to the
    /// library, lies outside its frame, area included: the library builds
    /// no focus that does, so this must stay zero.
    pub(crate) outside_frame: usize,
    /// Files whose frame is not their image size, or that record no image
    /// size. Printed, not asserted: a Sony picture taken at another aspect
    /// ratio than the sensor's, or a medium or small raw, differs by design.
    pub(crate) frame_not_image_size: usize,
    /// Files whose point could not be placed on their largest preview. The
    /// library refuses only a frame with a zero side, and a largest preview
    /// with a zero side would be a finding in itself, so this must stay
    /// zero.
    pub(crate) not_scaled: usize,
    /// Files whose point, once placed on their largest preview, lies
    /// outside the preview, area included, checked by hand as for
    /// `outside_frame`: this must stay zero too.
    pub(crate) scaled_outside_frame: usize,
}

impl FocusTally {
    /// Counts what `metadata` says about the focus.
    pub(crate) fn record(&mut self, metadata: &Metadata) {
        let layout = metadata.focus_layout();
        if let Some(layout) = layout {
            self.with_layout += 1;
            *self.layout_sizes.entry(layout.points().len()).or_default() += 1;
            self.layout_without_point += usize::from(
                metadata
                    .focus_points()
                    .and_then(FocusPoints::primary_focus)
                    .is_none(),
            );
            self.layout_not_for_model +=
                usize::from(metadata.camera().recorded_model() != Some(layout.recorded_model()));
        }
        if let Some(list) = metadata.focus_points() {
            self.record_list(list, layout);
        }
        self.record_placed_layout(metadata);
        self.list_not_focus += usize::from(!list_gives_focus(metadata));
        let Some(focus) = metadata.focus_points().and_then(FocusPoints::primary_focus) else {
            self.without_point += 1;
            return;
        };
        self.with_point += 1;
        *self.origins.entry(focus.origin().name()).or_default() += 1;
        match focus.in_focus() {
            Some(true) => self.confirmed += 1,
            Some(false) => self.missed += 1,
            None => self.unknown += 1,
        }
        let frame = focus.frame();
        *self.frames.entry((frame.width, frame.height)).or_default() += 1;
        if let Some(size) = focus.size() {
            self.area_sizes.insert((size.width, size.height));
        }
        self.outside_frame += usize::from(!lies_inside(focus.center(), focus.size(), frame));
        self.frame_not_image_size += usize::from(metadata.image_size() != Some(frame));
    }

    /// Counts what `list`, a file's list of the points the camera used,
    /// holds, and checks it against `layout`, the file's layout of the
    /// body's points, when its points are placed from a table.
    fn record_list(&mut self, list: &FocusPoints, layout: Option<FocusLayout>) {
        let points = list.points();
        self.with_list += 1;
        self.with_primary += usize::from(list.primary().is_some());
        *self.list_sizes.entry(points.len()).or_default() += 1;
        self.list_points += points.len();
        self.numbered_points += points
            .iter()
            .filter(|point| point.number().is_some())
            .count();
        self.list_outside_frame += usize::from(
            !points
                .iter()
                .all(|point| lies_inside(point.center(), point.size(), list.frame())),
        );
        match list.origin() {
            FocusOrigin::Recorded => {
                let numbered = points.iter().any(|point| point.number().is_some());
                let as_given = !numbered && (points.len() == 1 || several_in_focus(list));
                self.recorded_not_as_given += usize::from(!as_given);
            }
            FocusOrigin::Table => {
                self.single_placed += usize::from(points.len() == 1);
                match layout {
                    Some(layout) => {
                        self.placed_not_from_layout += usize::from(!placed_from(list, &layout));
                    }
                    None => self.placed_without_layout += 1,
                }
            }
            // An origin added to the library after this test is counted
            // above by its name and checked no further.
            _ => {}
        }
    }

    /// Counts the layout `metadata` gives placed on the picture, and checks
    /// it against the layout in the table's frame and against the list of
    /// the points used, when those are placed from a table.
    fn record_placed_layout(&mut self, metadata: &Metadata) {
        let (layout, placed) = (metadata.focus_layout(), metadata.placed_focus_layout());
        match (placed, layout) {
            (Some(placed), layout) => {
                let frame = placed.frame();
                self.with_placed_layout += 1;
                *self
                    .placed_layout_sizes
                    .entry(placed.points().len())
                    .or_default() += 1;
                *self
                    .placed_layout_frames
                    .entry((frame.width, frame.height))
                    .or_default() += 1;
                match layout {
                    Some(layout) => {
                        self.placed_layout_not_from_layout +=
                            usize::from(!placed_layout_from(placed, &layout));
                    }
                    None => self.placed_layout_without_layout += 1,
                }
            }
            (None, Some(_)) => self.layout_without_placed += 1,
            (None, None) => {}
        }
        if let Some(list) = metadata.focus_points()
            && list.origin() == FocusOrigin::Table
        {
            let on = placed.is_some_and(|placed| list_on_placed_layout(list, placed));
            self.list_not_on_placed_layout += usize::from(!on);
        }
    }

    /// Places the focus point, the list and the placed layout of
    /// `metadata` on a largest preview of size `preview`, and counts
    /// whether that worked and kept every point inside the preview.
    pub(crate) fn record_scaled(&mut self, metadata: &Metadata, preview: Size) {
        if let Some(focus) = metadata.focus_points().and_then(FocusPoints::primary_focus) {
            match focus.scaled_to(preview) {
                Ok(scaled) => {
                    self.scaled_outside_frame +=
                        usize::from(!lies_inside(scaled.center(), scaled.size(), preview));
                }
                Err(_) => self.not_scaled += 1,
            }
        }
        if let Some(list) = metadata.focus_points() {
            let inside = list.scaled_to(preview).is_ok_and(|scaled| {
                scaled
                    .points()
                    .iter()
                    .all(|point| lies_inside(point.center(), point.size(), preview))
            });
            self.list_scaled_outside_frame += usize::from(!inside);
        }
        if let Some(placed) = metadata.placed_focus_layout() {
            let inside = placed.scaled_to(preview).is_ok_and(|scaled| {
                scaled
                    .points()
                    .iter()
                    .all(|point| lies_inside(point.center(), Some(point.size()), preview))
            });
            self.placed_layout_scaled_outside_frame += usize::from(!inside);
        }
    }
}

/// Whether `metadata`'s focus point is its list's primary, as
/// `FocusPoints::primary_focus` documents: both absent, or the focus point at the
/// primary's center, with its area and whether focus was confirmed, in the
/// list's frame and with its origin. A list without a primary gives no focus
/// point, and passes only where a camera may record one
/// ([`several_in_focus`]).
fn list_gives_focus(metadata: &Metadata) -> bool {
    match (
        metadata.focus_points().and_then(FocusPoints::primary_focus),
        metadata.focus_points(),
    ) {
        (None, None) => true,
        (Some(focus), Some(list)) => list.primary().is_some_and(|primary| {
            focus.center() == primary.center()
                && focus.size() == primary.size()
                && focus.in_focus() == primary.in_focus()
                && focus.frame() == list.frame()
                && focus.origin() == list.origin()
        }),
        (None, Some(list)) => list.primary().is_none() && several_in_focus(list),
        (Some(_), None) => false,
    }
}

/// Whether `list` holds several recorded points, each in focus, as Canon's
/// focus record gives them.
fn several_in_focus(list: &FocusPoints) -> bool {
    let points = list.points();
    list.origin() == FocusOrigin::Recorded
        && points.len() > 1
        && points.iter().all(|point| point.in_focus() == Some(true))
}

/// Whether the points of `list`, placed from a table, are points of
/// `layout`, the body's layout from the same table, as
/// `Metadata::focus_points` and `Metadata::focus_layout` document: each
/// with a number, in rising order, and with the layout's box, its center
/// the layout's moved by the origin of the centered window that the list's
/// frame is in the layout's frame. On a file that is no crop the two
/// frames are the same and nothing moves; on a crop, or on a JPEG whose
/// size shows a window of the frame, such as the D600's Medium JPEG, the
/// window is the layout's frame less twice the origin on each side, so
/// the difference of the two frames is even on both axes and the origin
/// is half of it ([`centered_origin`]). Written out here, as `lies_inside`
/// is, so that the test does not take the library's word for it.
fn placed_from(list: &FocusPoints, layout: &FocusLayout) -> bool {
    let Some(origin) = centered_origin(layout.frame(), list.frame()) else {
        return false;
    };
    // No point is numbered 0, so every first number rises above it.
    let mut previous = 0;
    list.points().iter().all(|point| {
        let Some(number) = point.number() else {
            return false;
        };
        let rises = number > previous;
        previous = number;
        rises
            && layout.point(number).is_some_and(|table| {
                let center = table.center();
                point.size() == Some(table.size())
                    && center.x.checked_sub(origin.x) == Some(point.center().x)
                    && center.y.checked_sub(origin.y) == Some(point.center().y)
            })
    })
}

/// The origin of the centered window `window` in `frame`: half the
/// difference of the two on each axis, when the window is no larger than
/// the frame and the difference is even on both axes; `None` otherwise.
fn centered_origin(frame: Size, window: Size) -> Option<Point> {
    let across = frame.width.checked_sub(window.width)?;
    let down = frame.height.checked_sub(window.height)?;
    (across % 2 == 0 && down % 2 == 0).then_some(Point {
        x: across / 2,
        y: down / 2,
    })
}

/// Whether `placed`, a file's layout placed on its picture, is `layout`,
/// the body's layout in the table's frame, placed in `placed`'s frame, as
/// `Metadata::placed_focus_layout` documents: that frame is the centered
/// window of the layout's frame, as [`centered_origin`] finds it, and the
/// points are every point of the layout, in order, with its number and
/// box, its center moved back by the window's origin, exactly those whose
/// center and box then lie inside the window ([`lies_inside`]). Written
/// out here, as [`placed_from`] is, so that the test does not take the
/// library's word for it.
fn placed_layout_from(placed: &PlacedFocusLayout, layout: &FocusLayout) -> bool {
    let window = placed.frame();
    let Some(origin) = centered_origin(layout.frame(), window) else {
        return false;
    };
    let expected = layout.points().iter().filter_map(|point| {
        let (center, size) = (point.center(), point.size());
        let center = Point {
            x: center.x.checked_sub(origin.x)?,
            y: center.y.checked_sub(origin.y)?,
        };
        lies_inside(center, Some(size), window).then_some((point.number(), center, size))
    });
    let given = placed
        .points()
        .iter()
        .map(|point| (point.number(), point.center(), point.size()));
    expected.eq(given)
}

/// Whether `list`, a file's points placed from a table, lies on `placed`,
/// its layout placed on the picture, as `Metadata::placed_focus_layout`
/// documents: in the same frame, each point at the placed layout's point
/// of its number, with its box.
fn list_on_placed_layout(list: &FocusPoints, placed: &PlacedFocusLayout) -> bool {
    list.frame() == placed.frame()
        && list.points().iter().all(|point| {
            point
                .number()
                .and_then(|number| placed.point(number))
                .is_some_and(|at| point.center() == at.center() && point.size() == Some(at.size()))
        })
}

/// Whether `center` lies inside `frame`, edges included, and so does the
/// area of `size` around it when there is one: on each axis, from the
/// center less half the side, rounded up, to the center plus that half
/// lies between 0 and the frame's side. Written out here, from the rule
/// that `Focus::new` and `Focus::with_size` document, rather than asked
/// of the library, so that the test does not take the library's word for
/// it.
fn lies_inside(center: Point, size: Option<Size>, frame: Size) -> bool {
    let fits = |center: u32, side: u32, frame: u32| {
        let half = side.div_ceil(2);
        half <= center && u64::from(center) + u64::from(half) <= u64::from(frame)
    };
    center.x <= frame.width
        && center.y <= frame.height
        && size.is_none_or(|size| {
            fits(center.x, size.width, frame.width) && fits(center.y, size.height, frame.height)
        })
}

/// Three points of a 39-point layout in a 6016 × 4016 frame, from the
/// record of the Nikon D600 in the NEF format notes: 1, the center, 13 and
/// 38, each with its 164 × 164 box.
static THREE_POINTS: [raw_files::FocusLayoutPoint; 3] = {
    use raw_files::FocusLayoutPoint;
    const BOX: Size = Size {
        width: 164,
        height: 164,
    };
    [
        FocusLayoutPoint::new(1, Point { x: 3008, y: 2007 }, BOX),
        FocusLayoutPoint::new(13, Point { x: 2768, y: 1503 }, BOX),
        FocusLayoutPoint::new(38, Point { x: 1812, y: 1705 }, BOX),
    ]
};

/// A list placed from a table in `frame`: one point for each number and
/// center of `points`, in their order, each with the 164 × 164 box, the
/// one at index `primary` the primary.
fn placed_list(frame: Size, points: &[(u16, Point)], primary: usize) -> FocusPoints {
    use raw_files::FocusPoint;
    let size = Size {
        width: 164,
        height: 164,
    };
    let mut list = FocusPoints::new(frame, FocusOrigin::Table).unwrap();
    for &(number, center) in points {
        list = list
            .with_point(FocusPoint::new(center).with_number(number).with_size(size))
            .unwrap();
    }
    list.with_primary_index(primary).unwrap()
}

#[test]
fn the_focus_tally_counts_the_lists_and_layouts_and_checks_them_against_each_other() {
    use raw_files::{Focus, FocusPoint};

    let full = Size {
        width: 6016,
        height: 4016,
    };
    let layout = FocusLayout::new("NIKON D600", full, &THREE_POINTS).unwrap();
    let d600 = || {
        Metadata::default()
            .with_camera(Camera::default().with_recorded_model("NIKON D600"))
            .with_focus_layout(layout)
    };
    // An auto-area shot naming points 13 and 38, the primary 38; a DX
    // shot naming 38 alone, in the 3936 × 2624 window of origin
    // (1040, 696); a recorded position on a body without a table; and a
    // shot of the body with a table that names no point.
    let auto_area = placed_list(
        full,
        &[
            (13, Point { x: 2768, y: 1503 }),
            (38, Point { x: 1812, y: 1705 }),
        ],
        1,
    );
    let window = Size {
        width: 3936,
        height: 2624,
    };
    let dx = placed_list(window, &[(38, Point { x: 772, y: 1009 })], 0);
    let recorded = Focus::new(full, Point { x: 343, y: 343 }, FocusOrigin::Recorded)
        .unwrap()
        .with_size(Size {
            width: 540,
            height: 540,
        })
        .unwrap();
    let files = [
        d600().with_focus_points(auto_area),
        d600().with_focus_points(dx),
        Metadata::default().with_focus_points(FocusPoints::from(recorded)),
        d600(),
    ];
    let mut tally = FocusTally::default();
    for metadata in &files {
        tally.record(metadata);
        tally.record_scaled(metadata, full);
    }

    assert_eq!((tally.with_point, tally.without_point), (3, 1));
    assert_eq!(
        tally.origins,
        BTreeMap::from([("Recorded", 1), ("Placed from a table", 2)])
    );
    assert_eq!((tally.with_list, tally.with_primary), (3, 3));
    assert_eq!(tally.list_sizes, BTreeMap::from([(1, 2), (2, 1)]));
    assert_eq!((tally.list_points, tally.numbered_points), (4, 3));
    assert_eq!(tally.single_placed, 1);
    assert_eq!(
        (tally.with_layout, tally.layout_sizes.clone()),
        (3, BTreeMap::from([(3, 3)]))
    );
    assert_eq!(tally.layout_without_point, 1);
    let failures = |tally: &FocusTally| {
        [
            tally.list_not_focus,
            tally.recorded_not_as_given,
            tally.placed_without_layout,
            tally.layout_not_for_model,
            tally.placed_not_from_layout,
            tally.list_outside_frame,
            tally.list_scaled_outside_frame,
        ]
    };
    assert_eq!(failures(&tally), [0; 7]);

    // Several areas of a Canon camera, each in focus, with no primary.
    let in_focus = FocusPoint::new(Point { x: 1812, y: 1705 }).with_in_focus(true);
    let several = FocusPoints::new(full, FocusOrigin::Recorded)
        .and_then(|list| list.with_point(in_focus))
        .and_then(|list| list.with_point(in_focus))
        .unwrap();
    let mut canon = FocusTally::default();
    canon.record(&Metadata::default().with_focus_points(several));
    assert_eq!(failures(&canon), [0; 7]);
    let counts = (canon.with_list, canon.with_primary, canon.without_point);
    assert_eq!(counts, (1, 0, 1));

    // Each of these breaks one rule, and is counted under it alone. The
    // rules of the points inside the frame and the preview cannot be
    // broken here: `FocusPoints::with_point` refuses such a point.
    let one = |center| [(38, center)];
    let at_38 = Point { x: 1812, y: 1705 };
    let unmarked = FocusPoints::new(full, FocusOrigin::Table)
        .unwrap()
        .with_point(FocusPoint::new(at_38).with_number(38).with_size(Size {
            width: 164,
            height: 164,
        }))
        .unwrap();
    let two_recorded = FocusPoints::new(full, FocusOrigin::Recorded)
        .unwrap()
        .with_point(FocusPoint::new(at_38))
        .unwrap()
        .with_point(FocusPoint::new(at_38))
        .unwrap()
        .with_primary_index(0)
        .unwrap();
    let numbered_recorded = FocusPoints::new(full, FocusOrigin::Recorded)
        .unwrap()
        .with_point(FocusPoint::new(at_38).with_number(38))
        .unwrap()
        .with_primary_index(0)
        .unwrap();
    let off_by_one = Point { x: 1813, y: 1705 };
    let out_of_order = placed_list(full, &[(38, at_38), (13, Point { x: 2768, y: 1503 })], 0);
    // A window whose difference from the frame is odd across, which no
    // origin gives.
    let odd_window = Size {
        width: 3937,
        height: 2624,
    };
    let broken: [(Metadata, usize); 9] = [
        (d600().with_focus_points(unmarked), 0),
        (Metadata::default().with_focus_points(two_recorded), 1),
        (Metadata::default().with_focus_points(numbered_recorded), 1),
        (
            Metadata::default().with_focus_points(placed_list(full, &one(at_38), 0)),
            2,
        ),
        (
            Metadata::default()
                .with_camera(Camera::default().with_recorded_model("NIKON D610"))
                .with_focus_layout(layout),
            3,
        ),
        (
            d600().with_focus_points(placed_list(full, &one(off_by_one), 0)),
            4,
        ),
        (d600().with_focus_points(out_of_order), 4),
        (
            d600().with_focus_points(placed_list(odd_window, &one(Point { x: 772, y: 1009 }), 0)),
            4,
        ),
        (
            d600().with_focus_points(
                FocusPoints::new(full, FocusOrigin::Table)
                    .unwrap()
                    .with_point(FocusPoint::new(at_38).with_size(Size {
                        width: 164,
                        height: 164,
                    }))
                    .unwrap()
                    .with_primary_index(0)
                    .unwrap(),
            ),
            4,
        ),
    ];
    for (index, (metadata, rule)) in broken.iter().enumerate() {
        let mut tally = FocusTally::default();
        tally.record(metadata);
        tally.record_scaled(metadata, full);
        let mut expected = [0; 7];
        expected[*rule] = 1;
        assert_eq!(failures(&tally), expected, "broken file {index}");
    }
}

#[test]
fn the_focus_tally_checks_the_placed_layout_against_the_layout_and_the_list() {
    use raw_files::FocusLayoutPoint;

    let full = Size {
        width: 6016,
        height: 4016,
    };
    let window = Size {
        width: 3936,
        height: 2624,
    };
    let layout = FocusLayout::new("NIKON D600", full, &THREE_POINTS).unwrap();
    let d600 = || {
        Metadata::default()
            .with_camera(Camera::default().with_recorded_model("NIKON D600"))
            .with_focus_layout(layout)
    };
    let box_164 = Size {
        width: 164,
        height: 164,
    };
    // The three points placed in `frame` at these centers, in that order.
    let placed = |frame: Size, centers: &[(u16, u32, u32)]| {
        let points = centers
            .iter()
            .map(|&(number, x, y)| FocusLayoutPoint::new(number, Point { x, y }, box_164))
            .collect();
        PlacedFocusLayout::new(frame, points).unwrap()
    };
    let on_full = placed(full, &[(1, 3008, 2007), (13, 2768, 1503), (38, 1812, 1705)]);
    let on_dx = placed(window, &[(1, 1968, 1311), (13, 1728, 807), (38, 772, 1009)]);
    // A window of 2536 by 2624, at the origin (1740, 696): point 38, at
    // 72 across, has its box cross the left edge, and is left out.
    let narrow = Size {
        width: 2536,
        height: 2624,
    };
    let on_narrow = placed(narrow, &[(1, 1268, 1311), (13, 1028, 807)]);
    let auto_area = placed_list(
        full,
        &[
            (13, Point { x: 2768, y: 1503 }),
            (38, Point { x: 1812, y: 1705 }),
        ],
        1,
    );
    let dx = placed_list(window, &[(38, Point { x: 772, y: 1009 })], 0);
    // An FX shot and a DX shot with their placed layouts, a shot in the
    // narrow window with no list, and a shot with a layout and no placed
    // layout.
    let files = [
        d600()
            .with_focus_points(auto_area.clone())
            .with_placed_focus_layout(on_full.clone()),
        d600()
            .with_focus_points(dx.clone())
            .with_placed_focus_layout(on_dx.clone()),
        d600().with_placed_focus_layout(on_narrow),
        d600(),
    ];
    let mut tally = FocusTally::default();
    for metadata in &files {
        tally.record(metadata);
        tally.record_scaled(metadata, full);
    }
    assert_eq!(tally.with_placed_layout, 3);
    assert_eq!(tally.placed_layout_sizes, BTreeMap::from([(2, 1), (3, 2)]));
    assert_eq!(
        tally.placed_layout_frames,
        BTreeMap::from([((2536, 2624), 1), ((3936, 2624), 1), ((6016, 4016), 1)])
    );
    assert_eq!(tally.layout_without_placed, 1);
    let failures = |tally: &FocusTally| {
        [
            tally.placed_layout_without_layout,
            tally.placed_layout_not_from_layout,
            tally.list_not_on_placed_layout,
            tally.placed_layout_scaled_outside_frame,
        ]
    };
    assert_eq!(failures(&tally), [0; 4]);

    // Each of these breaks one rule, and is counted under it alone. The
    // rule of the points inside the preview cannot be broken here:
    // `PlacedFocusLayout::scaled_to` keeps no point outside it.
    let broken: [(Metadata, usize); 7] = [
        (
            Metadata::default().with_placed_focus_layout(on_full.clone()),
            0,
        ),
        // A point of the layout missing, with its box inside the frame.
        (
            d600().with_placed_focus_layout(placed(full, &[(1, 3008, 2007), (38, 1812, 1705)])),
            1,
        ),
        // A center a pixel off.
        (
            d600().with_placed_focus_layout(placed(
                full,
                &[(1, 3008, 2007), (13, 2768, 1503), (38, 1813, 1705)],
            )),
            1,
        ),
        // A window whose difference from the frame is odd across.
        (
            d600().with_placed_focus_layout(placed(
                Size {
                    width: 3937,
                    height: 2624,
                },
                &[(1, 1968, 1311), (13, 1728, 807), (38, 772, 1009)],
            )),
            1,
        ),
        // The narrow window with a point 38, which it leaves out: at its
        // own center, 72 across, its box crosses the left edge, so here
        // it lies at 82, where no point of the layout lands.
        (
            d600().with_placed_focus_layout(placed(
                Size {
                    width: 2536,
                    height: 2624,
                },
                &[(1, 1268, 1311), (13, 1028, 807), (38, 82, 1009)],
            )),
            1,
        ),
        // A list placed from a table with no placed layout, and one in
        // another frame than the placed layout's.
        (d600().with_focus_points(auto_area), 2),
        (
            d600()
                .with_focus_points(dx)
                .with_placed_focus_layout(on_full),
            2,
        ),
    ];
    for (index, (metadata, rule)) in broken.iter().enumerate() {
        let mut tally = FocusTally::default();
        tally.record(metadata);
        tally.record_scaled(metadata, full);
        let mut expected = [0; 4];
        expected[*rule] = 1;
        assert_eq!(failures(&tally), expected, "broken file {index}");
    }
}
