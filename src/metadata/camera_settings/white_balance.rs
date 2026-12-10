// SPDX-License-Identifier: GPL-3.0-or-later

//! The white balance, which keeps white looking white in the light a
//! picture was taken in: [`WhiteBalance`], with its [`WhiteBalanceMode`],
//! its [`WhiteBalanceFineTune`] and the [`FluorescentLamp`] it was set for.
//!
//! [`CameraSettings::white_balance`](crate::CameraSettings::white_balance)
//! gives it for a file.

use std::fmt;

use crate::rational::SignedRational;

/// The white balance the camera was set to: its mode, the color
/// temperature the file records, the photographer's fine-tuning, the
/// preset slot of a custom white balance and the kind of fluorescent lamp.
///
/// Every part is `None` when the file does not record it or records it in
/// a way that cannot be read. `WhiteBalance::default()` is the empty one,
/// with every part `None`; a caller's tests set the parts they need with
/// the `with_…` methods, each named after the method that reads the part
/// back and each replacing any value set before. The `with_…` methods
/// store each value as given, so a test reads back even a color
/// temperature of 0; the readers' rules that a recorded 0 or a number
/// above 99,999 K gives `None` are not the builders'. `WhiteBalance` is
/// `Clone` and not `Copy`.
///
/// # Examples
///
/// A Nikon body's auto white balance, with the color temperature it chose
/// and no shift:
///
/// ```
/// use raw_files::{SignedRational, WhiteBalance, WhiteBalanceFineTune, WhiteBalanceMode};
///
/// let zero = SignedRational { numerator: 0, denominator: 4 };
/// let white_balance = WhiteBalance::default()
///     .with_mode(WhiteBalanceMode::Auto)
///     .with_color_temperature(5_200)
///     .with_fine_tune(WhiteBalanceFineTune::new(zero, zero));
///
/// assert_eq!(white_balance.mode().map(WhiteBalanceMode::name), Some("Auto"));
/// assert_eq!(white_balance.color_temperature(), Some(5_200));
/// assert_eq!(
///     white_balance.fine_tune().map(|fine_tune| fine_tune.amber_blue()),
///     Some(zero)
/// );
/// assert_eq!(WhiteBalance::default().mode(), None);
/// ```
///
/// A Nikon body's custom white balance from its first preset slot, and a
/// white balance set for a cool white fluorescent lamp:
///
/// ```
/// use raw_files::{FluorescentLamp, WhiteBalance, WhiteBalanceMode};
///
/// let preset = WhiteBalance::default()
///     .with_mode(WhiteBalanceMode::Custom)
///     .with_preset_slot(1);
/// assert_eq!(preset.preset_slot(), Some(1));
///
/// let lamp = WhiteBalance::default()
///     .with_mode(WhiteBalanceMode::Fluorescent)
///     .with_fluorescent_lamp(FluorescentLamp::CoolWhite);
/// assert_eq!(lamp.fluorescent_lamp(), Some(FluorescentLamp::CoolWhite));
/// assert_eq!(lamp.preset_slot(), None);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WhiteBalance {
    pub(crate) mode: Option<WhiteBalanceMode>,
    pub(crate) color_temperature: Option<u32>,
    pub(crate) fine_tune: Option<WhiteBalanceFineTune>,
    pub(crate) preset_slot: Option<u32>,
    pub(crate) fluorescent_lamp: Option<FluorescentLamp>,
}

