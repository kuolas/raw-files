// SPDX-License-Identifier: GPL-3.0-or-later

//! The picture style, the maker's preset of how the camera processes a
//! picture: [`PictureStyle`] holds Nikon's [`PictureControl`], with its
//! parts, Sony's [`SonyPictureStyle`], a [`CreativeStyle`] or a
//! [`CreativeLook`], or Canon's [`CanonPictureStyle`].
//!
//! [`CameraSettings::picture_style`](crate::CameraSettings::picture_style)
//! gives it for a file.

use std::fmt;

use crate::rational::SignedRational;

/// The picture style the camera processed the picture in: the variant
/// names the maker, and holds that maker's own type.
///
/// A picture style is a preset of the processing the camera gives its
/// JPEG, such as its sharpening, contrast and saturation, which the
/// photographer picks and may adjust. Each maker names it and cuts its
/// values in its own way, so each keeps its own type:
///
/// - [`Nikon`](Self::Nikon) holds a [`PictureControl`], Nikon's Picture
///   Control;
/// - [`Sony`](Self::Sony) holds a [`SonyPictureStyle`]: a Creative Style,
///   or the Creative Look that Sony's later bodies have in its place;
/// - [`Canon`](Self::Canon) holds a [`CanonPictureStyle`], Canon's Picture
///   Style.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the style's
/// own name, whichever maker's it is.
///
/// `PictureStyle` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm: another maker's setting is added as a variant. It is `Clone` and
/// not `Copy`, and has no `Default`: a style is always one maker's. It has
/// no `Display` either: its name may be missing, and a style is a record
/// of many parts, as [`WhiteBalance`](crate::WhiteBalance) is. Nor has it
/// `Ord`: its variants are different makers' settings, and no order
/// between them means anything. Each maker's type converts into it
/// with `From`, and so do a [`CreativeStyle`] and a [`CreativeLook`].
///
/// # Examples
///
/// Each maker's style, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{
///     CanonPictureStyle, CanonPictureStyleKind, CreativeStyle, PictureControl,
///     PictureControlValue, PictureStyle, SignedRational, SonyPictureStyle,
/// };
///
/// let five = PictureControlValue::Steps(SignedRational { numerator: 20, denominator: 4 });
/// let nikon = PictureStyle::from(
///     PictureControl::default()
///         .with_name("VIVID")
///         .with_base("VIVID")
///         .with_sharpening(five),
/// );
/// let sony = PictureStyle::from(CreativeStyle::default().with_name("Vivid").with_sharpness(1));
/// let canon = PictureStyle::from(
///     CanonPictureStyle::new(CanonPictureStyleKind::Landscape).with_sharpness(4),
/// );
///
/// for style in [&nikon, &sony, &canon] {
///     let name = style.name().unwrap_or("unnamed");
///     let sharpness = match style {
///         PictureStyle::Nikon(control) => format!("{:?}", control.sharpening()),
///         PictureStyle::Sony(SonyPictureStyle::CreativeStyle(creative)) => {
///             format!("{:?}", creative.sharpness())
///         }
///         PictureStyle::Canon(canon) => format!("{:?}", canon.sharpness()),
///         _ => String::new(),
///     };
///     println!("{}: {name} {sharpness}", style.setting_name());
/// }
/// assert_eq!(nikon.setting_name(), "Picture Control");
/// assert_eq!(sony.setting_name(), "Creative Style");
/// assert_eq!(sony.name(), Some("Vivid"));
/// assert_eq!(canon.setting_name(), "Picture Style");
/// assert_eq!(canon.name(), Some("Landscape"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PictureStyle {
    /// Nikon's Picture Control.
    Nikon(PictureControl),
    /// Sony's Creative Style or Creative Look.
    Sony(SonyPictureStyle),
    /// Canon's Picture Style.
    Canon(CanonPictureStyle),
}

impl PictureStyle {
    /// The maker's word for the setting, for a viewer's label: "Picture
    /// Control", "Creative Style", "Creative Look" or "Picture Style".
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            PictureStyle::Nikon(_) => "Picture Control",
            PictureStyle::Sony(style) => style.setting_name(),
            PictureStyle::Canon(_) => "Picture Style",
        }
    }

    /// The style's name, whichever maker's style it is: the `name` of the
    /// variant's own type.
    ///
    /// [`PictureControl::name`] and [`SonyPictureStyle::name`] give the text
    /// the file records, such as `STANDARD`, `Vivid` or a name the
    /// photographer typed. `None` when they give none. Canon records a code,
    /// so [`CanonPictureStyle::name`] gives the word for it, such as
    /// "Landscape".
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match self {
            PictureStyle::Nikon(control) => control.name(),
            PictureStyle::Sony(style) => style.name(),
            PictureStyle::Canon(style) => Some(style.name()),
        }
    }
}

impl From<PictureControl> for PictureStyle {
    /// The Picture Control as a picture style, its
    /// [`Nikon`](PictureStyle::Nikon) variant.
    fn from(control: PictureControl) -> Self {
        PictureStyle::Nikon(control)
    }
}

impl From<CanonPictureStyle> for PictureStyle {
    /// Canon's Picture Style as a picture style, its
    /// [`Canon`](PictureStyle::Canon) variant.
    fn from(style: CanonPictureStyle) -> Self {
        PictureStyle::Canon(style)
    }
}

impl From<SonyPictureStyle> for PictureStyle {
    /// Sony's picture style as a picture style of any maker, its
    /// [`Sony`](PictureStyle::Sony) variant.
    fn from(style: SonyPictureStyle) -> Self {
        PictureStyle::Sony(style)
    }
}

impl From<CreativeStyle> for PictureStyle {
    /// The Creative Style as a picture style, the
    /// [`CreativeStyle`](SonyPictureStyle::CreativeStyle) of its
    /// [`Sony`](PictureStyle::Sony) variant.
    fn from(style: CreativeStyle) -> Self {
        PictureStyle::Sony(style.into())
    }
}

impl From<CreativeLook> for PictureStyle {
    /// The Creative Look as a picture style, the
    /// [`CreativeLook`](SonyPictureStyle::CreativeLook) of its
    /// [`Sony`](PictureStyle::Sony) variant.
    fn from(look: CreativeLook) -> Self {
        PictureStyle::Sony(look.into())
    }
}

