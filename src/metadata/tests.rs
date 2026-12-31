// SPDX-License-Identifier: GPL-3.0-or-later

use super::focus::Focus;
use super::*;
use crate::geometry::Point;
use crate::metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
use crate::metadata::camera_settings::image_quality::{ColorSpace, RawImageSize};
use crate::metadata::camera_settings::shutter_release::Shutter;
use crate::metadata::exposure::SubjectDistance;
use crate::metadata::focus::{FocusLayoutPoint, FocusOrigin, FocusPoint};
use crate::metadata::location::{Altitude, Direction, Latitude, Longitude, North};
use crate::metadata::menu_settings::{MenuItem, MenuSetting, MenuSettingOrigin};
use crate::rational::{Rational, SignedRational};
use crate::testing::fraction;
use crate::testing::{point, size, z_lens, z9_focus, z9_focus_from};

/// An exposure of 1/320 s at f/9, 14 mm, 14 mm in 35 mm terms too on a
/// full-frame body, and ISO 64, with -2/3 EV of compensation and a
/// subject 2.5 m away, as a camera stores it.
fn z9_exposure() -> Exposure {
    Exposure {
        iso: Some(64),
        exposure_time: Some(fraction(10, 3200)),
        f_number: Some(fraction(900, 100)),
        focal_length: Some(fraction(140, 10)),
        focal_length_in_35mm_film: Some(14),
        exposure_bias: Some(SignedRational {
            numerator: -4,
            denominator: 6,
        }),
        subject_distance: Some(SubjectDistance::Meters(fraction(25, 10))),
    }
}

#[test]
fn default_exposure_is_empty() {
    let exposure = Exposure::default();
    assert_eq!(exposure.iso(), None);
    assert_eq!(exposure.exposure_time(), None);
    assert_eq!(exposure.f_number(), None);
    assert_eq!(exposure.focal_length(), None);
    assert_eq!(exposure.focal_length_in_35mm_film(), None);
    assert_eq!(exposure.exposure_bias(), None);
    assert_eq!(exposure.subject_distance(), None);
}

#[test]
fn exposure_getters_return_what_was_set() {
    let exposure = z9_exposure();
    assert_eq!(exposure.iso(), Some(64));
    assert_eq!(exposure.exposure_time(), Some(fraction(10, 3200)));
    assert_eq!(exposure.f_number(), Some(fraction(900, 100)));
    assert_eq!(exposure.focal_length(), Some(fraction(140, 10)));
    assert_eq!(exposure.focal_length_in_35mm_film(), Some(14));
    assert_eq!(
        exposure.exposure_bias(),
        Some(SignedRational {
            numerator: -4,
            denominator: 6,
        })
    );
    assert_eq!(
        exposure.subject_distance(),
        Some(SubjectDistance::Meters(fraction(25, 10)))
    );
}

#[test]
fn exposure_equality_is_as_stored() {
    let reduced = Exposure {
        exposure_time: Some(fraction(1, 320)),
        ..z9_exposure()
    };
    assert_ne!(z9_exposure(), reduced);
    assert_eq!(z9_exposure(), z9_exposure());
}

#[test]
fn exif_says_infinity_by_the_numerator_alone() {
    let recorded = |numerator, denominator| {
        SubjectDistance::from_exif(Rational {
            numerator,
            denominator,
        })
    };
    assert_eq!(recorded(u32::MAX, 1), Some(SubjectDistance::Infinity));
    assert_eq!(recorded(u32::MAX, 0), Some(SubjectDistance::Infinity));
    assert_eq!(recorded(u32::MAX, 100), Some(SubjectDistance::Infinity));
    assert_eq!(recorded(0, 1), None);
    assert_eq!(recorded(0, 0), None);
    assert_eq!(recorded(25, 0), None);
    assert_eq!(
        recorded(25, 10),
        Some(SubjectDistance::Meters(fraction(25, 10)))
    );
    // One below infinity is a distance.
    assert_eq!(
        recorded(u32::MAX - 1, 1),
        Some(SubjectDistance::Meters(fraction(u32::MAX - 1, 1)))
    );
}

#[test]
fn a_subject_distance_gives_its_meters_to_sort_by() {
    assert_eq!(SubjectDistance::Meters(fraction(25, 10)).to_meters(), 2.5);
    assert_eq!(SubjectDistance::Infinity.to_meters(), f64::INFINITY);
    // As stored, so equal distances stored apart are not equal.
    let a = SubjectDistance::Meters(fraction(25, 10));
    let b = SubjectDistance::Meters(fraction(5, 2));
    assert_ne!(a, b);
    assert_eq!(a.to_meters(), b.to_meters());
}