impl WhiteBalance {
    /// The white balance setting, such as [`Auto`](WhiteBalanceMode::Auto)
    /// or [`Shade`](WhiteBalanceMode::Shade).
    ///
    /// Read from the maker's MakerNote first, which records the setting
    /// itself, and otherwise from Exif's WhiteBalance, which says auto or
    /// manual, and, for a manual one, from its LightSource, the kind of
    /// light it was set for, such as shade. Nikon's MakerNote records the
    /// setting as text, which is looked up in a table of the texts files
    /// are known to hold, such as `AUTO1` or `COOL WHT FL`; a chosen color
    /// temperature, written as its number, such as `3230K`, gives
    /// [`ColorTemperature`](WhiteBalanceMode::ColorTemperature), and a
    /// preset slot, `PRESET` and its number, such as `PRESET1`, gives
    /// [`Custom`](WhiteBalanceMode::Custom). A text the table lacks gives
    /// way to Exif's mode, never to a guess from its letters.
    /// Sony's MakerNote records the setting as a code, which gives a mode only
    /// where a file shows what the code means, such as
    /// [`Underwater`](WhiteBalanceMode::Underwater), which Exif calls auto, or
    /// [`ColorTemperature`](WhiteBalanceMode::ColorTemperature); any other code
    /// gives way to Exif's mode. The Sony DSLR-A100 keeps its code where
    /// raw-files does not read it, so its mode is Exif's. `None` when neither
    /// gives a mode: for a light no mode stands for, such as Exif's standard
    /// light D65, and when the camera records "unknown" or "other".
    pub fn mode(&self) -> Option<WhiteBalanceMode> {
        self.mode
    }

    /// The color temperature the file records, in kelvin. A recorded 0
    /// means that none was recorded, and is `None`; so is a number above
    /// 99,999 K, which is no temperature a camera is set to.
    ///
    /// What it means differs by maker, and only a maker's MakerNote records
    /// it. On Nikon, from its ColorTemperatureAuto, it is the color
    /// temperature of the white balance the camera applied, under any
    /// [`mode`](Self::mode): the temperature auto white balance chose, the
    /// one a chosen color temperature set, or the one a kind of light or a
    /// preset stands for. The D5, the D850, the D780 and the Z bodies
    /// checked record it; the Z 9 under every setting, while the D850 and
    /// the Z fc write 0 under daylight. The Nikon bodies before them record
    /// a temperature only under a chosen color temperature
    /// ([`ColorTemperature`](WhiteBalanceMode::ColorTemperature)), as the
    /// number of their white balance text, such as `3230K`, which gives it.
    /// On Sony, from its ColorTemperature, it is the color temperature the
    /// photographer chose under a chosen color temperature
    /// ([`ColorTemperature`](WhiteBalanceMode::ColorTemperature)), and the
    /// custom white balance's own under [`Custom`](WhiteBalanceMode::Custom),
    /// as the files checked show; the [`mode`](Self::mode) beside it says
    /// which. Under every other setting every Sony file checked records 0,
    /// which gives `None`.
    pub fn color_temperature(&self) -> Option<u32> {
        self.color_temperature
    }

    /// The photographer's shift of the white balance, a recorded zero shift
    /// included, signed as [`WhiteBalanceFineTune`] says, whatever the
    /// maker.
    ///
    /// Only a maker's MakerNote records it. Nikon's records it along both
    /// axes on the D300 and every later body checked, as fractions from the
    /// D810 on, of 4 on every file checked, and in whole steps before; the
    /// single value the D1 family, the D70, the D100 and the D200 record
    /// gives `None`, since no file shows which axis it is on or which way
    /// its sign points. Sony's records it along both axes, in whole steps,
    /// on every Sony body checked but the DSLR-A100, A200, A700 and A900,
    /// the SLT-A55V, the NEX-5, the DSC-F828 and the DSC-R1, which record
    /// none and give `None`.
    pub fn fine_tune(&self) -> Option<WhiteBalanceFineTune> {
        self.fine_tune
    }

