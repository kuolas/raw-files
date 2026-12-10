// SPDX-License-Identifier: GPL-3.0-or-later

//! The picture style, the maker's preset of how the camera processes a
//! picture: [`PictureStyle`] holds Nikon's [`PictureControl`], with its
//! parts, or Sony's [`CreativeStyle`] or [`CreativeLook`].
//!
//! [`CameraSettings::picture_style`](crate::CameraSettings::picture_style)
//! gives it for a file.

use std::fmt;

use crate::rational::SignedRational;

/// The picture style the camera processed the picture in, under its
/// maker's own name: the variant says which maker's setting it is, and
/// holds that setting's own type.
///
/// A picture style is a preset of the processing the camera gives its
/// JPEG, such as its sharpening, contrast and saturation, which the
/// photographer picks and may adjust. Each maker names it and cuts its
/// values in its own way, so each keeps its own type:
///
/// - [`PictureControl`](Self::PictureControl), Nikon's Picture Control;
/// - [`CreativeStyle`](Self::CreativeStyle), Sony's Creative Style;
/// - [`CreativeLook`](Self::CreativeLook), Sony's Creative Look, which its
///   later bodies have in the Creative Style's place.
///
/// [`setting_name`](Self::setting_name) gives the maker's word for the
/// setting, for a viewer's label, and [`name`](Self::name) the style's
/// own name, whichever maker's it is.
///
/// `PictureStyle` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm: another maker's setting is added as a variant. It is `Clone` and
/// not `Copy`, and has no `Default`: a style is always one maker's. It has
/// no `Display` either: its name may be missing, and a style is a record
/// of many parts, as [`WhiteBalance`](crate::WhiteBalance) is. Each maker's
/// type converts into it with `From`.
///
/// # Examples
///
/// Each maker's style, labeled for a viewer and read by its variant:
///
/// ```
/// use raw_files::{
///     CreativeStyle, PictureControl, PictureControlValue, PictureStyle, SignedRational,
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
///
/// for style in [&nikon, &sony] {
///     let name = style.name().unwrap_or("unnamed");
///     let sharpness = match style {
///         PictureStyle::PictureControl(control) => format!("{:?}", control.sharpening()),
///         PictureStyle::CreativeStyle(creative) => format!("{:?}", creative.sharpness()),
///         _ => String::new(),
///     };
///     println!("{}: {name} {sharpness}", style.setting_name());
/// }
/// assert_eq!(nikon.setting_name(), "Picture Control");
/// assert_eq!(sony.setting_name(), "Creative Style");
/// assert_eq!(sony.name(), Some("Vivid"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PictureStyle {
    /// Nikon's Picture Control.
    PictureControl(PictureControl),
    /// Sony's Creative Style.
    CreativeStyle(CreativeStyle),
    /// Sony's Creative Look.
    CreativeLook(CreativeLook),
}

impl PictureStyle {
    /// The maker's word for the setting, for a viewer's label: "Picture
    /// Control", "Creative Style" or "Creative Look".
    pub fn setting_name(&self) -> &'static str {
        match self {
            PictureStyle::PictureControl(_) => "Picture Control",
            PictureStyle::CreativeStyle(_) => "Creative Style",
            PictureStyle::CreativeLook(_) => "Creative Look",
        }
    }

    /// The style's name as the file records it, whichever maker's style
    /// it is, such as `STANDARD`, `Vivid` or a name the photographer
    /// typed: the `name` of the variant's own type,
    /// [`PictureControl::name`], [`CreativeStyle::name`] or
    /// [`CreativeLook::name`]. `None` when that type gives none.
    pub fn name(&self) -> Option<&str> {
        match self {
            PictureStyle::PictureControl(control) => control.name(),
            PictureStyle::CreativeStyle(style) => style.name(),
            PictureStyle::CreativeLook(look) => look.name(),
        }
    }
}

impl From<PictureControl> for PictureStyle {
    /// The Picture Control as a picture style, its
    /// [`PictureControl`](PictureStyle::PictureControl) variant.
    fn from(control: PictureControl) -> Self {
        PictureStyle::PictureControl(control)
    }
}

impl From<CreativeStyle> for PictureStyle {
    /// The Creative Style as a picture style, its
    /// [`CreativeStyle`](PictureStyle::CreativeStyle) variant.
    fn from(style: CreativeStyle) -> Self {
        PictureStyle::CreativeStyle(style)
    }
}