#[test]
fn lenses_and_exposures_collect_in_a_set() {
    // A culler listing the lenses of a folder puts them in a set.
    let lens = |model: &str| Lens::default().with_recorded_model(model);
    let lenses: std::collections::HashSet<Lens> =
        [lens("A"), lens("B"), lens("A")].into_iter().collect();
    assert_eq!(lenses.len(), 2);

    let exposure = |iso| Exposure {
        iso: Some(iso),
        ..Exposure::default()
    };
    let exposures: std::collections::HashSet<Exposure> =
        [exposure(64), exposure(64), exposure(100)]
            .into_iter()
            .collect();
    assert_eq!(exposures.len(), 2);
}

/// Camera settings of a Z 9 picture: aperture priority, matrix
/// metering and the electronic front curtain.
fn z9_camera_settings() -> CameraSettings {
    CameraSettings::default()
        .with_exposure_program(ExposureProgram::AperturePriority)
        .with_metering_mode(MeteringMode::MultiSegment)
        .with_shutter(Shutter::ElectronicFrontCurtain)
}

/// The authorship of a picture, every text set, each one different
/// from the others.
fn z9_authorship() -> Authorship {
    Authorship {
        artist: Some("Claude Monet".to_owned()),
        copyright: Some("Copyright Claude Monet".to_owned()),
        photographer: Some("Camille Pissarro".to_owned()),
        editor: Some("Alfred Sisley".to_owned()),
        title: Some("Impression, soleil levant".to_owned()),
        description: Some("The port of Le Havre\nat sunrise".to_owned()),
        comment: Some("Painted from a window".to_owned()),
    }
}

/// A made-up location, every part set and each unlike any other
/// value of these tests: the Eiffel Tower's position in degrees and
/// minutes, as Nikon writes one, with an altitude, a GPS time, a
/// direction and a datum, built field by field.
fn z9_location() -> Location {
    Location {
        latitude: Latitude::north(fraction(48, 1), fraction(514_933, 10_000), fraction(0, 1))
            .unwrap(),
        longitude: Longitude::east(fraction(2, 1), fraction(176_700, 10_000), fraction(0, 1))
            .unwrap(),
        altitude: Altitude::above(fraction(3_505, 100)).ok(),
        time: DateTime::new(2024, 5, 1, 8, 20, 30)
            .and_then(|time| time.with_subseconds(850_000_000, 2))
            .and_then(|time| time.with_offset_minutes(0))
            .ok(),
        image_direction: Direction::new(fraction(27_550, 100), North::Magnetic).ok(),
        map_datum: Some("WGS-84".to_owned()),
    }
}

/// The camera of a Z 9 picture, every value set.
fn z9_camera() -> Camera {
    Camera {
        recorded_make: Some("NIKON CORPORATION".to_owned()),
        recorded_model: Some("NIKON Z 9".to_owned()),
        serial_number: Some("3001234".to_owned()),
        owner_name: Some("Paul Cézanne".to_owned()),
    }
}

/// The state of the Z 9 that took the picture, every value set.
fn z9_camera_state() -> CameraState {
    CameraState {
        shutter_count: Some(12_345),
        mechanical_shutter_count: Some(10_002),
        ambient_temperature: Some(21),
        camera_temperature: Some(33),
        battery_level: Some(87),
        roll: Some(fraction(5_931_008, 65_536)),
        pitch: Some(fraction(23_478_272, 65_536)),
        yaw: Some(fraction(17_760_256, 65_536)),
        sequence_number: Some(7),
        shots_since_power_up: Some(19),
    }
}

/// Two settings of the camera's menus, the shooting menu bank named,
/// the flash sync speed not.
fn z9_menu_settings() -> MenuSettings {
    MenuSettings::default()
        .with_setting(
            MenuSetting::new(MenuItem::ShootingMenuBank, 2, MenuSettingOrigin::MenuBlock)
                .with_value_name("C"),
        )
        .with_setting(MenuSetting::new(
            MenuItem::FlashSyncSpeed,
            4,
            MenuSettingOrigin::MenuBlock,
        ))
}

/// The metadata of a Z 9 picture, every value set but the layout of the
/// body's autofocus points, which a Z 9 has none of, and each one
/// different from the others, so that a getter reading the wrong value
/// is caught.
fn z9_metadata() -> Metadata {
    Metadata {
        camera: z9_camera(),
        software: Some("Ver.01.00".to_owned()),
        authorship: z9_authorship(),
        location: Some(z9_location()),
        xmp: Some(z9_xmp()),
        iim: None,
        capture_time: DateTime::from_exif(b"2024:05:01 10:20:30", Some(b"85"), Some(b"+02:00")),
        digitized_time: DateTime::from_exif(b"2024:05:01 10:20:31", Some(b"5"), Some(b"+01:00")),
        orientation: Orientation::Rotate90,
        exposure: z9_exposure(),
        camera_settings: z9_camera_settings(),
        camera_state: z9_camera_state(),
        menu_settings: z9_menu_settings(),
        lens: Lens::default().with_recorded_model("NIKKOR Z 14-30mm f/4 S"),
        raw_size: Some(Size {
            width: 8_280,
            height: 5_520,
        }),
        image_size: Some(Size {
            width: 8_256,
            height: 5_504,
        }),
        aspect_crop: Some(z9_square()),
        focus_points: Some(FocusPoints::from(z9_focus())),
        focus_layout: None,
        placed_focus_layout: None,
    }
}

