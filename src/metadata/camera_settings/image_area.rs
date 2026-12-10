// SPDX-License-Identifier: GPL-3.0-or-later

//! The part of the sensor a picture uses: the [`ImageArea`], and
//! [`ApsCCapture`], whether a full-frame Sony body recorded only its center.
//!
//! [`CameraSettings::image_area`](crate::CameraSettings::image_area) and
//! [`aps_c_capture_setting`](crate::CameraSettings::aps_c_capture_setting)
//! give them for a file.

use std::fmt;

/// The part of the sensor the picture uses, in words that fit any maker.
///
/// Nikon records it as a crop setting. Its settings that files show give:
///
/// - FX uncropped: [`FullFrame`](Self::FullFrame);
/// - a DX crop of an FX sensor, and a DX body uncropped, its whole sensor:
///   [`ApsC`](Self::ApsC);
/// - an FX 1:1 crop: [`Square`](Self::Square);
/// - a DX 1:1 crop: [`ApsCSquare`](Self::ApsCSquare);
/// - the 16:9 crop of an FX body: [`Wide`](Self::Wide);
/// - on a DX body, the setting for a DX movie's 16:9 crop, which DX bodies
///   write on still pictures too: [`ApsCWide`](Self::ApsCWide);
/// - the 1.3x crop, and the setting for a 1.3x movie crop, which a DX body
///   writes on still pictures too: [`Crop1_3x`](Self::Crop1_3x).
///
/// No file read so far gives [`FiveByFour`](Self::FiveByFour) or
/// [`Crop2_7x`](Self::Crop2_7x): they name crops that some bodies offer, a
/// 5:4 one and a 2.7x one. Nikon's user manual for the D850, for one,
/// lists a 5:4 image area.
///
/// Nikon's "off" setting has no variant of its own, since it does not say
/// which sensor the body has: for a body raw-files' table of bodies holds,
/// it gives the body's sensor format, [`FullFrame`](Self::FullFrame) or
/// [`ApsC`](Self::ApsC)
/// ([`CameraSettings::image_area`](crate::CameraSettings::image_area)). Its 3:2
/// crop and its other movie crops have no variant either. A Sony body records
/// its APS-C capture setting, not the area the picture uses
/// ([`CameraSettings::aps_c_capture_setting`](crate::CameraSettings::aps_c_capture_setting)).
///
/// `ImageArea` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Full frame", "APS-C", "1:1", "1:1 (APS-C)",
/// "16:9", "16:9 (APS-C)", "5:4", "1.3x crop" and "2.7x crop".
///
/// # Examples
///
/// ```
/// use raw_files::ImageArea;
///
/// assert_eq!(ImageArea::ApsC.name(), "APS-C");
/// assert_eq!(ImageArea::ApsCSquare.to_string(), "1:1 (APS-C)");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ImageArea {
    /// The whole of a full-frame sensor.
    FullFrame,
    /// The APS-C area: a full-frame sensor's crop to that size, or the
    /// whole of an APS-C sensor.
    ApsC,
    /// A 1:1 crop of a full-frame sensor.
    Square,
    /// A 1:1 crop of the APS-C area.
    ApsCSquare,
    /// A 16:9 crop of a full-frame sensor.
    Wide,
    /// A 16:9 crop of the APS-C area.
    ApsCWide,
    /// A 5:4 crop: a picture 5 wide for 4 high.
    FiveByFour,
    /// A 1.3x crop: the center of the sensor, by a crop factor of 1.3.
    Crop1_3x,
    /// A 2.7x crop: the center of the sensor, by a crop factor of 2.7.
    Crop2_7x,
}

impl ImageArea {
    /// The area's name, for an information panel, such as "Full frame";
    /// the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            ImageArea::FullFrame => "Full frame",
            ImageArea::ApsC => "APS-C",
            ImageArea::Square => "1:1",
            ImageArea::ApsCSquare => "1:1 (APS-C)",
            ImageArea::Wide => "16:9",
            ImageArea::ApsCWide => "16:9 (APS-C)",
            ImageArea::FiveByFour => "5:4",
            ImageArea::Crop1_3x => "1.3x crop",
            ImageArea::Crop2_7x => "2.7x crop",
        }
    }
}

impl fmt::Display for ImageArea {
    /// Writes [`name`](ImageArea::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Sony's APS-C capture setting: whether a full-frame body was set to
/// record the center of its sensor, the APS-C area.
/// [`CameraSettings::aps_c_capture_setting`](crate::CameraSettings::aps_c_capture_setting)
/// gives it.
///
/// It is the menu's setting, not the area the picture uses, which an
/// [`ImageArea`] names. The menu also offers an automatic setting. No
/// documentation gives the value a file then holds, so it has no variant.
///
/// `ApsCCapture` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Off" and "On".
///
/// # Examples
///
/// ```
/// use raw_files::ApsCCapture;
///
/// assert_eq!(ApsCCapture::On.name(), "On");
/// assert_eq!(ApsCCapture::Off.to_string(), "Off");
/// assert!(ApsCCapture::Off < ApsCCapture::On);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ApsCCapture {
    /// The file records 0: the setting was off, or perhaps automatic.
    Off,
    /// The setting was on: the body records the APS-C area.
    On,
}

impl ApsCCapture {
    /// The setting's name, for an information panel: "Off" or "On".
    pub fn name(self) -> &'static str {
        match self {
            ApsCCapture::Off => "Off",
            ApsCCapture::On => "On",
        }
    }
}

impl fmt::Display for ApsCCapture {
    /// Writes [`name`](ApsCCapture::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{assert_names, assert_ordered};

    // Every variant of each enum, in the order of its declaration. Each
    // `match` has no wildcard arm, so a variant added later does not
    // compile until it is listed here too, and the test below then fails
    // until its name is listed there.

    fn all_image_areas() -> [ImageArea; 9] {
        use ImageArea::*;
        let all = [
            FullFrame, ApsC, Square, ApsCSquare, Wide, ApsCWide, FiveByFour, Crop1_3x, Crop2_7x,
        ];
        for area in all {
            match area {
                FullFrame | ApsC | Square | ApsCSquare | Wide | ApsCWide | FiveByFour
                | Crop1_3x | Crop2_7x => {}
            }
        }
        all
    }

    fn all_aps_c_captures() -> [ApsCCapture; 2] {
        use ApsCCapture::*;
        let all = [Off, On];
        for setting in all {
            match setting {
                Off | On => {}
            }
        }
        all
    }

    #[test]
    fn every_name_is_the_one_documented_and_display_writes_it() {
        // The names are stable once released: a program may show or store
        // them, so a changed one fails here.
        assert_names(
            &all_image_areas(),
            ImageArea::name,
            &[
                "Full frame",
                "APS-C",
                "1:1",
                "1:1 (APS-C)",
                "16:9",
                "16:9 (APS-C)",
                "5:4",
                "1.3x crop",
                "2.7x crop",
            ],
        );
        assert_names(&all_aps_c_captures(), ApsCCapture::name, &["Off", "On"]);
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_image_areas());
        assert_ordered(&all_aps_c_captures());
    }
}
