// SPDX-License-Identifier: GPL-3.0-or-later

//! The high dynamic range setting, which combines exposures into one
//! picture: [`HighDynamicRange`] holds Nikon's [`Hdr`], with its parts, or
//! Sony's [`AutoHdr`], with its exposure difference.
//!
//! [`CameraSettings::high_dynamic_range`](crate::CameraSettings::high_dynamic_range)
//! gives it for a file.

use std::fmt;

use crate::rational::Rational;

/// Whether the camera combined exposures into one picture of a high
/// dynamic range, and how, under its maker's own name: the variant says
/// which maker's setting it is, and holds that setting's own type.
///
/// Each maker names the setting and records its parts in its own way, so
/// each keeps its own type:
///
/// - [`Hdr`](Self::Hdr), Nikon's HDR (high dynamic range), which combines
///   two exposures;
/// - [`AutoHdr`](Self::AutoHdr), Sony's Auto HDR, which combines three.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`is_on`](Self::is_on) whether it
/// was on, whichever maker's it is.
///
/// `HighDynamicRange` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm: another maker's setting is added as a variant. It is
/// `Copy`, and has no `Default`: a setting is always one maker's. It has
/// no `Display` either: its parts hold numbers, which a viewer writes in
/// its own way. Each maker's type converts into it with `From`.
///
/// # Examples
///
/// Each maker's setting, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{AutoHdr, Hdr, HdrStrength, HighDynamicRange};
///
/// let nikon = HighDynamicRange::from(Hdr::on().with_strength(HdrStrength::Auto));
/// let sony = HighDynamicRange::from(AutoHdr::off());
///
/// for setting in [nikon, sony] {
///     let state = if setting.is_on() { "on" } else { "off" };
///     let detail = match setting {
///         HighDynamicRange::Hdr(hdr) => format!("{:?}", hdr.strength()),
///         HighDynamicRange::AutoHdr(auto_hdr) => format!("{:?}", auto_hdr.exposure_difference()),
///         _ => String::new(),
///     };
///     println!("{}: {state} {detail}", setting.setting_name());
/// }
/// assert_eq!(nikon.setting_name(), "HDR");
/// assert!(nikon.is_on());
/// assert_eq!(sony.setting_name(), "Auto HDR");
/// assert!(!sony.is_on());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HighDynamicRange {
    /// Nikon's HDR.
    Hdr(Hdr),
    /// Sony's Auto HDR.
    AutoHdr(AutoHdr),
}

impl HighDynamicRange {
    /// The maker's word for the setting, for a viewer's label: "HDR" or
    /// "Auto HDR".
    pub fn setting_name(&self) -> &'static str {
        match self {
            HighDynamicRange::Hdr(_) => "HDR",
            HighDynamicRange::AutoHdr(_) => "Auto HDR",
        }
    }

    /// Whether the setting was on, whichever maker's it is: the `is_on`
    /// of the variant's own type, [`Hdr::is_on`] or [`AutoHdr::is_on`].
    pub fn is_on(&self) -> bool {
        match self {
            HighDynamicRange::Hdr(hdr) => hdr.is_on(),
            HighDynamicRange::AutoHdr(auto_hdr) => auto_hdr.is_on(),
        }
    }
}

impl From<Hdr> for HighDynamicRange {
    /// Nikon's HDR as a high dynamic range setting, its
    /// [`Hdr`](HighDynamicRange::Hdr) variant.
    fn from(hdr: Hdr) -> Self {
        HighDynamicRange::Hdr(hdr)
    }
}