/// A made-up square of the middle of a Z 9 picture.
fn z9_square() -> Rectangle {
    Rectangle {
        top_left: point(1_376, 0),
        size: size(5_504, 5_504),
    }
}

/// The XMP packet of a Z 9 picture: its creator tool and a rating of
/// 0, as the camera writes them.
fn z9_xmp() -> Xmp {
    Xmp::default()
        .with_property(crate::namespaces::XMP, "CreatorTool", "NIKON Z 9 Ver.01.00")
        .with_property(crate::namespaces::XMP, "Rating", "0")
}

/// Two points of the Nikon D600's layout, as the record of my
/// D600 in the NEF format notes gives them: the center point, 1,
/// and the top point of the leftmost column, 38.
static D600_POINTS: [FocusLayoutPoint; 2] = [
    FocusLayoutPoint::new(1, D600_CENTER, D600_BOX),
    FocusLayoutPoint::new(38, Point { x: 1_812, y: 1_705 }, D600_BOX),
];

/// The D600's center point alone.
static D600_CENTER_POINT: [FocusLayoutPoint; 1] = [FocusLayoutPoint::new(1, D600_CENTER, D600_BOX)];

/// Where the D600's center point lies, and the box of every point.
const D600_CENTER: Point = Point { x: 3_008, y: 2_007 };
const D600_BOX: Size = Size {
    width: 164,
    height: 164,
};

/// A made-up layout of two of the D600's points, in its 6016 × 4016
/// frame: unlike any other value of these tests.
fn d600_layout() -> FocusLayout {
    FocusLayout::new("NIKON D600", size(6_016, 4_016), &D600_POINTS).unwrap()
}

/// A made-up layout of the D600's center point alone: unlike
/// [`d600_layout`].
fn d600_center_layout() -> FocusLayout {
    FocusLayout::new("NIKON D600", size(6_016, 4_016), &D600_CENTER_POINT).unwrap()
}

/// Two points placed from a table in a D600-sized frame, the second
/// the primary, in auto area: a list unlike the Z 9's in every value.
fn two_points() -> FocusPoints {
    FocusPoints::new(size(6_016, 4_016), FocusOrigin::Table)
        .and_then(|list| list.with_point(FocusPoint::new(point(1_000, 1_000)).with_number(1)))
        .and_then(|list| {
            list.with_point(
                FocusPoint::new(point(3_008, 2_008))
                    .with_number(21)
                    .with_size(size(164, 164)),
            )
        })
        .and_then(|list| list.with_primary_index(1))
        .unwrap()
}

#[test]
fn default_metadata_is_empty() {
    let metadata = Metadata::default();
    assert_eq!(metadata.camera(), &Camera::default());
    assert_eq!(metadata.software(), None);
    assert_eq!(metadata.authorship(), &Authorship::default());
    assert_eq!(metadata.location(), None);
    assert_eq!(metadata.xmp(), None);
    assert_eq!(metadata.capture_time(), None);
    assert_eq!(metadata.digitized_time(), None);
    assert_eq!(metadata.orientation(), Orientation::NoTransforms);
    assert_eq!(metadata.exposure(), &Exposure::default());
    assert_eq!(metadata.camera_settings(), &CameraSettings::default());
    assert_eq!(metadata.camera_state(), &CameraState::default());
    assert!(metadata.menu_settings().is_empty());
    assert_eq!(metadata.lens(), &Lens::default());
    assert_eq!(metadata.raw_size(), None);
    assert_eq!(metadata.image_size(), None);
    assert_eq!(metadata.aspect_crop(), None);
    assert_eq!(metadata.focus_points(), None);
    assert_eq!(metadata.focus_layout(), None);
    assert_eq!(metadata.placed_focus_layout(), None);
}