    /// The slot of a custom white balance, the preset the photographer
    /// measured and saved under a number, such as 1.
    ///
    /// Read from Nikon's MakerNote, the number after `PRESET` in its
    /// WhiteBalance text: `PRESET1` is the slot NX Studio calls "d-1", and
    /// the D3X's `PRESET0` is slot 0. A bare `PRESET`, which most bodies
    /// write, gives the [`Custom`](WhiteBalanceMode::Custom) mode and no
    /// slot. Only Nikon records it, so a file of any other maker gives
    /// `None`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(slot) = file.metadata().camera_settings().white_balance().preset_slot() {
    ///     println!("white balance preset d-{slot}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn preset_slot(&self) -> Option<u32> {
        self.preset_slot
    }

    /// The kind of fluorescent lamp the white balance was set for, such as
    /// [`CoolWhite`](FluorescentLamp::CoolWhite).
    ///
    /// Read from Exif's LightSource, 12 to 16, the five kinds of
    /// fluorescent lamp Exif names, whatever the maker, under Exif's manual
    /// white balance: as for the [`mode`](Self::mode), LightSource gives
    /// the light a manual white balance was set for. Sony's MakerNote also
    /// records the lamp, in its tag 0x0112, which repeats Exif's on every
    /// frame checked and is not read.
    ///
    /// `None` when:
    ///
    /// - LightSource names any other light;
    /// - Exif's WhiteBalance says auto, or the file has none;
    /// - LightSource or Exif's WhiteBalance is not one SHORT;
    /// - the maker's MakerNote names a [`mode`](Self::mode) other than
    ///   [`Fluorescent`](WhiteBalanceMode::Fluorescent).
    pub fn fluorescent_lamp(&self) -> Option<FluorescentLamp> {
        self.fluorescent_lamp
    }

    /// Sets the white balance setting, in place of any set before;
    /// [`mode`](Self::mode) reads it.
    #[must_use]
    pub fn with_mode(mut self, mode: WhiteBalanceMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Sets the color temperature, in kelvin, in place of any set before;
    /// [`color_temperature`](Self::color_temperature) reads it.
    #[must_use]
    pub fn with_color_temperature(mut self, kelvin: u32) -> Self {
        self.color_temperature = Some(kelvin);
        self
    }

    /// Sets the fine-tuning, in place of any set before;
    /// [`fine_tune`](Self::fine_tune) reads it.
    #[must_use]
    pub fn with_fine_tune(mut self, fine_tune: WhiteBalanceFineTune) -> Self {
        self.fine_tune = Some(fine_tune);
        self
    }

    /// Sets the preset slot, in place of any set before;
    /// [`preset_slot`](Self::preset_slot) reads it.
    #[must_use]
    pub fn with_preset_slot(mut self, slot: u32) -> Self {
        self.preset_slot = Some(slot);
        self
    }

    /// Sets the kind of fluorescent lamp, in place of any set before;
    /// [`fluorescent_lamp`](Self::fluorescent_lamp) reads it.
    #[must_use]
    pub fn with_fluorescent_lamp(mut self, lamp: FluorescentLamp) -> Self {
        self.fluorescent_lamp = Some(lamp);
        self
    }
}

/// The photographer's shift of the white balance along two axes, amber to
/// blue and green to magenta, in the camera's own steps.
///
/// Each shift is signed as its getter is named, whatever the maker:
/// [`amber_blue`](Self::amber_blue) is positive towards blue and negative
/// towards amber, and [`green_magenta`](Self::green_magenta) positive
/// towards magenta and negative towards green. So a viewer can show or
/// compare the shifts of any two files without knowing how each maker
/// signs them. A maker that signs an axis the other way has its value
/// turned around, its numerator negated, as frames shot with a known shift
/// show each maker's signs: Nikon stores a shift towards green as
/// positive, so its green to magenta value is negated; and Sony stores a
/// shift towards amber as positive, so its amber to blue value is negated.
///
/// The shifts are [`SignedRational`]s with the denominator the file
/// recorded, and the numerator too but for that sign, so a Nikon shift in
/// quarter steps stays, for example, `-24/4`; Sony records whole steps,
/// each read over 1, such as `-3/1`. How large a step is, no documentation
/// checked says. A recorded zero shift is a real setting, not an unknown
/// one.
///
/// A fine-tuning always has both shifts: a file that records a shift
/// along one axis only gives no fine-tuning, since no file shows which
/// axis it is on. There is no `Default`: a file that records none gives
/// `None` for [`WhiteBalance::fine_tune`].
///
/// # Equality
///
/// Two fine-tunings are equal when their shifts were stored the same way,
/// so `-24/4` is not equal to `-6/1`, although they are the same shift.
/// Compare the [`reduced`](SignedRational::reduced) forms of their shifts
/// to compare the shifts by value. Their signs follow the axes' names
/// whatever the maker, so the reduced shifts of any two files compare.
///
/// # Examples
///
/// A shift of six steps towards amber and none along the other axis, in a
/// Nikon body's quarter steps:
///
/// ```
/// use raw_files::{SignedRational, WhiteBalanceFineTune};
///
/// let shift = SignedRational { numerator: -24, denominator: 4 };
/// let zero = SignedRational { numerator: 0, denominator: 4 };
/// let fine_tune = WhiteBalanceFineTune::new(shift, zero);
/// assert_eq!(fine_tune.amber_blue(), shift);
/// assert_eq!(fine_tune.green_magenta(), zero);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WhiteBalanceFineTune {
    pub(crate) amber_blue: SignedRational,
    pub(crate) green_magenta: SignedRational,
}

