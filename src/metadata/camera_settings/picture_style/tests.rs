// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::testing::{full_control, steps};
use super::*;
use crate::testing::{assert_names, assert_ordered};

#[test]
fn the_empty_record_has_no_value() {
    let control = PictureControl::default();
    assert_eq!(control.name(), None);
    assert_eq!(control.base(), None);
    assert_eq!(control.adjustment(), None);
    assert_eq!(control.quick_adjust(), None);
    assert_eq!(control.quick_sharp(), None);
    assert_eq!(control.sharpening(), None);
    assert_eq!(control.mid_range_sharpening(), None);
    assert_eq!(control.clarity(), None);
    assert_eq!(control.contrast(), None);
    assert_eq!(control.brightness(), None);
    assert_eq!(control.saturation(), None);
    assert_eq!(control.hue(), None);
    assert_eq!(control.filter_effect(), None);
    assert_eq!(control.toning(), None);
    assert_eq!(control.toning_saturation(), None);
}

#[test]
fn getters_return_what_was_set() {
    let control = full_control();
    assert_eq!(control.name(), Some("VIVID-KR"));
    assert_eq!(control.base(), Some("VIVID"));
    assert_eq!(
        control.adjustment(),
        Some(PictureControlAdjustment::FullControl)
    );
    assert_eq!(control.quick_adjust(), Some(steps(1, 1)));
    assert_eq!(control.quick_sharp(), Some(steps(2, 1)));
    assert_eq!(control.sharpening(), Some(steps(20, 4)));
    assert_eq!(control.mid_range_sharpening(), Some(steps(14, 4)));
    assert_eq!(control.clarity(), Some(steps(8, 4)));
    assert_eq!(control.contrast(), Some(PictureControlValue::Auto));
    assert_eq!(control.brightness(), Some(steps(-4, 4)));
    assert_eq!(control.saturation(), Some(steps(3, 4)));
    assert_eq!(control.hue(), Some(steps(-1, 4)));
    assert_eq!(
        control.filter_effect(),
        Some(PictureControlFilterEffect::Red)
    );
    assert_eq!(control.toning(), Some(PictureControlToning::Sepia));
    assert_eq!(control.toning_saturation(), Some(steps(5, 4)));
}