#[test]
fn metadata_getters_return_what_was_set() {
    let metadata = z9_metadata();
    assert_eq!(metadata.camera(), &z9_camera());
    assert_eq!(metadata.software(), Some("Ver.01.00"));
    assert_eq!(metadata.authorship(), &z9_authorship());
    assert_eq!(metadata.location(), Some(&z9_location()));
    assert_eq!(metadata.xmp(), Some(&z9_xmp()));
    let time = metadata.capture_time().unwrap();
    assert_eq!(time.to_string(), "2024-05-01T10:20:30.85+02:00");
    let digitized = metadata.digitized_time().unwrap();
    assert_eq!(digitized.to_string(), "2024-05-01T10:20:31.5+01:00");
    assert_eq!(metadata.orientation(), Orientation::Rotate90);
    assert_eq!(metadata.exposure(), &z9_exposure());
    assert_eq!(metadata.camera_settings(), &z9_camera_settings());
    assert_eq!(metadata.camera_state(), &z9_camera_state());
    assert_eq!(metadata.menu_settings(), &z9_menu_settings());
    assert_eq!(
        metadata.lens().recorded_model(),
        Some("NIKKOR Z 14-30mm f/4 S")
    );
    assert_eq!(
        metadata.raw_size(),
        Some(Size {
            width: 8_280,
            height: 5_520,
        })
    );
    assert_eq!(
        metadata.image_size(),
        Some(Size {
            width: 8_256,
            height: 5_504,
        })
    );
    assert_eq!(metadata.aspect_crop(), Some(z9_square()));
    assert_eq!(
        metadata.focus_points().and_then(FocusPoints::primary_focus),
        Some(z9_focus())
    );
    assert_eq!(
        metadata.focus_points(),
        Some(&FocusPoints::from(z9_focus()))
    );
    // A Z 9 has no layout; one set beside its values is read back.
    assert_eq!(metadata.focus_layout(), None);
    let with_layout = Metadata {
        focus_layout: Some(d600_layout()),
        ..z9_metadata()
    };
    assert_eq!(with_layout.focus_layout(), Some(d600_layout()));
    assert_eq!(
        with_layout.focus_points(),
        Some(&FocusPoints::from(z9_focus()))
    );
}

#[test]
fn focus_is_the_primary_of_the_points() {
    let metadata = Metadata::default().with_focus_points(two_points());
    let focus = Focus::new(size(6_016, 4_016), point(3_008, 2_008), FocusOrigin::Table)
        .and_then(|focus| focus.with_size(size(164, 164)))
        .unwrap();
    assert_eq!(
        metadata.focus_points().and_then(FocusPoints::primary_focus),
        Some(focus)
    );
    assert_eq!(metadata.focus_points(), Some(&two_points()));

    // The first point as the primary gives that one instead.
    let first = two_points().with_primary_index(0).unwrap();
    let metadata = Metadata::default().with_focus_points(first);
    let focus = Focus::new(size(6_016, 4_016), point(1_000, 1_000), FocusOrigin::Table).unwrap();
    assert_eq!(
        metadata.focus_points().and_then(FocusPoints::primary_focus),
        Some(focus)
    );
}

#[test]
fn a_list_without_a_primary_gives_no_focus() {
    let unmarked = FocusPoints::new(size(6_016, 4_016), FocusOrigin::Recorded)
        .and_then(|list| list.with_point(FocusPoint::new(point(3_008, 2_008))))
        .unwrap();
    let metadata = Metadata::default().with_focus_points(unmarked.clone());
    assert_eq!(
        metadata.focus_points().and_then(FocusPoints::primary_focus),
        None
    );
    assert_eq!(metadata.focus_points(), Some(&unmarked));
    // Nor does an empty list.
    let empty = FocusPoints::new(size(6_016, 4_016), FocusOrigin::Recorded).unwrap();
    let metadata = Metadata::default().with_focus_points(empty);
    assert_eq!(
        metadata.focus_points().and_then(FocusPoints::primary_focus),
        None
    );
    assert!(metadata.focus_points().is_some());
}

#[test]
fn a_focus_makes_a_list_of_that_one_point() {
    let without_area = Focus::new(size(7, 3), point(6, 0), FocusOrigin::Recorded).unwrap();
    for focus in [z9_focus(), z9_focus_from(FocusOrigin::Table), without_area] {
        let metadata = Metadata::default().with_focus_points(FocusPoints::from(focus));
        let points = metadata.focus_points().unwrap();
        assert_eq!(points.frame(), focus.frame(), "{focus:?}");
        assert_eq!(points.origin(), focus.origin(), "{focus:?}");
        let only = FocusPoint::new(focus.center());
        let only = match focus.size() {
            Some(size) => only.with_size(size),
            None => only,
        };
        let only = match focus.in_focus() {
            Some(in_focus) => only.with_in_focus(in_focus),
            None => only,
        };
        assert_eq!(points.points(), [only], "{focus:?}");
        assert_eq!(points.primary(), Some(only), "{focus:?}");
        assert_eq!(points.primary().unwrap().number(), None, "{focus:?}");
        assert_eq!(
            metadata.focus_points().and_then(FocusPoints::primary_focus),
            Some(focus),
            "{focus:?}"
        );
    }
}

