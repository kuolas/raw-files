// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the camera settings, from the exposure program to the focus
//! mode: how many files have the setting, and how many each kind of it.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::io::{Read, Seek};
use std::path::Path;

use raw_files::{
    ApsCCapture, AutoHdrExposureDifference, CameraFile, Directory, HdrExposureDifferential,
    HighDynamicRange, Make, Metadata, PictureStyle, Size, SonyPictureStyle, Value,
};

use crate::{Body, body};

/// A fine-tuning's two shifts as the library gives them, amber to blue
/// first, each signed as its axis is named and as its numerator and
/// denominator, so that the counts sort.
type Shifts = ((i32, i32), (i32, i32));

/// How the camera was set for the files, in counts: for each setting, how
/// many files have it, and how many have each of its kinds, by the name the
/// library gives the kind, such as "Aperture priority". The flash is
/// counted by whether it fired too. A setting the library names no kinds
/// of is counted by what sets it apart instead: the electronic front
/// curtain setting by whether it was on, the APS-C capture setting by
/// whether it was on and the raw width, Sony's auto ISO by whether it was
/// on, the two on how many bodies, and the fine-tuning by its pair of
/// shifts, since a shift is a step the camera's menu offers, not a value
/// of one picture. The color temperature, a number, is given as the
/// lowest and the highest any file records. Like every other count, these
/// are totals over the files, tied to no file.
#[derive(Default)]
pub(crate) struct SettingsTally {
    pub(crate) exposure_program: usize,
    pub(crate) exposure_programs: BTreeMap<&'static str, usize>,
    pub(crate) metering_mode: usize,
    pub(crate) metering_modes: BTreeMap<&'static str, usize>,
    /// Files with a flash, of which `flash_fired` fired; `flash_modes`
    /// counts the ones with each mode, and `flash_without_mode` the ones
    /// that record none.
    pub(crate) flash: usize,
    pub(crate) flash_fired: usize,
    pub(crate) flash_modes: BTreeMap<&'static str, usize>,
    pub(crate) flash_without_mode: usize,
    /// Flashes with red-eye reduction on; with a return light, of which
    /// `flash_return_light_detected` detected; by source, control and
    /// sync; and with a compensation, of which
    /// `flash_compensation_not_zero` record one other than zero.
    pub(crate) flash_red_eye_reduction: usize,
    pub(crate) flash_return_light: usize,
    pub(crate) flash_return_light_detected: usize,
    pub(crate) flash_source: usize,
    pub(crate) flash_sources: BTreeMap<&'static str, usize>,
    pub(crate) flash_control: usize,
    pub(crate) flash_controls: BTreeMap<&'static str, usize>,
    pub(crate) flash_sync: usize,
    pub(crate) flash_syncs: BTreeMap<&'static str, usize>,
    pub(crate) flash_compensation: usize,
    pub(crate) flash_compensation_not_zero: usize,
    pub(crate) white_balance_mode: usize,
    pub(crate) white_balance_modes: BTreeMap<&'static str, usize>,
    /// Files with a color temperature, and the lowest and the highest
    /// recorded, `None` while no file has one.
    pub(crate) color_temperature: usize,
    pub(crate) color_temperature_range: Option<(u32, u32)>,
    pub(crate) fine_tune: usize,
    pub(crate) fine_tunes: BTreeMap<Shifts, usize>,
    pub(crate) shutter: usize,
    pub(crate) shutters: BTreeMap<&'static str, usize>,
    /// Files with an electronic front curtain setting, of which
    /// `electronic_front_curtain_on` had it on.
    pub(crate) electronic_front_curtain: usize,
    pub(crate) electronic_front_curtain_on: usize,
    pub(crate) image_area: usize,
    pub(crate) image_areas: BTreeMap<&'static str, usize>,
    /// Files with an APS-C capture setting, by the setting and the raw
    /// data's width, and on how many bodies.
    pub(crate) aps_c_capture: BTreeMap<(ApsCCapture, Option<u32>), usize>,
    pub(crate) aps_c_capture_bodies: BTreeSet<Body>,
    /// Files whose image area came from raw-files' table of bodies, not
    /// from a crop code ([`SettingsTally::record_table`]).
    pub(crate) image_area_from_table: usize,
    pub(crate) raw_image_size: usize,
    pub(crate) raw_image_sizes: BTreeMap<&'static str, usize>,
    /// Files whose raw size came from the table of bodies, not from a tag.
    pub(crate) raw_image_size_from_table: usize,
    pub(crate) color_space: usize,
    pub(crate) color_spaces: BTreeMap<&'static str, usize>,
    pub(crate) focus_area_mode: usize,
    pub(crate) focus_area_modes: BTreeMap<&'static str, usize>,
    pub(crate) focus_mode: usize,
    pub(crate) focus_modes: BTreeMap<&'static str, usize>,
    /// Files with AF fine-tune, of which `af_fine_tune_on` had it on, and
    /// `af_fine_tune_tele` gave a value at a zoom's long end too.
    pub(crate) af_fine_tune: usize,
    pub(crate) af_fine_tune_on: usize,
    pub(crate) af_fine_tune_tele: usize,
    /// Files with a stabilization, of which `stabilization_on` had it on;
    /// the modes of those that record one.
    pub(crate) stabilization: usize,
    pub(crate) stabilization_on: usize,
    pub(crate) stabilization_modes: BTreeMap<&'static str, usize>,
    /// Files with auto ISO, of which `auto_iso_on` had it on.
    pub(crate) auto_iso: usize,
    pub(crate) auto_iso_on: usize,
    /// Sony's files with auto ISO, of which `sony_auto_iso_on` had it on,
    /// and on how many bodies.
    pub(crate) sony_auto_iso: usize,
    pub(crate) sony_auto_iso_on: usize,
    pub(crate) sony_auto_iso_bodies: BTreeSet<Body>,
    /// Files with an exposure fine-tuning, of which
    /// `exposure_fine_tune_not_zero` record one other than zero.
    pub(crate) exposure_fine_tune: usize,
    pub(crate) exposure_fine_tune_not_zero: usize,
    pub(crate) release_mode: usize,
    pub(crate) release_modes: BTreeMap<&'static str, usize>,
    pub(crate) bracketing: usize,
    pub(crate) bracketings: BTreeMap<&'static str, usize>,
    /// Files with daylight saving time, of which `daylight_saving_time_on`
    /// had it on.
    pub(crate) daylight_saving_time: usize,
    pub(crate) daylight_saving_time_on: usize,
    /// Files with a preset slot, by slot, and with a kind of fluorescent
    /// lamp, by lamp.
    pub(crate) preset_slot: usize,
    pub(crate) preset_slots: BTreeMap<u32, usize>,
    pub(crate) fluorescent_lamp: usize,
    pub(crate) fluorescent_lamps: BTreeMap<&'static str, usize>,
    /// Files with a raw bit depth, by depth; with a raw compression, by
    /// compression; with a JPEG quality, by step; and with a JPEG
    /// compression, by compression.
    pub(crate) raw_bit_depth: usize,
    pub(crate) raw_bit_depths: BTreeMap<u32, usize>,
    pub(crate) raw_compression: usize,
    pub(crate) raw_compressions: BTreeMap<&'static str, usize>,
    pub(crate) jpeg_quality: usize,
    pub(crate) jpeg_qualities: BTreeMap<&'static str, usize>,
    pub(crate) jpeg_compression: usize,
    pub(crate) jpeg_compressions: BTreeMap<&'static str, usize>,
    /// Files with each of Exif's six values of how the camera processed
    /// the picture, by value; custom rendering by how many files mark a
    /// custom process, `custom_rendered_on`.
    pub(crate) contrast: usize,
    pub(crate) contrasts: BTreeMap<&'static str, usize>,
    pub(crate) saturation: usize,
    pub(crate) saturations: BTreeMap<&'static str, usize>,
    pub(crate) sharpness: usize,
    pub(crate) sharpnesses: BTreeMap<&'static str, usize>,
    pub(crate) scene_capture_type: usize,
    pub(crate) scene_capture_types: BTreeMap<&'static str, usize>,
    pub(crate) custom_rendered: usize,
    pub(crate) custom_rendered_on: usize,
    pub(crate) gain_control: usize,
    pub(crate) gain_controls: BTreeMap<&'static str, usize>,
    /// Files with a picture style, by the maker's word for it, such as
    /// "Picture Control"; the Picture Controls by the version of their
    /// record, which the raw view gives
    /// ([`SettingsTally::record_versions`]); the Picture Controls whose
    /// name equals their base, and those whose name does not, as a name
    /// its owner typed: never the names themselves; and the files by the
    /// maker's word and how many of the style's values it gives.
    pub(crate) picture_style: usize,
    pub(crate) picture_styles: BTreeMap<&'static str, usize>,
    pub(crate) picture_control_versions: BTreeMap<String, usize>,
    pub(crate) picture_control_named_as_base: usize,
    pub(crate) picture_control_named_otherwise: usize,
    pub(crate) picture_style_values: BTreeMap<(&'static str, usize), usize>,
    /// Files with a dynamic range optimization, by the maker's word for
    /// the setting and the step's name, such as ("Active D-Lighting",
    /// "Auto").
    pub(crate) dynamic_range_optimization: usize,
    pub(crate) dynamic_range_optimizations: BTreeMap<(&'static str, &'static str), usize>,
    /// Files with a high dynamic range setting, by the maker's word for it
    /// and whether it was on; and the parts the settings give, by part and
    /// value, such as "strength Auto".
    pub(crate) high_dynamic_range: usize,
    pub(crate) high_dynamic_ranges: BTreeMap<(&'static str, bool), usize>,
    pub(crate) high_dynamic_range_parts: BTreeMap<String, usize>,
    /// Files with a high ISO noise reduction, by step; with a long
    /// exposure noise reduction, by choice; and with a multi-frame noise
    /// reduction, and how many say on.
    pub(crate) high_iso_noise_reduction: usize,
    pub(crate) high_iso_noise_reductions: BTreeMap<&'static str, usize>,
    pub(crate) long_exposure_noise_reduction: usize,
    pub(crate) long_exposure_noise_reductions: BTreeMap<&'static str, usize>,
    pub(crate) multi_frame_noise_reduction: usize,
    pub(crate) multi_frame_noise_reduction_on: usize,
    /// Files with a vignetting correction, with a distortion correction
    /// and with a chromatic aberration correction, each by the maker's word
    /// for the setting and the value's name, such as ("Vignette control",
    /// "Normal").
    pub(crate) vignetting_correction: usize,
    pub(crate) vignetting_corrections: BTreeMap<(&'static str, &'static str), usize>,
    pub(crate) distortion_correction: usize,
    pub(crate) distortion_corrections: BTreeMap<(&'static str, &'static str), usize>,
    pub(crate) chromatic_aberration_correction: usize,
    pub(crate) chromatic_aberration_corrections: BTreeMap<(&'static str, &'static str), usize>,
    /// Files with a setting that one maker alone has and that has no count
    /// of its own, by the getter and the value.
    pub(crate) one_makers_settings: BTreeMap<(&'static str, String), usize>,
    /// Files with a scene, by the maker's word for the setting and the
    /// scene's name: Nikon's text as the camera writes it, a camera's own
    /// word and never anything a person typed, or the name of Sony's.
    pub(crate) scene: usize,
    pub(crate) scenes: BTreeMap<(&'static str, String), usize>,
}

impl SettingsTally {
    /// Counts the version of the Picture Control record that `file`'s
    /// MakerNote holds, when the file gives a Picture Control: the first
    /// four bytes of 0x0023, else of 0x00BD, as the raw view reads them.
    /// The getters do not give the version.
    pub(crate) fn record_versions<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        /// Nikon's PictureControlData, and the Coolpix bodies' copy.
        const PICTURE_CONTROL: [u16; 2] = [0x0023, 0x00BD];
        let settings = file.metadata().camera_settings();
        if !matches!(settings.picture_style(), Some(PictureStyle::Nikon(_))) {
            return;
        }
        let entries = file.entries();
        let version = PICTURE_CONTROL
            .iter()
            .find_map(|&tag| entries.entry(Directory::MakerNote, tag))
            .and_then(|entry| file.read_value(&entry).ok())
            .and_then(|value| {
                let bytes = value.as_bytes()?;
                Some(String::from_utf8_lossy(bytes.get(..4)?).into_owned())
            })
            .unwrap_or_else(|| "unread".into());
        *self.picture_control_versions.entry(version).or_default() += 1;
    }

    /// Counts whether `file`'s image area and raw size came from raw-files'
    /// table of bodies rather than from a tag the file records. The getters
    /// cannot tell, so the raw view does: an image area given where Nikon's
    /// MakerNote holds no CropHiSpeed (0x001B), or one whose first value is
    /// 0, "off", came from the table; so did a raw size given where the
    /// MakerNote holds no ImageSizeRAW (0x003E). A Canon file's image area came from
    /// the table unless its AspectInfo (0x009A) says 13, the crop to APS-C. A Sony file never gives
    /// either from the table, and gives neither value at all.
    pub(crate) fn record_table<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        /// Nikon's CropHiSpeed.
        const CROP_HI_SPEED: u16 = 0x001B;
        /// Canon's AspectInfo.
        const ASPECT_INFO: u16 = 0x009A;
        /// Nikon's ImageSizeRAW.
        const IMAGE_SIZE_RAW: u16 = 0x003E;
        let settings = file.metadata().camera_settings();
        let entries = file.entries();
        if settings.image_area().is_some() {
            let off = if file.metadata().camera().make() == Some(Make::Canon) {
                let info = entries.entry(Directory::MakerNote, ASPECT_INFO);
                !info.is_some_and(|entry| {
                    matches!(
                        file.read_value(&entry),
                        Ok(Value::Long(values)) if values.first() == Some(&13)
                    )
                })
            } else {
                match entries.entry(Directory::MakerNote, CROP_HI_SPEED) {
                    None => true,
                    Some(entry) => matches!(
                        file.read_value(&entry),
                        Ok(Value::Short(values)) if values.first() == Some(&0)
                    ),
                }
            };
            self.image_area_from_table += usize::from(off);
        }
        // Canon's comes from a record, never from the table.
        if settings.raw_image_size().is_some()
            && file.metadata().camera().make() == Some(Make::Nikon)
            && entries
                .entry(Directory::MakerNote, IMAGE_SIZE_RAW)
                .is_none()
        {
            self.raw_image_size_from_table += 1;
        }
    }

    /// Counts the camera settings `metadata` has.
    pub(crate) fn record(&mut self, metadata: &Metadata) {
        /// Counts one more file with the setting, in `total`, and one more
        /// with its kind `name`, in `by_kind`.
        fn count(
            total: &mut usize,
            by_kind: &mut BTreeMap<&'static str, usize>,
            name: &'static str,
        ) {
            *total += 1;
            *by_kind.entry(name).or_default() += 1;
        }
        let settings = metadata.camera_settings();
        if let Some(program) = settings.exposure_program() {
            count(
                &mut self.exposure_program,
                &mut self.exposure_programs,
                program.name(),
            );
        }
        if let Some(mode) = settings.metering_mode() {
            count(
                &mut self.metering_mode,
                &mut self.metering_modes,
                mode.name(),
            );
        }
        if let Some(flash) = settings.flash() {
            self.flash += 1;
            self.flash_fired += usize::from(flash.has_fired());
            match flash.mode() {
                Some(mode) => *self.flash_modes.entry(mode.name()).or_default() += 1,
                None => self.flash_without_mode += 1,
            }
            self.flash_red_eye_reduction += usize::from(flash.red_eye_reduction());
            if let Some(detected) = flash.return_light() {
                self.flash_return_light += 1;
                self.flash_return_light_detected += usize::from(detected);
            }
            if let Some(source) = flash.source() {
                count(
                    &mut self.flash_source,
                    &mut self.flash_sources,
                    source.name(),
                );
            }
            if let Some(control) = flash.control() {
                count(
                    &mut self.flash_control,
                    &mut self.flash_controls,
                    control.name(),
                );
            }
            if let Some(sync) = flash.sync() {
                count(&mut self.flash_sync, &mut self.flash_syncs, sync.name());
            }
            if let Some(compensation) = flash.compensation() {
                self.flash_compensation += 1;
                self.flash_compensation_not_zero += usize::from(compensation.numerator != 0);
            }
        }
        let white_balance = settings.white_balance();
        if let Some(mode) = white_balance.mode() {
            count(
                &mut self.white_balance_mode,
                &mut self.white_balance_modes,
                mode.name(),
            );
        }
        if let Some(temperature) = white_balance.color_temperature() {
            self.color_temperature += 1;
            self.color_temperature_range = Some(match self.color_temperature_range {
                Some((lowest, highest)) => (lowest.min(temperature), highest.max(temperature)),
                None => (temperature, temperature),
            });
        }
        if let Some(fine_tune) = white_balance.fine_tune() {
            let (amber_blue, green_magenta) = (fine_tune.amber_blue(), fine_tune.green_magenta());
            self.fine_tune += 1;
            *self
                .fine_tunes
                .entry((
                    (amber_blue.numerator, amber_blue.denominator),
                    (green_magenta.numerator, green_magenta.denominator),
                ))
                .or_default() += 1;
        }
        if let Some(shutter) = settings.shutter() {
            count(&mut self.shutter, &mut self.shutters, shutter.name());
        }
        if let Some(on) = settings.electronic_front_curtain_setting() {
            self.electronic_front_curtain += 1;
            self.electronic_front_curtain_on += usize::from(on);
        }
        if let Some(area) = settings.image_area() {
            count(&mut self.image_area, &mut self.image_areas, area.name());
        }
        if let Some(setting) = settings.aps_c_capture_setting() {
            let width = metadata.raw_size().map(|size| size.width);
            *self.aps_c_capture.entry((setting, width)).or_default() += 1;
            self.aps_c_capture_bodies.insert(body(metadata.camera()));
        }
        if let Some(size) = settings.raw_image_size() {
            count(
                &mut self.raw_image_size,
                &mut self.raw_image_sizes,
                size.name(),
            );
        }
        if let Some(color_space) = settings.color_space() {
            count(
                &mut self.color_space,
                &mut self.color_spaces,
                color_space.name(),
            );
        }
        if let Some(mode) = settings.focus_area_mode() {
            count(
                &mut self.focus_area_mode,
                &mut self.focus_area_modes,
                mode.name(),
            );
        }
        if let Some(mode) = settings.focus_mode() {
            count(&mut self.focus_mode, &mut self.focus_modes, mode.name());
        }
        if let Some(fine_tune) = settings.af_fine_tune() {
            self.af_fine_tune += 1;
            self.af_fine_tune_on += usize::from(fine_tune.is_on());
            self.af_fine_tune_tele += usize::from(fine_tune.tele_value().is_some());
        }
        if let Some(stabilization) = settings.stabilization() {
            self.stabilization += 1;
            self.stabilization_on += usize::from(stabilization.is_on());
            if let Some(mode) = stabilization.mode() {
                *self.stabilization_modes.entry(mode.name()).or_default() += 1;
            }
        }
        if let Some(on) = settings.auto_iso() {
            self.auto_iso += 1;
            self.auto_iso_on += usize::from(on);
            if metadata.camera().make() == Some(Make::Sony) {
                self.sony_auto_iso += 1;
                self.sony_auto_iso_on += usize::from(on);
                self.sony_auto_iso_bodies.insert(body(metadata.camera()));
            }
        }
        if let Some(fine_tune) = settings.exposure_fine_tune() {
            self.exposure_fine_tune += 1;
            self.exposure_fine_tune_not_zero += usize::from(fine_tune.numerator != 0);
        }
        if let Some(mode) = settings.release_mode() {
            count(&mut self.release_mode, &mut self.release_modes, mode.name());
        }
        if let Some(bracketing) = settings.bracketing() {
            count(
                &mut self.bracketing,
                &mut self.bracketings,
                bracketing.name(),
            );
        }
        if let Some(on) = settings.daylight_saving_time() {
            self.daylight_saving_time += 1;
            self.daylight_saving_time_on += usize::from(on);
        }
        if let Some(slot) = white_balance.preset_slot() {
            self.preset_slot += 1;
            *self.preset_slots.entry(slot).or_default() += 1;
        }
        if let Some(lamp) = white_balance.fluorescent_lamp() {
            count(
                &mut self.fluorescent_lamp,
                &mut self.fluorescent_lamps,
                lamp.name(),
            );
        }
        if let Some(bits) = settings.raw_bit_depth() {
            self.raw_bit_depth += 1;
            *self.raw_bit_depths.entry(bits).or_default() += 1;
        }
        if let Some(compression) = settings.raw_compression() {
            count(
                &mut self.raw_compression,
                &mut self.raw_compressions,
                compression.name(),
            );
        }
        if let Some(quality) = settings.jpeg_quality() {
            count(
                &mut self.jpeg_quality,
                &mut self.jpeg_qualities,
                quality.name(),
            );
        }
        if let Some(compression) = settings.jpeg_compression() {
            count(
                &mut self.jpeg_compression,
                &mut self.jpeg_compressions,
                compression.name(),
            );
        }
        if let Some(contrast) = settings.contrast() {
            count(&mut self.contrast, &mut self.contrasts, contrast.name());
        }
        if let Some(saturation) = settings.saturation() {
            count(
                &mut self.saturation,
                &mut self.saturations,
                saturation.name(),
            );
        }
        if let Some(sharpness) = settings.sharpness() {
            count(&mut self.sharpness, &mut self.sharpnesses, sharpness.name());
        }
        if let Some(scene) = settings.scene_capture_type() {
            count(
                &mut self.scene_capture_type,
                &mut self.scene_capture_types,
                scene.name(),
            );
        }
        if let Some(custom) = settings.custom_rendered() {
            self.custom_rendered += 1;
            self.custom_rendered_on += usize::from(custom);
        }
        if let Some(gain) = settings.gain_control() {
            count(&mut self.gain_control, &mut self.gain_controls, gain.name());
        }
        if let Some(style) = settings.picture_style() {
            count(
                &mut self.picture_style,
                &mut self.picture_styles,
                style.setting_name(),
            );
            let values = match style {
                PictureStyle::Nikon(control) => {
                    if control.name().is_some() && control.name() == control.base() {
                        self.picture_control_named_as_base += 1;
                    } else {
                        self.picture_control_named_otherwise += 1;
                    }
                    [
                        control.quick_adjust(),
                        control.quick_sharp(),
                        control.sharpening(),
                        control.mid_range_sharpening(),
                        control.clarity(),
                        control.contrast(),
                        control.brightness(),
                        control.saturation(),
                        control.hue(),
                        control.toning_saturation(),
                    ]
                    .iter()
                    .flatten()
                    .count()
                }
                PictureStyle::Sony(SonyPictureStyle::CreativeStyle(style)) => {
                    [style.contrast(), style.saturation(), style.sharpness()]
                        .iter()
                        .flatten()
                        .count()
                }
                PictureStyle::Sony(SonyPictureStyle::CreativeLook(look)) => {
                    [look.contrast(), look.saturation(), look.sharpness()]
                        .iter()
                        .flatten()
                        .count()
                }
                PictureStyle::Canon(style) => [
                    style.sharpness(),
                    style.sharpness_fineness(),
                    style.sharpness_threshold(),
                    style.contrast(),
                    style.saturation(),
                    style.color_tone(),
                ]
                .iter()
                .flatten()
                .count(),
                _ => 0,
            };
            *self
                .picture_style_values
                .entry((style.setting_name(), values))
                .or_default() += 1;
        }
        if let Some(optimization) = settings.dynamic_range_optimization() {
            self.dynamic_range_optimization += 1;
            *self
                .dynamic_range_optimizations
                .entry((optimization.setting_name(), optimization.name()))
                .or_default() += 1;
        }
        if let Some(setting) = settings.high_dynamic_range() {
            self.high_dynamic_range += 1;
            *self
                .high_dynamic_ranges
                .entry((setting.setting_name(), setting.is_on()))
                .or_default() += 1;
            let ev = |ev: raw_files::Rational| format!("{ev} EV");
            let parts = match setting {
                HighDynamicRange::Nikon(hdr) => [
                    hdr.strength()
                        .map(|strength| format!("strength {strength}")),
                    hdr.exposure_differential()
                        .map(|differential| match differential {
                            HdrExposureDifferential::Ev(value) => {
                                format!("exposure differential {}", ev(value))
                            }
                            _ => "exposure differential auto".to_string(),
                        }),
                    hdr.smoothing()
                        .map(|smoothing| format!("smoothing {smoothing}")),
                ],
                HighDynamicRange::Sony(auto_hdr) => [
                    auto_hdr
                        .exposure_difference()
                        .map(|difference| match difference {
                            AutoHdrExposureDifference::Ev(value) => {
                                format!("exposure difference {}", ev(value))
                            }
                            _ => "exposure difference auto".to_string(),
                        }),
                    None,
                    None,
                ],
                _ => [None, None, None],
            };
            for part in parts.into_iter().flatten() {
                *self.high_dynamic_range_parts.entry(part).or_default() += 1;
            }
        }
        if let Some(step) = settings.high_iso_noise_reduction() {
            count(
                &mut self.high_iso_noise_reduction,
                &mut self.high_iso_noise_reductions,
                step.name(),
            );
        }
        if let Some(choice) = settings.long_exposure_noise_reduction() {
            count(
                &mut self.long_exposure_noise_reduction,
                &mut self.long_exposure_noise_reductions,
                choice.name(),
            );
        }
        if let Some(on) = settings.multi_frame_noise_reduction() {
            self.multi_frame_noise_reduction += 1;
            self.multi_frame_noise_reduction_on += usize::from(on);
        }
        if let Some(correction) = settings.vignetting_correction() {
            self.vignetting_correction += 1;
            *self
                .vignetting_corrections
                .entry((correction.setting_name(), correction.name()))
                .or_default() += 1;
        }
        if let Some(correction) = settings.distortion_correction() {
            self.distortion_correction += 1;
            *self
                .distortion_corrections
                .entry((correction.setting_name(), correction.name()))
                .or_default() += 1;
        }
        if let Some(correction) = settings.chromatic_aberration_correction() {
            self.chromatic_aberration_correction += 1;
            *self
                .chromatic_aberration_corrections
                .entry((correction.setting_name(), correction.name()))
                .or_default() += 1;
        }
        let values = [
            (
                "highlight_tone_priority",
                settings
                    .highlight_tone_priority()
                    .map(|step| step.to_string()),
            ),
            ("hdr_pq", settings.hdr_pq().map(|on| on.to_string())),
            ("clarity", settings.clarity().map(|level| level.to_string())),
            (
                "dual_pixel_raw",
                settings.dual_pixel_raw().map(|on| on.to_string()),
            ),
            (
                "anti_flicker_shooting",
                settings.anti_flicker_shooting().map(|on| on.to_string()),
            ),
            (
                "multiple_exposure",
                settings
                    .multiple_exposure()
                    .map(|merged| merged.is_on().to_string()),
            ),
            (
                "digital_lens_optimizer",
                settings
                    .digital_lens_optimizer()
                    .map(|step| step.to_string()),
            ),
        ];
        for (getter, value) in values {
            if let Some(value) = value {
                *self.one_makers_settings.entry((getter, value)).or_default() += 1;
            }
        }
        if let Some(scene) = settings.scene() {
            self.scene += 1;
            *self
                .scenes
                .entry((scene.setting_name(), scene.name().to_string()))
                .or_default() += 1;
        }
    }
}

#[test]
fn the_settings_tally_counts_the_aps_c_capture_setting_by_raw_width_and_its_bodies() {
    use raw_files::{Camera, CameraSettings};

    // Two raw files of one body with the setting off, one of them cropped,
    // one with it on, a JPEG, and a file with no setting.
    let file = |model: &str, setting: Option<ApsCCapture>, width: Option<u32>| {
        let mut settings = CameraSettings::default();
        if let Some(setting) = setting {
            settings = settings.with_aps_c_capture_setting(setting);
        }
        let mut metadata = Metadata::default()
            .with_camera(Camera::default().with_recorded_model(model))
            .with_camera_settings(settings);
        if let Some(width) = width {
            metadata = metadata.with_raw_size(Size {
                width,
                height: 2832,
            });
        }
        metadata
    };
    let mut tally = SettingsTally::default();
    for metadata in [
        file("ILCE-7S", Some(ApsCCapture::Off), Some(4240)),
        file("ILCE-7S", Some(ApsCCapture::Off), Some(4240)),
        file("ILCE-7S", Some(ApsCCapture::Off), Some(2816)),
        file("ILCE-7M2", Some(ApsCCapture::On), Some(3936)),
        file("ILCE-7M2", Some(ApsCCapture::Off), None),
        file("ILCE-9", None, Some(6000)),
    ] {
        tally.record(&metadata);
    }
    assert_eq!(
        tally.aps_c_capture,
        BTreeMap::from([
            ((ApsCCapture::Off, None), 1),
            ((ApsCCapture::Off, Some(2816)), 1),
            ((ApsCCapture::Off, Some(4240)), 2),
            ((ApsCCapture::On, Some(3936)), 1),
        ])
    );
    assert_eq!(tally.aps_c_capture_bodies.len(), 2);
}

#[test]
fn the_settings_tally_counts_sonys_auto_iso_and_its_bodies() {
    use raw_files::{Camera, CameraSettings};

    // Sony files of two bodies, with auto ISO on and off, one with none,
    // and a Nikon file, counted in the total alone.
    let file = |make: &str, model: &str, on: Option<bool>| {
        let mut settings = CameraSettings::default();
        if let Some(on) = on {
            settings = settings.with_auto_iso(on);
        }
        Metadata::default()
            .with_camera(
                Camera::default()
                    .with_recorded_make(make)
                    .with_recorded_model(model),
            )
            .with_camera_settings(settings)
    };
    let mut tally = SettingsTally::default();
    for metadata in [
        file("SONY", "ILCE-7M2", Some(true)),
        file("SONY", "ILCE-7M2", Some(true)),
        file("SONY", "ILCE-7M2", Some(false)),
        file("SONY", "ILCE-6700", Some(true)),
        file("SONY", "ILCE-9", None),
        file("NIKON CORPORATION", "NIKON Z 9", Some(true)),
    ] {
        tally.record(&metadata);
    }
    assert_eq!((tally.auto_iso, tally.auto_iso_on), (5, 4));
    assert_eq!((tally.sony_auto_iso, tally.sony_auto_iso_on), (4, 3));
    assert_eq!(tally.sony_auto_iso_bodies.len(), 2);
}

#[test]
fn the_settings_tally_counts_the_makernote_settings() {
    use raw_files::{
        AfFineTune, Bracketing, CameraSettings, FocusAreaMode, FocusMode, ImageArea, RawImageSize,
        ReleaseMode, Shutter, SignedRational, Stabilization, StabilizationMode, WhiteBalance,
        WhiteBalanceFineTune,
    };

    let shift = |numerator, denominator| SignedRational {
        numerator,
        denominator,
    };
    let zero = shift(0, 4);
    let towards_amber = WhiteBalanceFineTune::new(shift(-24, 4), zero);
    // Three files with a color temperature each, neither the first the
    // lowest nor the highest, so that both ends of the range must move;
    // the first two with the same shift, the third with another; the
    // electronic front curtain setting on, off and on, so that on and off
    // differ in count. A fourth file has none of the settings.
    let first = CameraSettings::default()
        .with_white_balance(
            WhiteBalance::default()
                .with_color_temperature(4_000)
                .with_fine_tune(towards_amber),
        )
        .with_electronic_front_curtain_setting(true)
        .with_shutter(Shutter::Mechanical)
        .with_image_area(ImageArea::ApsC)
        .with_raw_image_size(RawImageSize::Small)
        .with_focus_area_mode(FocusAreaMode::Auto)
        .with_focus_mode(FocusMode::Continuous)
        .with_af_fine_tune(AfFineTune::on().with_value(-3).with_tele_value(2))
        .with_stabilization(Stabilization::on().with_mode(StabilizationMode::Sport))
        .with_auto_iso(true)
        .with_exposure_fine_tune(shift(-3, 6))
        .with_release_mode(ReleaseMode::Continuous)
        .with_bracketing(Bracketing::Off)
        .with_daylight_saving_time(true);
    let second = CameraSettings::default()
        .with_white_balance(
            WhiteBalance::default()
                .with_color_temperature(3_050)
                .with_fine_tune(towards_amber),
        )
        .with_electronic_front_curtain_setting(false)
        .with_focus_area_mode(FocusAreaMode::Zone)
        .with_focus_mode(FocusMode::Continuous)
        .with_af_fine_tune(AfFineTune::off())
        .with_stabilization(Stabilization::on())
        .with_auto_iso(false)
        .with_exposure_fine_tune(shift(0, 6))
        .with_release_mode(ReleaseMode::Continuous)
        .with_bracketing(Bracketing::WhiteBalance)
        .with_daylight_saving_time(false);
    let third = CameraSettings::default()
        .with_white_balance(
            WhiteBalance::default()
                .with_color_temperature(5_200)
                .with_fine_tune(WhiteBalanceFineTune::new(zero, zero)),
        )
        .with_electronic_front_curtain_setting(true)
        .with_focus_area_mode(FocusAreaMode::Auto)
        .with_focus_mode(FocusMode::Manual)
        .with_af_fine_tune(AfFineTune::off())
        .with_stabilization(Stabilization::off())
        .with_auto_iso(false)
        .with_release_mode(ReleaseMode::Single)
        .with_daylight_saving_time(false);
    let fourth = CameraSettings::default();
    let mut tally = SettingsTally::default();
    for settings in [first, second, third, fourth.clone()] {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!(tally.color_temperature, 3);
    assert_eq!(tally.color_temperature_range, Some((3_050, 5_200)));

    assert_eq!(tally.fine_tune, 3);
    assert_eq!(
        tally.fine_tunes,
        BTreeMap::from([(((-24, 4), (0, 4)), 2), (((0, 4), (0, 4)), 1)])
    );

    assert_eq!(tally.electronic_front_curtain, 3);
    assert_eq!(tally.electronic_front_curtain_on, 2);

    assert_eq!(
        (tally.shutter, tally.image_area, tally.raw_image_size),
        (1, 1, 1)
    );
    assert_eq!(tally.shutters, BTreeMap::from([("Mechanical", 1)]));
    assert_eq!(tally.image_areas, BTreeMap::from([("APS-C", 1)]));
    assert_eq!(tally.raw_image_sizes, BTreeMap::from([("Small", 1)]));

    // The AF-area mode: two files in auto area, one in zone, one with
    // none; the focus mode, two in continuous AF and one in manual
    // focus; AF fine-tune on one file, a zoom tuned at both ends, and off
    // on two.
    assert_eq!(tally.focus_area_mode, 3);
    assert_eq!(
        tally.focus_area_modes,
        BTreeMap::from([("Auto area", 2), ("Zone", 1)])
    );
    assert_eq!(tally.focus_mode, 3);
    assert_eq!(
        tally.focus_modes,
        BTreeMap::from([("Continuous AF", 2), ("Manual focus", 1)])
    );
    assert_eq!(
        (
            tally.af_fine_tune,
            tally.af_fine_tune_on,
            tally.af_fine_tune_tele
        ),
        (3, 1, 1)
    );

    // Stabilization on two files, one in sport mode and one with no mode,
    // and off on one; auto ISO on one of three; the exposure fine-tuning
    // on two, one of them zero; the release mode continuous on two and a
    // single frame on one; the bracketing off on one and white balance on
    // one; daylight saving time on one of three.
    assert_eq!((tally.stabilization, tally.stabilization_on), (3, 2));
    assert_eq!(tally.stabilization_modes, BTreeMap::from([("Sport", 1)]));
    assert_eq!((tally.auto_iso, tally.auto_iso_on), (3, 1));
    assert_eq!(
        (tally.exposure_fine_tune, tally.exposure_fine_tune_not_zero),
        (2, 1)
    );
    assert_eq!(tally.release_mode, 3);
    assert_eq!(
        tally.release_modes,
        BTreeMap::from([("Continuous", 2), ("Single frame", 1)])
    );
    assert_eq!(tally.bracketing, 2);
    assert_eq!(
        tally.bracketings,
        BTreeMap::from([("Off", 1), ("White balance", 1)])
    );
    assert_eq!(
        (tally.daylight_saving_time, tally.daylight_saving_time_on),
        (3, 1)
    );

    // Files without a color temperature leave the range empty.
    let mut without_color_temperature = SettingsTally::default();
    without_color_temperature.record(&Metadata::default().with_camera_settings(fourth));
    assert_eq!(without_color_temperature.color_temperature, 0);
    assert_eq!(without_color_temperature.color_temperature_range, None);
}

#[test]
fn the_settings_tally_counts_what_the_table_of_bodies_gave() {
    // Committed files: the D600's FX frame, crop code 0 and no
    // ImageSizeRAW, both from the table; its DX frame, crop code 2, the
    // raw size alone from the table; its JPEG, the image area alone; and a
    // Z 9 file, whose tags give both.
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let cases = [
        ("nikon-d600/frame-01.nef", (1, 1)),
        ("nikon-d600/frame-49.nef", (0, 1)),
        ("nikon-d600/frame-04.jpg", (1, 0)),
        ("nikon-z9-dx.nef", (0, 0)),
    ];
    let mut total = SettingsTally::default();
    for (name, from_table) in cases {
        let file = CameraFile::open(fixtures.join(name)).unwrap();
        let settings = file.metadata().camera_settings();
        assert!(settings.image_area().is_some(), "{name}");
        let mut tally = SettingsTally::default();
        tally.record_table(&file);
        total.record_table(&file);
        assert_eq!(
            (tally.image_area_from_table, tally.raw_image_size_from_table),
            from_table,
            "{name}"
        );
    }
    assert_eq!(
        (total.image_area_from_table, total.raw_image_size_from_table),
        (2, 2)
    );
}

#[test]
fn the_settings_tally_counts_the_flash() {
    use raw_files::{CameraSettings, Flash, FlashControl, FlashSource, FlashSync, SignedRational};

    let ev = |numerator, denominator| SignedRational {
        numerator,
        denominator,
    };
    // A flash unit that fired, everything recorded; a built-in flash with
    // red-eye reduction, its return light not detected, a compensation of
    // zero; a flash that did not fire, with a sync alone; and a file with
    // no flash.
    let unit = Flash::fired()
        .with_return_light(true)
        .with_source(FlashSource::External)
        .with_control(FlashControl::Manual)
        .with_sync(FlashSync::RearCurtain)
        .with_compensation(ev(-2, 6));
    let built_in = Flash::fired()
        .with_red_eye_reduction(true)
        .with_return_light(false)
        .with_source(FlashSource::BuiltIn)
        .with_control(FlashControl::Ttl)
        .with_sync(FlashSync::FrontCurtain)
        .with_compensation(ev(0, 6));
    let not_fired = Flash::not_fired().with_sync(FlashSync::FrontCurtain);
    let mut tally = SettingsTally::default();
    for flash in [Some(unit), Some(built_in), Some(not_fired), None] {
        let settings = match flash {
            Some(flash) => CameraSettings::default().with_flash(flash),
            None => CameraSettings::default(),
        };
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!((tally.flash, tally.flash_fired), (3, 2));
    assert_eq!(tally.flash_red_eye_reduction, 1);
    assert_eq!(
        (tally.flash_return_light, tally.flash_return_light_detected),
        (2, 1)
    );
    assert_eq!(tally.flash_source, 2);
    assert_eq!(
        tally.flash_sources,
        BTreeMap::from([("Built-in", 1), ("External", 1)])
    );
    assert_eq!(tally.flash_control, 2);
    assert_eq!(
        tally.flash_controls,
        BTreeMap::from([("Manual", 1), ("TTL", 1)])
    );
    assert_eq!(tally.flash_sync, 3);
    assert_eq!(
        tally.flash_syncs,
        BTreeMap::from([("Front curtain", 2), ("Rear curtain", 1)])
    );
    assert_eq!(
        (tally.flash_compensation, tally.flash_compensation_not_zero),
        (2, 1)
    );
}

#[test]
fn the_settings_tally_counts_the_image_quality_and_the_white_balance_parts() {
    use raw_files::{
        CameraSettings, FluorescentLamp, JpegCompression, JpegQuality, RawCompression, WhiteBalance,
    };

    // Two lossless 14-bit raw files, one from preset slot 1; a 12-bit
    // raw file with no compression the library names; a Nikon JPEG, fine
    // and compressed for quality, under a cool white lamp; a Sony JPEG,
    // extra fine, from preset slot 1 too; and a file with none of these.
    let lossless = CameraSettings::default()
        .with_raw_bit_depth(14)
        .with_raw_compression(RawCompression::Lossless);
    let files = [
        lossless
            .clone()
            .with_white_balance(WhiteBalance::default().with_preset_slot(1)),
        lossless,
        CameraSettings::default().with_raw_bit_depth(12),
        CameraSettings::default()
            .with_jpeg_quality(JpegQuality::Fine)
            .with_jpeg_compression(JpegCompression::OptimalQuality)
            .with_white_balance(
                WhiteBalance::default().with_fluorescent_lamp(FluorescentLamp::CoolWhite),
            ),
        CameraSettings::default()
            .with_jpeg_quality(JpegQuality::ExtraFine)
            .with_white_balance(WhiteBalance::default().with_preset_slot(1)),
        CameraSettings::default(),
    ];
    let mut tally = SettingsTally::default();
    for settings in files {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!(tally.raw_bit_depth, 3);
    assert_eq!(tally.raw_bit_depths, BTreeMap::from([(12, 1), (14, 2)]));
    assert_eq!(tally.raw_compression, 2);
    assert_eq!(
        tally.raw_compressions,
        BTreeMap::from([("Lossless compressed", 2)])
    );
    assert_eq!(tally.jpeg_quality, 2);
    assert_eq!(
        tally.jpeg_qualities,
        BTreeMap::from([("Extra fine", 1), ("Fine", 1)])
    );
    assert_eq!(tally.jpeg_compression, 1);
    assert_eq!(
        tally.jpeg_compressions,
        BTreeMap::from([("Optimal quality", 1)])
    );
    assert_eq!(tally.preset_slot, 2);
    assert_eq!(tally.preset_slots, BTreeMap::from([(1, 2)]));
    assert_eq!(tally.fluorescent_lamp, 1);
    assert_eq!(
        tally.fluorescent_lamps,
        BTreeMap::from([("Cool white fluorescent", 1)])
    );
}

#[test]
fn the_settings_tally_counts_exifs_processing_values() {
    use raw_files::{
        CameraSettings, Contrast, GainControl, Saturation, SceneCaptureType, Sharpness,
    };

    // A Nikon file of the Picture Control Landscape, processed hard and
    // marked custom, with a high gain up; a file of every normal value;
    // a phone's file whose scene and rendering codes Exif reserves, so
    // that it gives only its directions; and a file with none of them.
    let files = [
        CameraSettings::default()
            .with_contrast(Contrast::Hard)
            .with_saturation(Saturation::High)
            .with_sharpness(Sharpness::Hard)
            .with_scene_capture_type(SceneCaptureType::Landscape)
            .with_custom_rendered(true)
            .with_gain_control(GainControl::HighGainUp),
        CameraSettings::default()
            .with_contrast(Contrast::Normal)
            .with_saturation(Saturation::Normal)
            .with_sharpness(Sharpness::Normal)
            .with_scene_capture_type(SceneCaptureType::Standard)
            .with_custom_rendered(false)
            .with_gain_control(GainControl::NoAdjustment),
        CameraSettings::default()
            .with_contrast(Contrast::Normal)
            .with_saturation(Saturation::Low)
            .with_sharpness(Sharpness::Soft),
        CameraSettings::default(),
    ];
    let mut tally = SettingsTally::default();
    for settings in files {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!(tally.contrast, 3);
    assert_eq!(
        tally.contrasts,
        BTreeMap::from([("Hard", 1), ("Normal", 2)])
    );
    assert_eq!(tally.saturation, 3);
    assert_eq!(
        tally.saturations,
        BTreeMap::from([("High", 1), ("Low", 1), ("Normal", 1)])
    );
    assert_eq!(tally.sharpness, 3);
    assert_eq!(
        tally.sharpnesses,
        BTreeMap::from([("Hard", 1), ("Normal", 1), ("Soft", 1)])
    );
    assert_eq!(tally.scene_capture_type, 2);
    assert_eq!(
        tally.scene_capture_types,
        BTreeMap::from([("Landscape", 1), ("Standard", 1)])
    );
    assert_eq!((tally.custom_rendered, tally.custom_rendered_on), (2, 1));
    assert_eq!(tally.gain_control, 2);
    assert_eq!(
        tally.gain_controls,
        BTreeMap::from([("High gain up", 1), ("None", 1)])
    );
}

#[test]
fn the_settings_tally_counts_the_picture_style() {
    use raw_files::{
        CameraSettings, CreativeLook, CreativeStyle, PictureControl, PictureControlValue,
    };

    // A preset, a control with a typed name, an unnamed control, a
    // Creative Style with two values, a Creative Look with three, and a
    // file with no style.
    let auto = PictureControlValue::Auto;
    let styles = [
        Some(PictureStyle::from(
            PictureControl::default()
                .with_name("STANDARD")
                .with_base("STANDARD")
                .with_sharpening(auto)
                .with_contrast(auto),
        )),
        Some(PictureStyle::from(
            PictureControl::default()
                .with_name("MINE")
                .with_base("VIVID")
                .with_sharpening(auto)
                .with_contrast(auto),
        )),
        Some(PictureStyle::from(PictureControl::default())),
        Some(PictureStyle::from(
            CreativeStyle::default()
                .with_name("Vivid")
                .with_contrast(0)
                .with_sharpness(0),
        )),
        Some(PictureStyle::from(
            CreativeLook::default()
                .with_contrast(0)
                .with_saturation(0)
                .with_sharpness(4),
        )),
        None,
    ];
    let mut tally = SettingsTally::default();
    for style in styles {
        let settings = match style {
            Some(style) => CameraSettings::default().with_picture_style(style),
            None => CameraSettings::default(),
        };
        tally.record(&Metadata::default().with_camera_settings(settings));
    }
    assert_eq!(tally.picture_style, 5);
    assert_eq!(
        tally.picture_styles,
        BTreeMap::from([
            ("Creative Look", 1),
            ("Creative Style", 1),
            ("Picture Control", 3)
        ])
    );
    assert_eq!(tally.picture_control_named_as_base, 1);
    assert_eq!(tally.picture_control_named_otherwise, 2);
    assert_eq!(
        tally.picture_style_values,
        BTreeMap::from([
            (("Creative Look", 3), 1),
            (("Creative Style", 2), 1),
            (("Picture Control", 0), 1),
            (("Picture Control", 2), 2),
        ])
    );

    // The versions, from the raw view: my D600's JPEG holds 0100 and my
    // Z 9's 0310; the stripped NEF holds no record and gives no style.
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut tally = SettingsTally::default();
    for name in [
        "nikon-d600/frame-04.jpg",
        "nikon-z9-fx.jpg",
        "nikon-z9-dx.jpg",
        "nikon-z9-dx.nef",
    ] {
        let file = CameraFile::open(fixtures.join(name)).unwrap();
        tally.record_versions(&file);
    }
    assert_eq!(
        tally.picture_control_versions,
        BTreeMap::from([("0100".to_string(), 1), ("0310".to_string(), 2)])
    );
}

#[test]
fn the_settings_tally_counts_the_dynamic_range_and_noise_settings() {
    use raw_files::{
        ActiveDLighting, AutoHdr, CameraSettings, DRangeOptimizer, Hdr, HdrStrength,
        HighIsoNoiseReduction, HighlightTonePriority, LongExposureNoiseReduction, Rational,
    };

    // Each maker's settings as a file of each might give them, one file
    // with Auto HDR on at 2.5 EV, and a file with none.
    let nikon = CameraSettings::default()
        .with_dynamic_range_optimization(ActiveDLighting::Auto.into())
        .with_high_dynamic_range(Hdr::on().with_strength(HdrStrength::Auto).into())
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::Normal)
        .with_long_exposure_noise_reduction(LongExposureNoiseReduction::On);
    let sony = CameraSettings::default()
        .with_dynamic_range_optimization(DRangeOptimizer::Auto.into())
        .with_high_dynamic_range(AutoHdr::off().into())
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::Normal)
        .with_long_exposure_noise_reduction(LongExposureNoiseReduction::Off)
        .with_multi_frame_noise_reduction(false);
    let canon = CameraSettings::default()
        .with_highlight_tone_priority(HighlightTonePriority::Enhanced)
        .with_hdr_pq(true);
    let halves = Rational {
        numerator: 5,
        denominator: 2,
    };
    let sony_hdr = CameraSettings::default().with_high_dynamic_range(
        AutoHdr::on()
            .with_exposure_difference(AutoHdrExposureDifference::Ev(halves))
            .into(),
    );
    let mut tally = SettingsTally::default();
    for settings in [nikon, sony, sony_hdr, canon, CameraSettings::default()] {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }
    assert_eq!(
        tally.one_makers_settings,
        BTreeMap::from([
            (("highlight_tone_priority", "Enhanced".to_string()), 1),
            (("hdr_pq", "true".to_string()), 1),
        ])
    );
    assert_eq!(tally.dynamic_range_optimization, 2);
    assert_eq!(
        tally.dynamic_range_optimizations,
        BTreeMap::from([
            (("Active D-Lighting", "Auto"), 1),
            (("D-Range Optimizer", "Auto"), 1)
        ])
    );
    assert_eq!(tally.high_dynamic_range, 3);
    assert_eq!(
        tally.high_dynamic_ranges,
        BTreeMap::from([
            (("Auto HDR", false), 1),
            (("Auto HDR", true), 1),
            (("HDR", true), 1)
        ])
    );
    assert_eq!(
        tally.high_dynamic_range_parts,
        BTreeMap::from([
            ("exposure difference 5/2 EV".to_string(), 1),
            ("strength Auto".to_string(), 1)
        ])
    );
    assert_eq!(tally.high_iso_noise_reduction, 2);
    assert_eq!(
        tally.high_iso_noise_reductions,
        BTreeMap::from([("Normal", 2)])
    );
    assert_eq!(tally.long_exposure_noise_reduction, 2);
    assert_eq!(
        tally.long_exposure_noise_reductions,
        BTreeMap::from([("Off", 1), ("On", 1)])
    );
    assert_eq!(tally.multi_frame_noise_reduction, 1);
    assert_eq!(tally.multi_frame_noise_reduction_on, 0);
}

#[test]
fn the_settings_tally_counts_the_lens_corrections_and_the_scene() {
    use raw_files::{
        AutoDistortionControl, CameraSettings, LensCompensation, Scene, SceneSelection,
        VignetteControl,
    };

    // Each maker's settings as a file of each might give them, two Nikon
    // files in one auto mode, and a file with none.
    let nikon = CameraSettings::default()
        .with_vignetting_correction(VignetteControl::Normal.into())
        .with_distortion_correction(AutoDistortionControl::On.into())
        .with_scene(Scene::Nikon("AUTO".to_string()));
    let sony = CameraSettings::default()
        .with_vignetting_correction(LensCompensation::Auto.into())
        .with_distortion_correction(LensCompensation::Off.into())
        .with_chromatic_aberration_correction(LensCompensation::Auto.into())
        .with_scene(SceneSelection::IntelligentAuto.into());
    let mut tally = SettingsTally::default();
    for settings in [nikon.clone(), nikon, sony, CameraSettings::default()] {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }
    assert_eq!(tally.vignetting_correction, 3);
    assert_eq!(
        tally.vignetting_corrections,
        BTreeMap::from([
            (("Shading Comp.", "Auto"), 1),
            (("Vignette control", "Normal"), 2)
        ])
    );
    assert_eq!(tally.distortion_correction, 3);
    assert_eq!(
        tally.distortion_corrections,
        BTreeMap::from([
            (("Auto distortion control", "On"), 2),
            (("Distortion Comp.", "Off"), 1)
        ])
    );
    assert_eq!(tally.chromatic_aberration_correction, 1);
    assert_eq!(
        tally.chromatic_aberration_corrections,
        BTreeMap::from([(("Chro. Aber. Comp.", "Auto"), 1)])
    );
    assert_eq!(tally.scene, 3);
    assert_eq!(
        tally.scenes,
        BTreeMap::from([
            (("Scene Selection", "Intelligent auto".to_string()), 1),
            (("Scene mode", "AUTO".to_string()), 2)
        ])
    );
}