#[test]
fn each_picture_control_builder_sets_its_own_value_and_no_other() {
    let zero = steps(0, 1);
    for start in [PictureControl::default(), full_control()] {
        let cases = [
            (
                start.clone().with_name("STANDARD"),
                PictureControl {
                    name: Some("STANDARD".into()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_base("STANDARD"),
                PictureControl {
                    base: Some("STANDARD".into()),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_adjustment(PictureControlAdjustment::QuickAdjust),
                PictureControl {
                    adjustment: Some(PictureControlAdjustment::QuickAdjust),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_quick_adjust(zero),
                PictureControl {
                    quick_adjust: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_quick_sharp(zero),
                PictureControl {
                    quick_sharp: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_sharpening(zero),
                PictureControl {
                    sharpening: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_mid_range_sharpening(zero),
                PictureControl {
                    mid_range_sharpening: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_clarity(zero),
                PictureControl {
                    clarity: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_contrast(zero),
                PictureControl {
                    contrast: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_brightness(zero),
                PictureControl {
                    brightness: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_saturation(zero),
                PictureControl {
                    saturation: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_hue(zero),
                PictureControl {
                    hue: Some(zero),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_filter_effect(PictureControlFilterEffect::Green),
                PictureControl {
                    filter_effect: Some(PictureControlFilterEffect::Green),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_toning(PictureControlToning::RedPurple),
                PictureControl {
                    toning: Some(PictureControlToning::RedPurple),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_toning_saturation(zero),
                PictureControl {
                    toning_saturation: Some(zero),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

/// A Creative Style with every part set, each value different.
fn full_creative_style() -> CreativeStyle {
    CreativeStyle {
        name: Some("Vivid".into()),
        contrast: Some(-3),
        saturation: Some(2),
        sharpness: Some(1),
    }
}

/// A Creative Look with every part set, each value different.
fn full_creative_look() -> CreativeLook {
    CreativeLook {
        name: Some("Standard".into()),
        contrast: Some(1),
        saturation: Some(-3),
        sharpness: Some(4),
    }
}

#[test]
fn a_picture_style_gives_its_makers_word_and_its_name() {
    let cases = [
        (
            PictureStyle::from(full_control()),
            PictureStyle::Nikon(full_control()),
            "Picture Control",
            "VIVID-KR",
        ),
        (
            PictureStyle::from(full_creative_style()),
            PictureStyle::Sony(SonyPictureStyle::CreativeStyle(full_creative_style())),
            "Creative Style",
            "Vivid",
        ),
        (
            PictureStyle::from(full_creative_look()),
            PictureStyle::Sony(SonyPictureStyle::CreativeLook(full_creative_look())),
            "Creative Look",
            "Standard",
        ),
    ];
    for (style, variant, setting, name) in cases {
        assert_eq!(style, variant);
        assert_eq!(style.setting_name(), setting);
        assert_eq!(style.name(), Some(name));
    }
    for unnamed in [
        PictureStyle::from(PictureControl::default()),
        PictureStyle::from(CreativeStyle::default()),
        PictureStyle::from(CreativeLook::default()),
    ] {
        assert_eq!(unnamed.name(), None, "{unnamed:?}");
    }
}

#[test]
fn sonys_picture_style_gives_its_word_and_its_name() {
    let cases = [
        (
            SonyPictureStyle::from(full_creative_style()),
            SonyPictureStyle::CreativeStyle(full_creative_style()),
            "Creative Style",
            "Vivid",
        ),
        (
            SonyPictureStyle::from(full_creative_look()),
            SonyPictureStyle::CreativeLook(full_creative_look()),
            "Creative Look",
            "Standard",
        ),
    ];
    for (style, variant, setting, name) in cases {
        assert_eq!(style, variant);
        assert_eq!(style.setting_name(), setting);
        assert_eq!(style.name(), Some(name));
        assert_eq!(
            PictureStyle::from(style.clone()),
            PictureStyle::Sony(style),
            "{setting}"
        );
    }
    for unnamed in [
        SonyPictureStyle::from(CreativeStyle::default()),
        SonyPictureStyle::from(CreativeLook::default()),
    ] {
        assert_eq!(unnamed.name(), None, "{unnamed:?}");
    }
}

#[test]
fn a_creative_style_and_a_creative_look_give_what_was_set() {
    let style = full_creative_style();
    assert_eq!(style.name(), Some("Vivid"));
    assert_eq!(style.contrast(), Some(-3));
    assert_eq!(style.saturation(), Some(2));
    assert_eq!(style.sharpness(), Some(1));
    let look = full_creative_look();
    assert_eq!(look.name(), Some("Standard"));
    assert_eq!(look.contrast(), Some(1));
    assert_eq!(look.saturation(), Some(-3));
    assert_eq!(look.sharpness(), Some(4));
    let empty = CreativeStyle::default();
    assert_eq!(
        (
            empty.name(),
            empty.contrast(),
            empty.saturation(),
            empty.sharpness()
        ),
        (None, None, None, None)
    );
    let empty = CreativeLook::default();
    assert_eq!(
        (
            empty.name(),
            empty.contrast(),
            empty.saturation(),
            empty.sharpness()
        ),
        (None, None, None, None)
    );
}

#[test]
fn each_creative_style_and_look_builder_sets_its_own_value_and_no_other() {
    for start in [CreativeStyle::default(), full_creative_style()] {
        let cases = [
            (
                start.clone().with_name("Neutral"),
                CreativeStyle {
                    name: Some("Neutral".into()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_contrast(0),
                CreativeStyle {
                    contrast: Some(0),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_saturation(0),
                CreativeStyle {
                    saturation: Some(0),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_sharpness(0),
                CreativeStyle {
                    sharpness: Some(0),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
    for start in [CreativeLook::default(), full_creative_look()] {
        let cases = [
            (
                start.clone().with_name("Off"),
                CreativeLook {
                    name: Some("Off".into()),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_contrast(0),
                CreativeLook {
                    contrast: Some(0),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_saturation(0),
                CreativeLook {
                    saturation: Some(0),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_sharpness(0),
                CreativeLook {
                    sharpness: Some(0),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
    // A chain equals the value built field by field, and a later value
    // replaces an earlier one.
    let style = CreativeStyle::default()
        .with_name("BW")
        .with_contrast(9)
        .with_saturation(9)
        .with_sharpness(9)
        .with_name("Vivid")
        .with_contrast(-3)
        .with_saturation(2)
        .with_sharpness(1);
    assert_eq!(style, full_creative_style());
    let look = CreativeLook::default()
        .with_name("Off")
        .with_contrast(9)
        .with_saturation(9)
        .with_sharpness(9)
        .with_name("Standard")
        .with_contrast(1)
        .with_saturation(-3)
        .with_sharpness(4);
    assert_eq!(look, full_creative_look());
}

#[test]
fn a_later_value_replaces_an_earlier_one() {
    let control = PictureControl::default()
        .with_name("FLAT")
        .with_base("FLAT")
        .with_adjustment(PictureControlAdjustment::Default)
        .with_quick_adjust(steps(-1, 1))
        .with_quick_sharp(steps(-2, 1))
        .with_sharpening(PictureControlValue::Auto)
        .with_mid_range_sharpening(steps(0, 4))
        .with_clarity(PictureControlValue::Auto)
        .with_contrast(steps(0, 4))
        .with_brightness(steps(0, 4))
        .with_saturation(PictureControlValue::Auto)
        .with_hue(steps(0, 4))
        .with_filter_effect(PictureControlFilterEffect::Off)
        .with_toning(PictureControlToning::BlackAndWhite)
        .with_toning_saturation(steps(0, 4))
        .with_name("VIVID-KR")
        .with_base("VIVID")
        .with_adjustment(PictureControlAdjustment::FullControl)
        .with_quick_adjust(steps(1, 1))
        .with_quick_sharp(steps(2, 1))
        .with_sharpening(steps(20, 4))
        .with_mid_range_sharpening(steps(14, 4))
        .with_clarity(steps(8, 4))
        .with_contrast(PictureControlValue::Auto)
        .with_brightness(steps(-4, 4))
        .with_saturation(steps(3, 4))
        .with_hue(steps(-1, 4))
        .with_filter_effect(PictureControlFilterEffect::Red)
        .with_toning(PictureControlToning::Sepia)
        .with_toning_saturation(steps(5, 4));
    assert_eq!(control, full_control());
}

/// Canon's Picture Style with every part set, each value different from the
/// others and from what the builders set in the tests that use it.
fn full_canon_picture_style() -> CanonPictureStyle {
    CanonPictureStyle {
        kind: CanonPictureStyleKind::UserDefined2,
        base: Some(CanonPictureStyleKind::Portrait),
        sharpness: Some(5),
        sharpness_fineness: Some(2),
        sharpness_threshold: Some(3),
        contrast: Some(-1),
        saturation: Some(1),
        color_tone: Some(-2),
        filter_effect: Some(CanonPictureStyleFilterEffect::Red),
        toning_effect: Some(CanonPictureStyleToningEffect::Blue),
    }
}

#[test]
fn a_canon_picture_style_is_built_from_its_kind() {
    for kind in all_canon_picture_style_kinds() {
        let style = CanonPictureStyle::new(kind);
        assert_eq!((style.kind(), style.name()), (kind, kind.name()));
        assert_eq!(style.base(), None);
        assert_eq!(style.sharpness(), None);
        assert_eq!(style.sharpness_fineness(), None);
        assert_eq!(style.sharpness_threshold(), None);
        assert_eq!(style.contrast(), None);
        assert_eq!(style.saturation(), None);
        assert_eq!(style.color_tone(), None);
        assert_eq!(style.filter_effect(), None);
        assert_eq!(style.toning_effect(), None);
        let shared = PictureStyle::from(style.clone());
        assert_eq!(shared, PictureStyle::Canon(style));
        assert_eq!(shared.setting_name(), "Picture Style");
        assert_eq!(shared.name(), Some(kind.name()));
    }
}

#[test]
fn a_canon_picture_style_gives_what_was_set() {
    let style = full_canon_picture_style();
    assert_eq!(style.kind(), CanonPictureStyleKind::UserDefined2);
    assert_eq!(style.base(), Some(CanonPictureStyleKind::Portrait));
    assert_eq!(style.sharpness(), Some(5));
    assert_eq!(style.sharpness_fineness(), Some(2));
    assert_eq!(style.sharpness_threshold(), Some(3));
    assert_eq!(style.contrast(), Some(-1));
    assert_eq!(style.saturation(), Some(1));
    assert_eq!(style.color_tone(), Some(-2));
    assert_eq!(
        style.filter_effect(),
        Some(CanonPictureStyleFilterEffect::Red)
    );
    assert_eq!(
        style.toning_effect(),
        Some(CanonPictureStyleToningEffect::Blue)
    );
}

#[test]
fn each_canon_picture_style_builder_sets_its_own_value_and_no_other() {
    let empty = CanonPictureStyle::new(CanonPictureStyleKind::Auto);
    for start in [empty, full_canon_picture_style()] {
        let cases = [
            (
                start.clone().with_base(CanonPictureStyleKind::Pc2),
                CanonPictureStyle {
                    base: Some(CanonPictureStyleKind::Pc2),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_sharpness(7),
                CanonPictureStyle {
                    sharpness: Some(7),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_sharpness_fineness(1),
                CanonPictureStyle {
                    sharpness_fineness: Some(1),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_sharpness_threshold(4),
                CanonPictureStyle {
                    sharpness_threshold: Some(4),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_contrast(4),
                CanonPictureStyle {
                    contrast: Some(4),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_saturation(-4),
                CanonPictureStyle {
                    saturation: Some(-4),
                    ..start.clone()
                },
            ),
            (
                start.clone().with_color_tone(3),
                CanonPictureStyle {
                    color_tone: Some(3),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_filter_effect(CanonPictureStyleFilterEffect::Off),
                CanonPictureStyle {
                    filter_effect: Some(CanonPictureStyleFilterEffect::Off),
                    ..start.clone()
                },
            ),
            (
                start
                    .clone()
                    .with_toning_effect(CanonPictureStyleToningEffect::Off),
                CanonPictureStyle {
                    toning_effect: Some(CanonPictureStyleToningEffect::Off),
                    ..start.clone()
                },
            ),
        ];
        for (place, (built, expected)) in cases.into_iter().enumerate() {
            assert_eq!(built, expected, "builder {place} from {start:?}");
        }
    }
}

// Every variant of each enum, in the order of its declaration. Each
// `match` has no wildcard arm, so a variant added later does not
// compile until it is listed here too, and the test below then fails
// until its name is listed there.

fn all_picture_control_adjustments() -> [PictureControlAdjustment; 3] {
    use PictureControlAdjustment::*;
    let all = [Default, QuickAdjust, FullControl];
    for adjustment in all {
        match adjustment {
            Default | QuickAdjust | FullControl => {}
        }
    }
    all
}

fn all_picture_control_filter_effects() -> [PictureControlFilterEffect; 5] {
    use PictureControlFilterEffect::*;
    let all = [Off, Yellow, Orange, Red, Green];
    for effect in all {
        match effect {
            Off | Yellow | Orange | Red | Green => {}
        }
    }
    all
}

fn all_picture_control_tonings() -> [PictureControlToning; 10] {
    use PictureControlToning::*;
    let all = [
        BlackAndWhite,
        Sepia,
        Cyanotype,
        Red,
        Yellow,
        Green,
        BlueGreen,
        Blue,
        PurpleBlue,
        RedPurple,
    ];
    for toning in all {
        match toning {
            BlackAndWhite | Sepia | Cyanotype | Red | Yellow | Green | BlueGreen | Blue
            | PurpleBlue | RedPurple => {}
        }
    }
    all
}

fn all_canon_picture_style_kinds() -> [CanonPictureStyleKind; 14] {
    use CanonPictureStyleKind::*;
    let all = [
        Auto,
        Standard,
        Portrait,
        Landscape,
        FineDetail,
        Neutral,
        Faithful,
        Monochrome,
        UserDefined1,
        UserDefined2,
        UserDefined3,
        Pc1,
        Pc2,
        Pc3,
    ];
    for kind in all {
        match kind {
            Auto | Standard | Portrait | Landscape | FineDetail | Neutral | Faithful
            | Monochrome | UserDefined1 | UserDefined2 | UserDefined3 | Pc1 | Pc2 | Pc3 => {}
        }
    }
    all
}

fn all_canon_picture_style_filter_effects() -> [CanonPictureStyleFilterEffect; 5] {
    use CanonPictureStyleFilterEffect::*;
    let all = [Off, Yellow, Orange, Red, Green];
    for effect in all {
        match effect {
            Off | Yellow | Orange | Red | Green => {}
        }
    }
    all
}

fn all_canon_picture_style_toning_effects() -> [CanonPictureStyleToningEffect; 5] {
    use CanonPictureStyleToningEffect::*;
    let all = [Off, Sepia, Blue, Purple, Green];
    for effect in all {
        match effect {
            Off | Sepia | Blue | Purple | Green => {}
        }
    }
    all
}

#[test]
fn every_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show or store
    // them, so a changed one fails here.
    assert_names(
        &all_picture_control_adjustments(),
        PictureControlAdjustment::name,
        &["Default settings", "Quick adjust", "Full control"],
    );
    assert_names(
        &all_picture_control_filter_effects(),
        PictureControlFilterEffect::name,
        &["Off", "Yellow", "Orange", "Red", "Green"],
    );
    assert_names(
        &all_picture_control_tonings(),
        PictureControlToning::name,
        &[
            "Black-and-white",
            "Sepia",
            "Cyanotype",
            "Red",
            "Yellow",
            "Green",
            "Blue green",
            "Blue",
            "Purple blue",
            "Red purple",
        ],
    );
    assert_names(
        &all_canon_picture_style_kinds(),
        CanonPictureStyleKind::name,
        &[
            "Auto",
            "Standard",
            "Portrait",
            "Landscape",
            "Fine detail",
            "Neutral",
            "Faithful",
            "Monochrome",
            "User defined 1",
            "User defined 2",
            "User defined 3",
            "PC 1",
            "PC 2",
            "PC 3",
        ],
    );
    assert_names(
        &all_canon_picture_style_filter_effects(),
        CanonPictureStyleFilterEffect::name,
        &["None", "Yellow", "Orange", "Red", "Green"],
    );
    assert_names(
        &all_canon_picture_style_toning_effects(),
        CanonPictureStyleToningEffect::name,
        &["None", "Sepia", "Blue", "Purple", "Green"],
    );
}

#[test]
fn every_enum_orders_as_its_variants_are_listed() {
    // A program may key a sorted map by these enums, and the order is
    // a promise: a variant moved, or added before the others, fails.
    assert_ordered(&all_picture_control_adjustments());
    assert_ordered(&all_picture_control_filter_effects());
    assert_ordered(&all_picture_control_tonings());
    assert_ordered(&all_canon_picture_style_kinds());
    assert_ordered(&all_canon_picture_style_filter_effects());
    assert_ordered(&all_canon_picture_style_toning_effects());
}