#[test]
fn the_layout_and_the_points_used_are_set_apart() {
    let (layout, list, z9) = (d600_layout(), two_points(), z9_focus());
    // A layout alone gives no points and no focus.
    let alone = Metadata::default().with_focus_layout(layout);
    assert_eq!(alone.focus_layout(), Some(layout));
    assert_eq!(alone.focus_points(), None);
    // A layout set after the points, or after the focus, leaves them.
    let listed = Metadata::default()
        .with_focus_points(list.clone())
        .with_focus_layout(layout);
    assert_eq!(listed.focus_points(), Some(&list));
    assert_eq!(listed.focus_layout(), Some(layout));
    let focused = Metadata::default()
        .with_focus_points(FocusPoints::from(z9))
        .with_focus_layout(layout);
    assert_eq!(
        focused.focus_points().and_then(FocusPoints::primary_focus),
        Some(z9)
    );
    assert_eq!(focused.focus_layout(), Some(layout));
    // The points, or the focus, set after the layout leave it.
    let listed_after = Metadata::default()
        .with_focus_layout(layout)
        .with_focus_points(list.clone());
    assert_eq!(listed_after, listed);
    let focused_after = Metadata::default()
        .with_focus_layout(layout)
        .with_focus_points(FocusPoints::from(z9));
    assert_eq!(focused_after, focused);
}

#[test]
fn the_placed_layout_is_set_apart_from_the_layout_and_the_points() {
    let (layout, list) = (d600_layout(), two_points());
    let placed = PlacedFocusLayout::new(size(3_936, 2_624), D600_POINTS.to_vec()).unwrap();
    // Alone, it gives nothing else.
    let alone = Metadata::default().with_placed_focus_layout(placed.clone());
    assert_eq!(alone.placed_focus_layout(), Some(&placed));
    assert_eq!(alone.focus_layout(), None);
    assert_eq!(alone.focus_points(), None);
    // Set before or after the layout and the points, each setter
    // leaves the others.
    let after = Metadata::default()
        .with_focus_layout(layout)
        .with_focus_points(list.clone())
        .with_placed_focus_layout(placed.clone());
    let before = Metadata::default()
        .with_placed_focus_layout(placed.clone())
        .with_focus_layout(layout)
        .with_focus_points(list.clone());
    assert_eq!(after, before);
    assert_eq!(after.placed_focus_layout(), Some(&placed));
    assert_eq!(after.focus_layout(), Some(layout));
    assert_eq!(after.focus_points(), Some(&list));
    // A later placed layout replaces the earlier one.
    let empty = PlacedFocusLayout::new(size(1, 1), Vec::new()).unwrap();
    let replaced = after.with_placed_focus_layout(empty.clone());
    assert_eq!(replaced.placed_focus_layout(), Some(&empty));
}

#[test]
fn a_later_focus_or_list_replaces_the_earlier_one() {
    let one = Focus::new(size(1, 1), point(0, 0), FocusOrigin::Recorded).unwrap();
    let z9 = z9_focus();
    let list = two_points();
    // Each pair in turn, the later one kept whatever the earlier.
    let by_focus = |metadata: Metadata| metadata.with_focus_points(FocusPoints::from(z9));
    let by_list = |metadata: Metadata| metadata.with_focus_points(list.clone());
    for earlier in [
        Metadata::default().with_focus_points(FocusPoints::from(one)),
        Metadata::default().with_focus_points(list.clone().with_primary_index(0).unwrap()),
    ] {
        let focused = by_focus(earlier.clone());
        assert_eq!(
            focused.focus_points().and_then(FocusPoints::primary_focus),
            Some(z9),
            "{earlier:?}"
        );
        assert_eq!(
            focused.focus_points(),
            Some(&FocusPoints::from(z9)),
            "{earlier:?}"
        );
        let listed = by_list(earlier.clone());
        assert_eq!(listed.focus_points(), Some(&list), "{earlier:?}");
        assert_eq!(
            listed.focus_points().and_then(FocusPoints::primary_focus),
            list.primary_focus(),
            "{earlier:?}"
        );
    }
}

#[test]
fn metadata_collects_in_a_set() {
    // A renamer grouping a folder's pictures by what they record puts
    // their metadata in a set.
    let metadata = |model: &str| Metadata {
        camera: Camera {
            recorded_model: Some(model.to_owned()),
            ..Camera::default()
        },
        ..Metadata::default()
    };
    let all: std::collections::HashSet<Metadata> = [metadata("A"), metadata("B"), metadata("A")]
        .into_iter()
        .collect();
    assert_eq!(all.len(), 2);
}