impl WhiteBalanceFineTune {
    /// The fine-tuning with a shift of `amber_blue` along the amber to blue
    /// axis and one of `green_magenta` along the green to magenta axis,
    /// each signed as its getter is named and kept as given.
    #[must_use]
    pub fn new(amber_blue: SignedRational, green_magenta: SignedRational) -> Self {
        Self {
            amber_blue,
            green_magenta,
        }
    }

    /// The shift along the amber to blue axis, in the camera's steps:
    /// positive towards blue, negative towards amber.
    pub fn amber_blue(&self) -> SignedRational {
        self.amber_blue
    }

    /// The shift along the green to magenta axis, in the camera's steps:
    /// positive towards magenta, negative towards green.
    pub fn green_magenta(&self) -> SignedRational {
        self.green_magenta
    }
}

/// The white balance setting, in words that fit any maker.
///
/// Each maker's finer kinds fold into one variant: every auto setting into
/// [`Auto`](Self::Auto), every fluorescent lamp into
/// [`Fluorescent`](Self::Fluorescent).
///
/// `WhiteBalanceMode` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added after
/// the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Auto", "Daylight",
/// "Cloudy", "Shade", "Tungsten", "Fluorescent", "Flash", "Underwater",
/// "Custom" and "Color temperature".
///
/// # Examples
///
/// ```
/// use raw_files::WhiteBalanceMode;
///
/// assert_eq!(WhiteBalanceMode::Shade.name(), "Shade");
/// assert_eq!(WhiteBalanceMode::ColorTemperature.to_string(), "Color temperature");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum WhiteBalanceMode {
    /// The camera chose the white balance, in any of its auto settings.
    Auto,
    /// Direct sunlight.
    Daylight,
    /// A cloudy sky.
    Cloudy,
    /// Shade.
    Shade,
    /// Tungsten, or incandescent, light.
    Tungsten,
    /// Fluorescent light, of any kind of lamp.
    Fluorescent,
    /// Flash.
    Flash,
    /// Under water.
    Underwater,
    /// A white balance measured from a reference, such as a gray card:
    /// Nikon's preset manual, Sony's custom.
    Custom,
    /// A color temperature the photographer chose.
    ColorTemperature,
}

impl WhiteBalanceMode {
    /// The setting's name, for an information panel, such as "Daylight";
    /// the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            WhiteBalanceMode::Auto => "Auto",
            WhiteBalanceMode::Daylight => "Daylight",
            WhiteBalanceMode::Cloudy => "Cloudy",
            WhiteBalanceMode::Shade => "Shade",
            WhiteBalanceMode::Tungsten => "Tungsten",
            WhiteBalanceMode::Fluorescent => "Fluorescent",
            WhiteBalanceMode::Flash => "Flash",
            WhiteBalanceMode::Underwater => "Underwater",
            WhiteBalanceMode::Custom => "Custom",
            WhiteBalanceMode::ColorTemperature => "Color temperature",
        }
    }
}