/// Nikon's HDR (high dynamic range): whether the camera combined two
/// exposures into one JPEG, and, when it did, the parts of the setting the
/// file records.
///
/// Nikon's DSLRs and Z bodies record no NEF under HDR, so their JPEGs
/// alone hold it. The parts are Nikon's words, and which a file records
/// depends on its body:
///
/// - the D600 sets an [`exposure_differential`](Self::exposure_differential)
///   and a [`smoothing`](Self::smoothing);
/// - the D7100 and later bodies set a [`strength`](Self::strength).
///
/// There is no `Default`: a file that records no HDR gives `None` for
/// [`CameraSettings::high_dynamic_range`](crate::CameraSettings::high_dynamic_range).
/// A file that records it off gives one that [`is_on`](Self::is_on) says is
/// off, with no parts.
///
/// # Examples
///
/// HDR on at an auto strength, as a D7100 records it, on as a D600
/// records it, and off:
///
/// ```
/// use raw_files::{Hdr, HdrExposureDifferential, HdrSmoothing, HdrStrength, Rational};
///
/// let d7100 = Hdr::on().with_strength(HdrStrength::Auto);
/// assert!(d7100.is_on());
/// assert_eq!(d7100.strength(), Some(HdrStrength::Auto));
/// assert_eq!(d7100.smoothing(), None);
///
/// let two_ev = Rational { numerator: 2, denominator: 1 };
/// let d600 = Hdr::on()
///     .with_exposure_differential(HdrExposureDifferential::Ev(two_ev))
///     .with_smoothing(HdrSmoothing::Normal);
/// assert_eq!(d600.exposure_differential(), Some(HdrExposureDifferential::Ev(two_ev)));
///
/// let off = Hdr::off();
/// assert!(!off.is_on());
/// assert_eq!(off.strength(), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Hdr {
    pub(crate) on: bool,
    pub(crate) strength: Option<HdrStrength>,
    pub(crate) exposure_differential: Option<HdrExposureDifferential>,
    pub(crate) smoothing: Option<HdrSmoothing>,
}

impl Hdr {
    /// HDR that was on, with no parts yet; the `with_…` methods add them.
    #[must_use]
    pub fn on() -> Self {
        Self {
            on: true,
            strength: None,
            exposure_differential: None,
            smoothing: None,
        }
    }

    /// HDR that was off, with no parts.
    #[must_use]
    pub fn off() -> Self {
        Self {
            on: false,
            ..Self::on()
        }
    }

    /// This HDR with the strength `strength`, in place of any it had. It
    /// is stored as given, whether or not HDR is on: the readers give a
    /// part only when it is.
    #[must_use]
    pub fn with_strength(self, strength: HdrStrength) -> Self {
        Self {
            strength: Some(strength),
            ..self
        }
    }

    /// This HDR with the exposure differential `differential`, in place of
    /// any it had, stored as given, as
    /// [`with_strength`](Self::with_strength) stores its part.
    #[must_use]
    pub fn with_exposure_differential(self, differential: HdrExposureDifferential) -> Self {
        Self {
            exposure_differential: Some(differential),
            ..self
        }
    }

    /// This HDR with the smoothing `smoothing`, in place of any it had,
    /// stored as given, as [`with_strength`](Self::with_strength) stores
    /// its part.
    #[must_use]
    pub fn with_smoothing(self, smoothing: HdrSmoothing) -> Self {
        Self {
            smoothing: Some(smoothing),
            ..self
        }
    }

    /// Whether HDR was on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// How strongly the camera combined the exposures, the D7100's HDR
    /// strength.
    ///
    /// `None` when:
    ///
    /// - the file records HDR as off;
    /// - the file records the D600's parts instead;
    /// - the record marks the strength not available.
    pub fn strength(&self) -> Option<HdrStrength> {
        self.strength
    }

    /// The difference in exposure between the two shots, the D600's
    /// exposure differential, or `None` when none is recorded: when the
    /// file records HDR as off, or a strength instead.
    pub fn exposure_differential(&self) -> Option<HdrExposureDifferential> {
        self.exposure_differential
    }

    /// How much the camera smoothed the boundaries between the two shots,
    /// the D600's smoothing, or `None` when none is recorded: when the
    /// file records HDR as off, or a strength instead.
    pub fn smoothing(&self) -> Option<HdrSmoothing> {
        self.smoothing
    }
}

/// How strongly Nikon's HDR combined the exposures, in the steps of the
/// D7100's menu: low, normal, high, extra high or auto.
///
/// ExifTool's documentation calls extra high "High+"; the D7100's manual
/// names it extra high.
///
/// `HdrStrength` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. The steps are listed from the weakest to the strongest, then
/// auto, and `HdrStrength` orders as they are listed. A new step is added
/// where the ladder puts it, between the existing ones if need be, so two
/// steps keep the order once observed between them. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Low",
/// "Normal", "High", "Extra high" and "Auto".
///
/// # Examples
///
/// ```
/// use raw_files::HdrStrength;
///
/// assert_eq!(HdrStrength::ExtraHigh.name(), "Extra high");
/// assert!(HdrStrength::Low < HdrStrength::High);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum HdrStrength {
    /// The low step.
    Low,
    /// The normal step.
    Normal,
    /// The high step.
    High,
    /// The extra high step, the documentation's "High+".
    ExtraHigh,
    /// The camera chose the strength from the scene.
    Auto,
}