#[test]
fn each_exposure_builder_sets_its_own_value_and_no_other() {
    let bias = SignedRational {
        numerator: 3,
        denominator: 3,
    };
    // From the empty exposure, and from a full one whose every value
    // differs from the one set, so that a builder writing another
    // value, or clearing one, is caught. The expected value is built
    // field by field, not through the builders.
    for start in [Exposure::default(), z9_exposure()] {
        let cases = [
            (
                start.clone().with_iso(100),
                Exposure {
                    iso: Some(100),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_exposure_time(fraction(1, 250)),
                Exposure {
                    exposure_time: Some(fraction(1, 250)),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_f_number(fraction(56, 10)),
                Exposure {
                    f_number: Some(fraction(56, 10)),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_focal_length(fraction(240, 10)),
                Exposure {
                    focal_length: Some(fraction(240, 10)),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_focal_length_in_35mm_film(36),
                Exposure {
                    focal_length_in_35mm_film: Some(36),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_exposure_bias(bias),
                Exposure {
                    exposure_bias: Some(bias),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_subject_distance(SubjectDistance::Infinity),
                Exposure {
                    subject_distance: Some(SubjectDistance::Infinity),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

#[test]
fn each_metadata_builder_sets_its_own_value_and_no_other() {
    let time = DateTime::new(2022, 2, 5, 13, 46, 41).unwrap();
    let exposure = Exposure {
        iso: Some(100),
        ..Exposure::default()
    };
    let focus = Focus::new(
        size(6_000, 4_000),
        point(3_000, 2_000),
        FocusOrigin::Recorded,
    )
    .unwrap();
    let points = two_points();
    let camera = Camera {
        recorded_model: Some("NIKON Z 8".to_owned()),
        ..Camera::default()
    };
    let settings = CameraSettings::default().with_color_space(ColorSpace::Srgb);
    let state = CameraState::default().with_shutter_count(1);
    let authorship = Authorship::default().with_artist("Berthe Morisot");
    let location = Location::new(
        Latitude::south(fraction(33, 1), fraction(51, 1), fraction(31_000, 1000)).unwrap(),
        Longitude::east(fraction(151, 1), fraction(12, 1), fraction(55_000, 1000)).unwrap(),
    );
    let xmp = Xmp::default().with_property(crate::namespaces::XMP, "Label", "Red");
    let iim = Iim::default().with_dataset(crate::datasets::KEYWORDS, "harbor");
    // From the empty metadata, and from a full one whose every value
    // differs from the one set, so that a builder writing another
    // value, or clearing one, is caught: the Z 9's, which has no
    // layout, and the Z 9's with a layout, so that a builder clearing
    // the layout is caught too. The expected value is built field by
    // field, not through the builders.
    let z9_with_layout = Metadata {
        focus_layout: Some(d600_center_layout()),
        ..z9_metadata()
    };
    for start in [Metadata::default(), z9_metadata(), z9_with_layout] {
        let cases = [
            (
                start.clone().with_camera(camera.clone()),
                Metadata {
                    camera: camera.clone(),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_software("Ver.01.10"),
                Metadata {
                    software: Some("Ver.01.10".to_owned()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_authorship(authorship.clone()),
                Metadata {
                    authorship: authorship.clone(),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_location(location.clone()),
                Metadata {
                    location: Some(location.clone()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_xmp(xmp.clone()),
                Metadata {
                    xmp: Some(xmp.clone()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_iim(iim.clone()),
                Metadata {
                    iim: Some(iim.clone()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_capture_time(time),
                Metadata {
                    capture_time: Some(time),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_digitized_time(time),
                Metadata {
                    digitized_time: Some(time),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_orientation(Orientation::Rotate270),
                Metadata {
                    orientation: Orientation::Rotate270,
                    ..start.clone()
                },
            ),
            (
                start.clone().with_exposure(exposure.clone()),
                Metadata {
                    exposure: exposure.clone(),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_camera_settings(settings.clone()),
                Metadata {
                    camera_settings: settings.clone(),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_camera_state(state.clone()),
                Metadata {
                    camera_state: state.clone(),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_menu_settings(z9_menu_settings()),
                Metadata {
                    menu_settings: z9_menu_settings(),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_lens(z_lens()),
                Metadata {
                    lens: z_lens(),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_raw_size(size(6_048, 4_024)),
                Metadata {
                    raw_size: Some(size(6_048, 4_024)),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_image_size(size(6_000, 4_000)),
                Metadata {
                    image_size: Some(size(6_000, 4_000)),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_aspect_crop(z9_square()),
                Metadata {
                    aspect_crop: Some(z9_square()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_focus_points(FocusPoints::from(focus)),
                Metadata {
                    focus_points: Some(FocusPoints::from(focus)),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_focus_points(points.clone()),
                Metadata {
                    focus_points: Some(points.clone()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_focus_layout(d600_layout()),
                Metadata {
                    focus_layout: Some(d600_layout()),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

/// [`z9_metadata`] built through fourteen of its sixteen builders, all but
/// [`Metadata::with_focus_points`], whose list `with_focus` makes, and
/// [`Metadata::with_focus_layout`], since a Z 9 has no layout.
fn z9_metadata_built() -> Metadata {
    let lens = Lens::default().with_recorded_model("NIKKOR Z 14-30mm f/4 S");
    Metadata::default()
        .with_camera(z9_camera())
        .with_software("Ver.01.00")
        .with_authorship(z9_authorship_built())
        .with_location(z9_location())
        .with_xmp(z9_xmp())
        .with_capture_time(
            DateTime::from_exif(b"2024:05:01 10:20:30", Some(b"85"), Some(b"+02:00")).unwrap(),
        )
        .with_digitized_time(
            DateTime::from_exif(b"2024:05:01 10:20:31", Some(b"5"), Some(b"+01:00")).unwrap(),
        )
        .with_orientation(Orientation::Rotate90)
        .with_exposure(z9_exposure_built())
        .with_camera_settings(z9_camera_settings())
        .with_camera_state(z9_camera_state_built())
        .with_menu_settings(z9_menu_settings())
        .with_lens(lens)
        .with_raw_size(size(8_280, 5_520))
        .with_image_size(size(8_256, 5_504))
        .with_aspect_crop(z9_square())
        .with_focus_points(FocusPoints::from(z9_focus()))
}

/// [`z9_camera_state`] built through its builders.
fn z9_camera_state_built() -> CameraState {
    CameraState::default()
        .with_shutter_count(12_345)
        .with_mechanical_shutter_count(10_002)
        .with_ambient_temperature(21)
        .with_camera_temperature(33)
        .with_battery_level(87)
        .with_roll(fraction(5_931_008, 65_536))
        .with_pitch(fraction(23_478_272, 65_536))
        .with_yaw(fraction(17_760_256, 65_536))
        .with_sequence_number(7)
        .with_shots_since_power_up(19)
}

/// [`z9_authorship`] built through the seven builders.
fn z9_authorship_built() -> Authorship {
    Authorship::default()
        .with_artist("Claude Monet")
        .with_copyright("Copyright Claude Monet")
        .with_photographer("Camille Pissarro")
        .with_editor("Alfred Sisley")
        .with_title("Impression, soleil levant")
        .with_description("The port of Le Havre\nat sunrise")
        .with_comment("Painted from a window")
}

/// [`z9_exposure`] built through the seven builders.
fn z9_exposure_built() -> Exposure {
    Exposure::default()
        .with_iso(64)
        .with_exposure_time(fraction(10, 3200))
        .with_f_number(fraction(900, 100))
        .with_focal_length(fraction(140, 10))
        .with_focal_length_in_35mm_film(14)
        .with_exposure_bias(SignedRational {
            numerator: -4,
            denominator: 6,
        })
        .with_subject_distance(SubjectDistance::Meters(fraction(25, 10)))
}

#[test]
fn every_builder_in_a_chain_equals_the_value_built_field_by_field() {
    assert_eq!(z9_exposure_built(), z9_exposure());
    assert_eq!(z9_authorship_built(), z9_authorship());
    assert_eq!(z9_metadata_built(), z9_metadata());
    // The fifteenth builder at the end of the chain.
    assert_eq!(
        z9_metadata_built().with_focus_layout(d600_layout()),
        Metadata {
            focus_layout: Some(d600_layout()),
            ..z9_metadata()
        }
    );
}

#[test]
fn a_later_exposure_or_metadata_value_replaces_an_earlier_one() {
    let one = fraction(1, 1);
    let exposure = Exposure::default()
        .with_iso(1)
        .with_exposure_time(one)
        .with_f_number(one)
        .with_focal_length(one)
        .with_focal_length_in_35mm_film(1)
        .with_exposure_bias(SignedRational {
            numerator: 1,
            denominator: 1,
        })
        .with_subject_distance(SubjectDistance::Infinity);
    // The Z 9's values, each set after a value of 1, or infinity.
    let exposure = exposure
        .with_iso(64)
        .with_exposure_time(fraction(10, 3200))
        .with_f_number(fraction(900, 100))
        .with_focal_length(fraction(140, 10))
        .with_focal_length_in_35mm_film(14)
        .with_exposure_bias(SignedRational {
            numerator: -4,
            denominator: 6,
        })
        .with_subject_distance(SubjectDistance::Meters(fraction(25, 10)));
    assert_eq!(exposure, z9_exposure());

    let earlier = Metadata::default()
        .with_camera(Camera {
            recorded_make: Some("A".to_owned()),
            recorded_model: Some("A".to_owned()),
            serial_number: Some("A".to_owned()),
            owner_name: Some("A".to_owned()),
        })
        .with_software("A")
        .with_authorship(Authorship::default().with_title("A"))
        .with_location(Location::new(
            Latitude::north(fraction(1, 1), fraction(1, 1), fraction(1, 1)).unwrap(),
            Longitude::west(fraction(1, 1), fraction(1, 1), fraction(1, 1)).unwrap(),
        ))
        .with_xmp(Xmp::default().with_property(crate::namespaces::XMP, "Rating", "1"))
        .with_capture_time(DateTime::new(2000, 1, 1, 0, 0, 0).unwrap())
        .with_digitized_time(DateTime::new(2000, 1, 1, 0, 0, 1).unwrap())
        .with_orientation(Orientation::Rotate180)
        .with_exposure(Exposure::default().with_iso(1))
        .with_camera_settings(CameraSettings::default().with_raw_image_size(RawImageSize::Small))
        .with_camera_state(CameraState::default().with_mechanical_shutter_count(1))
        .with_menu_settings(MenuSettings::default().with_setting(MenuSetting::new(
            MenuItem::Language,
            1,
            MenuSettingOrigin::SettingsRecord,
        )))
        .with_lens(Lens::default().with_recorded_model("A"))
        .with_raw_size(size(1, 1))
        .with_image_size(size(1, 1))
        .with_aspect_crop(Rectangle::from_size(size(1, 1)))
        .with_focus_points(two_points())
        .with_focus_layout(d600_center_layout());
    // Every value of `earlier` differs from the Z 9's, and its layout
    // from the one set below, so each builder below has one to
    // replace.
    let z9 = Metadata {
        focus_layout: Some(d600_layout()),
        ..z9_metadata()
    };
    let metadata = earlier
        .with_camera(z9.camera.clone())
        .with_software("Ver.01.00")
        .with_authorship(z9.authorship.clone())
        .with_location(z9.location.clone().unwrap())
        .with_xmp(z9.xmp.clone().unwrap())
        .with_capture_time(z9.capture_time.unwrap())
        .with_digitized_time(z9.digitized_time.unwrap())
        .with_orientation(z9.orientation)
        .with_exposure(z9.exposure.clone())
        .with_camera_settings(z9.camera_settings.clone())
        .with_camera_state(z9.camera_state.clone())
        .with_menu_settings(z9.menu_settings.clone())
        .with_lens(z9.lens.clone())
        .with_raw_size(z9.raw_size.unwrap())
        .with_image_size(z9.image_size.unwrap())
        .with_aspect_crop(z9.aspect_crop.unwrap())
        .with_focus_points(FocusPoints::from(
            z9.focus_points()
                .and_then(FocusPoints::primary_focus)
                .unwrap(),
        ))
        .with_focus_layout(d600_layout());
    assert_eq!(metadata, z9);
}

#[test]
fn the_software_builder_moves_an_owned_text_rather_than_copy_it() {
    let software = String::from("Ver.01.00");
    let address = software.as_ptr();
    let metadata = Metadata::default().with_software(software);
    assert_eq!(metadata.software(), Some("Ver.01.00"));
    // The very text given, not a copy of it.
    assert_eq!(metadata.software().map(str::as_ptr), Some(address));
}

#[test]
fn the_builders_store_values_as_given() {
    // Neither cleaned nor refused, as the readers would a file's: a
    // padded text, a zero ISO, fraction or focal length in 35 mm terms,
    // and an image size with no raw size.
    let zero = Rational {
        numerator: 0,
        denominator: 1,
    };
    let exposure = Exposure::default()
        .with_iso(0)
        .with_exposure_time(zero)
        .with_f_number(zero)
        .with_focal_length(zero)
        .with_focal_length_in_35mm_film(0);
    assert_eq!(exposure.iso(), Some(0));
    assert_eq!(exposure.exposure_time(), Some(zero));
    assert_eq!(exposure.f_number(), Some(zero));
    assert_eq!(exposure.focal_length(), Some(zero));
    assert_eq!(exposure.focal_length_in_35mm_film(), Some(0));

    let metadata = Metadata::default()
        .with_software("Ver.1.10 ")
        .with_image_size(size(0, 0));
    assert_eq!(metadata.software(), Some("Ver.1.10 "));
    assert_eq!(metadata.raw_size(), None);
    assert_eq!(metadata.image_size(), Some(size(0, 0)));
}