/// Nikon's Picture Control: the preset of sharpening, contrast,
/// brightness, saturation and hue the camera processed the picture in,
/// with the photographer's adjustments.
///
/// Each part is in Nikon's own words, those of its cameras' manuals:
/// sharpening, quick adjust, filter effects, toning. The name and the
/// base, the preset the control was made from, are as the file records
/// them, `STANDARD` or a name its owner typed: raw-files keeps no list of
/// Picture Control names. Each value is a [`PictureControlValue`], auto
/// or a count of steps as recorded.
///
/// Read from Nikon's MakerNote, from the record PictureControlData
/// (0x0023), or from the same record under 0x00BD, which the Coolpix
/// bodies write, where a file holds no 0x0023. The record is read at the
/// versions and lengths that measured files hold: 0100, of 58 bytes, whose
/// values count whole steps; 0200, of 68, and 0300, 0301, 0302 and 0310,
/// of 108, whose values count quarter steps. A record of another version,
/// or of another length than its version's, gives no Picture Control.
///
/// Every part is `None` when the record marks it not available, as Nikon
/// does for quick adjust under `NEUTRAL` and for the filter effect
/// outside a monochrome control, or holds a byte its field cannot hold;
/// each getter lists its own cases. In the records that keep a divisor
/// beside each value, every value is also `None` where its divisor is 0.
/// A damaged part costs only itself.
/// What files record is in the
/// [NEF notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing).
///
/// `PictureControl::default()` is the empty control, with every part
/// `None`; a caller's tests set the parts they need with the `with_…`
/// methods, each named after the method that reads the part back, each
/// replacing any value set before and storing it as given.
/// `PictureControl` is `Clone` and not `Copy`.
///
/// # Examples
///
/// The `VIVID` control of a Nikon Z 9 with Quick sharp at +1:
///
/// ```
/// use raw_files::{
///     PictureControl, PictureControlAdjustment, PictureControlValue, SignedRational,
/// };
///
/// let steps = |numerator, denominator| {
///     PictureControlValue::Steps(SignedRational { numerator, denominator })
/// };
/// let control = PictureControl::default()
///     .with_name("VIVID")
///     .with_base("VIVID")
///     .with_adjustment(PictureControlAdjustment::FullControl)
///     .with_quick_sharp(steps(1, 1))
///     .with_sharpening(steps(20, 4))
///     .with_mid_range_sharpening(steps(14, 4))
///     .with_clarity(steps(8, 4));
///
/// assert_eq!(control.name(), Some("VIVID"));
/// assert_eq!(control.sharpening(), Some(steps(20, 4)));
/// assert_eq!(control.quick_adjust(), None);
/// assert_eq!(control.filter_effect(), None);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct PictureControl {
    pub(crate) name: Option<String>,
    pub(crate) base: Option<String>,
    pub(crate) adjustment: Option<PictureControlAdjustment>,
    pub(crate) quick_adjust: Option<PictureControlValue>,
    pub(crate) quick_sharp: Option<PictureControlValue>,
    pub(crate) sharpening: Option<PictureControlValue>,
    pub(crate) mid_range_sharpening: Option<PictureControlValue>,
    pub(crate) clarity: Option<PictureControlValue>,
    pub(crate) contrast: Option<PictureControlValue>,
    pub(crate) brightness: Option<PictureControlValue>,
    pub(crate) saturation: Option<PictureControlValue>,
    pub(crate) hue: Option<PictureControlValue>,
    pub(crate) filter_effect: Option<PictureControlFilterEffect>,
    pub(crate) toning: Option<PictureControlToning>,
    pub(crate) toning_saturation: Option<PictureControlValue>,
}

impl PictureControl {
    /// The control's name as the file records it, such as `STANDARD`,
    /// `VIVID` or a name the photographer typed, cleaned as every text.
    ///
    /// `None` when the name is blank, or holds a byte that is not ASCII.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The name of the preset the control was made from, as the file
    /// records it, such as `VIVID` under a name the photographer typed.
    /// Under a preset itself it equals [`name`](Self::name).
    ///
    /// `None` when the base is blank, or holds a byte that is not ASCII.
    #[must_use]
    pub fn base(&self) -> Option<&str> {
        self.base.as_deref()
    }

    /// How the photographer adjusted the control: not at all, by quick
    /// adjust or Quick sharp, or value by value.
    ///
    /// `None` when the record holds a code the list does not name.
    #[must_use]
    pub fn adjustment(&self) -> Option<PictureControlAdjustment> {
        self.adjustment
    }

    /// Quick adjust, which mutes or heightens the whole control, in
    /// whole steps.
    ///
    /// `None` when:
    ///
    /// - the record marks it not available, as under `NEUTRAL`, `FLAT`,
    ///   `MONOCHROME` and a name the photographer typed;
    /// - the record holds 0, which this value cannot hold;
    /// - the record is of a version that has Quick sharp in its place,
    ///   0300, 0301, 0302 or 0310.
    #[must_use]
    pub fn quick_adjust(&self) -> Option<PictureControlValue> {
        self.quick_adjust
    }

    /// Quick sharp, which raises or lowers sharpening, mid-range
    /// sharpening and clarity together, in whole steps, or
    /// [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when:
    ///
    /// - the record marks it not available, as under a name the
    ///   photographer typed;
    /// - the record is of a version that has quick adjust in its place,
    ///   0100 or 0200.
    #[must_use]
    pub fn quick_sharp(&self) -> Option<PictureControlValue> {
        self.quick_sharp
    }

    /// Sharpening, in steps, or [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when the record marks it not available, as under the
    /// `AUTO` control of the later bodies, or holds 0 at the 108-byte
    /// versions: the Z bodies offer no auto sharpening.
    #[must_use]
    pub fn sharpening(&self) -> Option<PictureControlValue> {
        self.sharpening
    }

    /// Mid-range sharpening, in steps.
    ///
    /// `None` when:
    ///
    /// - the record marks it not available;
    /// - the record holds 0;
    /// - the record is of a version that records none, 0100 or 0200.
    #[must_use]
    pub fn mid_range_sharpening(&self) -> Option<PictureControlValue> {
        self.mid_range_sharpening
    }

    /// Clarity, in steps, or [`Auto`](PictureControlValue::Auto). Canon's is a
    /// setting of its own, [`CameraSettings::clarity`](crate::CameraSettings::clarity).
    ///
    /// `None` when:
    ///
    /// - the record marks it not available;
    /// - the record holds 0 at the 108-byte versions, whose bodies offer
    ///   no auto clarity;
    /// - the record is of a version that records none, as 0100 is.
    #[must_use]
    pub fn clarity(&self) -> Option<PictureControlValue> {
        self.clarity
    }