impl HdrStrength {
    /// The step's name, for an information panel, such as "Extra high";
    /// the type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            HdrStrength::Low => "Low",
            HdrStrength::Normal => "Normal",
            HdrStrength::High => "High",
            HdrStrength::ExtraHigh => "Extra high",
            HdrStrength::Auto => "Auto",
        }
    }
}

impl fmt::Display for HdrStrength {
    /// Writes [`name`](HdrStrength::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The difference in exposure between the two shots of Nikon's HDR, the
/// D600's exposure differential: chosen by the camera, or a number of EV.
///
/// The D600 offers auto and 1, 2 or 3 EV. The value is one or the other,
/// as a [`PictureControlValue`](crate::PictureControlValue) is auto or a count
/// of steps.
///
/// `HdrExposureDifferential` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It has no `Display`: how a number of EV is written is the
/// viewer's choice.
///
/// # Examples
///
/// ```
/// use raw_files::{HdrExposureDifferential, Rational};
///
/// let differential = HdrExposureDifferential::Ev(Rational { numerator: 3, denominator: 1 });
/// let text = match differential {
///     HdrExposureDifferential::Auto => "auto".to_string(),
///     HdrExposureDifferential::Ev(ev) => format!("{} EV", ev.to_f64()),
///     _ => String::new(),
/// };
/// assert_eq!(text, "3 EV");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HdrExposureDifferential {
    /// The camera chose the differential from the scene.
    Auto,
    /// A differential of this many EV, in whole steps, such as `2/1`.
    Ev(Rational),
}

/// How much Nikon's HDR smoothed the boundaries between the two shots, in
/// the steps of the D600's menu: low, normal or high, with auto and off,
/// which the documentation also lists.
///
/// `HdrSmoothing` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. The steps are listed from none to the strongest, then auto, and
/// `HdrSmoothing` orders as they are listed. A new step is added where the
/// ladder puts it, between the existing ones if need be, so two steps keep
/// the order once observed between them. Its [`name`](Self::name)s, which
/// `Display` writes too, are "Off", "Low", "Normal", "High" and "Auto".
///
/// # Examples
///
/// ```
/// use raw_files::HdrSmoothing;
///
/// assert_eq!(HdrSmoothing::Normal.to_string(), "Normal");
/// assert!(HdrSmoothing::Off < HdrSmoothing::Low);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum HdrSmoothing {
    /// No smoothing, which the D600's menu does not offer.
    Off,
    /// The low step.
    Low,
    /// The normal step.
    Normal,
    /// The high step.
    High,
    /// The camera chose the smoothing.
    Auto,
}

impl HdrSmoothing {
    /// The step's name, for an information panel, such as "Normal"; the
    /// type's docs list them all.
    pub fn name(self) -> &'static str {
        match self {
            HdrSmoothing::Off => "Off",
            HdrSmoothing::Low => "Low",
            HdrSmoothing::Normal => "Normal",
            HdrSmoothing::High => "High",
            HdrSmoothing::Auto => "Auto",
        }
    }
}

impl fmt::Display for HdrSmoothing {
    /// Writes [`name`](HdrSmoothing::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl From<AutoHdr> for HighDynamicRange {
    /// Sony's Auto HDR as a high dynamic range setting, its
    /// [`AutoHdr`](HighDynamicRange::AutoHdr) variant.
    fn from(auto_hdr: AutoHdr) -> Self {
        HighDynamicRange::AutoHdr(auto_hdr)
    }
}

