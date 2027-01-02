// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera was set for a picture.
//!
//! Beside the exposure, a viewer's information panel shows how the camera
//! was set for the shot: the white balance, the exposure program, the
//! metering mode, the flash, the shutter, the image area, the APS-C capture
//! setting, the raw image size, the color space, the focus mode, the
//! AF-area mode, AF fine-tune, the stabilization, auto ISO, the exposure
//! fine-tuning, the release mode, bracketing, whether the clock was on
//! daylight saving time, the raw data's bit depth and compression, the JPEG
//! quality and compression, and how the camera processed the picture: the
//! directions of contrast, saturation and sharpness, the scene capture
//! type, custom rendering, gain control, the maker's picture style, its
//! dynamic range optimization and its high dynamic range setting, the high
//! ISO, long exposure and multi-frame noise reductions, its vignetting,
//! distortion and chromatic aberration corrections, Nikon's
//! diffraction compensation, and the scene it was set for. [`CameraSettings`] holds them all, and
//! [`Metadata::camera_settings`](crate::Metadata::camera_settings) gives
//! them for a file. [`WhiteBalance`],
//! [`WhiteBalanceFineTune`](crate::WhiteBalanceFineTune), [`Flash`],
//! [`AfFineTune`], [`Stabilization`], [`Hdr`](crate::Hdr),
//! [`AutoHdr`](crate::AutoHdr), [`MultipleExposure`] and
//! [`CanonPictureStyle`](crate::CanonPictureStyle) hold the settings made of several parts; each
//! enum, such as [`ExposureProgram`], names one setting's choices in words that
//! fit any maker, with a [`name`](ExposureProgram::name) to show. Some
//! settings keep each maker's own words instead, in an enum with a variant per
//! maker, named for the maker, such as [`PictureStyle::Nikon`]:
//! [`PictureStyle`] holds Nikon's
//! [`PictureControl`](crate::PictureControl), Sony's
//! [`SonyPictureStyle`](crate::SonyPictureStyle), a
//! [`CreativeStyle`](crate::CreativeStyle) or a
//! [`CreativeLook`](crate::CreativeLook), or Canon's
//! [`CanonPictureStyle`](crate::CanonPictureStyle);
//! [`DynamicRangeOptimization`] holds Nikon's
//! [`ActiveDLighting`](crate::ActiveDLighting), Sony's
//! [`DRangeOptimizer`](crate::DRangeOptimizer) or Canon's
//! [`AutoLightingOptimizer`](crate::AutoLightingOptimizer),
//! [`HighDynamicRange`] Nikon's [`Hdr`](crate::Hdr), Sony's
//! [`AutoHdr`](crate::AutoHdr) or Canon's
//! [`CanonHdrMode`](crate::CanonHdrMode),
//! [`VignettingCorrection`] Nikon's
//! [`VignetteControl`](crate::VignetteControl), Sony's shading compensation or
//! Canon's peripheral illumination correction, [`DistortionCorrection`] Nikon's
//! [`AutoDistortionControl`](crate::AutoDistortionControl), Sony's distortion
//! compensation or Canon's distortion correction, and
//! [`ChromaticAberrationCorrection`] Sony's chromatic aberration compensation
//! or Canon's chromatic aberration correction, each of Sony's a
//! [`LensCompensation`](crate::LensCompensation) and each of Canon's a
//! [`LensAberrationCorrection`](crate::LensAberrationCorrection); and [`Scene`]
//! holds Nikon's scene mode, its own text, Sony's
//! [`SceneSelection`](crate::SceneSelection) or Canon's
//! [`SpecialSceneMode`](crate::SpecialSceneMode).
//!
//! Every value is optional. A file may not record it, or may record it in
//! a way that cannot be read, such as a code no variant names; either way
//! the value is `None`, and a damaged value costs only itself.
//!
//! Files of every format give the settings that their standard Exif tags
//! record: the exposure program, the metering mode, the flash, the white
//! balance mode and the kind of fluorescent lamp it was set for, the color
//! space and exposure bracketing, the directions of contrast, saturation and
//! sharpness, the scene capture type, custom rendering and gain control. Raw
//! files give the raw data's bit depth from its own standard tags, and its
//! compression where those tags say it is uncompressed. The DSLR-A100's file
//! has no such tags, and gives both from its own block and layout. The others are
//! recorded only in a maker's own tags, its MakerNote, or in a maker's own
//! codes:
//!
//! - Nikon's MakerNote, in NEF files, in the JPEGs of Nikon cameras and in the
//!   DNG files that Adobe's software makes from NEF files,
//!   gives the white balance setting, finer than Exif's, in place of
//!   Exif's, with its color temperature, fine-tuning and preset slot; the
//!   shutter, the image area, the focus mode, the AF-area mode, AF
//!   fine-tune, the stabilization, auto ISO, the exposure fine-tuning, the
//!   release mode and bracketing, daylight saving time, and the flash's
//!   source, control, sync and compensation; the color space where the
//!   Exif tags record none, as in every Nikon raw file checked; in a raw
//!   file, the raw image size and how a compressed raw is compressed; and
//!   in a JPEG, its quality and the choice between size priority and
//!   optimal quality; the Picture Control, Nikon's picture style; Active
//!   D-Lighting; HDR; the high ISO noise reduction; whether the long
//!   exposure noise reduction ran, which says it was on; vignette
//!   control; auto distortion control; the scene mode; and the
//!   diffraction compensation, from the menu block of a record Nikon
//!   encrypts, on the Z bodies and firmware whose block checks.
//! - Sony's MakerNote, in ARW files and their family, in the JPEGs of
//!   Sony cameras and in the DNG files made from ARW files, gives the white balance setting in place of Exif's, with
//!   its fine-tuning and the color temperature of a chosen color
//!   temperature or a custom white balance; the electronic front curtain
//!   setting, which only Sony records; the shutter used, from a record Sony
//!   enciphers, with that setting, and the APS-C capture setting of its
//!   first full-frame bodies, from the same record; the focus mode, the
//!   AF-area mode, the stabilization, without a mode, auto ISO, from
//!   another enciphered record, on the bodies whose record checks, the
//!   exposure fine-tuning, the release mode and bracketing, the flash's source
//!   when it is external and its compensation, the JPEG quality, the Creative
//!   Style or Creative Look, Sony's picture style, the D-Range Optimizer, Auto
//!   HDR, the high ISO noise reduction, which a raw file's 0 does not give,
//!   the long exposure and multi-frame noise reductions, the shading,
//!   distortion and chromatic aberration compensations, and the Scene
//!   Selection. A Sony raw file says how a compressed raw is compressed in
//!   codes of Sony's own.
//! - Canon's MakerNote, in CR2 and CR3 files, in the JPEGs of Canon cameras and in the DNG
//!   files made from their raw files, gives:
//!   - the white balance setting, with its fine-tuning, a chosen color temperature
//!     and a PowerShot's preset slot;
//!   - the shutter used, the focus mode, the AF-area mode, AF fine-tune, the
//!     stabilization, without a mode, auto ISO, the release mode and bracketing;
//!   - daylight saving time, the image area of a crop to APS-C, and the flash's
//!     source, control, sync and compensation;
//!   - the Picture Style, Canon's picture style, the Auto Lighting Optimizer,
//!     Highlight tone priority, HDR Mode and HDR shooting (PQ);
//!   - the corrections of the lens's peripheral illumination, distortion and
//!     chromatic aberration, and the Digital Lens Optimizer;
//!   - Clarity, Dual Pixel RAW, anti-flicker shooting, multiple exposure, and the
//!     special scene mode;
//!   - the high ISO and long exposure noise reductions;
//!   - in a raw file, the raw image size, and Adobe RGB, where the Exif tags leave the
//!     color space unnamed;
//!   - in a JPEG, its quality.
//!
//! Where a Nikon MakerNote records its crop as "off", or holds no crop,
//! raw-files gives the body's sensor format from a table of its own, for
//! the bodies that table holds; and where a Nikon raw file's MakerNote
//! holds no raw size, it gives large for a body the table says offers no
//! raw sizes.
//!
//! On Sony files six settings are `None`:
//!
//! - the image area: Sony records its APS-C capture setting, not the area
//!   the picture uses;
//! - the raw image size: Sony's tag gives an APS-C raw the code of a
//!   medium one;
//! - AF fine-tune: Sony keeps its AF micro adjustment in blocks raw-files
//!   does not read, or in an enciphered one that no file can check;
//! - daylight saving time: Sony records none in a plain tag;
//! - the JPEG compression: it is a setting of Nikon's alone;
//! - the diffraction compensation: Sony records no such setting.
//!
//! On Canon files, the exposure fine-tuning is `None`, since it is among Canon's custom
//! functions. So is what is a setting of another maker alone.
//!
//! A program that uses raw-files can build these values for its own
//! tests, without a camera file: [`CameraSettings`], [`WhiteBalance`],
//! [`PictureControl`](crate::PictureControl),
//! [`CreativeStyle`](crate::CreativeStyle) and
//! [`CreativeLook`](crate::CreativeLook) through their `with_…` methods, and a
//! [`WhiteBalanceFineTune`](crate::WhiteBalanceFineTune), a [`Flash`], an
//! [`AfFineTune`], a [`Stabilization`], an [`Hdr`](crate::Hdr), an
//! [`AutoHdr`](crate::AutoHdr), a [`CanonHdrMode`](crate::CanonHdrMode), a
//! [`MultipleExposure`] and a [`CanonPictureStyle`](crate::CanonPictureStyle) through their constructors. [`CameraSettings`]'s
//! docs show how.
//!
//! Each kind of setting has a file of its own in this module's folder, with
//! its types: [`dynamic_range_optimization`], [`exif_processing`],
//! [`exposure_control`], [`flash`], [`focusing`], [`high_dynamic_range`],
//! [`image_area`], [`image_quality`], [`lens_corrections`],
//! [`multiple_exposure`], [`noise_reduction`], [`picture_style`], [`scene`], [`shutter_release`],
//! [`stabilization`] and [`white_balance`].

pub(crate) mod dynamic_range_optimization;
pub(crate) mod exif_processing;
pub(crate) mod exposure_control;
pub(crate) mod flash;
pub(crate) mod focusing;
pub(crate) mod high_dynamic_range;
pub(crate) mod image_area;
pub(crate) mod image_quality;
pub(crate) mod lens_corrections;
pub(crate) mod multiple_exposure;
pub(crate) mod noise_reduction;
pub(crate) mod picture_style;
pub(crate) mod scene;
pub(crate) mod shutter_release;
pub(crate) mod stabilization;
#[cfg(test)]
mod testing;
pub(crate) mod white_balance;

use dynamic_range_optimization::{DynamicRangeOptimization, HighlightTonePriority};
use exif_processing::{Contrast, GainControl, Saturation, SceneCaptureType, Sharpness};
use exposure_control::{ExposureProgram, MeteringMode};
use flash::Flash;
use focusing::{AfFineTune, FocusAreaMode, FocusMode};
use high_dynamic_range::HighDynamicRange;
use image_area::{ApsCCapture, ImageArea};
use image_quality::{ColorSpace, JpegCompression, JpegQuality, RawCompression, RawImageSize};
use lens_corrections::{
    ChromaticAberrationCorrection, DigitalLensOptimizer, DistortionCorrection, VignettingCorrection,
};
use multiple_exposure::MultipleExposure;
use noise_reduction::{HighIsoNoiseReduction, LongExposureNoiseReduction};
use picture_style::PictureStyle;
use scene::Scene;
use shutter_release::{Bracketing, ReleaseMode, Shutter};
use stabilization::Stabilization;
use white_balance::WhiteBalance;

use crate::rational::SignedRational;