    /// Contrast, in steps, or [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when the record marks it not available.
    #[must_use]
    pub fn contrast(&self) -> Option<PictureControlValue> {
        self.contrast
    }

    /// Brightness, in steps.
    ///
    /// `None` when the record marks it not available, as on the Coolpix
    /// bodies, or holds 0.
    #[must_use]
    pub fn brightness(&self) -> Option<PictureControlValue> {
        self.brightness
    }

    /// Saturation, in steps, or [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when the record marks it not available, as under
    /// `MONOCHROME`.
    #[must_use]
    pub fn saturation(&self) -> Option<PictureControlValue> {
        self.saturation
    }

    /// Hue, in steps.
    ///
    /// `None` when the record marks it not available, as under
    /// `MONOCHROME` and on the Coolpix bodies, or holds 0.
    #[must_use]
    pub fn hue(&self) -> Option<PictureControlValue> {
        self.hue
    }

    /// The filter effect of a monochrome control, such as
    /// [`Yellow`](PictureControlFilterEffect::Yellow).
    ///
    /// `None` when the record marks it not available, as outside a
    /// monochrome control, or holds a code the list does not name.
    #[must_use]
    pub fn filter_effect(&self) -> Option<PictureControlFilterEffect> {
        self.filter_effect
    }

    /// The toning of a monochrome control, such as
    /// [`Sepia`](PictureControlToning::Sepia).
    ///
    /// `None` when the record marks it not available, as outside a
    /// monochrome control, or holds a code the list does not name.
    #[must_use]
    pub fn toning(&self) -> Option<PictureControlToning> {
        self.toning
    }

    /// The saturation of a monochrome control's toning, in steps.
    ///
    /// `None` when the record marks it not available, as every measured
    /// file does, or holds 0.
    #[must_use]
    pub fn toning_saturation(&self) -> Option<PictureControlValue> {
        self.toning_saturation
    }

    /// Sets the name, in place of any set before;
    /// [`name`](Self::name) reads it.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the base, in place of any set before;
    /// [`base`](Self::base) reads it.
    #[must_use]
    pub fn with_base(mut self, base: impl Into<String>) -> Self {
        self.base = Some(base.into());
        self
    }

    /// Sets how the control was adjusted, in place of any value set
    /// before; [`adjustment`](Self::adjustment) reads it.
    #[must_use]
    pub fn with_adjustment(mut self, adjustment: PictureControlAdjustment) -> Self {
        self.adjustment = Some(adjustment);
        self
    }

    /// Sets quick adjust, in place of any value set before;
    /// [`quick_adjust`](Self::quick_adjust) reads it.
    #[must_use]
    pub fn with_quick_adjust(mut self, value: PictureControlValue) -> Self {
        self.quick_adjust = Some(value);
        self
    }

    /// Sets Quick sharp, in place of any value set before;
    /// [`quick_sharp`](Self::quick_sharp) reads it.
    #[must_use]
    pub fn with_quick_sharp(mut self, value: PictureControlValue) -> Self {
        self.quick_sharp = Some(value);
        self
    }

    /// Sets sharpening, in place of any value set before;
    /// [`sharpening`](Self::sharpening) reads it.
    #[must_use]
    pub fn with_sharpening(mut self, value: PictureControlValue) -> Self {
        self.sharpening = Some(value);
        self
    }

    /// Sets mid-range sharpening, in place of any value set before;
    /// [`mid_range_sharpening`](Self::mid_range_sharpening) reads it.
    #[must_use]
    pub fn with_mid_range_sharpening(mut self, value: PictureControlValue) -> Self {
        self.mid_range_sharpening = Some(value);
        self
    }

    /// Sets clarity, in place of any value set before;
    /// [`clarity`](Self::clarity) reads it.
    #[must_use]
    pub fn with_clarity(mut self, value: PictureControlValue) -> Self {
        self.clarity = Some(value);
        self
    }

    /// Sets contrast, in place of any value set before;
    /// [`contrast`](Self::contrast) reads it.
    #[must_use]
    pub fn with_contrast(mut self, value: PictureControlValue) -> Self {
        self.contrast = Some(value);
        self
    }

    /// Sets brightness, in place of any value set before;
    /// [`brightness`](Self::brightness) reads it.
    #[must_use]
    pub fn with_brightness(mut self, value: PictureControlValue) -> Self {
        self.brightness = Some(value);
        self
    }

    /// Sets saturation, in place of any value set before;
    /// [`saturation`](Self::saturation) reads it.
    #[must_use]
    pub fn with_saturation(mut self, value: PictureControlValue) -> Self {
        self.saturation = Some(value);
        self
    }

    /// Sets hue, in place of any value set before;
    /// [`hue`](Self::hue) reads it.
    #[must_use]
    pub fn with_hue(mut self, value: PictureControlValue) -> Self {
        self.hue = Some(value);
        self
    }

    /// Sets the filter effect, in place of any set before;
    /// [`filter_effect`](Self::filter_effect) reads it.
    #[must_use]
    pub fn with_filter_effect(mut self, effect: PictureControlFilterEffect) -> Self {
        self.filter_effect = Some(effect);
        self
    }

    /// Sets the toning, in place of any set before;
    /// [`toning`](Self::toning) reads it.
    #[must_use]
    pub fn with_toning(mut self, toning: PictureControlToning) -> Self {
        self.toning = Some(toning);
        self
    }

    /// Sets the toning's saturation, in place of any value set before;
    /// [`toning_saturation`](Self::toning_saturation) reads it.
    #[must_use]
    pub fn with_toning_saturation(mut self, value: PictureControlValue) -> Self {
        self.toning_saturation = Some(value);
        self
    }
}