/// Sony's Auto HDR: whether the camera shot three exposures and overlaid
/// them into one picture, and, when it did, the exposure difference
/// between them.
///
/// There is no `Default`: a file that records no Auto HDR gives `None`
/// for
/// [`CameraSettings::high_dynamic_range`](crate::CameraSettings::high_dynamic_range).
/// A file that records it off gives one that [`is_on`](Self::is_on) says is
/// off, with no exposure difference.
///
/// # Examples
///
/// Auto HDR on with a difference of 2.5 EV, on with the difference left to
/// the camera, and off:
///
/// ```
/// use raw_files::{AutoHdr, AutoHdrExposureDifference, Rational};
///
/// let halves = Rational { numerator: 5, denominator: 2 };
/// let chosen = AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Ev(halves));
/// assert!(chosen.is_on());
/// assert_eq!(chosen.exposure_difference(), Some(AutoHdrExposureDifference::Ev(halves)));
///
/// let auto = AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Auto);
/// assert_eq!(auto.exposure_difference(), Some(AutoHdrExposureDifference::Auto));
///
/// let off = AutoHdr::off();
/// assert!(!off.is_on());
/// assert_eq!(off.exposure_difference(), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AutoHdr {
    pub(crate) on: bool,
    pub(crate) exposure_difference: Option<AutoHdrExposureDifference>,
}

impl AutoHdr {
    /// Auto HDR that was on, with no exposure difference yet;
    /// [`with_exposure_difference`](Self::with_exposure_difference) adds
    /// it.
    #[must_use]
    pub fn on() -> Self {
        Self {
            on: true,
            exposure_difference: None,
        }
    }

    /// Auto HDR that was off, with no exposure difference.
    #[must_use]
    pub fn off() -> Self {
        Self {
            on: false,
            exposure_difference: None,
        }
    }

    /// This Auto HDR with the exposure difference `difference`, in place
    /// of any it had. It is stored as given, whether or not Auto HDR is
    /// on: the readers give it only when it is.
    #[must_use]
    pub fn with_exposure_difference(self, difference: AutoHdrExposureDifference) -> Self {
        Self {
            exposure_difference: Some(difference),
            ..self
        }
    }

    /// Whether Auto HDR was on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The difference in exposure between the three shots, or `None`
    /// when none is recorded, as when Auto HDR is off.
    pub fn exposure_difference(&self) -> Option<AutoHdrExposureDifference> {
        self.exposure_difference
    }
}

/// The difference in exposure between the three shots of Sony's Auto
/// HDR: chosen by the camera, or a number of EV, from 1.0 to 6.0 EV in
/// steps of half an EV.
///
/// The value is one or the other, as a
/// [`PictureControlValue`](crate::PictureControlValue) is auto or a count of
/// steps. A number of EV is kept in halves, as the camera counts its steps: 1.0
/// EV is `2/2` and 2.5 EV `5/2`.
///
/// `AutoHdrExposureDifference` is `#[non_exhaustive]`, so match on it with
/// a wildcard arm. It has no `Display`: how a number of EV is written is
/// the viewer's choice.
///
/// # Examples
///
/// ```
/// use raw_files::{AutoHdrExposureDifference, Rational};
///
/// let difference = AutoHdrExposureDifference::Ev(Rational { numerator: 5, denominator: 2 });
/// let text = match difference {
///     AutoHdrExposureDifference::Auto => "auto".to_string(),
///     AutoHdrExposureDifference::Ev(ev) => format!("{} EV", ev.to_f64()),
///     _ => String::new(),
/// };
/// assert_eq!(text, "2.5 EV");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AutoHdrExposureDifference {
    /// The camera chose the difference from the scene.
    Auto,
    /// A difference of this many EV, in halves, from `2/2` to `12/2`.
    Ev(Rational),
}

#[cfg(test)]
mod tests {
    use super::super::testing::full_hdr;
    use super::*;
    use crate::testing::{assert_names, assert_ordered};

    #[test]
    fn getters_return_what_was_set() {
        let hdr = full_hdr();
        assert!(hdr.is_on());
        assert_eq!(hdr.strength(), Some(HdrStrength::ExtraHigh));
        assert_eq!(
            hdr.exposure_differential(),
            Some(HdrExposureDifferential::Ev(Rational {
                numerator: 2,
                denominator: 1
            }))
        );
        assert_eq!(hdr.smoothing(), Some(HdrSmoothing::High));
    }