impl fmt::Display for WhiteBalanceMode {
    /// Writes [`name`](WhiteBalanceMode::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The kind of fluorescent lamp a white balance was set for, as Exif's
/// LightSource names the five kinds, from the coolest light to the warmest
/// (Exif 3.1, 4.6.6.7.20):
///
/// - 12, daylight fluorescent, 5700 to 7100 K: [`Daylight`](Self::Daylight);
/// - 13, day white fluorescent, 4600 to 5500 K: [`DayWhite`](Self::DayWhite);
/// - 14, cool white fluorescent, 3800 to 4500 K:
///   [`CoolWhite`](Self::CoolWhite);
/// - 15, white fluorescent, 3250 to 3800 K: [`White`](Self::White);
/// - 16, warm white fluorescent, 2600 to 3250 K:
///   [`WarmWhite`](Self::WarmWhite).
///
/// `FluorescentLamp` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Daylight
/// fluorescent", "Day white fluorescent", "Cool white fluorescent", "White
/// fluorescent" and "Warm white fluorescent".
///
/// # Examples
///
/// ```
/// use raw_files::FluorescentLamp;
///
/// assert_eq!(FluorescentLamp::CoolWhite.name(), "Cool white fluorescent");
/// assert_eq!(FluorescentLamp::Daylight.to_string(), "Daylight fluorescent");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum FluorescentLamp {
    /// A daylight fluorescent lamp, Exif's D, 5700 to 7100 K.
    Daylight,
    /// A day white fluorescent lamp, Exif's N, 4600 to 5500 K.
    DayWhite,
    /// A cool white fluorescent lamp, Exif's W, 3800 to 4500 K.
    CoolWhite,
    /// A white fluorescent lamp, Exif's WW, 3250 to 3800 K.
    White,
    /// A warm white fluorescent lamp, Exif's L, 2600 to 3250 K.
    WarmWhite,
}

impl FluorescentLamp {
    /// The lamp's name, for an information panel, such as "Cool white
    /// fluorescent"; the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            FluorescentLamp::Daylight => "Daylight fluorescent",
            FluorescentLamp::DayWhite => "Day white fluorescent",
            FluorescentLamp::CoolWhite => "Cool white fluorescent",
            FluorescentLamp::White => "White fluorescent",
            FluorescentLamp::WarmWhite => "Warm white fluorescent",
        }
    }
}

impl fmt::Display for FluorescentLamp {
    /// Writes [`name`](FluorescentLamp::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::nikon_white_balance;
    use super::*;
    use crate::testing::signed_fraction;
    use crate::testing::{assert_names, assert_ordered};

    #[test]
    fn the_empty_record_has_no_value() {
        let white_balance = WhiteBalance::default();
        assert_eq!(white_balance.mode(), None);
        assert_eq!(white_balance.color_temperature(), None);
        assert_eq!(white_balance.fine_tune(), None);
        assert_eq!(white_balance.preset_slot(), None);
        assert_eq!(white_balance.fluorescent_lamp(), None);
    }

    #[test]
    fn getters_return_what_was_set() {
        let white_balance = nikon_white_balance();
        assert_eq!(white_balance.mode(), Some(WhiteBalanceMode::Auto));
        assert_eq!(white_balance.color_temperature(), Some(5_200));
        let fine_tune = white_balance.fine_tune().unwrap();
        assert_eq!(fine_tune.amber_blue(), signed_fraction(-24, 4));
        assert_eq!(fine_tune.green_magenta(), signed_fraction(4, 4));
        assert_eq!(white_balance.preset_slot(), Some(2));
        assert_eq!(
            white_balance.fluorescent_lamp(),
            Some(FluorescentLamp::CoolWhite)
        );
    }