/// Sony's picture style: its Creative Style, or the Creative Look that its
/// later bodies have in the Creative Style's place.
///
/// A body has one or the other, under Sony's own words and with its own
/// steps, so each keeps its own type:
///
/// - [`CreativeStyle`](Self::CreativeStyle), on the earlier bodies;
/// - [`CreativeLook`](Self::CreativeLook), from the ILCE-7SM3 on.
///
/// It is what [`PictureStyle::Sony`] holds.
/// [`setting_name`](Self::setting_name) gives Sony's word for the setting,
/// for a viewer's label, and [`name`](Self::name) the style's own name.
///
/// `SonyPictureStyle` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm: a setting that takes the Creative Look's place is added as
/// a variant. It is `Clone` and not `Copy`, and has no `Default`: a style is
/// always one of the two settings. It has no `Display` and no `Ord`, as
/// [`PictureStyle`] has none: a style is a record of many parts, and no order
/// between two settings means anything. A [`CreativeStyle`] and a
/// [`CreativeLook`] convert into it with `From`.
///
/// # Examples
///
/// ```
/// use raw_files::{CreativeLook, PictureStyle, SonyPictureStyle};
///
/// let sony = SonyPictureStyle::from(CreativeLook::default().with_name("Vivid"));
/// assert_eq!(sony.setting_name(), "Creative Look");
/// assert_eq!(sony.name(), Some("Vivid"));
///
/// // A picture style gives the same two texts, whichever maker's it is.
/// let style = PictureStyle::from(sony);
/// assert_eq!(style.setting_name(), "Creative Look");
/// assert_eq!(style.name(), Some("Vivid"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SonyPictureStyle {
    /// The Creative Style.
    CreativeStyle(CreativeStyle),
    /// The Creative Look.
    CreativeLook(CreativeLook),
}

impl SonyPictureStyle {
    /// Sony's word for the setting, for a viewer's label: "Creative Style"
    /// or "Creative Look".
    #[must_use]
    pub fn setting_name(&self) -> &'static str {
        match self {
            SonyPictureStyle::CreativeStyle(_) => "Creative Style",
            SonyPictureStyle::CreativeLook(_) => "Creative Look",
        }
    }

    /// The style's name as the file records it, such as `Vivid`: the `name`
    /// of the variant's own type, [`CreativeStyle::name`] or
    /// [`CreativeLook::name`]. `None` when that type gives none.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        match self {
            SonyPictureStyle::CreativeStyle(style) => style.name(),
            SonyPictureStyle::CreativeLook(look) => look.name(),
        }
    }
}

impl From<CreativeStyle> for SonyPictureStyle {
    /// The Creative Style as Sony's picture style, its
    /// [`CreativeStyle`](SonyPictureStyle::CreativeStyle) variant.
    fn from(style: CreativeStyle) -> Self {
        SonyPictureStyle::CreativeStyle(style)
    }
}

impl From<CreativeLook> for SonyPictureStyle {
    /// The Creative Look as Sony's picture style, its
    /// [`CreativeLook`](SonyPictureStyle::CreativeLook) variant.
    fn from(look: CreativeLook) -> Self {
        SonyPictureStyle::CreativeLook(look)
    }
}

/// Sony's Creative Style: the preset of image processing the camera
/// processed the picture in, with the photographer's contrast, saturation
/// and sharpness.
///
/// The name is as the file records it, such as `Standard`, `Vivid`, `BW`,
/// or `Off` and `None`, which files hold too: raw-files keeps no list of
/// Creative Style names. The three values are the camera's steps from the
/// style's own value, as recorded: 0 is the style's own, and Sony's later
/// bodies have a [`CreativeLook`] in its place, whose sharpness counts on
/// another scale.
///
/// Read from Sony's MakerNote, in a raw file and a JPEG alike: the name
/// from CreativeStyle (0xB020), and the contrast, saturation and sharpness
/// from Contrast, Saturation and Sharpness (0x2004 to 0x2006), each one
/// SLONG. A file gives a Creative Style when at least one of the four
/// gives a value and the file records none of a Creative Look's further
/// values. Each part is `None` when its tag is missing or breaks its rule,
/// and a damaged part costs only itself. What files record is in the
/// [ARW notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing).
///
/// `CreativeStyle::default()` is the empty style, with every part `None`;
/// a caller's tests set the parts they need with the `with_…` methods,
/// each named after the method that reads the part back, each replacing
/// any value set before and storing it as given. `CreativeStyle` is
/// `Clone` and not `Copy`.
///
/// # Examples
///
/// ```
/// use raw_files::CreativeStyle;
///
/// let style = CreativeStyle::default()
///     .with_name("Vivid")
///     .with_contrast(0)
///     .with_saturation(1)
///     .with_sharpness(0);
/// assert_eq!(style.name(), Some("Vivid"));
/// assert_eq!(style.saturation(), Some(1));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CreativeStyle {
    pub(crate) name: Option<String>,
    pub(crate) contrast: Option<i32>,
    pub(crate) saturation: Option<i32>,
    pub(crate) sharpness: Option<i32>,
}

impl CreativeStyle {
    /// The style's name as the file records it, such as `Standard`,
    /// cleaned as every text.
    ///
    /// `None` when:
    ///
    /// - the file records none, as seven of Sony's DSLRs do;
    /// - the text is blank;
    /// - the tag is not ASCII.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The contrast, in the camera's steps from the style's own, 0.
    ///
    /// `None` when the file records none, as the DSC-R1 and the DSLR-A100
    /// do, or when the tag is not one SLONG.
    #[must_use]
    pub fn contrast(&self) -> Option<i32> {
        self.contrast
    }

    /// The saturation, in the camera's steps from the style's own, 0.
    ///
    /// `None` when the file records none, as the DSC-R1 and the DSLR-A100
    /// do, or when the tag is not one SLONG.
    #[must_use]
    pub fn saturation(&self) -> Option<i32> {
        self.saturation
    }

    /// The sharpness, in the camera's steps from the style's own, 0.
    ///
    /// `None` when the file records none, as the DSC-R1 and the DSLR-A100
    /// do, or when the tag is not one SLONG.
    #[must_use]
    pub fn sharpness(&self) -> Option<i32> {
        self.sharpness
    }

    /// Sets the name, in place of any set before;
    /// [`name`](Self::name) reads it.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the contrast, in place of any set before;
    /// [`contrast`](Self::contrast) reads it.
    #[must_use]
    pub fn with_contrast(mut self, steps: i32) -> Self {
        self.contrast = Some(steps);
        self
    }

    /// Sets the saturation, in place of any set before;
    /// [`saturation`](Self::saturation) reads it.
    #[must_use]
    pub fn with_saturation(mut self, steps: i32) -> Self {
        self.saturation = Some(steps);
        self
    }

    /// Sets the sharpness, in place of any set before;
    /// [`sharpness`](Self::sharpness) reads it.
    #[must_use]
    pub fn with_sharpness(mut self, steps: i32) -> Self {
        self.sharpness = Some(steps);
        self
    }
}