/// How the camera was set for a picture: what a viewer's information panel
/// shows beside the exposure.
///
/// Each setting has a getter. The white balance is always there, with each
/// of its parts optional. Every other getter returns an `Option` of its
/// type, or of a reference to it:
///
/// | Setting | Getter | Type |
/// |---|---|---|
/// | The white balance, with its color temperature and fine-tuning | [`white_balance`](Self::white_balance) | [`WhiteBalance`] |
/// | The exposure program, such as aperture priority | [`exposure_program`](Self::exposure_program) | [`ExposureProgram`] |
/// | The metering mode | [`metering_mode`](Self::metering_mode) | [`MeteringMode`] |
/// | The flash: whether it fired, and how | [`flash`](Self::flash) | [`Flash`] |
/// | The shutter used, such as electronic | [`shutter`](Self::shutter) | [`Shutter`] |
/// | Canon's anti-flicker shooting | [`anti_flicker_shooting`](Self::anti_flicker_shooting) | `bool` |
/// | Sony's electronic front curtain setting | [`electronic_front_curtain_setting`](Self::electronic_front_curtain_setting) | `bool` |
/// | The image area, such as full frame or an APS-C crop | [`image_area`](Self::image_area) | [`ImageArea`] |
/// | Sony's APS-C capture setting | [`aps_c_capture_setting`](Self::aps_c_capture_setting) | [`ApsCCapture`] |
/// | The raw image size, such as large | [`raw_image_size`](Self::raw_image_size) | [`RawImageSize`] |
/// | The color space | [`color_space`](Self::color_space) | [`ColorSpace`] |
/// | The focus mode | [`focus_mode`](Self::focus_mode) | [`FocusMode`] |
/// | The AF-area mode | [`focus_area_mode`](Self::focus_area_mode) | [`FocusAreaMode`] |
/// | AF fine-tune | [`af_fine_tune`](Self::af_fine_tune) | [`AfFineTune`] |
/// | The stabilization | [`stabilization`](Self::stabilization) | [`Stabilization`] |
/// | Auto ISO | [`auto_iso`](Self::auto_iso) | `bool` |
/// | The fine-tuning of the metering, in EV | [`exposure_fine_tune`](Self::exposure_fine_tune) | [`SignedRational`] |
/// | The release mode, such as continuous | [`release_mode`](Self::release_mode) | [`ReleaseMode`] |
/// | Bracketing | [`bracketing`](Self::bracketing) | [`Bracketing`] |
/// | Whether the picture is a multiple exposure | [`multiple_exposure`](Self::multiple_exposure) | [`MultipleExposure`] |
/// | Daylight saving time on the camera's clock | [`daylight_saving_time`](Self::daylight_saving_time) | `bool` |
/// | The bits of each raw sample | [`raw_bit_depth`](Self::raw_bit_depth) | `u32` |
/// | How the raw data is compressed | [`raw_compression`](Self::raw_compression) | [`RawCompression`] |
/// | Canon's Dual Pixel RAW | [`dual_pixel_raw`](Self::dual_pixel_raw) | `bool` |
/// | The JPEG's quality step | [`jpeg_quality`](Self::jpeg_quality) | [`JpegQuality`] |
/// | Nikon's JPEG compression, for an even size or the best quality | [`jpeg_compression`](Self::jpeg_compression) | [`JpegCompression`] |
/// | The direction of the contrast processing | [`contrast`](Self::contrast) | [`Contrast`] |
/// | The direction of the saturation processing | [`saturation`](Self::saturation) | [`Saturation`] |
/// | The direction of the sharpness processing | [`sharpness`](Self::sharpness) | [`Sharpness`] |
/// | Exif's type of scene, such as a portrait | [`scene_capture_type`](Self::scene_capture_type) | [`SceneCaptureType`] |
/// | Whether the picture was processed in a custom way | [`custom_rendered`](Self::custom_rendered) | `bool` |
/// | The gain adjustment | [`gain_control`](Self::gain_control) | [`GainControl`] |
/// | The maker's picture style, such as a Picture Control | [`picture_style`](Self::picture_style) | [`PictureStyle`] |
/// | Canon's Clarity | [`clarity`](Self::clarity) | `i32` |
/// | The dynamic range optimization, such as Active D-Lighting | [`dynamic_range_optimization`](Self::dynamic_range_optimization) | [`DynamicRangeOptimization`] |
/// | Canon's Highlight tone priority | [`highlight_tone_priority`](Self::highlight_tone_priority) | [`HighlightTonePriority`] |
/// | The high dynamic range setting | [`high_dynamic_range`](Self::high_dynamic_range) | [`HighDynamicRange`] |
/// | Canon's HDR shooting (PQ) | [`hdr_pq`](Self::hdr_pq) | `bool` |
/// | The high ISO noise reduction | [`high_iso_noise_reduction`](Self::high_iso_noise_reduction) | [`HighIsoNoiseReduction`] |
/// | The long exposure noise reduction | [`long_exposure_noise_reduction`](Self::long_exposure_noise_reduction) | [`LongExposureNoiseReduction`] |
/// | Sony's multi-frame noise reduction | [`multi_frame_noise_reduction`](Self::multi_frame_noise_reduction) | `bool` |
/// | The vignetting correction | [`vignetting_correction`](Self::vignetting_correction) | [`VignettingCorrection`] |
/// | The distortion correction | [`distortion_correction`](Self::distortion_correction) | [`DistortionCorrection`] |
/// | The chromatic aberration correction | [`chromatic_aberration_correction`](Self::chromatic_aberration_correction) | [`ChromaticAberrationCorrection`] |
/// | Canon's Digital Lens Optimizer | [`digital_lens_optimizer`](Self::digital_lens_optimizer) | [`DigitalLensOptimizer`] |
/// | Nikon's diffraction compensation | [`diffraction_compensation`](Self::diffraction_compensation) | `bool` |
/// | The scene the camera was set to, or its auto mode | [`scene`](Self::scene) | [`Scene`] |
///
/// A setting that is on or off is an `Option<bool>`, as
/// [`auto_iso`](Self::auto_iso) and
/// [`diffraction_compensation`](Self::diffraction_compensation) are. It is
/// an enum where its menu has or may have a third value, as [`ApsCCapture`],
/// or where its values are not on and off, as
/// [`LensCompensation`](crate::LensCompensation). Where the setting has parts
/// of its own, it is a struct built by `on()` and `off()`, as
/// [`Stabilization`] and [`AfFineTune`]. A maker's value inside an enum with a
/// variant per maker takes the shape of the other makers' values there.
///
/// Every value is `None` when the file does not record it or records it in
/// a way that cannot be read, such as a code that no variant names. A
/// damaged value costs only itself.
/// [`Metadata::camera_settings`](crate::Metadata::camera_settings) gives
/// the values a file's standard Exif tags record: the exposure program, the
/// metering mode, the flash, the white balance mode and its kind of
/// fluorescent lamp, the color space and exposure bracketing, the
/// directions of contrast, saturation and sharpness, the scene capture
/// type, custom rendering and gain control, and the raw bit depth and an
/// uncompressed raw's compression that the standard tags of a raw file's
/// raw data record. The others, which only a maker's MakerNote or its own
/// codes record, it gives from Nikon's MakerNote and Sony's, each those its
/// MakerNote records in plain tags, from each maker's compression codes and
/// DNG's,
/// Sony's shutter used and APS-C capture setting from a record Sony
/// enciphers, auto ISO from another, and Nikon's diffraction compensation
/// from a record Nikon encrypts; the image area, the raw image size, AF
/// fine-tune, daylight saving time, the JPEG compression and the
/// diffraction compensation are `None` for every Sony file; the APS-C
/// capture setting and the electronic front curtain setting, the
/// multi-frame noise reduction and the chromatic aberration correction
/// for every Nikon file. A Nikon file's long exposure noise reduction is
/// never [`Off`](LongExposureNoiseReduction::Off), nor is that of a Canon
/// body that records it in FileInfo, such as the EOS 40D and the EOS 2000D.
///
/// Canon's MakerNote gives the white balance, the shutter used, the focus mode, the
/// AF-area mode, AF fine-tune, the stabilization, auto ISO, the release mode,
/// bracketing, daylight saving time, the parts of the flash, the image area of a crop
/// to APS-C, a raw file's size and its Adobe RGB, a JPEG's quality, and how the
/// camera processed the picture, with the settings that Canon alone has. Each getter
/// says where its value comes from.
///
/// `CameraSettings::default()` is the empty record, with every value
/// `None` and an empty [`WhiteBalance`]. A caller's tests start from it and
/// set the values they need with the `with_…` methods, such as
/// [`with_metering_mode`](Self::with_metering_mode), each named after the
/// method that reads the value back and each replacing any value set
/// before. The empty record is the start of every chain.
///
/// The `with_…` methods store each value as given: none refuses or changes
/// one. `CameraSettings` is `Clone` and not `Copy`.
///
/// # Examples
///
/// The settings a file records, each on its own, since each is optional:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// let settings = file.metadata().camera_settings();
/// if let Some(program) = settings.exposure_program() {
///     println!("program: {program}");
/// }
/// if let Some(mode) = settings.white_balance().mode() {
///     println!("white balance: {mode}");
/// }
/// if let Some(flash) = settings.flash() {
///     println!("flash fired: {}", flash.has_fired());
/// }
/// # Ok(())
/// # }
/// ```
///
/// Canon has settings of its own beside those it shares with other makers. Each
/// is `None` for another maker's file:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.cr3")?;
/// let settings = file.metadata().camera_settings();
/// if let Some(priority) = settings.highlight_tone_priority() {
///     println!("Highlight tone priority: {priority}");
/// }
/// if let Some(optimizer) = settings.digital_lens_optimizer() {
///     println!("Digital Lens Optimizer: {optimizer}");
/// }
/// if settings.dual_pixel_raw() == Some(true) {
///     println!("a Dual Pixel RAW");
/// }
/// if let Some(level) = settings.clarity().filter(|&level| level != 0) {
///     println!("Clarity: {level:+}");
/// }
/// # Ok(())
/// # }
/// ```
///
/// A program's tests build the settings without a camera file, from the
/// empty record, and read back what they set; what they do not set stays
/// `None`:
///
/// ```
/// use raw_files::{
///     CameraSettings, ExposureProgram, Flash, FlashMode, MeteringMode, WhiteBalance,
///     WhiteBalanceMode,
/// };
///
/// let settings = CameraSettings::default()
///     .with_exposure_program(ExposureProgram::AperturePriority)
///     .with_metering_mode(MeteringMode::MultiSegment)
///     .with_white_balance(
///         WhiteBalance::default()
///             .with_mode(WhiteBalanceMode::Auto)
///             .with_color_temperature(5_200),
///     )
///     .with_flash(Flash::not_fired().with_mode(FlashMode::Off));
///
/// assert_eq!(
///     settings.exposure_program().map(ExposureProgram::name),
///     Some("Aperture priority")
/// );
/// assert_eq!(settings.metering_mode(), Some(MeteringMode::MultiSegment));
/// assert_eq!(settings.white_balance().color_temperature(), Some(5_200));
/// assert_eq!(settings.flash().map(|flash| flash.has_fired()), Some(false));
/// assert_eq!(settings.shutter(), None);
/// assert_eq!(settings.color_space(), None);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CameraSettings {
    pub(crate) white_balance: WhiteBalance,
    pub(crate) exposure_program: Option<ExposureProgram>,
    pub(crate) metering_mode: Option<MeteringMode>,
    pub(crate) flash: Option<Flash>,
    pub(crate) shutter: Option<Shutter>,
    pub(crate) anti_flicker_shooting: Option<bool>,
    pub(crate) electronic_front_curtain_setting: Option<bool>,
    pub(crate) image_area: Option<ImageArea>,
    pub(crate) aps_c_capture_setting: Option<ApsCCapture>,
    pub(crate) raw_image_size: Option<RawImageSize>,
    pub(crate) color_space: Option<ColorSpace>,
    pub(crate) focus_mode: Option<FocusMode>,
    pub(crate) focus_area_mode: Option<FocusAreaMode>,
    pub(crate) af_fine_tune: Option<AfFineTune>,
    pub(crate) stabilization: Option<Stabilization>,
    pub(crate) auto_iso: Option<bool>,
    pub(crate) exposure_fine_tune: Option<SignedRational>,
    pub(crate) release_mode: Option<ReleaseMode>,
    pub(crate) bracketing: Option<Bracketing>,
    pub(crate) multiple_exposure: Option<MultipleExposure>,
    pub(crate) daylight_saving_time: Option<bool>,
    pub(crate) raw_bit_depth: Option<u32>,
    pub(crate) raw_compression: Option<RawCompression>,
    pub(crate) dual_pixel_raw: Option<bool>,
    pub(crate) jpeg_quality: Option<JpegQuality>,
    pub(crate) jpeg_compression: Option<JpegCompression>,
    pub(crate) contrast: Option<Contrast>,
    pub(crate) saturation: Option<Saturation>,
    pub(crate) sharpness: Option<Sharpness>,
    pub(crate) scene_capture_type: Option<SceneCaptureType>,
    pub(crate) custom_rendered: Option<bool>,
    pub(crate) gain_control: Option<GainControl>,
    pub(crate) picture_style: Option<PictureStyle>,
    pub(crate) clarity: Option<i32>,
    pub(crate) dynamic_range_optimization: Option<DynamicRangeOptimization>,
    pub(crate) highlight_tone_priority: Option<HighlightTonePriority>,
    pub(crate) high_dynamic_range: Option<HighDynamicRange>,
    pub(crate) hdr_pq: Option<bool>,
    pub(crate) high_iso_noise_reduction: Option<HighIsoNoiseReduction>,
    pub(crate) long_exposure_noise_reduction: Option<LongExposureNoiseReduction>,
    pub(crate) multi_frame_noise_reduction: Option<bool>,
    pub(crate) vignetting_correction: Option<VignettingCorrection>,
    pub(crate) distortion_correction: Option<DistortionCorrection>,
    pub(crate) chromatic_aberration_correction: Option<ChromaticAberrationCorrection>,
    pub(crate) digital_lens_optimizer: Option<DigitalLensOptimizer>,
    pub(crate) diffraction_compensation: Option<bool>,
    pub(crate) scene: Option<Scene>,
}

impl CameraSettings {
    /// The white balance the camera was set to. Always present, though
    /// each of its parts is optional.
    #[must_use]
    pub fn white_balance(&self) -> &WhiteBalance {
        &self.white_balance
    }

    /// The exposure program: how the camera chose the exposure, such as
    /// [`AperturePriority`](ExposureProgram::AperturePriority).
    ///
    /// Read from Exif's ExposureProgram. `None` also when the camera
    /// records its 0, "not defined", as some cameras do, and when it does not
    /// write the tag, as many of Canon's PowerShots do not.
    #[must_use]
    pub fn exposure_program(&self) -> Option<ExposureProgram> {
        self.exposure_program
    }

    /// How the camera metered the light, such as
    /// [`MultiSegment`](MeteringMode::MultiSegment).
    ///
    /// Read from Exif's MeteringMode. `None` also when the camera records
    /// its 0, "unknown".
    #[must_use]
    pub fn metering_mode(&self) -> Option<MeteringMode> {
        self.metering_mode
    }

    /// Whether the flash fired, and the parts of its setting the file
    /// records, such as its mode.
    ///
    /// Read from Exif's Flash, to which a maker's tags add the parts Exif
    /// does not record; each getter of [`Flash`] says where its part comes
    /// from. `None` when the file has no Exif Flash, whatever the maker's
    /// tags hold, and when the value contradicts itself, as a flash that
    /// fired on a camera without a flash function does, or sets bits Exif
    /// reserves.
    #[must_use]
    pub fn flash(&self) -> Option<Flash> {
        self.flash
    }

    /// The shutter the camera used for the picture: on an auto setting, the
    /// one the camera chose.
    ///
    /// Read from Nikon's MakerNote, its ShutterMode, which the Nikon 1 J1,
    /// the D850, the D780 and the Z bodies checked record; and from Canon's, its
    /// FileInfo: 0 mechanical, 1 the electronic front curtain and 2 electronic.
    ///
    /// A Sony body records it only in a block of its MakerNote that Sony
    /// enciphers, whose layout goes with the body. raw-files reads it on
    /// the 52 bodies whose files check that layout, from the NEX-5N to the
    /// ILCE-7RM5, where the file's own block agrees with its Exif exposure
    /// time. The block says whether the release was
    /// [`Electronic`](Shutter::Electronic). Any other release ended the
    /// exposure with the mechanical shutter, and the
    /// [`electronic_front_curtain_setting`](Self::electronic_front_curtain_setting)
    /// says what started it:
    /// [`ElectronicFrontCurtain`](Shutter::ElectronicFrontCurtain) when on,
    /// [`Mechanical`](Shutter::Mechanical) when off. The setting alone is
    /// not the shutter used: a body may release silently with it on or off.
    ///
    /// `None` when:
    ///
    /// - a Nikon file records no ShutterMode, as on every checked DSLR older
    ///   than the D850;
    /// - ShutterMode holds a code for a movie's shutter, or one no checked
    ///   file holds;
    /// - a Sony body's files check no layout of the block that holds the
    ///   release, as the compacts' and the ILCE-9M3's, or have not been
    ///   measured;
    /// - a Sony body's block records no release, as the ILCE-6700's, 7CM2's,
    ///   7CR's and ZV-E1's;
    /// - a Sony file holds no block, as the DSLRs' and the NEX-5's, or one
    ///   too short, or one that does not agree with its Exif exposure time,
    ///   or Exif records none;
    /// - a Sony block's bytes for the release are all `FF`;
    /// - a Sony release was not electronic, and the file records no
    ///   electronic front curtain setting, as on some older bodies, such as
    ///   the NEX-7 and the SLT-A77V;
    /// - a Canon file records none, as the older bodies' do not, or another code, as
    ///   the PowerShots with a CR3 do;
    /// - the file is of another maker's camera, but for the Sony-built
    ///   Hasselblad Lunar.
    #[must_use]
    pub fn shutter(&self) -> Option<Shutter> {
        self.shutter
    }

    /// Whether Canon's anti-flicker shooting was on: `Some(true)` when the
    /// camera was set to time the shutter by the flicker of the light, as
    /// that of fluorescent lamps, so that pictures of a burst have the
    /// same brightness and color.
    ///
    /// Read from Canon's MakerNote, from FileInfo (0x0093), number 32, in
    /// a raw file and a JPEG alike: 0 off and 1 on.
    ///
    /// `None` when the file does not record it, as those of older bodies
    /// and of every other maker, or the number is any other.
    ///
    /// What files record is in the [CR3
    /// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#10-the-settings).
    #[must_use]
    pub fn anti_flicker_shooting(&self) -> Option<bool> {
        self.anti_flicker_shooting
    }