    #[test]
    fn on_and_off_build_an_hdr_that_says_so_with_no_parts() {
        for (hdr, on) in [(Hdr::on(), true), (Hdr::off(), false)] {
            assert_eq!(hdr.is_on(), on);
            assert_eq!(hdr.strength(), None);
            assert_eq!(hdr.exposure_differential(), None);
            assert_eq!(hdr.smoothing(), None);
        }
        // A part is stored as given, even on an HDR that was off.
        let off = Hdr::off().with_strength(HdrStrength::Normal);
        assert!(!off.is_on());
        assert_eq!(off.strength(), Some(HdrStrength::Normal));
    }

    #[test]
    fn on_and_off_build_an_auto_hdr_that_says_so_with_no_difference() {
        for (auto_hdr, on) in [(AutoHdr::on(), true), (AutoHdr::off(), false)] {
            assert_eq!(auto_hdr.is_on(), on);
            assert_eq!(auto_hdr.exposure_difference(), None);
        }
        // The difference is stored as given, even on an Auto HDR that was
        // off, and a later one replaces an earlier one.
        let halves = AutoHdrExposureDifference::Ev(Rational {
            numerator: 5,
            denominator: 2,
        });
        let off = AutoHdr::off()
            .with_exposure_difference(AutoHdrExposureDifference::Auto)
            .with_exposure_difference(halves);
        assert!(!off.is_on());
        assert_eq!(off.exposure_difference(), Some(halves));
    }

    #[test]
    fn a_high_dynamic_range_gives_its_makers_word_and_whether_it_was_on() {
        for hdr in [Hdr::on(), Hdr::off(), full_hdr()] {
            let setting = HighDynamicRange::from(hdr);
            assert_eq!(setting, HighDynamicRange::Hdr(hdr));
            assert_eq!(setting.setting_name(), "HDR");
            assert_eq!(setting.is_on(), hdr.is_on());
        }
        let auto = AutoHdr::on().with_exposure_difference(AutoHdrExposureDifference::Auto);
        for auto_hdr in [AutoHdr::on(), AutoHdr::off(), auto] {
            let setting = HighDynamicRange::from(auto_hdr);
            assert_eq!(setting, HighDynamicRange::AutoHdr(auto_hdr));
            assert_eq!(setting.setting_name(), "Auto HDR");
            assert_eq!(setting.is_on(), auto_hdr.is_on());
        }
    }

    #[test]
    fn a_later_value_replaces_an_earlier_one() {
        let hdr = Hdr::on()
            .with_strength(HdrStrength::Low)
            .with_exposure_differential(HdrExposureDifferential::Auto)
            .with_smoothing(HdrSmoothing::Off)
            .with_strength(HdrStrength::ExtraHigh)
            .with_exposure_differential(HdrExposureDifferential::Ev(Rational {
                numerator: 2,
                denominator: 1,
            }))
            .with_smoothing(HdrSmoothing::High);
        assert_eq!(hdr, full_hdr());
    }

    // Every variant of each enum, in the order of its declaration. Each
    // `match` has no wildcard arm, so a variant added later does not
    // compile until it is listed here too, and the test below then fails
    // until its name is listed there.

    fn all_hdr_strengths() -> [HdrStrength; 5] {
        use HdrStrength::*;
        let all = [Low, Normal, High, ExtraHigh, Auto];
        for step in all {
            match step {
                Low | Normal | High | ExtraHigh | Auto => {}
            }
        }
        all
    }

    fn all_hdr_smoothings() -> [HdrSmoothing; 5] {
        use HdrSmoothing::*;
        let all = [Off, Low, Normal, High, Auto];
        for step in all {
            match step {
                Off | Low | Normal | High | Auto => {}
            }
        }
        all
    }

    #[test]
    fn every_name_is_the_one_documented_and_display_writes_it() {
        // The names are stable once released: a program may show or store
        // them, so a changed one fails here.
        assert_names(
            &all_hdr_strengths(),
            HdrStrength::name,
            &["Low", "Normal", "High", "Extra high", "Auto"],
        );
        assert_names(
            &all_hdr_smoothings(),
            HdrSmoothing::name,
            &["Off", "Low", "Normal", "High", "Auto"],
        );
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_hdr_strengths());
        assert_ordered(&all_hdr_smoothings());
    }
}