/// Sony's Creative Look: the picture style that Sony's later bodies, from
/// the ILCE-7SM3 on, have in the [`CreativeStyle`]'s place, with the
/// photographer's contrast, saturation and sharpness.
///
/// The name is as the file records it, such as `Standard` or `Off`, and
/// written out where the camera's menu abbreviates it: a look the menu
/// calls VV is `Vivid`. raw-files keeps no list of names. The three values
/// are the camera's steps, as recorded, and the sharpness counts on
/// another scale than a Creative Style's: its default is 4, where a
/// Creative Style's is 0.
///
/// Read from Sony's MakerNote, in the same four tags as a Creative Style:
/// the name from CreativeStyle (0xB020), and the contrast, saturation and
/// sharpness from 0x2004 to 0x2006, each one SLONG. A file gives a
/// Creative Look in place of a Creative Style when it also records any of
/// the look's five further values, 0x2032 to 0x2036: highlights, shadows,
/// fade, sharpness range and clarity. Those five are not given. An entry
/// the MakerNote skipped as damaged is not counted among them, so a look
/// whose five entries were all damaged reads as a Creative Style. Each part
/// is `None` when its tag is missing or breaks its rule, and a damaged
/// part costs only itself. What files record is in the
/// [ARW notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing).
///
/// `CreativeLook::default()` is the empty look, with every part `None`;
/// a caller's tests set the parts they need with the `with_…` methods,
/// each named after the method that reads the part back, each replacing
/// any value set before and storing it as given. `CreativeLook` is
/// `Clone` and not `Copy`.
///
/// # Examples
///
/// ```
/// use raw_files::CreativeLook;
///
/// let look = CreativeLook::default().with_name("Standard").with_sharpness(4);
/// assert_eq!(look.sharpness(), Some(4));
/// assert_eq!(look.contrast(), None);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CreativeLook {
    pub(crate) name: Option<String>,
    pub(crate) contrast: Option<i32>,
    pub(crate) saturation: Option<i32>,
    pub(crate) sharpness: Option<i32>,
}

impl CreativeLook {
    /// The look's name as the file records it, such as `Standard`,
    /// cleaned as every text.
    ///
    /// `None` when:
    ///
    /// - the file records none;
    /// - the text is blank;
    /// - the tag is not ASCII.
    #[must_use]
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The contrast, in the camera's steps from the look's own, 0.
    ///
    /// `None` when the file records none, or when the tag is not one
    /// SLONG.
    #[must_use]
    pub fn contrast(&self) -> Option<i32> {
        self.contrast
    }

    /// The saturation, in the camera's steps from the look's own, 0.
    ///
    /// `None` when the file records none, or when the tag is not one
    /// SLONG.
    #[must_use]
    pub fn saturation(&self) -> Option<i32> {
        self.saturation
    }

    /// The sharpness, in the camera's steps, as recorded: 4 is the look's
    /// own, where a Creative Style's is 0, and Exif's Sharpness says
    /// normal beside both.
    ///
    /// `None` when the file records none, or when the tag is not one
    /// SLONG.
    #[must_use]
    pub fn sharpness(&self) -> Option<i32> {
        self.sharpness
    }

    /// Sets the name, in place of any set before;
    /// [`name`](Self::name) reads it.
    #[must_use]
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets the contrast, in place of any set before;
    /// [`contrast`](Self::contrast) reads it.
    #[must_use]
    pub fn with_contrast(mut self, steps: i32) -> Self {
        self.contrast = Some(steps);
        self
    }

    /// Sets the saturation, in place of any set before;
    /// [`saturation`](Self::saturation) reads it.
    #[must_use]
    pub fn with_saturation(mut self, steps: i32) -> Self {
        self.saturation = Some(steps);
        self
    }

    /// Sets the sharpness, in place of any set before;
    /// [`sharpness`](Self::sharpness) reads it.
    #[must_use]
    pub fn with_sharpness(mut self, steps: i32) -> Self {
        self.sharpness = Some(steps);
        self
    }
}

/// One value of a Picture Control: auto, where the camera chooses it, or
/// a count of steps.
///
/// The steps are kept as the record holds them: the byte less 128 over
/// the divisor recorded beside it. So five steps are `20/4` in the
/// records that count quarter steps, and `5/1` in the oldest, which
/// counts whole steps. Each is the value on the menu's own scale.
/// Contrast, brightness, saturation, hue, quick adjust, Quick sharp and
/// the toning's saturation are 0 under a preset's own settings.
/// Sharpening, mid-range sharpening and clarity hold the preset's level
/// instead, such as a sharpening of 3 under an unadjusted `STANDARD`. Two values of one count in different records are
/// so not equal; compare their [`reduced`](SignedRational::reduced)
/// forms, or [`to_f64`](SignedRational::to_f64), to compare counts.
///
/// `PictureControlValue` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It is `Copy`, and has no `Display`: how a quarter step
/// is written is the viewer's choice. It has no `Ord`, as
/// [`SignedRational`] has none.
///
/// # Examples
///
/// ```
/// use raw_files::{PictureControlValue, SignedRational};
///
/// let value = PictureControlValue::Steps(SignedRational { numerator: 14, denominator: 4 });
/// match value {
///     PictureControlValue::Auto => println!("auto"),
///     PictureControlValue::Steps(steps) => assert_eq!(steps.to_f64(), 3.5),
///     _ => {}
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PictureControlValue {
    /// The camera chooses the value: "A (auto)" in Nikon's menus.
    Auto,
    /// A count of steps on the menu's scale, as recorded.
    Steps(SignedRational),
}

/// How the photographer adjusted a Picture Control, as Nikon's record
/// names it: 0 the default settings, 1 by quick adjust or Quick sharp, 2
/// value by value, full control. A code the list does not name gives
/// `None`.
///
/// `PictureControlAdjustment` is `#[non_exhaustive]`, so match on it with
/// a wildcard arm. It orders as its variants are listed, and a new
/// variant is added after the existing ones, so an order once observed
/// holds. Its [`name`](Self::name)s, which `Display` writes too, are
/// "Default settings", "Quick adjust" and "Full control".
///
/// # Examples
///
/// ```
/// use raw_files::PictureControlAdjustment;
///
/// assert_eq!(PictureControlAdjustment::FullControl.name(), "Full control");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PictureControlAdjustment {
    /// The preset's own values, unadjusted.
    Default,
    /// Adjusted by quick adjust or, on the Z bodies, Quick sharp.
    QuickAdjust,
    /// Adjusted value by value.
    FullControl,
}