    /// Whether Sony's electronic front curtain setting was on: `Some(true)`
    /// when on, `Some(false)` when off.
    ///
    /// It is the menu setting, not the shutter used, which
    /// [`shutter`](Self::shutter) gives: a body may use another shutter,
    /// such as a silent electronic one, with the setting on.
    ///
    /// Read from Sony's MakerNote, its ElectronicFrontCurtainShutter, 0 off
    /// and 1 on, which the SLT-A99V, the ILCE-7S and every later Sony body
    /// checked record; any other value gives `None`. Only Sony records it,
    /// so a file of any other maker gives `None`.
    #[must_use]
    pub fn electronic_front_curtain_setting(&self) -> Option<bool> {
        self.electronic_front_curtain_setting
    }

    /// The part of the sensor the picture uses, such as the whole of a
    /// full-frame sensor or its APS-C crop; [`ImageArea`] says which of a
    /// maker's settings gives each.
    ///
    /// Read from Nikon's MakerNote, the crop setting of its CropHiSpeed,
    /// which the D200 and every later body checked record, but of the Coolpix
    /// bodies only the A. Nikon's "off" setting, which some of those bodies write,
    /// does not say which sensor the body has. For it, and for a MakerNote
    /// that holds no CropHiSpeed, the value is the body's sensor format
    /// from raw-files' table of bodies, such as
    /// [`FullFrame`](ImageArea::FullFrame) for the D600 and
    /// [`ApsC`](ImageArea::ApsC) for the D7100. The table holds the bodies
    /// whose sensor format the
    /// [notes on camera names](https://github.com/kuolas/raw-files/blob/master/docs/formats/camera-names.md)
    /// give from the maker's manual, and a caller cannot tell an area the
    /// table gave from one the file recorded.
    ///
    /// Read from Canon's MakerNote too, whose AspectInfo has the camera's aspect ratio
    /// and the crop of a full-frame body to [`ApsC`](ImageArea::ApsC):
    ///
    /// - a picture in 3:2, or of an older body with no ratio to set, has the body's sensor
    ///   format, from the same table;
    /// - so has a raw file at any other ratio. The ratio does not cut its picture;
    ///   [`Metadata::aspect_crop`](crate::Metadata::aspect_crop) gives the part it keeps;
    /// - a JPEG is cut by the camera. At 16:9 it gives [`Wide`](ImageArea::Wide) or
    ///   [`ApsCWide`](ImageArea::ApsCWide), and at 1:1 [`Square`](ImageArea::Square) or
    ///   [`ApsCSquare`](ImageArea::ApsCSquare).
    ///
    /// `None` when:
    ///
    /// - the table gives the Canon body no sensor format: one with an APS-H sensor, most
    ///   compacts, or a body it does not hold;
    /// - a Canon JPEG is in 4:3 or 4:5, which no [`ImageArea`] names, or a DNG made from a
    ///   Canon raw file has a ratio other than 3:2;
    /// - a Canon file has another code, as every file of the EOS 7D has, or an AspectInfo
    ///   that cannot be read;
    /// - the crop setting is "off", or the MakerNote holds no CropHiSpeed,
    ///   on a body the table does not hold;
    /// - the crop setting is "off" beside a cropped size smaller than the
    ///   original, which no measured file holds;
    /// - the CropHiSpeed cannot be read, since its setting may have named
    ///   a crop;
    /// - the MakerNote holds no CropHiSpeed but has an entry too damaged
    ///   to read, which may be it;
    /// - the crop setting is one that gives no area: the 5:4, 3:2 and
    ///   2.7x crops, which no file checked holds, a movie's crop other
    ///   than the two [`ImageArea`] lists, or a code nothing names;
    /// - the file is a Sony body's, whatever the body: Sony records its
    ///   APS-C capture setting, which
    ///   [`aps_c_capture_setting`](Self::aps_c_capture_setting) gives, but
    ///   not the area the picture uses. A cropped ILCE-7S raw gives the
    ///   setting [`Off`](ApsCCapture::Off).
    #[must_use]
    pub fn image_area(&self) -> Option<ImageArea> {
        self.image_area
    }

    /// Sony's APS-C capture setting. A full-frame body with it
    /// [`On`](ApsCCapture::On) records the center of its sensor, the APS-C
    /// area.
    ///
    /// It is the menu setting, not the area the picture uses, which
    /// [`image_area`](Self::image_area) would give. Sony's menu also
    /// offers an automatic setting, which crops when an APS-C lens is
    /// mounted, and the documentation lists no value for it. So an
    /// [`Off`](ApsCCapture::Off) may be that setting. A cropped ILCE-7S raw
    /// gives it.
    ///
    /// Read from a block of Sony's MakerNote that Sony enciphers, on the
    /// five full-frame bodies of its first layout whose files check that
    /// layout: the ILCE-7, ILCE-7M2, ILCE-7R, ILCE-7S and SLT-A99V. 0 is
    /// [`Off`](ApsCCapture::Off) and 1 [`On`](ApsCCapture::On), as
    /// ExifTool's documentation lists them. No raw file of those bodies
    /// measured holds 1.
    ///
    /// `None` when:
    ///
    /// - the body is another than the five. An APS-C body has no such
    ///   setting, though most hold a 1 at the same place. On the later
    ///   full-frame bodies, no files show which place holds it, if one does;
    /// - the file holds no block, or one too short, or one that does not
    ///   agree with its Exif exposure time, or Exif records none;
    /// - the value is neither 0 nor 1;
    /// - the file is of another maker's camera.
    #[must_use]
    pub fn aps_c_capture_setting(&self) -> Option<ApsCCapture> {
        self.aps_c_capture_setting
    }

    /// The raw size the camera was set to: large, medium or small. The
    /// size in pixels is [`Metadata::raw_size`](crate::Metadata::raw_size).
    ///
    /// Read from the MakerNote of a raw file, or of a DNG made from one:
    ///
    /// - Nikon's ImageSizeRAW. Of the bodies checked, the DSLRs from the D4S on, the
    ///   Nikon 1 J5 and every Z body record it in their raw files. No Coolpix does;
    /// - Canon's CameraSettings, its number 46: 0 large, 1 medium, which Canon calls
    ///   mRAW or sRAW1, and 2 small, sRAW or sRAW2. Every CR3
    ///   checked is large.
    ///
    /// A Nikon raw file whose MakerNote holds no ImageSizeRAW, and which holds
    /// raw data, is [`Large`](RawImageSize::Large) when raw-files' table of
    /// bodies says the body offers no raw sizes, as for the D600. The table
    /// holds the bodies the
    /// [notes on camera names](https://github.com/kuolas/raw-files/blob/master/docs/formats/camera-names.md)
    /// say this of, from the maker's manual. So large also means a body
    /// that offers no other size, and a caller cannot tell a size the
    /// table gave from one the file recorded.
    ///
    /// `None` when:
    ///
    /// - a Nikon raw file's MakerNote holds no ImageSizeRAW, and the table does
    ///   not hold the body or says it offers raw sizes;
    /// - the MakerNote holds no ImageSizeRAW and the file holds no raw
    ///   data, as a TIFF image a Nikon body writes;
    /// - the MakerNote holds no ImageSizeRAW but has an entry too damaged
    ///   to read, which may be it;
    /// - ImageSizeRAW holds a code other than 1, large, 2, medium, and 3,
    ///   small;
    /// - ImageSizeRAW has another type or count than Nikon writes;
    /// - the file is a JPEG, whatever its MakerNote records, since it
    ///   holds no raw data: the Z 9 writes the JPEG's own size there;
    /// - a Canon file's CameraSettings ends before the number, as on the bodies from
    ///   before small raws, such as the EOS 20D and the EOS 5D, or holds another code;
    /// - the file is a Sony body's, since its tag gives an APS-C raw the
    ///   code of a medium one.
    ///
    /// The columns and rows of the decoded raw data are
    /// [`RawImage::size`](crate::RawImage::size).
    ///
    /// The notes say what [Canon's files record](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#the-raw-size).
    #[must_use]
    pub fn raw_image_size(&self) -> Option<RawImageSize> {
        self.raw_image_size
    }

    /// The color space the camera was set to, such as sRGB.
    ///
    /// Read from Exif's ColorSpace, with the Interoperability IFD's index
    /// for Adobe RGB, as [`ColorSpace`] says. Only when the Exif tags hold
    /// no ColorSpace at all, as in every Nikon raw file checked, is it read
    /// from Nikon's MakerNote. The D200 and every later body checked record it
    /// there, but of the Coolpix bodies only the A. A ColorSpace that gives none,
    /// such as the "uncalibrated" a program may write when it rewrites a
    /// JPEG, is never overruled by a MakerNote the program left behind,
    /// which may no longer describe the picture.
    ///
    /// A Canon raw file, or a DNG made from one, is the exception. Its Exif tags say
    /// "uncalibrated" for Adobe RGB, and no index in the file names it. Canon's
    /// MakerNote does, and is read there.
    ///
    /// `None` when:
    ///
    /// - the file records no ColorSpace, neither in its Exif tags nor in a
    ///   Nikon MakerNote;
    /// - Exif's ColorSpace is neither 1, sRGB, nor 65535, "uncalibrated",
    ///   such as 2, which Exif does not define;
    /// - Exif's is "uncalibrated", and there is no Interoperability IFD, or
    ///   its index is missing or is not `R03`, Adobe RGB's, and it is no Canon raw
    ///   file whose MakerNote says Adobe RGB. One shot in HDR PQ says neither;
    /// - Exif's is missing, and Nikon's code is neither 1, sRGB, nor 2,
    ///   Adobe RGB, such as 4, BT.2100;
    /// - the ColorSpace read, Exif's where the file holds one, else Nikon's,
    ///   is not one SHORT.
    #[must_use]
    pub fn color_space(&self) -> Option<ColorSpace> {
        self.color_space
    }

    /// How the camera focused: by hand, or in which autofocus mode, such
    /// as [`Continuous`](FocusMode::Continuous); [`FocusMode`] says which
    /// of a maker's settings gives each.
    ///
    /// Read from the MakerNote:
    ///
    /// - Nikon's FocusMode text, without its padding, looked up whole:
    ///   `MANUAL`, `AF-S`, `AF-C`, `AF-A` and `AF-F`;
    /// - Sony's FocusMode code: 0 manual focus, 2 AF-S, 3 AF-C, 4 AF-A,
    ///   6 DMF and 7 AF-D, continuous AF with a depth map assisting;
    /// - Canon's CameraSettings: 0, 4 and 256 single, 1, 5 and 257 continuous, 2 and
    ///   258 automatic, 3 and 6 manual focus, and 519 full-time AF.
    ///
    /// `None` when:
    ///
    /// - the file records no focus mode, as the Coolpix JPEGs whose
    ///   MakerNote has the short header do, and the Sony A-mount DSLRs,
    ///   the first NEX and SLT bodies, the RX100 and the SR2 and SRF files;
    /// - it records a text outside the list above, or a code the
    ///   documentation does not give, such as Sony's 1 or 5;
    /// - it records a mode that no variant names, Canon's pan focus or movie snap
    ///   focus;
    /// - the tag has another type or count than the maker writes.
    ///
    /// What each maker's files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings)
    /// and
    /// [Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, FocusMode};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// match file.metadata().camera_settings().focus_mode() {
    ///     Some(FocusMode::Manual) => println!("focused by hand"),
    ///     Some(mode) => println!("focus: {mode}"),
    ///     None => println!("no focus mode recorded"),
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn focus_mode(&self) -> Option<FocusMode> {
        self.focus_mode
    }