    #[test]
    fn each_white_balance_builder_sets_its_own_value_and_no_other() {
        let fine_tune = WhiteBalanceFineTune {
            amber_blue: signed_fraction(1, 2),
            green_magenta: signed_fraction(-1, 2),
        };
        for start in [WhiteBalance::default(), nikon_white_balance()] {
            let cases = [
                (
                    start.clone().with_mode(WhiteBalanceMode::ColorTemperature),
                    WhiteBalance {
                        mode: Some(WhiteBalanceMode::ColorTemperature),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_color_temperature(3_200),
                    WhiteBalance {
                        color_temperature: Some(3_200),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_fine_tune(fine_tune),
                    WhiteBalance {
                        fine_tune: Some(fine_tune),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_preset_slot(0),
                    WhiteBalance {
                        preset_slot: Some(0),
                        ..start.clone()
                    },
                ),
                (
                    start
                        .clone()
                        .with_fluorescent_lamp(FluorescentLamp::WarmWhite),
                    WhiteBalance {
                        fluorescent_lamp: Some(FluorescentLamp::WarmWhite),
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
    fn a_later_value_replaces_an_earlier_one() {
        let white_balance = WhiteBalance::default()
            .with_mode(WhiteBalanceMode::Daylight)
            .with_color_temperature(1)
            .with_fine_tune(WhiteBalanceFineTune::new(
                signed_fraction(1, 1),
                signed_fraction(1, 1),
            ))
            .with_preset_slot(4)
            .with_fluorescent_lamp(FluorescentLamp::Daylight)
            .with_mode(WhiteBalanceMode::Auto)
            .with_color_temperature(5_200)
            .with_fine_tune(WhiteBalanceFineTune::new(
                signed_fraction(-24, 4),
                signed_fraction(4, 4),
            ))
            .with_preset_slot(2)
            .with_fluorescent_lamp(FluorescentLamp::CoolWhite);
        assert_eq!(white_balance, nikon_white_balance());
    }

    #[test]
    fn a_fine_tune_keeps_both_shifts_as_given() {
        // Two different shifts, so that one given for the other is caught.
        let fine_tune = WhiteBalanceFineTune::new(signed_fraction(-6, 1), signed_fraction(2, 4));
        assert_eq!(fine_tune.amber_blue(), signed_fraction(-6, 1));
        assert_eq!(fine_tune.green_magenta(), signed_fraction(2, 4));
        // As stored: -24/4 is not -6/1, and a zero shift is a value.
        assert_ne!(
            WhiteBalanceFineTune::new(signed_fraction(-24, 4), signed_fraction(2, 4)),
            fine_tune
        );
        let zero = WhiteBalanceFineTune::new(signed_fraction(0, 4), signed_fraction(0, 4));
        assert_eq!(zero.amber_blue(), signed_fraction(0, 4));
        assert_eq!(zero.green_magenta(), signed_fraction(0, 4));
    }

    // Every variant of each enum, in the order of its declaration. Each
    // `match` has no wildcard arm, so a variant added later does not
    // compile until it is listed here too, and the test below then fails
    // until its name is listed there.

    fn all_white_balance_modes() -> [WhiteBalanceMode; 10] {
        use WhiteBalanceMode::*;
        let all = [
            Auto,
            Daylight,
            Cloudy,
            Shade,
            Tungsten,
            Fluorescent,
            Flash,
            Underwater,
            Custom,
            ColorTemperature,
        ];
        for mode in all {
            match mode {
                Auto | Daylight | Cloudy | Shade | Tungsten | Fluorescent | Flash | Underwater
                | Custom | ColorTemperature => {}
            }
        }
        all
    }

    fn all_fluorescent_lamps() -> [FluorescentLamp; 5] {
        use FluorescentLamp::*;
        let all = [Daylight, DayWhite, CoolWhite, White, WarmWhite];
        for lamp in all {
            match lamp {
                Daylight | DayWhite | CoolWhite | White | WarmWhite => {}
            }
        }
        all
    }

    #[test]
    fn every_name_is_the_one_documented_and_display_writes_it() {
        // The names are stable once released: a program may show or store
        // them, so a changed one fails here.
        assert_names(
            &all_white_balance_modes(),
            WhiteBalanceMode::name,
            &[
                "Auto",
                "Daylight",
                "Cloudy",
                "Shade",
                "Tungsten",
                "Fluorescent",
                "Flash",
                "Underwater",
                "Custom",
                "Color temperature",
            ],
        );
        assert_names(
            &all_fluorescent_lamps(),
            FluorescentLamp::name,
            &[
                "Daylight fluorescent",
                "Day white fluorescent",
                "Cool white fluorescent",
                "White fluorescent",
                "Warm white fluorescent",
            ],
        );
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_white_balance_modes());
        assert_ordered(&all_fluorescent_lamps());
    }
}