impl PictureControlAdjustment {
    /// The adjustment's name, for an information panel, such as "Quick
    /// adjust"; the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            PictureControlAdjustment::Default => "Default settings",
            PictureControlAdjustment::QuickAdjust => "Quick adjust",
            PictureControlAdjustment::FullControl => "Full control",
        }
    }
}

impl fmt::Display for PictureControlAdjustment {
    /// Writes [`name`](PictureControlAdjustment::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The filter effect of a monochrome Picture Control, which imitates a
/// color filter on black-and-white film, as Nikon's manuals list them:
/// off, yellow, orange, red and green. A code the list does not name
/// gives `None`.
///
/// `PictureControlFilterEffect` is `#[non_exhaustive]`, so match on it
/// with a wildcard arm. It orders as its variants are listed, and a new
/// variant is added after the existing ones, so an order once observed
/// holds. Its [`name`](Self::name)s, which `Display` writes too, are
/// "Off", "Yellow", "Orange", "Red" and "Green".
///
/// # Examples
///
/// ```
/// use raw_files::PictureControlFilterEffect;
///
/// assert_eq!(PictureControlFilterEffect::Orange.to_string(), "Orange");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PictureControlFilterEffect {
    /// No filter effect.
    Off,
    /// A yellow filter.
    Yellow,
    /// An orange filter.
    Orange,
    /// A red filter.
    Red,
    /// A green filter.
    Green,
}

impl PictureControlFilterEffect {
    /// The filter effect's name, for an information panel, such as
    /// "Yellow"; the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            PictureControlFilterEffect::Off => "Off",
            PictureControlFilterEffect::Yellow => "Yellow",
            PictureControlFilterEffect::Orange => "Orange",
            PictureControlFilterEffect::Red => "Red",
            PictureControlFilterEffect::Green => "Green",
        }
    }
}

impl fmt::Display for PictureControlFilterEffect {
    /// Writes [`name`](PictureControlFilterEffect::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The toning of a monochrome Picture Control, as Nikon's manuals list
/// them: black-and-white, sepia, cyanotype, and seven tints. A code the
/// list does not name gives `None`.
///
/// `PictureControlToning` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are
/// "Black-and-white", "Sepia", "Cyanotype", "Red", "Yellow", "Green",
/// "Blue green", "Blue", "Purple blue" and "Red purple".
///
/// # Examples
///
/// ```
/// use raw_files::PictureControlToning;
///
/// assert_eq!(PictureControlToning::BlueGreen.name(), "Blue green");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum PictureControlToning {
    /// Black-and-white, untinted.
    BlackAndWhite,
    /// Sepia.
    Sepia,
    /// Cyanotype, a blue tint.
    Cyanotype,
    /// A red tint.
    Red,
    /// A yellow tint.
    Yellow,
    /// A green tint.
    Green,
    /// A blue-green tint.
    BlueGreen,
    /// A blue tint.
    Blue,
    /// A purple-blue tint.
    PurpleBlue,
    /// A red-purple tint.
    RedPurple,
}

impl PictureControlToning {
    /// The toning's name, for an information panel, such as "Sepia"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            PictureControlToning::BlackAndWhite => "Black-and-white",
            PictureControlToning::Sepia => "Sepia",
            PictureControlToning::Cyanotype => "Cyanotype",
            PictureControlToning::Red => "Red",
            PictureControlToning::Yellow => "Yellow",
            PictureControlToning::Green => "Green",
            PictureControlToning::BlueGreen => "Blue green",
            PictureControlToning::Blue => "Blue",
            PictureControlToning::PurpleBlue => "Purple blue",
            PictureControlToning::RedPurple => "Red purple",
        }
    }
}

impl fmt::Display for PictureControlToning {
    /// Writes [`name`](PictureControlToning::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Canon's Picture Style: the preset of sharpness, contrast, saturation
/// and color tone the camera processed the picture in, with the
/// photographer's adjustments.
///
/// Which style it is, its [`kind`](Self::kind), is always there: a file
/// whose code names no Picture Style gives no `CanonPictureStyle`. Every
/// other part is optional. The words are those of Canon's manuals. A value
/// is the number in the camera's menu, as recorded, and belongs to the
/// style in use.
///
/// Read from Canon's MakerNote:
///
/// - the kind, the sharpness and its two further values from
///   ProcessingInfo (0x00A0), numbers 10, 2, 14 and 15;
/// - the contrast, the saturation and the color tone from CameraSettings
///   (0x0001), numbers 13, 14 and 42;
/// - the two effects from FileInfo (0x0093), numbers 14 and 15;
/// - the base of a user-defined style from 0x4008.
///
/// Bodies from before Picture Styles, such as the EOS 20D, write codes of
/// an older setting in the kind's place, and give none. A damaged part
/// costs only itself. What files record is in the [CR3
/// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
///
/// `CanonPictureStyle::new` builds a style of a kind, with no other part.
/// A caller's tests set the parts they need with the `with_…` methods,
/// each named after the method that reads the part back, each replacing
/// any value set before and storing it as given. There is no `Default`,
/// since no kind stands for none. `CanonPictureStyle` is `Clone` and not
/// `Copy`, as a later part may be a text.
///
/// # Examples
///
/// A style of the photographer's own, made from Landscape:
///
/// ```
/// use raw_files::{CanonPictureStyle, CanonPictureStyleKind, PictureStyle};
///
/// let style = CanonPictureStyle::new(CanonPictureStyleKind::UserDefined1)
///     .with_base(CanonPictureStyleKind::Landscape)
///     .with_sharpness(4)
///     .with_saturation(1);
/// assert_eq!(style.name(), "User defined 1");
/// assert_eq!(style.base(), Some(CanonPictureStyleKind::Landscape));
/// assert_eq!(style.contrast(), None);
///
/// let style = PictureStyle::from(style);
/// assert_eq!(style.setting_name(), "Picture Style");
/// assert_eq!(style.name(), Some("User defined 1"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CanonPictureStyle {
    pub(crate) kind: CanonPictureStyleKind,
    pub(crate) base: Option<CanonPictureStyleKind>,
    pub(crate) sharpness: Option<i32>,
    pub(crate) sharpness_fineness: Option<i32>,
    pub(crate) sharpness_threshold: Option<i32>,
    pub(crate) contrast: Option<i32>,
    pub(crate) saturation: Option<i32>,
    pub(crate) color_tone: Option<i32>,
    pub(crate) filter_effect: Option<CanonPictureStyleFilterEffect>,
    pub(crate) toning_effect: Option<CanonPictureStyleToningEffect>,
}