    /// How the camera chose its autofocus points, the AF-area mode, such
    /// as [`Auto`](FocusAreaMode::Auto).
    ///
    /// It is a setting: it is given whatever the focus mode, manual focus
    /// included, and whether or not the file gives
    /// [focus points](crate::Metadata::focus_points). A viewer labels the
    /// points with it, or shows it beside the other settings.
    ///
    /// Read from the MakerNote:
    ///
    /// - Nikon's AFInfo2, at the versions whose layout raw-files reads,
    ///   the Nikon 1 bodies' included, by the code and the detection
    ///   method the record names, in the version's list of codes;
    /// - on the Nikon bodies without AFInfo2, from the D1 to the D80 and
    ///   the Coolpix bodies, AFInfo's first byte;
    /// - Sony's AFAreaModeSetting, by the codes of the body's family,
    ///   which the Model gives: the SLT bodies, the ILCA bodies, or every
    ///   other body, the E-mount bodies and compacts among them;
    /// - Canon's AFInfo2, or AFInfo3 on some EOS M bodies and PowerShots.
    ///
    /// `None` when:
    ///
    /// - the file records no AF-area mode, as the Sony A-mount DSLRs, the
    ///   first NEX and SLT bodies and the SR2 and SRF files do;
    /// - it records a code that no variant names, such as Nikon's face
    ///   priority in a DSLR's live view, or a code that its list does not
    ///   hold;
    /// - Nikon's AFInfo2 records hybrid detection at a version from 0100 to
    ///   0301 with a DSLR code, from 0 to 18, which no list gives for that
    ///   method, or a detection method the documentation does not name
    ///   (byte 4 above 2) at those versions;
    /// - AFInfo2 is of a version whose layout raw-files does not read, is
    ///   shorter than its layout, or has another type than Nikon writes;
    /// - a Sony file has no Model, which gives the body's family;
    /// - a Canon file was shot in manual focus, where most bodies record no mode, or
    ///   with face detection alone, or is of a body older than AFInfo2.
    ///
    /// The codes named are in the notes on
    /// [Nikon's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#86-focus-point),
    /// [Sony's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings)
    /// and
    /// [Canon's settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#10-the-settings).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let settings = file.metadata().camera_settings();
    /// if let Some(mode) = settings.focus_area_mode() {
    ///     println!("AF-area mode: {mode}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn focus_area_mode(&self) -> Option<FocusAreaMode> {
        self.focus_area_mode
    }

    /// AF fine-tune: whether the photographer's correction of where the
    /// autofocus lands was on, and its value when it was; [`AfFineTune`]
    /// says what each holds.
    ///
    /// Read from Nikon's MakerNote, its AFTune: four bytes, whether it is
    /// on, the saved lens's index, the value, and the value at a zoom's
    /// long end, which is given when the first byte says the fine-tune is
    /// on for a zoom. The saved lens's index is not given.
    ///
    /// Read from Canon's MakerNote too, its AFMicroAdj, where it is on for one amount
    /// for all lenses or an amount for each lens. The amount is given when it is a
    /// whole number of steps. The record does not say which end of a zoom it is for.
    ///
    /// `None` when:
    ///
    /// - the file records no AF fine-tune, as every Sony file does: the
    ///   E-mount bodies record their AF micro adjustment only in
    ///   enciphered blocks, and the A-mount bodies in a plain block whose
    ///   layout raw-files does not read;
    /// - the first byte is a code the documentation does not name;
    /// - AFTune has another type or count than Nikon writes;
    /// - Canon's record holds a code that nothing names, as the EOS 7D's does.
    ///
    /// What the files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(fine_tune) = file.metadata().camera_settings().af_fine_tune() {
    ///     match fine_tune.value() {
    ///         Some(value) => println!("AF fine-tune: {value:+}"),
    ///         None => println!("AF fine-tune: off"),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn af_fine_tune(&self) -> Option<AfFineTune> {
        self.af_fine_tune
    }

    /// Whether the camera's image stabilization was on, and its mode when
    /// the file records one; [`Stabilization`] says what each holds.
    ///
    /// Read from the MakerNote:
    ///
    /// - Nikon's VRInfo, at its versions 0100, 0101 and 0200, each of the
    ///   length the published documentation gives: its fifth byte says on
    ///   or off, and its seventh byte the mode, read only when on, in the
    ///   version's list of codes. Nikon calls it vibration reduction (VR);
    /// - Sony's ImageStabilization, 1 on and 0 off; no plain Sony tag
    ///   records a mode;
    /// - Canon's CameraSettings, on or off. Canon's modes, such as the one that
    ///   stabilizes only while shooting, have no name here and give none.
    ///
    /// Which kind of stabilization it was, in the lens, in the body or
    /// both, is not given.
    ///
    /// `None` when:
    ///
    /// - the file records none, as Nikon's Coolpix bodies but the Coolpix
    ///   A, its DSLRs from the D1 to the D200, and Sony's SR2 and SRF files
    ///   do;
    /// - Nikon's fifth byte is neither 1 nor 2, as some files hold 0, or
    ///   Sony's value is neither 0 nor 1, as its documented 4294967295,
    ///   "n/a", or Canon's is 65535, as on most of its DSLRs;
    /// - VRInfo is of a version no measured file holds, or of another
    ///   length than its version's, or the tag has another type or count
    ///   than the maker writes.
    ///
    /// What each maker's files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings)
    /// and
    /// [Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(stabilization) = file.metadata().camera_settings().stabilization() {
    ///     match (stabilization.is_on(), stabilization.mode()) {
    ///         (true, Some(mode)) => println!("stabilization: {mode}"),
    ///         (true, None) => println!("stabilization: on"),
    ///         (false, _) => println!("stabilization: off"),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn stabilization(&self) -> Option<Stabilization> {
        self.stabilization
    }

    /// Whether auto ISO was on: `Some(true)` when the camera chose the ISO,
    /// `Some(false)` when the photographer set it.
    ///
    /// The ISO the camera took the picture at is
    /// [`Exposure::iso`](crate::Exposure::iso), whichever chose it.
    ///
    /// Read from the MakerNote:
    ///
    /// - bit 5 of Nikon's ShootingMode, which every Nikon DSLR checked but
    ///   the D1 bodies, the D100 and the D2H records as one SHORT, as do
    ///   the Nikon 1 and Z bodies and the Coolpix A;
    /// - on Nikon's other Coolpix bodies, which record no ShootingMode,
    ///   the text of ISOSelection, `AUTO` or `MANUAL`;
    /// - Sony's ISO setting, in a block Sony enciphers, at the place the
    ///   block's version gives, on the versions whose files check that
    ///   place, and on the 17 bodies whose measured files write one of
    ///   them, the ILCE-7S, ILCE-7M2, ILCE-7M3 and ILCE-6700 among them.
    ///   Another body gives `None`, whatever its version. A set ISO
    ///   reads as off only where it agrees with the file's Exif ISO, and
    ///   auto ISO as on where the Exif ISO lies between the bounds the
    ///   photographer gave it, or, in the auto and scene modes, which
    ///   record no bounds, where Sony's ExposureMode names a mode in which
    ///   the camera chooses the ISO, such as Intelligent Auto or a scene
    ///   of Scene Selection;
    /// - Canon's CameraSettings, its number 16: on for 15, auto, and 14, auto high, and
    ///   off for an ISO that the photographer set. Compacts and some EOS M bodies record
    ///   a set ISO. Another EOS body gives `Some(true)` or `None`
    ///   ([the notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#auto-iso)).
    ///
    /// `None` when:
    ///
    /// - the file is a D70's, whose bit 5 has another meaning;
    /// - ISOSelection holds any other text, or is not a text;
    /// - ShootingMode is not one SHORT and the file records no
    ///   ISOSelection, as on the D1 bodies, the D100 and the D2H, which
    ///   write ShootingMode as one BYTE, which is not read;
    /// - a Sony file records no Model, or holds no such block, or one too
    ///   short for the setting's place, or of a version not listed for the
    ///   body, or one that does not check: its set ISO disagrees with
    ///   Exif's, Exif records none, or 0, auto ISO's bounds do not hold
    ///   Exif's ISO, or auto ISO has one bound only, or none in a file
    ///   whose ExposureMode is missing, is not one SHORT, is a program,
    ///   priority or manual mode, or is a mode the guides of these bodies
    ///   do not name, such as Beach or Snow;
    /// - the file is of an older Sony body, a DSLR, one of the first SLT
    ///   bodies or the NEX-3, NEX-5 or NEX-C3, which record the ISO
    ///   setting in a plain block whose layout raw-files does not read;
    /// - a Canon file holds any other code. Many EOS bodies write 32767, which no
    ///   documentation explains. It may mean a set ISO, but no file shows what most of
    ///   them write when auto ISO is on.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let metadata = file.metadata();
    /// if let Some(iso) = metadata.exposure().iso() {
    ///     match metadata.camera_settings().auto_iso() {
    ///         Some(true) => println!("ISO {iso}, chosen by the camera"),
    ///         _ => println!("ISO {iso}"),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn auto_iso(&self) -> Option<bool> {
        self.auto_iso
    }

    /// The photographer's fine-tuning of the camera's metering, in EV, as
    /// the file records it: a fraction with the numerator and denominator
    /// it stored, such as `-3/6`, half a stop under, which
    /// [`display_ev`](SignedRational::display_ev) prints as `-0.5 EV`. A
    /// recorded zero, such as `0/6`, is a fine-tuning of zero.
    ///
    /// It shifts every exposure the camera meters, unlike the exposure
    /// compensation of one shot,
    /// [`Exposure::exposure_bias`](crate::Exposure::exposure_bias).
    ///
    /// Read from the MakerNote:
    ///
    /// - Nikon's ExposureTuning, three bytes, a signed count, a factor and
    ///   a divisor, read as the count times the factor over the divisor:
    ///   `fd 01 06` is `-3/6`. The D600's manual sets the fine-tuning in
    ///   steps of 1/6 EV, and every file holds 1 and 6 after the count;
    /// - Sony's ExposureStandardAdjustment, one SRATIONAL, `0/6` on every
    ///   file checked.
    ///
    /// `None` when:
    ///
    /// - the file records none, as the Coolpix and Nikon 1 bodies, the
    ///   oldest Nikon DSLRs and the D40 to the D80, and many Sony bodies
    ///   older than the ILCE-9, the ILCE-7M2 among them, do;
    /// - the denominator is zero;
    /// - Nikon's factor is zero, which no file holds;
    /// - the tag has another type or count than the maker writes: some
    ///   JPEGs that a program made from a NEF file store Nikon's with four
    ///   bytes.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(fine_tune) = file.metadata().camera_settings().exposure_fine_tune() {
    ///     if fine_tune.numerator != 0 {
    ///         println!("metering fine-tuned by {}", fine_tune.display_ev());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn exposure_fine_tune(&self) -> Option<SignedRational> {
        self.exposure_fine_tune
    }

    /// How the shutter was released for the picture: one frame for each
    /// press, a burst, by the self-timer or by a remote, such as
    /// [`Continuous`](ReleaseMode::Continuous); [`ReleaseMode`] says which
    /// of a maker's settings gives each.
    ///
    /// Read from the MakerNote:
    ///
    /// - Nikon's ShootingMode, a value of bits: bit 0 continuous, bit 3
    ///   the self-timer, bit 7 an infrared remote, and none of the three a
    ///   single frame;
    /// - Sony's ReleaseMode code: 0 a single frame, 2 continuous;
    /// - Canon's CameraSettings, its drive mode, or the self-timer where it holds a
    ///   time. It records no remote.
    ///
    /// `None` when:
    ///
    /// - the file records no release mode, as the Coolpix bodies but the
    ///   Coolpix A and the oldest Sony bodies do;
    /// - Nikon's ShootingMode sets two of bits 0, 3 and 7, which no file
    ///   does, or bit 11, pre-capture, a burst that begins before the
    ///   shutter button is pressed all the way, which no file does either;
    /// - Sony's code records a bracketed series, which does not say
    ///   whether the frames were shot one at a time or as a burst, or is a
    ///   code the documentation does not give;
    /// - Canon's drive mode is a movie, or a code the documentation does not give, or
    ///   is a burst beside a self-timer;
    /// - the tag has another type or count than the maker writes, as
    ///   Nikon's D1 bodies, D100 and D2H, which write ShootingMode as one
    ///   BYTE, do.
    ///
    /// Sony records the self-timer and the remote only in blocks raw-files
    /// does not read, and whether a self-timer release writes 0 is not
    /// known: a Sony file gives [`Single`](ReleaseMode::Single) or
    /// [`Continuous`](ReleaseMode::Continuous) alone.
    ///
    /// What each maker's files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings)
    /// and
    /// [Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, ReleaseMode};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if file.metadata().camera_settings().release_mode() == Some(ReleaseMode::Continuous) {
    ///     println!("one frame of a burst");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn release_mode(&self) -> Option<ReleaseMode> {
        self.release_mode
    }

    /// Whether the picture is one of a bracketed series, and of which kind:
    /// [`Off`](Bracketing::Off) when it is not, or the setting the series
    /// varied, such as [`Exposure`](Bracketing::Exposure); [`Bracketing`]
    /// says which of a maker's settings gives each.
    ///
    /// Read from the MakerNote where it records the bracketing:
    ///
    /// - Nikon's ShootingMode, a value of bits: bit 4 exposure, bit 6
    ///   white balance and bit 8 Active D-Lighting bracketing, and none of
    ///   the three [`Off`](Bracketing::Off);
    /// - Sony's ReleaseMode code: 6 white balance and 8 DRO bracketing,
    ///   and 0 and 2, a single frame and continuous release,
    ///   [`Off`](Bracketing::Off);
    /// - Canon's ShotInfo for exposure and FileInfo for white balance bracketing.
    ///   It is [`Off`](Bracketing::Off) where every record of a kind of bracketing
    ///   says so.
    ///
    /// Where the MakerNote gives none, Exif's ExposureMode 2, auto
    /// bracket, gives [`Exposure`](Bracketing::Exposure); Exif records no
    /// other bracketing, so its other codes give none.
    ///
    /// The MakerNote gives no value, and Exif's stands, when:
    ///
    /// - Nikon's ShootingMode sets two of bits 4, 6 and 8, which no file
    ///   does;
    /// - Sony's code is 5, which ExifTool's documentation names exposure
    ///   bracketing but files contradict: the ILCE-7RM3 writes it on
    ///   pixel-shift frames too, while the RX100M3 and RX100M6 write it
    ///   with Exif's auto bracket, and so give
    ///   [`Exposure`](Bracketing::Exposure);
    /// - a Canon file has no FileInfo, as those of the oldest bodies and of many
    ///   compacts, and exposure bracketing was off: white balance bracketing would
    ///   not show. Focus bracketing, which no variant names, gives none either;
    /// - the tag has another type or count than its maker writes.
    ///
    /// `None` when neither the MakerNote nor Exif gives one.
    ///
    /// Nikon's bits 6 and 8 are named from the documentation, with the rest
    /// of their list, though no measured file holds either; the notes say
    /// which codes files hold.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{Bracketing, CameraFile};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.arw")?;
    /// match file.metadata().camera_settings().bracketing() {
    ///     Some(Bracketing::Off) | None => {}
    ///     Some(kind) => println!("one of a series: {kind}"),
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn bracketing(&self) -> Option<Bracketing> {
        self.bracketing
    }

    /// Whether the camera merged several exposures into this picture, with how
    /// it blended them and how many there were ([`MultipleExposure`]).
    ///
    /// Read from Canon's MakerNote, from MultiExp (0x4021), in a raw file
    /// and a JPEG alike. Its number 1 is 0 off, and 1 and 2 on, which the
    /// documentation tells apart as on and on for RAW. Where it is on,
    /// number 2 is the [`blend_mode`](MultipleExposure::blend_mode) and number 3
    /// the [`exposure_count`](MultipleExposure::exposure_count).
    ///
    /// `None` when:
    ///
    /// - the file does not record it, as those of many Canon bodies;
    /// - number 1 is any other;
    /// - another maker's camera wrote the file. Nikon's record one too, which
    ///   raw-files does not read.
    ///
    /// What files record is in the [CR3
    /// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    #[must_use]
    pub fn multiple_exposure(&self) -> Option<MultipleExposure> {
        self.multiple_exposure
    }

    /// Whether daylight saving time was on in the camera's clock:
    /// `Some(true)` when on, `Some(false)` when off.
    ///
    /// It is a setting of the clock, as the time zone is. Where the
    /// capture time's offset from UTC comes from the clock's time zone, on
    /// the Nikon and Canon bodies that record no Exif offset, the offset already
    /// includes the daylight hour
    /// ([`Metadata::capture_time`](crate::Metadata::capture_time)).
    ///
    /// Read from Nikon's MakerNote, the third byte of its WorldTime, 0 off
    /// and 1 on, which the D300 and every later body checked record, and
    /// the Coolpix A; and from Canon's, the minutes that its TimeInfo adds, 0 off and
    /// 60 on.
    ///
    /// `None` when:
    ///
    /// - the byte, or Canon's number, holds any other value;
    /// - the file records no WorldTime, as the older Nikon bodies and the
    ///   other Coolpix bodies do, or no TimeInfo, as Canon's older bodies;
    /// - WorldTime has another type or count than Nikon writes;
    /// - the file is a Sony body's, since Sony records no such setting in
    ///   a plain tag.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if file.metadata().camera_settings().daylight_saving_time() == Some(true) {
    ///     println!("the clock was on daylight saving time");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn daylight_saving_time(&self) -> Option<bool> {
        self.daylight_saving_time
    }

    /// How many bits each sample of the raw data holds, as the file records
    /// it, such as 12 or 14.
    ///
    /// Read from the BitsPerSample of the raw data, in the IFD that gives
    /// [`Metadata::raw_size`](crate::Metadata::raw_size), when it is one
    /// SHORT above zero. A DNG's holds one for each sample of a pixel, and
    /// gives their depth when they are all the same. It is the depth the file records, which is not
    /// always the depth of the stored samples: a lossy curve may store
    /// fewer bits. Nor does it say what the bits are: those of a few DNG files
    /// are floating-point numbers. The DSLR-A100's file has no such IFD, and records the
    /// depth in a block of its own. Nor has a CR2 the tag. Its depth is the one that the
    /// header of its lossless JPEG gives: 12 or 14, and 15 for a small raw.
    ///
    /// `None` when:
    ///
    /// - the file holds no raw data, as a JPEG;
    /// - it is a CR3. The byte that may give the depth is 14 on every measured file,
    ///   which cannot confirm what it means;
    /// - BitsPerSample holds several values, as Sony's medium and small
    ///   raws in YCbCr do, which record three, one a sample, or in a DNG
    ///   values that differ;
    /// - it is missing, is zero or has another type than SHORT;
    /// - a CR2 has no [`Metadata::raw_size`](crate::Metadata::raw_size), or its raw data
    ///   has no header of a lossless JPEG.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(bits) = file.metadata().camera_settings().raw_bit_depth() {
    ///     println!("{bits}-bit raw");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn raw_bit_depth(&self) -> Option<u32> {
        self.raw_bit_depth
    }

    /// How the raw data is compressed, such as
    /// [`Lossless`](RawCompression::Lossless); [`RawCompression`] says
    /// which of a maker's codes gives each.
    ///
    /// Read from the Compression of the raw data, in the IFD that gives
    /// [`Metadata::raw_size`](crate::Metadata::raw_size). It is one SHORT, or
    /// one LONG as the Coolpix A1000 writes it:
    ///
    /// - 1, uncompressed by TIFF 6.0, whatever the maker;
    /// - on a Nikon file, 34713, Nikon's compressed form, refined by its
    ///   MakerNote's NEFCompression or, on the Z bodies that record none,
    ///   by the code at byte 10 of its tag 0x0051;
    /// - on a Sony file, 7, lossless; 32766, lossy, the ILCE-7M5's compressed
    ///   raws; and 32767, which three layouts share:
    ///   - lossless where SonyRawFileType is 3, as on the DSLR-A200 to A390;
    ///   - lossy where the data is one strip of one byte a pixel, Sony's
    ///     compressed raw;
    ///   - uncompressed where it is one strip of 1.5 bytes a pixel, the packed
    ///     12-bit samples of the DSLR-A850 and A900;
    /// - on a DNG, 7, JPEG, lossless or lossy as the frame header of its first
    ///   stream says; 8, Deflate, which is lossless; and 34892, JPEG with loss.
    ///
    /// The DSLR-A100's file has no such IFD, and no tag that names a
    /// compression. It gives lossless where the file's block describes the raw
    /// data, since that data has one coding, which loses nothing.
    ///
    /// Nor has a CR3 such an IFD. The box of its full-size raw image says how many
    /// wavelet levels the compression has: none is lossless, Canon's RAW, and three
    /// are lossy, its C-RAW.
    ///
    /// A CR2's raw data is a lossless JPEG, and gives lossless where the header of that
    /// JPEG says so.
    ///
    /// `None` when:
    ///
    /// - the file is a JPEG, which holds no raw data;
    /// - Nikon's code is 8, which names a small raw, a size and not a
    ///   compression, or one the documentation does not give, or Nikon's
    ///   34713 comes without a code to refine it, as when a Z body's tag
    ///   0x0051 is not UNDEFINED or does not hold the 24 bytes every
    ///   measured file holds;
    /// - Sony's 32767 comes without a SonyRawFileType of 3, and with data of
    ///   any other size or in more than one strip;
    /// - a DNG's code is 52546, JPEG XL, which codes with loss or without, or 9,
    ///   the VC-5 of GoPro's GPR files, whose tags do not say whether it lost
    ///   anything, or its JPEG has no frame header that can be read;
    /// - the Compression is another code, or another type or count, or the
    ///   maker's MakerNote cannot be read;
    /// - a CR3 has another number of wavelet levels, or no
    ///   [`Metadata::raw_size`](crate::Metadata::raw_size);
    /// - a CR2 has no such size, or its raw data has no header of a lossless JPEG.
    ///
    /// What each maker's files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings)
    /// and
    /// [Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings),
    /// and on
    /// [how DNG files store their raw data](https://github.com/kuolas/raw-files/blob/master/docs/formats/dng/raw-data.md#1-the-layouts).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, RawCompression};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// match file.metadata().camera_settings().raw_compression() {
    ///     Some(RawCompression::Uncompressed) => println!("uncompressed raw"),
    ///     Some(compression) => println!("raw: {compression}"),
    ///     None => println!("no raw compression recorded"),
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn raw_compression(&self) -> Option<RawCompression> {
        self.raw_compression
    }

    /// Whether Canon's Dual Pixel RAW was on: `Some(true)` when the raw
    /// file has a second raw image from one half of each pixel, for
    /// Canon's software to correct the focus or the viewpoint by a little.
    ///
    /// Read from Canon's MakerNote, from LightingOpt (0x4018), number 11,
    /// in a raw file and a JPEG alike: 0 off and 1 on. It is on in the 16
    /// public CR3 files and the one public CR2 file that have such an image, and in
    /// no other.
    ///
    /// In a CR2 that image is the second of
    /// [`CameraFile::raw_frames`](crate::CameraFile::raw_frames). A CR3's is not listed
    /// there.
    ///
    /// `None` when the file does not record it, as those of older bodies
    /// and of every other maker, or the number is any other.
    ///
    /// What files record is in the [CR3
    /// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    #[must_use]
    pub fn dual_pixel_raw(&self) -> Option<bool> {
        self.dual_pixel_raw
    }

    /// The quality step of the JPEG the camera wrote, such as
    /// [`Fine`](JpegQuality::Fine), in its maker's own words; on a Sony raw
    /// file shot with a JPEG beside it, the step of that JPEG.
    ///
    /// Read from the MakerNote:
    ///
    /// - in a Nikon JPEG, its Quality text: `FINE`, `NORMAL` and `BASIC`;
    /// - in a Sony file, the first of three tags that names a step: the
    ///   second value of its tag 0x202E, which the ILCE-7RM3, the RX100M6
    ///   and later bodies write, in raw files too; in a JPEG, its tag
    ///   0x0102; and its JPEGQuality;
    /// - in a Canon JPEG, number 3 of its CameraSettings: economy, normal, fine and
    ///   superfine.
    ///
    /// `None` when:
    ///
    /// - the file is a TIFF picture, which holds no JPEG the camera wrote,
    ///   whatever its MakerNote records;
    /// - the file is a Nikon raw file, or a Nikon JPEG whose Quality says
    ///   `RAW`, one that a program made from a raw file;
    /// - the file is a Canon raw file, or a DNG made from one. Most that were shot with
    ///   a JPEG beside them do not name its quality;
    /// - Sony's 0x0102, or in a raw file its 0x202E, says the camera wrote
    ///   the raw file alone, so that JPEGQuality is not read;
    /// - the file records none of these tags. The ILCE-7M2 records its
    ///   JPEG quality in no plain tag the documentation names, so its
    ///   files give `None`;
    /// - the tag holds a text or a code the documentation does not give.
    ///
    /// What each maker's files record is in the notes on
    /// [Nikon's capture settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#810-more-capture-settings),
    /// [Sony's](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#910-more-capture-settings)
    /// and
    /// [Canon's](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#the-jpeg-quality).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// if let Some(quality) = file.metadata().camera_settings().jpeg_quality() {
    ///     println!("JPEG quality: {quality}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn jpeg_quality(&self) -> Option<JpegQuality> {
        self.jpeg_quality
    }

    /// How Nikon's JPEG compression was set: for a file size kept even, or
    /// for the best quality the picture allows, which the Z bodies mark
    /// with a star.
    ///
    /// Read from the MakerNote of a Nikon JPEG, its JPGCompression, one
    /// SHORT: 1 size priority and 3 optimal quality.
    ///
    /// `None` when:
    ///
    /// - the code is any other, such as 0, which the JPEGs a program made
    ///   from a raw file hold;
    /// - JPGCompression is not one SHORT;
    /// - the file is a Nikon raw file, which gives no JPEG quality either:
    ///   every one checked holds 0;
    /// - the file is a TIFF picture, which holds no JPEG the camera wrote,
    ///   whatever its MakerNote records;
    /// - the file is of any other maker, since only Nikon records it.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, JpegCompression};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// let settings = file.metadata().camera_settings();
    /// if settings.jpeg_compression() == Some(JpegCompression::OptimalQuality) {
    ///     println!("JPEG compressed for quality");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn jpeg_compression(&self) -> Option<JpegCompression> {
        self.jpeg_compression
    }

    /// The direction of the contrast processing the camera applied, as
    /// Exif records it: [`Normal`](Contrast::Normal),
    /// [`Soft`](Contrast::Soft) or [`Hard`](Contrast::Hard).
    ///
    /// It gives a direction only. A maker's finer value, such as the steps
    /// of a Nikon Picture Control's contrast, is part of the maker's picture
    /// style ([`picture_style`](Self::picture_style)).
    ///
    /// Read from Exif's Contrast, one SHORT: 0 normal, 1 soft and 2 hard,
    /// for every maker, in a raw file and a JPEG alike. No MakerNote fills
    /// it.
    ///
    /// `None` when:
    ///
    /// - the file records none, as Sony's DSC-F828 does;
    /// - the code is one Exif reserves, 3 or above;
    /// - the tag is not one SHORT.
    ///
    /// What files record is in the notes on
    /// [the Exif segment](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, Contrast};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// match file.metadata().camera_settings().contrast() {
    ///     Some(Contrast::Normal) | None => {}
    ///     Some(contrast) => println!("contrast: {contrast}"),
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn contrast(&self) -> Option<Contrast> {
        self.contrast
    }

    /// The direction of the saturation processing the camera applied, as
    /// Exif records it: [`Normal`](Saturation::Normal),
    /// [`Low`](Saturation::Low) or [`High`](Saturation::High).
    ///
    /// It gives a direction only. A maker's finer value, such as the steps
    /// of a Nikon Picture Control's saturation, is part of the maker's
    /// picture style ([`picture_style`](Self::picture_style)).
    ///
    /// Read from Exif's Saturation, one SHORT: 0 normal, 1 low saturation
    /// and 2 high saturation, for every maker, in a raw file and a JPEG
    /// alike. No MakerNote fills it.
    ///
    /// `None` when:
    ///
    /// - the file records none, as Sony's DSC-F828 does;
    /// - the code is one Exif reserves, 3 or above;
    /// - the tag is not one SHORT.
    ///
    /// What files record is in the notes on
    /// [the Exif segment](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, Saturation};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// if file.metadata().camera_settings().saturation() == Some(Saturation::High) {
    ///     println!("colors heightened in the camera");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn saturation(&self) -> Option<Saturation> {
        self.saturation
    }

    /// The direction of the sharpening the camera applied, as Exif
    /// records it: [`Normal`](Sharpness::Normal),
    /// [`Soft`](Sharpness::Soft) or [`Hard`](Sharpness::Hard).
    ///
    /// It gives a direction only. A maker's finer value, such as the steps
    /// of a Nikon Picture Control's sharpening, is part of the maker's
    /// picture style ([`picture_style`](Self::picture_style)).
    ///
    /// Read from Exif's Sharpness, one SHORT: 0 normal, 1 soft and 2 hard,
    /// for every maker, in a raw file and a JPEG alike. No MakerNote fills
    /// it.
    ///
    /// `None` when:
    ///
    /// - the file records none, as Sony's DSC-F828 does;
    /// - the code is one Exif reserves, 3 or above;
    /// - the tag is not one SHORT.
    ///
    /// What files record is in the notes on
    /// [the Exif segment](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(sharpness) = file.metadata().camera_settings().sharpness() {
    ///     println!("sharpness: {sharpness}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn sharpness(&self) -> Option<Sharpness> {
        self.sharpness
    }

    /// The type of scene the camera was set for, as Exif records it, such
    /// as [`Landscape`](SceneCaptureType::Landscape).
    /// [`Standard`](SceneCaptureType::Standard) is a type the camera
    /// recorded, not the absence of one.
    ///
    /// Exif says it may also record the mode the picture was shot in. On
    /// the Nikon files measured it follows the Picture Control more than
    /// the mode: files shot in a program mode under the Landscape and
    /// Portrait controls record landscape and portrait.
    ///
    /// Read from Exif's SceneCaptureType, one SHORT: 0 standard, 1
    /// landscape, 2 portrait and 3 night scene, for every maker, in a raw
    /// file and a JPEG alike. No MakerNote fills it.
    ///
    /// `None` when:
    ///
    /// - the file records none;
    /// - the code is one Exif reserves, 4 or above, as some phones write:
    ///   4, 5, 6 and 64 are on phones' JPEGs measured;
    /// - the tag is not one SHORT.
    ///
    /// What files record is in the notes on
    /// [the Exif segment](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, SceneCaptureType};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// match file.metadata().camera_settings().scene_capture_type() {
    ///     Some(SceneCaptureType::Standard) | None => {}
    ///     Some(scene) => println!("scene: {scene}"),
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn scene_capture_type(&self) -> Option<SceneCaptureType> {
        self.scene_capture_type
    }

    /// Whether the camera processed the picture in a special way, as Exif
    /// records it: `Some(true)` for its custom process, `Some(false)` for
    /// its normal process.
    ///
    /// Exif means it to mark processing aimed at the picture's output: a
    /// reader that finds it is expected not to apply processing of its
    /// own. Bodies set it for different things. Every Nikon Z 9 file
    /// measured is marked, for a reason not known, while the D3200 and
    /// D7200 mark only the files whose long exposure noise reduction ran.
    ///
    /// Read from Exif's CustomRendered, one SHORT: 0 normal process and 1
    /// custom process, for every maker, in a raw file and a JPEG alike. No
    /// MakerNote fills it.
    ///
    /// `None` when:
    ///
    /// - the file records none;
    /// - the code is one Exif reserves, 2 or above, as some phones write:
    ///   3 and 4 are on phones' JPEGs measured;
    /// - the tag is not one SHORT.
    ///
    /// What files record is in the notes on
    /// [the Exif segment](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// if file.metadata().camera_settings().custom_rendered() == Some(true) {
    ///     println!("processed in a custom way");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn custom_rendered(&self) -> Option<bool> {
        self.custom_rendered
    }

    /// The degree of overall gain adjustment the camera applied, as Exif
    /// records it, such as [`LowGainUp`](GainControl::LowGainUp), or
    /// [`NoAdjustment`](GainControl::NoAdjustment), whose name is Exif's
    /// "None".
    ///
    /// Read from Exif's GainControl, one SHORT: 0 none, 1 low gain up, 2
    /// high gain up, 3 low gain down and 4 high gain down, for every maker,
    /// in a raw file and a JPEG alike. No MakerNote fills it. In practice
    /// Nikon bodies write it; nearly every Sony file measured records
    /// none.
    ///
    /// `None` when:
    ///
    /// - the file records none;
    /// - the code is one Exif reserves, 5 or above;
    /// - the tag is not one SHORT.
    ///
    /// What files record is in the notes on
    /// [the Exif segment](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, GainControl};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// match file.metadata().camera_settings().gain_control() {
    ///     Some(GainControl::NoAdjustment) | None => {}
    ///     Some(gain) => println!("gain control: {gain}"),
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn gain_control(&self) -> Option<GainControl> {
        self.gain_control
    }

    /// The picture style the camera processed the picture in, under its
    /// maker's own name: Nikon's [`PictureControl`](crate::PictureControl),
    /// Sony's [`SonyPictureStyle`](crate::SonyPictureStyle), a Creative Style
    /// or a Creative Look, or Canon's
    /// [`CanonPictureStyle`](crate::CanonPictureStyle), with its name and its
    /// values ([`PictureStyle`]).
    ///
    /// Read from the maker's MakerNote, in a raw file and a JPEG alike:
    ///
    /// - Nikon's from the record PictureControlData (0x0023), or from the
    ///   same record under 0x00BD, which the Coolpix bodies write, where a
    ///   file holds no 0x0023. The record is read at the versions and
    ///   lengths that measured files hold: 0100, of 58 bytes; 0200, of 68;
    ///   0300, 0301, 0302 and 0310, of 108.
    /// - Sony's from CreativeStyle's name (0xB020) and the contrast,
    ///   saturation and sharpness beside it (0x2004 to 0x2006). It is a
    ///   Creative Look when the file also records any of the look's five
    ///   further values (0x2032 to 0x2036), and a Creative Style
    ///   otherwise.
    /// - Canon's from the code of ProcessingInfo (0x00A0), number 10, with
    ///   the values that four records hold
    ///   ([`CanonPictureStyle`](crate::CanonPictureStyle)): 129 to 136 the
    ///   camera's eight styles, 33 to 35 the photographer's three, and 65 to
    ///   67 the documentation's PC 1 to PC 3.
    ///
    /// `None` when:
    ///
    /// - the file records no picture style, as every file of another
    ///   maker does, five of Sony's oldest bodies, such as the DSC-F828, and
    ///   many of Canon's compacts;
    /// - Nikon's record is of another version, or of another length than
    ///   its version's: no measured file shows which layout it takes;
    /// - Nikon's record is not of type UNDEFINED;
    /// - none of Sony's four tags gives a value;
    /// - Canon's code is any other, such as those that bodies from before
    ///   Picture Styles write.
    ///
    /// What files record is in the NEF notes on
    /// [the Picture Control](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
    /// the ARW notes on
    /// [the Creative Style](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the CR3 notes on
    /// [the Picture Style](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, PictureStyle};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(style) = file.metadata().camera_settings().picture_style() {
    ///     let name = style.name().unwrap_or("unnamed");
    ///     println!("{}: {name}", style.setting_name());
    ///     if let PictureStyle::Nikon(control) = style {
    ///         println!("sharpening: {:?}", control.sharpening());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn picture_style(&self) -> Option<&PictureStyle> {
        self.picture_style.as_ref()
    }

    /// Canon's Clarity, a setting of its own beside the Picture Style,
    /// from -4 to 4: how much contrast the camera gave the edges in the
    /// picture, softer below 0 and sharper above. A Nikon file's clarity
    /// is a part of its Picture Control,
    /// [`PictureControl::clarity`](crate::PictureControl::clarity).
    ///
    /// Read from Canon's MakerNote, from CameraSettings (0x0001), number
    /// 51, on the 13 models whose manual has the setting, from the EOS-1D
    /// X Mark III on. Every measured file of them holds 0. Two PowerShots hold
    /// 1, and the guide of one has no such setting.
    ///
    /// `None` when the model is another, so for every other maker, or the
    /// file marks it not recorded.
    ///
    /// What files record is in the [CR3
    /// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    #[must_use]
    pub fn clarity(&self) -> Option<i32> {
        self.clarity
    }

    /// How the camera optimized the picture's dynamic range, keeping
    /// detail in its highlights and shadows, under its maker's own name:
    /// Nikon's [`ActiveDLighting`](crate::ActiveDLighting), Sony's
    /// [`DRangeOptimizer`](crate::DRangeOptimizer) or Canon's
    /// [`AutoLightingOptimizer`](crate::AutoLightingOptimizer)
    /// ([`DynamicRangeOptimization`]).
    ///
    /// Read from the maker's MakerNote, in a raw file and a JPEG alike, by
    /// the lists ExifTool's documentation gives, each read whole, since
    /// files hold part of it:
    ///
    /// - Nikon's Active D-Lighting from ActiveD-Lighting (0x0022), one
    ///   SHORT: 0 off, 1 low, 3 normal, 5 high, 7 extra high, 8 to 11
    ///   extra high 1 to 4, and 65535 auto.
    /// - Sony's D-Range Optimizer from DynamicRangeOptimizer (0xB025), one
    ///   LONG: 0 off, 1 standard, 2 advanced auto, 3 auto, 8 to 12
    ///   advanced levels 1 to 5, and 16 to 23 levels 1 to 8. 0xB04F, which
    ///   repeats it in three steps, is not read.
    /// - Canon's Auto Lighting Optimizer from LightingOpt (0x4018), number 2:
    ///   0 standard, 1 low, 2 high and 3 off. EOS bodies write the record
    ///   since the 7D. Many PowerShots, such as the G7 X, do not.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does, and
    ///   two of Sony's oldest bodies, the DSC-F828 and the DSC-R1;
    /// - the code is one its list lacks, such as Nikon's 2 or Sony's 4;
    /// - the tag is not Nikon's one SHORT, Sony's one LONG or Canon's record.
    ///
    /// What files record is in the NEF notes on
    /// [Active D-Lighting](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
    /// the ARW notes on
    /// [the D-Range Optimizer](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the CR3 notes on
    /// [the Auto Lighting Optimizer](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{ActiveDLighting, CameraFile, DRangeOptimizer, DynamicRangeOptimization};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let settings = file.metadata().camera_settings();
    /// if let Some(optimization) = settings.dynamic_range_optimization() {
    ///     println!("{}: {}", optimization.setting_name(), optimization.name());
    ///     match optimization {
    ///         DynamicRangeOptimization::Nikon(ActiveDLighting::Auto)
    ///         | DynamicRangeOptimization::Sony(DRangeOptimizer::Auto) => {
    ///             println!("the camera chose the strength");
    ///         }
    ///         _ => {}
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn dynamic_range_optimization(&self) -> Option<DynamicRangeOptimization> {
        self.dynamic_range_optimization
    }

    /// Canon's Highlight tone priority
    /// ([`HighlightTonePriority`]): whether
    /// the camera kept more gradation in the picture's highlights. A Canon
    /// body has it beside its Auto Lighting Optimizer, which
    /// [`dynamic_range_optimization`](Self::dynamic_range_optimization)
    /// gives.
    ///
    /// Read from Canon's MakerNote, from LightingOpt (0x4018), number 3,
    /// in a raw file and a JPEG alike: 0 off, 1 on and 2 enhanced. No
    /// measured file holds 2.
    ///
    /// `None` when the file does not record it, or the number is any other.
    /// Bodies before the EOS 7D have no such record, and that of many later
    /// ones, such as the EOS 60D, 600D and 2000D, ends before the number. Many
    /// PowerShots, such as the G7 X, have none either. No other maker's file
    /// records it.
    ///
    /// What files record is in the [CR3
    /// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    #[must_use]
    pub fn highlight_tone_priority(&self) -> Option<HighlightTonePriority> {
        self.highlight_tone_priority
    }

    /// Whether the camera combined exposures into one picture of a high
    /// dynamic range, and how, under its maker's own name: Nikon's
    /// [`Hdr`](crate::Hdr), Sony's [`AutoHdr`](crate::AutoHdr) or Canon's
    /// [`CanonHdrMode`](crate::CanonHdrMode) ([`HighDynamicRange`]).
    ///
    /// Read from the maker's MakerNote:
    ///
    /// - Nikon's HDR from HDRInfo (0x0035), a record that starts with a
    ///   four-digit version, at the versions and lengths measured files
    ///   hold: 0100 and 0101, of 8 bytes, and 0200, of 6. Its byte 4 is 0
    ///   off and 1 on. Under on, byte 5 at 0200 gives the
    ///   [`strength`](crate::Hdr::strength), and bytes 5 and 6 at 0100 and 0101
    ///   the [`exposure_differential`](crate::Hdr::exposure_differential) and
    ///   the [`smoothing`](crate::Hdr::smoothing), each by the list ExifTool's
    ///   documentation gives; a code its list lacks gives no part. Byte 7
    ///   of the 8-byte versions is not read. Nikon's DSLRs and Z bodies
    ///   write the record in their JPEGs alone; Coolpix and Nikon 1 bodies
    ///   write it in their raw files too.
    /// - Sony's Auto HDR from the first of the two 16-bit numbers of HDR
    ///   (0x200A), one LONG, in a raw file and a JPEG alike: 0 off, 1 on
    ///   with the [`exposure_difference`](crate::AutoHdr::exposure_difference)
    ///   left to the camera, and 0x10 to 0x1A on with a difference of 1.0
    ///   to 6.0 EV in steps of half an EV. The second number, whether the
    ///   camera made the HDR picture, is not read. Every measured file
    ///   holds 0.
    /// - Canon's HDR Mode from HDRInfo (0x4025), number 1, in a raw file and a
    ///   JPEG alike: 0 off, and 1 and 2 on. The documentation calls 1 auto,
    ///   which is read as on with the dynamic range left to the camera, the
    ///   Auto of the menu. Every measured file holds 0.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does, and
    ///   every NEF file of a Nikon DSLR or Z body measured;
    /// - Nikon's record is of another version, or of another length than
    ///   its version's, or starts with no version, as a COOLPIX P7100's
    ///   does;
    /// - Nikon's byte 4 holds any other code, such as 48, which the
    ///   documentation calls auto and which says neither on nor off; no
    ///   file holds it;
    /// - Sony's first number is any other code, such as 2;
    /// - Canon's number is any other;
    /// - the tag is not Nikon's record of type UNDEFINED, Sony's one LONG or
    ///   Canon's record.
    ///
    /// What files record is in the NEF notes on
    /// [HDR](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
    /// the ARW notes on
    /// [Auto HDR](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the CR3 notes on
    /// [HDR Mode](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{AutoHdrExposureDifference, CameraFile, HighDynamicRange};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// if let Some(setting) = file.metadata().camera_settings().high_dynamic_range() {
    ///     let state = if setting.is_on() { "on" } else { "off" };
    ///     println!("{}: {state}", setting.setting_name());
    ///     match setting {
    ///         HighDynamicRange::Nikon(hdr) => {
    ///             if let Some(strength) = hdr.strength() {
    ///                 println!("strength: {strength}");
    ///             }
    ///         }
    ///         HighDynamicRange::Sony(auto_hdr) => {
    ///             if let Some(AutoHdrExposureDifference::Ev(ev)) = auto_hdr.exposure_difference() {
    ///                 println!("exposure difference: {} EV", ev.to_f64());
    ///             }
    ///         }
    ///         _ => {}
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn high_dynamic_range(&self) -> Option<HighDynamicRange> {
        self.high_dynamic_range
    }

    /// Whether Canon's HDR shooting (PQ) was on: `Some(true)` when the
    /// camera stored the picture's tones by the PQ curve, for a display of
    /// a high dynamic range. Its pictures are then HEIF files, and those
    /// inside a raw file are HEVC. It is not HDR Mode, which
    /// [`high_dynamic_range`](Self::high_dynamic_range) gives.
    ///
    /// Read from Canon's MakerNote, from CameraSettings (0x0001), number
    /// 52: 0 off and 1 on.
    ///
    /// `None` when the file does not record it, as those of older bodies
    /// and of every other maker, or the number is any other, such as the
    /// 65535 of a body without the setting.
    ///
    /// What files record is in the [CR3
    /// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    #[must_use]
    pub fn hdr_pq(&self) -> Option<bool> {
        self.hdr_pq
    }

    /// How strongly the camera reduced the noise of pictures taken at
    /// high sensitivities, such as
    /// [`Normal`](HighIsoNoiseReduction::Normal). One list holds every
    /// maker's steps ([`HighIsoNoiseReduction`]).
    ///
    /// Read from the maker's MakerNote, by the lists ExifTool's
    /// documentation gives, each read whole, since files hold part of it:
    ///
    /// - Nikon's from HighISONoiseReduction (0x00B1), one SHORT, in a raw
    ///   file and a JPEG alike: 0 off, 1 minimal, 2 low, 3 medium low, 4
    ///   normal, 5 medium high and 6 high.
    /// - Sony's from HighISONoiseReduction (0x2009), one SHORT: 0 off, 1
    ///   low, 2 normal, 3 high and 256 auto. In a raw file its 0 gives
    ///   `None`: on every shot of an ILCE-7M2 measured with both files, the
    ///   raw file holds 0 where its JPEG holds the step, so a raw file's 0
    ///   does not say the setting. A raw file's other codes are read.
    /// - Canon's from LightingOpt (0x4018), number 5, in a raw file and a JPEG
    ///   alike: 0 standard, 1 low, 2 high and 3 off. Bodies before the EOS 7D
    ///   have no such record, and that of many later ones, such as the EOS
    ///   60D, 600D and 2000D, ends before the number. Their custom functions,
    ///   which may have the setting, are not read. Many PowerShots, such as the
    ///   G7 X, have no such record either.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does;
    /// - the code is one its list lacks, such as Sony's 65535, which the
    ///   documentation calls "n/a";
    /// - a Sony raw file holds 0;
    /// - Nikon's or Sony's tag is not one SHORT.
    ///
    /// Sony's DSC bodies record a second tag, 0xB050, with another list;
    /// it is not read. What files record is in the NEF notes on
    /// [the high ISO noise reduction](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing)
    /// and on the same in the
    /// [ARW notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the
    /// [CR3 notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, HighIsoNoiseReduction};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// match file.metadata().camera_settings().high_iso_noise_reduction() {
    ///     Some(HighIsoNoiseReduction::Off) => println!("high ISO NR: off"),
    ///     Some(step) => println!("high ISO NR: {step}"),
    ///     None => {}
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn high_iso_noise_reduction(&self) -> Option<HighIsoNoiseReduction> {
        self.high_iso_noise_reduction
    }

    /// How the camera was set to reduce the noise of a long exposure, by
    /// taking a dark frame after it and subtracting it
    /// ([`LongExposureNoiseReduction`]). Nikon's D600 manual applies the
    /// reduction at shutter speeds slower than 1 s. Sony's SLT-A99 manual and
    /// Canon's of the EOS R6 Mark II apply it to exposures of 1 s or longer.
    ///
    /// Read from the maker's MakerNote, in a raw file and a JPEG alike:
    ///
    /// - Nikon's from the text of NoiseReduction (0x0095), looked up whole:
    ///   `FPNR` gives [`On`](LongExposureNoiseReduction::On). The text says whether the reduction
    ///   ran on this picture, not how the camera was set: on the files
    ///   measured, `FPNR` stands only on exposures of 1 s or longer, and
    ///   `OFF` on every shorter one, whatever the setting. So `OFF` gives
    ///   `None`, and a Nikon file never gives
    ///   [`Off`](LongExposureNoiseReduction::Off).
    /// - Sony's from the low 16 bits of LongExposureNoiseReduction
    ///   (0x2008), one LONG or one SLONG: 0 off and 1 on. Its high 16
    ///   bits, which say whether the camera took the dark frame, are not
    ///   read.
    /// - Canon's from LightingOpt (0x4018), number 4: 0 off, 1 auto and 2 on.
    ///   Where that record is missing or ends before the number, it is in
    ///   FileInfo (0x0093), number 8: 1 and 3 on and 4 auto. Such are the
    ///   bodies before the EOS 7D, and later ones such as the EOS 60D, 600D
    ///   and 2000D. The documentation says that on some
    ///   bodies this number is what the camera did, and not how it was set. So
    ///   its 0 gives `None`, and such a body never gives
    ///   [`Off`](LongExposureNoiseReduction::Off).
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does;
    /// - Nikon's text is `OFF`, or any text but `FPNR`, or is not ASCII;
    /// - Sony's low half is neither 0 nor 1, as in 0xFFFFFFFF, which the
    ///   documentation calls "n/a";
    /// - Sony's tag is not one LONG or one SLONG;
    /// - Canon's file has neither record, as those of its older compacts, or
    ///   the code is any other.
    ///
    /// What files record is in the NEF notes on
    /// [the long exposure noise reduction](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
    /// and on the same in the
    /// [ARW notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the
    /// [CR3 notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.arw")?;
    /// let settings = file.metadata().camera_settings();
    /// if let Some(reduction) = settings.long_exposure_noise_reduction() {
    ///     println!("long exposure NR: {reduction}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn long_exposure_noise_reduction(&self) -> Option<LongExposureNoiseReduction> {
        self.long_exposure_noise_reduction
    }

    /// Whether Sony's multi-frame noise reduction was on: `Some(true)` when
    /// the camera combined a burst into one picture with less noise,
    /// `Some(false)` when it did not. Sony's menu calls it Multi Frame
    /// Noise Reduct.; Nikon has no such setting.
    ///
    /// Read from Sony's MakerNote, from MultiFrameNoiseReduction (0x200B),
    /// one LONG, in a raw file and a JPEG alike: 0 off and 1 on. Every
    /// measured file holds 0. MultiFrameNREffect (0x2023), the effect's
    /// level, is not read.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does;
    /// - the code is any other, such as 255, which the documentation calls
    ///   "n/a";
    /// - the tag is not one LONG.
    ///
    /// What files record is in the ARW notes on
    /// [the multi-frame noise reduction](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.arw")?;
    /// if file.metadata().camera_settings().multi_frame_noise_reduction() == Some(true) {
    ///     println!("a burst combined into one picture");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn multi_frame_noise_reduction(&self) -> Option<bool> {
        self.multi_frame_noise_reduction
    }

    /// How the camera corrected the drop in brightness toward the
    /// picture's edges, its vignetting, under its maker's own name:
    /// Nikon's [`VignetteControl`](crate::VignetteControl), Sony's shading
    /// compensation, a [`LensCompensation`](crate::LensCompensation), or
    /// Canon's peripheral illumination correction, a
    /// [`LensAberrationCorrection`](crate::LensAberrationCorrection)
    /// ([`VignettingCorrection`]).
    ///
    /// Nikon's and Sony's are the menu setting: what the camera was set to do.
    /// Canon's says whether the camera corrected the picture. Exif 3.1's
    /// ShadingCorrection, which says that too, is not read here. Only
    /// [`CameraFile::entries`](crate::CameraFile::entries) gives that one, by
    /// its tag
    /// [`SHADING_CORRECTION`](crate::tags::exif::SHADING_CORRECTION).
    ///
    /// Read from the maker's MakerNote, in a raw file and a JPEG alike, by
    /// the lists ExifTool's documentation gives, each read whole, since
    /// files hold part of it:
    ///
    /// - Nikon's vignette control from VignetteControl (0x002A), one
    ///   SHORT: 0 off, 1 low, 3 normal and 5 high.
    /// - Sony's shading compensation from 0x2011, which the documentation
    ///   calls VignettingCorrection, one LONG: 0 off and 2 auto. The raw
    ///   SubIFD's own vignetting code is not read: it is not the menu
    ///   setting.
    /// - Canon's peripheral illumination correction from VignettingCorr2
    ///   (0x4016), number 5: 0 off and 1 on. LightingOpt has a number for it
    ///   too, which says the opposite of its documentation, and is not read.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does, and
    ///   every file of the D300S, D3200, D3300 and D7100 measured;
    /// - the code is one its list lacks, such as Nikon's 2, or Sony's
    ///   4294967295, which the documentation calls "n/a" and which the
    ///   fixed-lens bodies write;
    /// - the tag is not Nikon's one SHORT, Sony's one LONG or Canon's record.
    ///
    /// What files record is in the NEF notes on
    /// [vignette control](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
    /// the ARW notes on
    /// [the lens compensations](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the CR3 notes on
    /// [the lens corrections](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#the-lens-corrections-are-recorded-twice).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(correction) = file.metadata().camera_settings().vignetting_correction() {
    ///     println!("{}: {}", correction.setting_name(), correction.name());
    ///     if !correction.is_on() {
    ///         println!("the edges left as the lens drew them");
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn vignetting_correction(&self) -> Option<VignettingCorrection> {
        self.vignetting_correction
    }

    /// How the camera corrected the lens's distortion, the bending of
    /// straight lines toward or away from the picture's center, under its
    /// maker's own name: Nikon's
    /// [`AutoDistortionControl`](crate::AutoDistortionControl), Sony's
    /// distortion compensation, a [`LensCompensation`](crate::LensCompensation),
    /// or Canon's distortion correction, a
    /// [`LensAberrationCorrection`](crate::LensAberrationCorrection)
    /// ([`DistortionCorrection`]).
    ///
    /// Nikon's and Sony's are the menu setting: what the camera was set to do.
    /// Canon's says whether the camera corrected the picture. Exif 3.1's
    /// DistortionCorrection, which says that too, is not read here. Only
    /// [`CameraFile::entries`](crate::CameraFile::entries) gives that one, by
    /// its tag
    /// [`DISTORTION_CORRECTION`](crate::tags::exif::DISTORTION_CORRECTION).
    ///
    /// Read from the maker's MakerNote, in a raw file and a JPEG alike, by
    /// the lists ExifTool's documentation gives, each read whole, since
    /// files hold part of it:
    ///
    /// - Nikon's auto distortion control from DistortInfo (0x002B), a
    ///   record of 16 bytes that starts with its version, at the one
    ///   version measured files hold, 0100. Its byte 4 is 0 off, 1 on and
    ///   2 on for underwater. Bytes 5 to 7, which vary with the lens, are
    ///   not read.
    /// - Sony's distortion compensation from 0x2013, which the
    ///   documentation calls DistortionCorrectionSetting, one LONG: 0 off
    ///   and 2 auto. The raw SubIFD's own distortion code is not read: it
    ///   is not the menu setting.
    /// - Canon's distortion correction from VignettingCorr2 (0x4016), number
    ///   7: 0 off and 1 on.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does, and
    ///   every file of the D300S measured;
    /// - Nikon's record is of another version, or of another length than
    ///   16 bytes, or is not of type UNDEFINED, as the D3000's one SHORT;
    /// - the code is one its list lacks, such as Nikon's 3, or Sony's
    ///   4294967295, which the documentation calls "n/a" and which the
    ///   fixed-lens bodies write;
    /// - Sony's tag is not one LONG;
    /// - Canon's record ends before the number, as on its older bodies.
    ///
    /// What files record is in the NEF notes on
    /// [auto distortion control](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
    /// the ARW notes on
    /// [the lens compensations](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the CR3 notes on
    /// [the lens corrections](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#the-lens-corrections-are-recorded-twice).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.arw")?;
    /// if let Some(correction) = file.metadata().camera_settings().distortion_correction() {
    ///     println!("{}: {}", correction.setting_name(), correction.name());
    ///     if !correction.is_on() {
    ///         println!("the lines left as the lens drew them");
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn distortion_correction(&self) -> Option<DistortionCorrection> {
        self.distortion_correction
    }

    /// How the camera corrected the lens's chromatic aberration, the color
    /// fringes toward the picture's corners, under its maker's own name:
    /// Sony's chromatic aberration compensation, a
    /// [`LensCompensation`](crate::LensCompensation), or Canon's chromatic
    /// aberration correction, a
    /// [`LensAberrationCorrection`](crate::LensAberrationCorrection)
    /// ([`ChromaticAberrationCorrection`]). Nikon records no such setting in
    /// a plain tag.
    ///
    /// Sony's is the menu setting: what the camera was set to do. Canon's says
    /// whether the camera corrected the picture. Exif 3.1's
    /// ChromaticAberrationCorrection, which says that too, is not read here.
    /// Only
    /// [`CameraFile::entries`](crate::CameraFile::entries) gives that one, by
    /// its tag
    /// [`CHROMATIC_ABERRATION_CORRECTION`](crate::tags::exif::CHROMATIC_ABERRATION_CORRECTION).
    ///
    /// Read from the maker's MakerNote, in a raw file and a JPEG alike, by the
    /// lists ExifTool's documentation gives:
    ///
    /// - Sony's from 0x2012, which the documentation calls
    ///   LateralChromaticAberration, one LONG, its list read whole, since files
    ///   hold part of it: 0 off and 2 auto. The raw SubIFD's own chromatic
    ///   aberration code is not read: it is not the menu setting.
    /// - Canon's from VignettingCorr2 (0x4016), number 6: 0 off and 1 on.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does;
    /// - the code is one its list lacks, such as 4294967295, which the
    ///   documentation calls "n/a" and which the fixed-lens bodies write;
    /// - the tag is not Sony's one LONG or Canon's record.
    ///
    /// What files record is in the ARW notes on
    /// [the lens compensations](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the CR3 notes on
    /// [the lens corrections](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#the-lens-corrections-are-recorded-twice).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.arw")?;
    /// let settings = file.metadata().camera_settings();
    /// if let Some(correction) = settings.chromatic_aberration_correction() {
    ///     println!("{}: {}", correction.setting_name(), correction.name());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn chromatic_aberration_correction(&self) -> Option<ChromaticAberrationCorrection> {
        self.chromatic_aberration_correction
    }

    /// Canon's Digital Lens Optimizer
    /// ([`DigitalLensOptimizer`]): how
    /// strongly the camera was set to correct the lens's aberrations and
    /// its diffraction. It is the menu setting, where the three
    /// corrections of a Canon file beside it, such as
    /// [`vignetting_correction`](Self::vignetting_correction), say what
    /// the camera did.
    ///
    /// Read from Canon's MakerNote, from LightingOpt (0x4018), number 10,
    /// in a raw file and a JPEG alike: 0 off, 1 standard and 2 high. No
    /// measured file holds 2.
    ///
    /// `None` when the file does not record it, as those of older bodies
    /// and of every other maker, or the number is any other.
    ///
    /// What files record is in the [CR3
    /// notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#the-lens-corrections-are-recorded-twice).
    #[must_use]
    pub fn digital_lens_optimizer(&self) -> Option<DigitalLensOptimizer> {
        self.digital_lens_optimizer
    }

    /// Whether Nikon's camera reduced the softening that diffraction
    /// brings at small apertures, high f-numbers: `Some(true)` when its
    /// photo shooting menu's Diffraction compensation was on, `Some(false)`
    /// when it was off. Sony records no such setting. The video recording
    /// menu has the same setting, with the same value, as the Z 9's
    /// Reference Guide says.
    ///
    /// Read from the menu block of a Z body's ShotInfo, a block of Nikon's
    /// MakerNote that Nikon encrypts, from the byte that
    /// [`Metadata::menu_settings`](crate::Metadata::menu_settings) reads
    /// as its [`MenuItem::DiffractionCompensation`](crate::MenuItem::DiffractionCompensation)
    /// item: on the Z 9 at firmware 01.00 and 05.30, the Z 8 at 01.00 and
    /// the Z6III at 01.00, where the block passes the checks that list
    /// says. 0 is off and 1 on, the Z 9's Reference Guide's OFF and ON, as
    /// ExifTool's documentation lists them. The list's
    /// [`value_name`](crate::MenuSetting::value_name) gives the guide's
    /// words. Every measured file whose block is read holds 1. No plain tag
    /// records the setting.
    ///
    /// `None` when:
    ///
    /// - the body or its firmware is another than the four pairs, the file
    ///   gives no key, or the menu block fails its checks, so that the list
    ///   of menu settings is not the block's. The D6 records the setting in
    ///   a record of its own, which no check of files supports yet. On the
    ///   other Z bodies, no file singles out the block's place, or no
    ///   documentation places the setting;
    /// - the value is neither 0 nor 1;
    /// - the file is of another maker's camera.
    ///
    /// What files record is in the NEF notes on
    /// [the menu block](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#7-lensdata-and-shotinfo).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let settings = file.metadata().camera_settings();
    /// if settings.diffraction_compensation() == Some(true) {
    ///     println!("diffraction compensated");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn diffraction_compensation(&self) -> Option<bool> {
        self.diffraction_compensation
    }

    /// The scene the photographer set the camera for, or its auto mode,
    /// under its maker's own name: Nikon's scene mode, the camera's own
    /// text, Sony's [`SceneSelection`](crate::SceneSelection) or Canon's
    /// [`SpecialSceneMode`](crate::SpecialSceneMode) ([`Scene`]).
    /// Exif's [`scene_capture_type`](Self::scene_capture_type) is a value of
    /// its own.
    ///
    /// Read from the maker's MakerNote, in a raw file and a JPEG alike:
    ///
    /// - Nikon's scene mode from the text of 0x00AB, which ExifTool's
    ///   documentation calls VariProgram and the DSLR and Z bodies write,
    ///   or, in a file without it, of SceneMode (0x008F), which the
    ///   Coolpix bodies write. No measured file holds both. The text is
    ///   given as the camera writes it, cleaned as every text, such as
    ///   `PORTRAIT`, `CLOSE UP`, or an effect such as `TOY CAMERA`; the
    ///   auto modes too, `AUTO` and `AUTO(FLASH OFF)`. raw-files keeps no
    ///   list of the texts. On the measured files a text is set exactly
    ///   where Exif's ExposureProgram is 0, "not defined", so that
    ///   [`exposure_program`](Self::exposure_program) is `None`.
    /// - Sony's Scene Selection from 0xB023, which the documentation calls
    ///   SceneMode, one LONG, by the list the documentation gives, read
    ///   whole, since files hold part of it: the scenes, such as 1
    ///   portrait and 5 sports action, and the auto modes, 16 Intelligent
    ///   Auto, 22 Auto+ and 24 Superior Auto.
    ///   [`SceneSelection`](crate::SceneSelection) lists them all.
    /// - Canon's special scene mode from CameraSettings (0x0001), number 11,
    ///   which the documentation calls EasyMode, by the list the
    ///   documentation gives, read whole, since files hold part of it: the
    ///   scenes, such as 2 landscape and 68 food, and the auto modes, such
    ///   as 0 full auto and 59 Scene Intelligent Auto.
    ///   [`SpecialSceneMode`](crate::SpecialSceneMode) lists them all.
    ///
    /// `None` when:
    ///
    /// - the file records none, as every file of another maker does, and
    ///   every file of the D300S measured;
    /// - Nikon's text is blank, as it is under the program, priority and
    ///   manual modes, Sony's code is 0, which the documentation calls
    ///   "Standard", and Canon's is 1, its "Manual", both of which the files
    ///   hold under those modes;
    /// - Nikon's text is not ASCII, or is longer than 255 bytes; a 0x00AB
    ///   that gives none does not give way to 0x008F;
    /// - Sony's code is one its list lacks, such as 10, or 65535, which the
    ///   documentation calls "n/a";
    /// - Sony's tag is not one LONG;
    /// - Canon's code is one its list lacks.
    ///
    /// What files record is in the NEF notes on
    /// [the scene mode](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
    /// the ARW notes on
    /// [the scene](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#911-picture-style-and-processing)
    /// and the CR3 notes on
    /// [the scene modes](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#the-scene-modes).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, Scene, SceneSelection};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.arw")?;
    /// if let Some(scene) = file.metadata().camera_settings().scene() {
    ///     println!("{}: {}", scene.setting_name(), scene.name());
    ///     match scene {
    ///         Scene::Nikon(text) if text.starts_with("AUTO") => {
    ///             println!("one of Nikon's auto modes");
    ///         }
    ///         Scene::Sony(
    ///             SceneSelection::IntelligentAuto
    ///             | SceneSelection::AutoPlus
    ///             | SceneSelection::SuperiorAuto,
    ///         ) => println!("one of Sony's auto modes"),
    ///         _ => {}
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn scene(&self) -> Option<&Scene> {
        self.scene.as_ref()
    }

    /// Sets the white balance, in place of the one it had;
    /// [`white_balance`](Self::white_balance) reads it.
    #[must_use]
    pub fn with_white_balance(mut self, white_balance: WhiteBalance) -> Self {
        self.white_balance = white_balance;
        self
    }

    /// Sets the exposure program, in place of any set before;
    /// [`exposure_program`](Self::exposure_program) reads it.
    #[must_use]
    pub fn with_exposure_program(mut self, program: ExposureProgram) -> Self {
        self.exposure_program = Some(program);
        self
    }

    /// Sets the metering mode, in place of any set before;
    /// [`metering_mode`](Self::metering_mode) reads it.
    #[must_use]
    pub fn with_metering_mode(mut self, mode: MeteringMode) -> Self {
        self.metering_mode = Some(mode);
        self
    }

    /// Sets the flash, in place of any set before; [`flash`](Self::flash)
    /// reads it.
    #[must_use]
    pub fn with_flash(mut self, flash: Flash) -> Self {
        self.flash = Some(flash);
        self
    }

    /// Sets the shutter used, in place of any set before;
    /// [`shutter`](Self::shutter) reads it.
    #[must_use]
    pub fn with_shutter(mut self, shutter: Shutter) -> Self {
        self.shutter = Some(shutter);
        self
    }

    /// Sets whether Canon's anti-flicker shooting was on, in place of any
    /// value set before;
    /// [`anti_flicker_shooting`](Self::anti_flicker_shooting) reads it.
    #[must_use]
    pub fn with_anti_flicker_shooting(mut self, on: bool) -> Self {
        self.anti_flicker_shooting = Some(on);
        self
    }

    /// Sets whether the electronic front curtain setting was on, in place
    /// of any value set before;
    /// [`electronic_front_curtain_setting`](Self::electronic_front_curtain_setting)
    /// reads it.
    #[must_use]
    pub fn with_electronic_front_curtain_setting(mut self, on: bool) -> Self {
        self.electronic_front_curtain_setting = Some(on);
        self
    }

    /// Sets the image area, in place of any set before;
    /// [`image_area`](Self::image_area) reads it.
    #[must_use]
    pub fn with_image_area(mut self, area: ImageArea) -> Self {
        self.image_area = Some(area);
        self
    }

    /// Sets Sony's APS-C capture setting, in place of any set before;
    /// [`aps_c_capture_setting`](Self::aps_c_capture_setting) reads it.
    #[must_use]
    pub fn with_aps_c_capture_setting(mut self, setting: ApsCCapture) -> Self {
        self.aps_c_capture_setting = Some(setting);
        self
    }

    /// Sets the raw image size, in place of any set before;
    /// [`raw_image_size`](Self::raw_image_size) reads it.
    #[must_use]
    pub fn with_raw_image_size(mut self, size: RawImageSize) -> Self {
        self.raw_image_size = Some(size);
        self
    }

    /// Sets the color space, in place of any set before;
    /// [`color_space`](Self::color_space) reads it.
    #[must_use]
    pub fn with_color_space(mut self, color_space: ColorSpace) -> Self {
        self.color_space = Some(color_space);
        self
    }

    /// Sets the focus mode, in place of any set before;
    /// [`focus_mode`](Self::focus_mode) reads it.
    #[must_use]
    pub fn with_focus_mode(mut self, mode: FocusMode) -> Self {
        self.focus_mode = Some(mode);
        self
    }

    /// Sets the AF-area mode, in place of any set before;
    /// [`focus_area_mode`](Self::focus_area_mode) reads it.
    #[must_use]
    pub fn with_focus_area_mode(mut self, mode: FocusAreaMode) -> Self {
        self.focus_area_mode = Some(mode);
        self
    }

    /// Sets AF fine-tune, in place of any set before;
    /// [`af_fine_tune`](Self::af_fine_tune) reads it.
    #[must_use]
    pub fn with_af_fine_tune(mut self, fine_tune: AfFineTune) -> Self {
        self.af_fine_tune = Some(fine_tune);
        self
    }

    /// Sets the stabilization, in place of any set before;
    /// [`stabilization`](Self::stabilization) reads it.
    #[must_use]
    pub fn with_stabilization(mut self, stabilization: Stabilization) -> Self {
        self.stabilization = Some(stabilization);
        self
    }

    /// Sets whether auto ISO was on, in place of any value set before;
    /// [`auto_iso`](Self::auto_iso) reads it.
    #[must_use]
    pub fn with_auto_iso(mut self, on: bool) -> Self {
        self.auto_iso = Some(on);
        self
    }

    /// Sets the exposure fine-tuning, in place of any set before;
    /// [`exposure_fine_tune`](Self::exposure_fine_tune) reads it.
    #[must_use]
    pub fn with_exposure_fine_tune(mut self, fine_tune: SignedRational) -> Self {
        self.exposure_fine_tune = Some(fine_tune);
        self
    }

    /// Sets the release mode, in place of any set before;
    /// [`release_mode`](Self::release_mode) reads it.
    #[must_use]
    pub fn with_release_mode(mut self, mode: ReleaseMode) -> Self {
        self.release_mode = Some(mode);
        self
    }

    /// Sets the bracketing, in place of any set before;
    /// [`bracketing`](Self::bracketing) reads it.
    #[must_use]
    pub fn with_bracketing(mut self, bracketing: Bracketing) -> Self {
        self.bracketing = Some(bracketing);
        self
    }

    /// Sets the multiple exposure, in place of any value set before;
    /// [`multiple_exposure`](Self::multiple_exposure) reads it.
    #[must_use]
    pub fn with_multiple_exposure(mut self, exposure: MultipleExposure) -> Self {
        self.multiple_exposure = Some(exposure);
        self
    }

    /// Sets whether daylight saving time was on, in place of any value set
    /// before; [`daylight_saving_time`](Self::daylight_saving_time) reads
    /// it.
    #[must_use]
    pub fn with_daylight_saving_time(mut self, on: bool) -> Self {
        self.daylight_saving_time = Some(on);
        self
    }

    /// Sets the raw bit depth, in place of any set before;
    /// [`raw_bit_depth`](Self::raw_bit_depth) reads it.
    #[must_use]
    pub fn with_raw_bit_depth(mut self, bits: u32) -> Self {
        self.raw_bit_depth = Some(bits);
        self
    }

    /// Sets the raw compression, in place of any set before;
    /// [`raw_compression`](Self::raw_compression) reads it.
    #[must_use]
    pub fn with_raw_compression(mut self, compression: RawCompression) -> Self {
        self.raw_compression = Some(compression);
        self
    }

    /// Sets whether Canon's Dual Pixel RAW was on, in place of any value
    /// set before; [`dual_pixel_raw`](Self::dual_pixel_raw) reads it.
    #[must_use]
    pub fn with_dual_pixel_raw(mut self, on: bool) -> Self {
        self.dual_pixel_raw = Some(on);
        self
    }

    /// Sets the JPEG quality, in place of any set before;
    /// [`jpeg_quality`](Self::jpeg_quality) reads it.
    #[must_use]
    pub fn with_jpeg_quality(mut self, quality: JpegQuality) -> Self {
        self.jpeg_quality = Some(quality);
        self
    }

    /// Sets the JPEG compression, in place of any set before;
    /// [`jpeg_compression`](Self::jpeg_compression) reads it.
    #[must_use]
    pub fn with_jpeg_compression(mut self, compression: JpegCompression) -> Self {
        self.jpeg_compression = Some(compression);
        self
    }

    /// Sets the contrast, in place of any set before;
    /// [`contrast`](Self::contrast) reads it.
    #[must_use]
    pub fn with_contrast(mut self, contrast: Contrast) -> Self {
        self.contrast = Some(contrast);
        self
    }

    /// Sets the saturation, in place of any set before;
    /// [`saturation`](Self::saturation) reads it.
    #[must_use]
    pub fn with_saturation(mut self, saturation: Saturation) -> Self {
        self.saturation = Some(saturation);
        self
    }

    /// Sets the sharpness, in place of any set before;
    /// [`sharpness`](Self::sharpness) reads it.
    #[must_use]
    pub fn with_sharpness(mut self, sharpness: Sharpness) -> Self {
        self.sharpness = Some(sharpness);
        self
    }

    /// Sets the scene capture type, in place of any set before;
    /// [`scene_capture_type`](Self::scene_capture_type) reads it.
    #[must_use]
    pub fn with_scene_capture_type(mut self, scene: SceneCaptureType) -> Self {
        self.scene_capture_type = Some(scene);
        self
    }

    /// Sets whether the camera processed the picture in a special way, in
    /// place of any value set before;
    /// [`custom_rendered`](Self::custom_rendered) reads it.
    #[must_use]
    pub fn with_custom_rendered(mut self, custom: bool) -> Self {
        self.custom_rendered = Some(custom);
        self
    }

    /// Sets the gain control, in place of any set before;
    /// [`gain_control`](Self::gain_control) reads it.
    #[must_use]
    pub fn with_gain_control(mut self, gain: GainControl) -> Self {
        self.gain_control = Some(gain);
        self
    }

    /// Sets the picture style, in place of any set before;
    /// [`picture_style`](Self::picture_style) reads it. Each maker's type
    /// converts into a [`PictureStyle`] with `From`.
    #[must_use]
    pub fn with_picture_style(mut self, style: PictureStyle) -> Self {
        self.picture_style = Some(style);
        self
    }

    /// Sets Canon's Clarity, in place of any value set before;
    /// [`clarity`](Self::clarity) reads it.
    #[must_use]
    pub fn with_clarity(mut self, level: i32) -> Self {
        self.clarity = Some(level);
        self
    }

    /// Sets the dynamic range optimization, in place of any set before;
    /// [`dynamic_range_optimization`](Self::dynamic_range_optimization)
    /// reads it. Each maker's type converts into a
    /// [`DynamicRangeOptimization`] with `From`.
    #[must_use]
    pub fn with_dynamic_range_optimization(
        mut self,
        optimization: DynamicRangeOptimization,
    ) -> Self {
        self.dynamic_range_optimization = Some(optimization);
        self
    }

    /// Sets the Highlight tone priority, in place of any value set before;
    /// [`highlight_tone_priority`](Self::highlight_tone_priority) reads
    /// it.
    #[must_use]
    pub fn with_highlight_tone_priority(mut self, step: HighlightTonePriority) -> Self {
        self.highlight_tone_priority = Some(step);
        self
    }

    /// Sets the high dynamic range setting, in place of any set before;
    /// [`high_dynamic_range`](Self::high_dynamic_range) reads it. Each
    /// maker's type converts into a [`HighDynamicRange`] with `From`.
    #[must_use]
    pub fn with_high_dynamic_range(mut self, setting: HighDynamicRange) -> Self {
        self.high_dynamic_range = Some(setting);
        self
    }

    /// Sets whether Canon's HDR shooting (PQ) was on, in place of any
    /// value set before; [`hdr_pq`](Self::hdr_pq) reads it.
    #[must_use]
    pub fn with_hdr_pq(mut self, on: bool) -> Self {
        self.hdr_pq = Some(on);
        self
    }

    /// Sets the high ISO noise reduction, in place of any set before;
    /// [`high_iso_noise_reduction`](Self::high_iso_noise_reduction) reads
    /// it.
    #[must_use]
    pub fn with_high_iso_noise_reduction(mut self, step: HighIsoNoiseReduction) -> Self {
        self.high_iso_noise_reduction = Some(step);
        self
    }

    /// Sets the long exposure noise reduction, in place of any set before;
    /// [`long_exposure_noise_reduction`](Self::long_exposure_noise_reduction)
    /// reads it.
    #[must_use]
    pub fn with_long_exposure_noise_reduction(
        mut self,
        reduction: LongExposureNoiseReduction,
    ) -> Self {
        self.long_exposure_noise_reduction = Some(reduction);
        self
    }

    /// Sets whether multi-frame noise reduction was on, in place of any
    /// value set before;
    /// [`multi_frame_noise_reduction`](Self::multi_frame_noise_reduction)
    /// reads it.
    #[must_use]
    pub fn with_multi_frame_noise_reduction(mut self, on: bool) -> Self {
        self.multi_frame_noise_reduction = Some(on);
        self
    }

    /// Sets the vignetting correction, in place of any set before;
    /// [`vignetting_correction`](Self::vignetting_correction) reads it.
    #[must_use]
    pub fn with_vignetting_correction(mut self, correction: VignettingCorrection) -> Self {
        self.vignetting_correction = Some(correction);
        self
    }

    /// Sets the distortion correction, in place of any set before;
    /// [`distortion_correction`](Self::distortion_correction) reads it.
    #[must_use]
    pub fn with_distortion_correction(mut self, correction: DistortionCorrection) -> Self {
        self.distortion_correction = Some(correction);
        self
    }

    /// Sets the chromatic aberration correction, in place of any set
    /// before;
    /// [`chromatic_aberration_correction`](Self::chromatic_aberration_correction)
    /// reads it.
    #[must_use]
    pub fn with_chromatic_aberration_correction(
        mut self,
        correction: ChromaticAberrationCorrection,
    ) -> Self {
        self.chromatic_aberration_correction = Some(correction);
        self
    }

    /// Sets the Digital Lens Optimizer, in place of any value set before;
    /// [`digital_lens_optimizer`](Self::digital_lens_optimizer) reads it.
    #[must_use]
    pub fn with_digital_lens_optimizer(mut self, step: DigitalLensOptimizer) -> Self {
        self.digital_lens_optimizer = Some(step);
        self
    }

    /// Sets whether Nikon's diffraction compensation was on, in place of any
    /// value set before;
    /// [`diffraction_compensation`](Self::diffraction_compensation) reads
    /// it.
    #[must_use]
    pub fn with_diffraction_compensation(mut self, on: bool) -> Self {
        self.diffraction_compensation = Some(on);
        self
    }

    /// Sets the scene, in place of any set before; [`scene`](Self::scene)
    /// reads it.
    #[must_use]
    pub fn with_scene(mut self, scene: Scene) -> Self {
        self.scene = Some(scene);
        self
    }
}

#[cfg(test)]
mod tests;