impl From<CreativeLook> for PictureStyle {
    /// The Creative Look as a picture style, its
    /// [`CreativeLook`](PictureStyle::CreativeLook) variant.
    fn from(look: CreativeLook) -> Self {
        PictureStyle::CreativeLook(look)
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
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The name of the preset the control was made from, as the file
    /// records it, such as `VIVID` under a name the photographer typed.
    /// Under a preset itself it equals [`name`](Self::name).
    ///
    /// `None` when the base is blank, or holds a byte that is not ASCII.
    pub fn base(&self) -> Option<&str> {
        self.base.as_deref()
    }

    /// How the photographer adjusted the control: not at all, by quick
    /// adjust or Quick sharp, or value by value.
    ///
    /// `None` when the record holds a code the list does not name.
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
    pub fn quick_sharp(&self) -> Option<PictureControlValue> {
        self.quick_sharp
    }

    /// Sharpening, in steps, or [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when the record marks it not available, as under the
    /// `AUTO` control of the later bodies, or holds 0 at the 108-byte
    /// versions: the Z bodies offer no auto sharpening.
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
    pub fn mid_range_sharpening(&self) -> Option<PictureControlValue> {
        self.mid_range_sharpening
    }

    /// Clarity, in steps, or [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when:
    ///
    /// - the record marks it not available;
    /// - the record holds 0 at the 108-byte versions, whose bodies offer
    ///   no auto clarity;
    /// - the record is of a version that records none, as 0100 is.
    pub fn clarity(&self) -> Option<PictureControlValue> {
        self.clarity
    }

    /// Contrast, in steps, or [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when the record marks it not available.
    pub fn contrast(&self) -> Option<PictureControlValue> {
        self.contrast
    }

    /// Brightness, in steps.
    ///
    /// `None` when the record marks it not available, as on the Coolpix
    /// bodies, or holds 0.
    pub fn brightness(&self) -> Option<PictureControlValue> {
        self.brightness
    }

    /// Saturation, in steps, or [`Auto`](PictureControlValue::Auto).
    ///
    /// `None` when the record marks it not available, as under
    /// `MONOCHROME`.
    pub fn saturation(&self) -> Option<PictureControlValue> {
        self.saturation
    }

    /// Hue, in steps.
    ///
    /// `None` when the record marks it not available, as under
    /// `MONOCHROME` and on the Coolpix bodies, or holds 0.
    pub fn hue(&self) -> Option<PictureControlValue> {
        self.hue
    }

    /// The filter effect of a monochrome control, such as
    /// [`Yellow`](PictureControlFilterEffect::Yellow).
    ///
    /// `None` when the record marks it not available, as outside a
    /// monochrome control, or holds a code the list does not name.
    pub fn filter_effect(&self) -> Option<PictureControlFilterEffect> {
        self.filter_effect
    }

    /// The toning of a monochrome control, such as
    /// [`Sepia`](PictureControlToning::Sepia).
    ///
    /// `None` when the record marks it not available, as outside a
    /// monochrome control, or holds a code the list does not name.
    pub fn toning(&self) -> Option<PictureControlToning> {
        self.toning
    }

    /// The saturation of a monochrome control's toning, in steps.
    ///
    /// `None` when the record marks it not available, as every measured
    /// file does, or holds 0.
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
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The contrast, in the camera's steps from the style's own, 0.
    ///
    /// `None` when the file records none, as the DSC-R1 and the DSLR-A100
    /// do, or when the tag is not one SLONG.
    pub fn contrast(&self) -> Option<i32> {
        self.contrast
    }

    /// The saturation, in the camera's steps from the style's own, 0.
    ///
    /// `None` when the file records none, as the DSC-R1 and the DSLR-A100
    /// do, or when the tag is not one SLONG.
    pub fn saturation(&self) -> Option<i32> {
        self.saturation
    }

    /// The sharpness, in the camera's steps from the style's own, 0.
    ///
    /// `None` when the file records none, as the DSC-R1 and the DSLR-A100
    /// do, or when the tag is not one SLONG.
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
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The contrast, in the camera's steps from the look's own, 0.
    ///
    /// `None` when the file records none, or when the tag is not one
    /// SLONG.
    pub fn contrast(&self) -> Option<i32> {
        self.contrast
    }

    /// The saturation, in the camera's steps from the look's own, 0.
    ///
    /// `None` when the file records none, or when the tag is not one
    /// SLONG.
    pub fn saturation(&self) -> Option<i32> {
        self.saturation
    }

    /// The sharpness, in the camera's steps, as recorded: 4 is the look's
    /// own, where a Creative Style's is 0, and Exif's Sharpness says
    /// normal beside both.
    ///
    /// `None` when the file records none, or when the tag is not one
    /// SLONG.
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
/// is written is the viewer's choice.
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

#[cfg(test)]
mod tests {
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
                PictureStyle::PictureControl(full_control()),
                "Picture Control",
                "VIVID-KR",
            ),
            (
                PictureStyle::from(full_creative_style()),
                PictureStyle::CreativeStyle(full_creative_style()),
                "Creative Style",
                "Vivid",
            ),
            (
                PictureStyle::from(full_creative_look()),
                PictureStyle::CreativeLook(full_creative_look()),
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
    }

    #[test]
    fn every_enum_orders_as_its_variants_are_listed() {
        // A program may key a sorted map by these enums, and the order is
        // a promise: a variant moved, or added before the others, fails.
        assert_ordered(&all_picture_control_adjustments());
        assert_ordered(&all_picture_control_filter_effects());
        assert_ordered(&all_picture_control_tonings());
    }
}