impl CanonPictureStyle {
    /// A style of the kind `kind`, with no other part yet; the `with_…`
    /// methods add them.
    #[must_use]
    pub fn new(kind: CanonPictureStyleKind) -> Self {
        Self {
            kind,
            base: None,
            sharpness: None,
            sharpness_fineness: None,
            sharpness_threshold: None,
            contrast: None,
            saturation: None,
            color_tone: None,
            filter_effect: None,
            toning_effect: None,
        }
    }

    /// Which style it is.
    #[must_use]
    pub fn kind(&self) -> CanonPictureStyleKind {
        self.kind
    }

    /// The style's name, such as "Landscape": the
    /// [`name`](CanonPictureStyleKind::name) of its kind.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.kind.name()
    }

    /// The style that a user-defined one was made from, such as
    /// [`Landscape`](CanonPictureStyleKind::Landscape).
    ///
    /// `None` for every other style, and when the file records no base or
    /// a code the list does not name.
    #[must_use]
    pub fn base(&self) -> Option<CanonPictureStyleKind> {
        self.base
    }

    /// The sharpness, from 0 to 7. Later bodies call it the strength of
    /// the sharpness, beside its fineness and its threshold.
    ///
    /// `None` when the file marks it not recorded.
    #[must_use]
    pub fn sharpness(&self) -> Option<i32> {
        self.sharpness
    }

    /// How fine the outlines are that the sharpness works on, from 1,
    /// fine, to 5, grainy.
    ///
    /// `None` when the file does not record it, as those of older bodies.
    #[must_use]
    pub fn sharpness_fineness(&self) -> Option<i32> {
        self.sharpness_fineness
    }

    /// How much contrast an edge needs before the sharpness works on it,
    /// from 1, low, to 5, high.
    ///
    /// `None` when the file does not record it, as those of older bodies.
    #[must_use]
    pub fn sharpness_threshold(&self) -> Option<i32> {
        self.sharpness_threshold
    }

    /// The contrast, from -4 to 4, where 0 is the style's own.
    ///
    /// `None` when the file marks it not recorded.
    #[must_use]
    pub fn contrast(&self) -> Option<i32> {
        self.contrast
    }

    /// The saturation, from -4 to 4, where 0 is the style's own.
    ///
    /// `None` when the file marks it not recorded, as under
    /// [`Monochrome`](CanonPictureStyleKind::Monochrome).
    #[must_use]
    pub fn saturation(&self) -> Option<i32> {
        self.saturation
    }

    /// The color tone, from -4, reddish skin, to 4, yellowish skin, where
    /// 0 is the style's own.
    ///
    /// `None` when the file marks it not recorded, as under
    /// [`Monochrome`](CanonPictureStyleKind::Monochrome).
    #[must_use]
    pub fn color_tone(&self) -> Option<i32> {
        self.color_tone
    }

    /// The filter effect of a monochrome style, such as
    /// [`Yellow`](CanonPictureStyleFilterEffect::Yellow).
    ///
    /// `None` when the file marks it not recorded, as most do, or holds a
    /// code the list does not name. Some older bodies hold
    /// [`Off`](CanonPictureStyleFilterEffect::Off) under every style.
    #[must_use]
    pub fn filter_effect(&self) -> Option<CanonPictureStyleFilterEffect> {
        self.filter_effect
    }

    /// The toning effect of a monochrome style, such as
    /// [`Sepia`](CanonPictureStyleToningEffect::Sepia).
    ///
    /// `None` in the cases that [`filter_effect`](Self::filter_effect)
    /// lists.
    #[must_use]
    pub fn toning_effect(&self) -> Option<CanonPictureStyleToningEffect> {
        self.toning_effect
    }

    /// Sets the base, in place of any set before; [`base`](Self::base)
    /// reads it.
    #[must_use]
    pub fn with_base(mut self, base: CanonPictureStyleKind) -> Self {
        self.base = Some(base);
        self
    }

    /// Sets the sharpness, in place of any set before;
    /// [`sharpness`](Self::sharpness) reads it.
    #[must_use]
    pub fn with_sharpness(mut self, sharpness: i32) -> Self {
        self.sharpness = Some(sharpness);
        self
    }

    /// Sets the fineness of the sharpness, in place of any set before;
    /// [`sharpness_fineness`](Self::sharpness_fineness) reads it.
    #[must_use]
    pub fn with_sharpness_fineness(mut self, fineness: i32) -> Self {
        self.sharpness_fineness = Some(fineness);
        self
    }

    /// Sets the threshold of the sharpness, in place of any set before;
    /// [`sharpness_threshold`](Self::sharpness_threshold) reads it.
    #[must_use]
    pub fn with_sharpness_threshold(mut self, threshold: i32) -> Self {
        self.sharpness_threshold = Some(threshold);
        self
    }

    /// Sets the contrast, in place of any set before;
    /// [`contrast`](Self::contrast) reads it.
    #[must_use]
    pub fn with_contrast(mut self, contrast: i32) -> Self {
        self.contrast = Some(contrast);
        self
    }

    /// Sets the saturation, in place of any set before;
    /// [`saturation`](Self::saturation) reads it.
    #[must_use]
    pub fn with_saturation(mut self, saturation: i32) -> Self {
        self.saturation = Some(saturation);
        self
    }

    /// Sets the color tone, in place of any set before;
    /// [`color_tone`](Self::color_tone) reads it.
    #[must_use]
    pub fn with_color_tone(mut self, color_tone: i32) -> Self {
        self.color_tone = Some(color_tone);
        self
    }

    /// Sets the filter effect, in place of any set before;
    /// [`filter_effect`](Self::filter_effect) reads it.
    #[must_use]
    pub fn with_filter_effect(mut self, effect: CanonPictureStyleFilterEffect) -> Self {
        self.filter_effect = Some(effect);
        self
    }

    /// Sets the toning effect, in place of any set before;
    /// [`toning_effect`](Self::toning_effect) reads it.
    #[must_use]
    pub fn with_toning_effect(mut self, effect: CanonPictureStyleToningEffect) -> Self {
        self.toning_effect = Some(effect);
        self
    }
}

/// Which of Canon's Picture Styles a picture was processed in: one of the
/// camera's presets, or one of the photographer's own.
///
/// The EOS R6 Mark II's manual names the eight presets and User Def. 1 to
/// User Def. 3. PC 1 to PC 3 are in ExifTool's documentation alone.
///
/// `CanonPictureStyleKind` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant
/// is added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Auto",
/// "Standard", "Portrait", "Landscape", "Fine detail", "Neutral",
/// "Faithful", "Monochrome", "User defined 1", "User defined 2", "User
/// defined 3", "PC 1", "PC 2" and "PC 3".
///
/// # Examples
///
/// ```
/// use raw_files::CanonPictureStyleKind;
///
/// assert_eq!(CanonPictureStyleKind::FineDetail.name(), "Fine detail");
/// assert_eq!(CanonPictureStyleKind::Standard.to_string(), "Standard");
/// assert!(CanonPictureStyleKind::Auto < CanonPictureStyleKind::Standard);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CanonPictureStyleKind {
    /// The camera adjusts the colors to suit the scene.
    Auto,
    /// A vivid, sharp picture, for most scenes.
    Standard,
    /// Smooth skin tones, slightly less sharp.
    Portrait,
    /// Vivid blues and greens, very sharp.
    Landscape,
    /// Fine contours and subtle textures.
    FineDetail,
    /// Subdued, for later work on a computer.
    Neutral,
    /// Subdued, with the colors as measured in daylight.
    Faithful,
    /// Black and white.
    Monochrome,
    /// The first style of the photographer's own, User Def. 1 in the menu.
    UserDefined1,
    /// The second, User Def. 2.
    UserDefined2,
    /// The third, User Def. 3.
    UserDefined3,
    /// The documentation's PC 1, read as a style file that was registered
    /// from a computer. Files hold it as the base of a user-defined style.
    Pc1,
    /// The documentation's PC 2.
    Pc2,
    /// The documentation's PC 3.
    Pc3,
}

impl CanonPictureStyleKind {
    /// The style's name, for an information panel, such as "Fine detail";
    /// the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            CanonPictureStyleKind::Auto => "Auto",
            CanonPictureStyleKind::Standard => "Standard",
            CanonPictureStyleKind::Portrait => "Portrait",
            CanonPictureStyleKind::Landscape => "Landscape",
            CanonPictureStyleKind::FineDetail => "Fine detail",
            CanonPictureStyleKind::Neutral => "Neutral",
            CanonPictureStyleKind::Faithful => "Faithful",
            CanonPictureStyleKind::Monochrome => "Monochrome",
            CanonPictureStyleKind::UserDefined1 => "User defined 1",
            CanonPictureStyleKind::UserDefined2 => "User defined 2",
            CanonPictureStyleKind::UserDefined3 => "User defined 3",
            CanonPictureStyleKind::Pc1 => "PC 1",
            CanonPictureStyleKind::Pc2 => "PC 2",
            CanonPictureStyleKind::Pc3 => "PC 3",
        }
    }
}

impl fmt::Display for CanonPictureStyleKind {
    /// Writes [`name`](CanonPictureStyleKind::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The filter effect of Canon's Monochrome Picture Style, which makes a
/// black-and-white picture as a color filter on the lens does.
///
/// The effects are those of Canon's manuals. The measured files hold none
/// alone.
///
/// `CanonPictureStyleFilterEffect` is `#[non_exhaustive]`, so match on it
/// with a wildcard arm. It orders as its variants are listed, and a new
/// variant is added after the existing ones, so an order once observed
/// holds. Its [`name`](Self::name)s, which `Display` writes too, are
/// "None", "Yellow", "Orange", "Red" and "Green".
///
/// # Examples
///
/// ```
/// use raw_files::CanonPictureStyleFilterEffect;
///
/// assert_eq!(CanonPictureStyleFilterEffect::Off.name(), "None");
/// assert_eq!(CanonPictureStyleFilterEffect::Red.to_string(), "Red");
/// assert!(CanonPictureStyleFilterEffect::Off < CanonPictureStyleFilterEffect::Red);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CanonPictureStyleFilterEffect {
    /// No filter effect, None in the menu.
    Off,
    /// A yellow filter.
    Yellow,
    /// An orange filter.
    Orange,
    /// A red filter.
    Red,
    /// A green filter.
    Green,
}

impl CanonPictureStyleFilterEffect {
    /// The effect's name, for an information panel, such as "Yellow"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            CanonPictureStyleFilterEffect::Off => "None",
            CanonPictureStyleFilterEffect::Yellow => "Yellow",
            CanonPictureStyleFilterEffect::Orange => "Orange",
            CanonPictureStyleFilterEffect::Red => "Red",
            CanonPictureStyleFilterEffect::Green => "Green",
        }
    }
}

impl fmt::Display for CanonPictureStyleFilterEffect {
    /// Writes [`name`](CanonPictureStyleFilterEffect::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The toning effect of Canon's Monochrome Picture Style, which gives a
/// black-and-white picture one color.
///
/// The effects are those of Canon's manuals. The measured files hold none
/// alone.
///
/// `CanonPictureStyleToningEffect` is `#[non_exhaustive]`, so match on it
/// with a wildcard arm. It orders as its variants are listed, and a new
/// variant is added after the existing ones, so an order once observed
/// holds. Its [`name`](Self::name)s, which `Display` writes too, are
/// "None", "Sepia", "Blue", "Purple" and "Green".
///
/// # Examples
///
/// ```
/// use raw_files::CanonPictureStyleToningEffect;
///
/// assert_eq!(CanonPictureStyleToningEffect::Off.name(), "None");
/// assert_eq!(CanonPictureStyleToningEffect::Sepia.to_string(), "Sepia");
/// assert!(CanonPictureStyleToningEffect::Off < CanonPictureStyleToningEffect::Sepia);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CanonPictureStyleToningEffect {
    /// No toning effect, None in the menu.
    Off,
    /// A sepia tone.
    Sepia,
    /// A blue tone.
    Blue,
    /// A purple tone.
    Purple,
    /// A green tone.
    Green,
}

impl CanonPictureStyleToningEffect {
    /// The effect's name, for an information panel, such as "Sepia"; the
    /// type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            CanonPictureStyleToningEffect::Off => "None",
            CanonPictureStyleToningEffect::Sepia => "Sepia",
            CanonPictureStyleToningEffect::Blue => "Blue",
            CanonPictureStyleToningEffect::Purple => "Purple",
            CanonPictureStyleToningEffect::Green => "Green",
        }
    }
}

impl fmt::Display for CanonPictureStyleToningEffect {
    /// Writes [`name`](CanonPictureStyleToningEffect::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
