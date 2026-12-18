// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the metadata: how many files have each field, and how the
//! sizes are distributed. It counts the bodies that give each kind of lens
//! identifier and the settings of the camera's menus, and names none.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use raw_files::{
    Altitude, Authorship, Camera, CameraSettings, DateTime, DiffractionCompensation, Direction,
    Format, Latitude, Lens, LensIdentifier, Location, Longitude, MenuItem, MenuSetting,
    MenuSettingOrigin, MenuSettings, Metadata, North, Rational,
};

use crate::support::samples::diffraction_agrees;
use crate::{Body, Tally, body, report};

/// How many files have each metadata field, and how the sizes are
/// distributed. Counts only: no value of a text, a time, an exposure or a
/// lens is printed. A few are kept to be counted. The capture times are
/// kept to count the files that share one, and the lenses' identifiers to
/// count how many differ. The bodies ([`Body`]) and the pairs of Model and
/// firmware's text are kept to count how many there are. The makers are
/// counted by the name the library gives each, such as "Nikon", as the
/// camera settings are by the names of their kinds.
#[derive(Default)]
pub(crate) struct MetadataTally {
    /// Files by the maker the library recognizes from their recorded
    /// Make, and files whose recorded Make names no maker.
    pub(crate) makers: BTreeMap<&'static str, usize>,
    pub(crate) make_without_maker: usize,
    /// Files with a name from the library's table, and files with a
    /// recorded Model but no name.
    pub(crate) model: usize,
    pub(crate) recorded_model_without_model: usize,
    /// Files whose text to show breaks one of its rules: it is there
    /// exactly when a Model is recorded; it is the maker's name and the
    /// body's, joined by a space, where the library has both; and it is
    /// the recorded Model wherever the library has no name for the body.
    pub(crate) display_name_not_by_rule: usize,
    pub(crate) recorded_make: usize,
    pub(crate) recorded_model: usize,
    pub(crate) software: usize,
    pub(crate) serial_number: usize,
    /// Files with each text of who made the picture, in the order of
    /// [`AUTHORSHIP_TEXTS`], the camera's owner last.
    pub(crate) authorship: [usize; 8],
    /// Files with a location, then with each of its parts, in the order of
    /// [`LOCATION_PARTS`].
    pub(crate) location: [usize; 5],
    pub(crate) capture_time: usize,
    pub(crate) with_subseconds: usize,
    pub(crate) with_offset: usize,
    /// Files with a digitized time, of which `digitized_time_differs` gave
    /// one other than their capture time, or no capture time.
    pub(crate) digitized_time: usize,
    pub(crate) digitized_time_differs: usize,
    pub(crate) iso: usize,
    pub(crate) exposure_time: usize,
    pub(crate) f_number: usize,
    pub(crate) focal_length: usize,
    pub(crate) focal_length_in_35mm_film: usize,
    pub(crate) exposure_bias: usize,
    pub(crate) lens: usize,
    pub(crate) lens_recorded_model: usize,
    pub(crate) lens_focal_range: usize,
    /// The files that give the lens's identifier, by its kind, as
    /// [`identifier_kind`] names it.
    pub(crate) lens_identifiers: BTreeMap<&'static str, IdentifierCount>,
    /// Files with a lens's name from the library's table, by the name of
    /// the lens's maker.
    pub(crate) lens_makers: BTreeMap<&'static str, usize>,
    /// Files by the camera's maker, as the library recognizes it, or
    /// [`NO_MAKER`], and by where the lens's text to show comes from, in
    /// the order of [`LENS_TEXT_SOURCES`].
    pub(crate) lens_texts: BTreeMap<&'static str, [usize; 4]>,
    /// Files with an F-mount identifier that record a lens model and get
    /// a text built from the range, of which `lens_built_text_differs`
    /// get one other than the recorded model.
    pub(crate) lens_built_text_compared: usize,
    pub(crate) lens_built_text_differs: usize,
    pub(crate) raw_sizes: BTreeMap<(u32, u32), usize>,
    pub(crate) image_sizes: BTreeMap<(u32, u32), usize>,
    /// How many files record each capture time, sub-seconds and offset
    /// included (`DateTime` equality counts both), to count the files whose
    /// time is not their own.
    capture_times: HashMap<DateTime, usize>,
    /// The files that give the settings of the camera's menus.
    pub(crate) menu_settings: MenuSettingsCount,
}

/// How many files give the settings of the camera's menus, on how many
/// bodies, how many settings they give and how many of those have a
/// value's name, and the files by how many settings each gives, which
/// differ by body. The bodies are kept only to count them. The same files
/// are counted by the place their list comes from, its settings'
/// [`origin`](MenuSetting::origin), and those whose list holds settings of
/// two origins, which must stay none: the reader takes a file's list from
/// one place.
///
/// The files of the bodies that write a menu block, the Z 8, Z 9 and
/// Z6III, are also counted three ways: those whose list comes from the
/// block, those whose firmware the reader leaves out, not one whose files
/// were measured, and those of a measured firmware that give no list: a
/// file with no key or no ShotInfo, such as a copy whose serial number
/// was taken out, or a block the reader refuses for its length or its
/// check. Their pairs of Model and firmware's text are kept only to count
/// them.
///
/// The files that give a diffraction compensation are counted by setting,
/// on how many bodies, and those whose diffraction compensation disagrees
/// with their list's item ([`diffraction_agrees`]), which must stay none.
#[derive(Default)]
pub(crate) struct MenuSettingsCount {
    pub(crate) files: usize,
    pub(crate) bodies: BTreeSet<Body>,
    pub(crate) settings: usize,
    pub(crate) named: usize,
    pub(crate) by_settings: BTreeMap<usize, usize>,
    pub(crate) by_origin: BTreeMap<MenuSettingOrigin, usize>,
    pub(crate) two_origins: usize,
    /// Read, left out, no list.
    pub(crate) menu_blocks: [usize; 3],
    /// Each recorded Model with its Software.
    pub(crate) menu_block_firmware: BTreeSet<(String, String)>,
    pub(crate) diffraction: BTreeMap<DiffractionCompensation, usize>,
    pub(crate) diffraction_bodies: BTreeSet<Body>,
    pub(crate) diffraction_disagrees: usize,
}

/// The bodies that write a menu block, by their Model.
const MENU_BLOCK_BODIES: [&str; 3] = ["NIKON Z 8", "NIKON Z 9", "NIKON Z6_3"];

/// The pairs of Model and Software whose menu block the reader reads,
/// where it passes: those the NEF notes measured.
const MENU_BLOCK_PAIRS: [(&str, &str); 4] = [
    ("NIKON Z 9", "Ver.01.00"),
    ("NIKON Z 9", "Ver.05.30"),
    ("NIKON Z 8", "Ver.01.00"),
    ("NIKON Z6_3", "Ver.01.00"),
];

/// How many files give one kind of lens identifier, and the bodies and
/// the identifiers themselves, kept only to count how many differ.
#[derive(Default)]
pub(crate) struct IdentifierCount {
    pub(crate) files: usize,
    pub(crate) bodies: BTreeSet<Body>,
    pub(crate) identifiers: BTreeSet<LensIdentifier>,
}

impl IdentifierCount {
    /// How many of the identifiers that differ have no name in the
    /// library's table of lenses.
    pub(crate) fn without_name(&self) -> usize {
        self.identifiers
            .iter()
            .filter(|&&identifier| {
                Lens::default()
                    .with_identifier(identifier)
                    .model()
                    .is_none()
            })
            .count()
    }
}

/// The name of `identifier`'s kind, as printed: its maker and mount.
fn identifier_kind(identifier: LensIdentifier) -> &'static str {
    match identifier {
        LensIdentifier::NikonF(_) => "Nikon F",
        LensIdentifier::NikonZ(_) => "Nikon Z",
        LensIdentifier::SonyE(_) => "Sony E",
        LensIdentifier::SonyA(_) => "Sony A",
        _ => "another kind",
    }
}

/// What the counts of [`MetadataTally::authorship`] are of, as printed.
pub(crate) const AUTHORSHIP_TEXTS: [&str; 8] = [
    "an artist",
    "a copyright notice",
    "a photographer",
    "an editor",
    "a title",
    "a description",
    "a comment",
    "an owner",
];

/// What the counts of [`MetadataTally::location`] are of, as printed.
pub(crate) const LOCATION_PARTS: [&str; 5] = [
    "a location",
    "an altitude",
    "a GPS time",
    "an image direction",
    "a map datum",
];

/// Where a lens's text to show comes from, as the counts of
/// [`MetadataTally::lens_texts`] are printed: the library's names, the
/// recorded model, the text built from the range, or nowhere.
pub(crate) const LENS_TEXT_SOURCES: [&str; 4] = ["name", "recorded model", "built", "none"];

/// The camera's maker in [`MetadataTally::lens_texts`] for a file whose
/// recorded Make names none, or that records none.
const NO_MAKER: &str = "no maker";

/// The text built from `lens`'s range alone, as the last of
/// `Lens::display_name`'s three gives it: from the four values and, for an
/// F-mount identifier, its lens type byte. The other seven bytes are set to
/// 0, which no row of the library's table holds, so that a lens the table
/// names gets its built text too, and the recorded model is left out.
fn built_text(lens: &Lens) -> Option<String> {
    let mut built = Lens::default()
        .with_min_focal_length(lens.min_focal_length()?)
        .with_max_focal_length(lens.max_focal_length()?)
        .with_f_number_at_min_focal_length(lens.f_number_at_min_focal_length()?)
        .with_f_number_at_max_focal_length(lens.f_number_at_max_focal_length()?);
    if let Some(LensIdentifier::NikonF(bytes)) = lens.identifier() {
        built = built.with_identifier(LensIdentifier::NikonF([0, 0, 0, 0, 0, 0, 0, bytes[7]]));
    }
    built.display_name()
}

impl MetadataTally {
    /// Counts what `metadata` has.
    pub(crate) fn record(&mut self, metadata: &Metadata) {
        let camera = metadata.camera();
        match (camera.make(), camera.recorded_make()) {
            (Some(make), _) => *self.makers.entry(make.name()).or_default() += 1,
            (None, Some(_)) => self.make_without_maker += 1,
            (None, None) => {}
        }
        match (camera.model(), camera.recorded_model()) {
            (Some(_), _) => self.model += 1,
            (None, Some(_)) => self.recorded_model_without_model += 1,
            (None, None) => {}
        }
        let shown = camera.display_name();
        let by_rule = match (camera.make(), camera.model()) {
            (Some(make), Some(model)) => shown == Some(format!("{make} {model}")),
            _ => shown.as_deref() == camera.recorded_model(),
        };
        self.display_name_not_by_rule +=
            usize::from(!by_rule || shown.is_some() != camera.recorded_model().is_some());
        self.recorded_make += usize::from(camera.recorded_make().is_some());
        self.recorded_model += usize::from(camera.recorded_model().is_some());
        self.software += usize::from(metadata.software().is_some());
        self.serial_number += usize::from(camera.serial_number().is_some());
        let authorship = metadata.authorship();
        let texts = [
            authorship.artist(),
            authorship.copyright(),
            authorship.photographer(),
            authorship.editor(),
            authorship.title(),
            authorship.description(),
            authorship.comment(),
            camera.owner_name(),
        ];
        for (count, text) in self.authorship.iter_mut().zip(texts) {
            *count += usize::from(text.is_some());
        }
        if let Some(location) = metadata.location() {
            let parts = [
                true,
                location.altitude().is_some(),
                location.time().is_some(),
                location.image_direction().is_some(),
                location.map_datum().is_some(),
            ];
            for (count, part) in self.location.iter_mut().zip(parts) {
                *count += usize::from(part);
            }
        }
        if let Some(time) = metadata.capture_time() {
            self.capture_time += 1;
            self.with_subseconds += usize::from(time.subsecond_digits() > 0);
            self.with_offset += usize::from(time.offset_minutes().is_some());
            *self.capture_times.entry(time).or_default() += 1;
        }
        if let Some(time) = metadata.digitized_time() {
            self.digitized_time += 1;
            self.digitized_time_differs += usize::from(metadata.capture_time() != Some(time));
        }
        let exposure = metadata.exposure();
        self.iso += usize::from(exposure.iso().is_some());
        self.exposure_time += usize::from(exposure.exposure_time().is_some());
        self.f_number += usize::from(exposure.f_number().is_some());
        self.focal_length += usize::from(exposure.focal_length().is_some());
        self.focal_length_in_35mm_film +=
            usize::from(exposure.focal_length_in_35mm_film().is_some());
        self.exposure_bias += usize::from(exposure.exposure_bias().is_some());
        // A lens with no value is a file that describes none.
        let lens = metadata.lens();
        if *lens != Lens::default() {
            self.lens += 1;
            self.lens_recorded_model += usize::from(lens.recorded_model().is_some());
            self.lens_focal_range +=
                usize::from(lens.min_focal_length().is_some() && lens.max_focal_length().is_some());
        }
        if let Some(identifier) = lens.identifier() {
            let count = self
                .lens_identifiers
                .entry(identifier_kind(identifier))
                .or_default();
            count.files += 1;
            count.bodies.insert(body(camera));
            count.identifiers.insert(identifier);
        }
        if let Some(make) = lens.make() {
            *self.lens_makers.entry(make.name()).or_default() += 1;
        }
        let settings = metadata.menu_settings();
        if !settings.is_empty() {
            let count = &mut self.menu_settings;
            count.files += 1;
            count.bodies.insert(body(camera));
            count.settings += settings.len();
            count.named += settings
                .iter()
                .filter(|setting| setting.value_name().is_some())
                .count();
            *count.by_settings.entry(settings.len()).or_default() += 1;
            let origins: BTreeSet<MenuSettingOrigin> =
                settings.iter().map(MenuSetting::origin).collect();
            match origins.first() {
                Some(&origin) if origins.len() == 1 => {
                    *count.by_origin.entry(origin).or_default() += 1;
                }
                _ => count.two_origins += 1,
            }
        }
        if let Some(model) = camera
            .recorded_model()
            .filter(|model| MENU_BLOCK_BODIES.contains(model))
        {
            let software = metadata.software().unwrap_or_default();
            let measured = MENU_BLOCK_PAIRS.contains(&(model, software));
            let column = match (settings.is_empty(), measured) {
                (false, _) => 0,
                (true, false) => 1,
                (true, true) => 2,
            };
            let count = &mut self.menu_settings;
            count.menu_blocks[column] += 1;
            count
                .menu_block_firmware
                .insert((model.to_owned(), software.to_owned()));
        }
        if let Some(setting) = metadata.camera_settings().diffraction_compensation() {
            let count = &mut self.menu_settings;
            *count.diffraction.entry(setting).or_default() += 1;
            count.diffraction_bodies.insert(body(camera));
        }
        self.menu_settings.diffraction_disagrees += usize::from(!diffraction_agrees(metadata));
        let source = match (lens.model(), lens.recorded_model()) {
            (Some(_), _) => 0,
            (None, Some(_)) => 1,
            (None, None) if lens.display_name().is_some() => 2,
            (None, None) => 3,
        };
        let maker = camera.make().map_or(NO_MAKER, |make| make.name());
        self.lens_texts.entry(maker).or_default()[source] += 1;
        if let (Some(LensIdentifier::NikonF(_)), Some(recorded), Some(built)) =
            (lens.identifier(), lens.recorded_model(), built_text(lens))
        {
            self.lens_built_text_compared += 1;
            self.lens_built_text_differs += usize::from(built != recorded);
        }
        if let Some(size) = metadata.raw_size() {
            *self.raw_sizes.entry((size.width, size.height)).or_default() += 1;
        }
        if let Some(size) = metadata.image_size() {
            *self
                .image_sizes
                .entry((size.width, size.height))
                .or_default() += 1;
        }
    }

    /// How many files record a capture time that another file records too,
    /// sub-seconds and offset included. Two frames of a burst share their
    /// second, and a camera that records hundredths tells them apart: a
    /// change that lost or rounded the sub-seconds would show here.
    pub(crate) fn shared_capture_times(&self) -> usize {
        self.capture_times
            .values()
            .filter(|&&count| count > 1)
            .sum()
    }
}

#[test]
fn the_metadata_tally_counts_the_makers_and_the_names() {
    // Two Nikon bodies, one with a name and one without; a Sony body with
    // a name; a Make that names no maker, with a Model; a Model alone,
    // which gives neither a maker nor a name; and a file with neither.
    let cameras = [
        Camera::default()
            .with_recorded_make("NIKON CORPORATION")
            .with_recorded_model("NIKON Z 9"),
        Camera::default()
            .with_recorded_make("NIKON CORPORATION")
            .with_recorded_model("NIKON D7200"),
        Camera::default()
            .with_recorded_make("SONY")
            .with_recorded_model("ILCE-7M2"),
        Camera::default()
            .with_recorded_make("Sony")
            .with_recorded_model("ILCE-7M2"),
        Camera::default().with_recorded_model("NIKON Z 9"),
        Camera::default(),
    ];
    let mut tally = MetadataTally::default();
    for camera in cameras {
        tally.record(&Metadata::default().with_camera(camera));
    }
    assert_eq!(tally.makers, BTreeMap::from([("Nikon", 2), ("Sony", 1)]));
    assert_eq!(tally.make_without_maker, 1);
    assert_eq!(tally.model, 2);
    assert_eq!(tally.recorded_model_without_model, 3);
    assert_eq!((tally.recorded_make, tally.recorded_model), (4, 5));
    assert_eq!(tally.display_name_not_by_rule, 0);
}

#[test]
fn the_metadata_tally_counts_the_lens_identifiers_by_kind() {
    let camera = |model: &str| Camera::default().with_recorded_model(model);
    let files = [
        // One lens on two bodies, and another on one of them.
        ("D600", Some(LensIdentifier::NikonF([1; 8]))),
        ("D7200", Some(LensIdentifier::NikonF([1; 8]))),
        ("D600", Some(LensIdentifier::NikonF([2; 8]))),
        // One number in three kinds.
        ("Z 9", Some(LensIdentifier::NikonZ(1))),
        ("ILCE-9", Some(LensIdentifier::SonyE(1))),
        ("DSLR-A100", Some(LensIdentifier::SonyA(1))),
        ("D1", None),
    ];
    let mut tally = MetadataTally::default();
    for (model, identifier) in files {
        let lens = match identifier {
            Some(identifier) => Lens::default().with_identifier(identifier),
            None => Lens::default(),
        };
        tally.record(
            &Metadata::default()
                .with_camera(camera(model))
                .with_lens(lens),
        );
    }
    let counts: Vec<_> = tally
        .lens_identifiers
        .iter()
        .map(|(kind, count)| {
            (
                *kind,
                count.files,
                count.bodies.len(),
                count.identifiers.len(),
            )
        })
        .collect();
    assert_eq!(
        counts,
        [
            ("Nikon F", 3, 2, 2),
            ("Nikon Z", 1, 1, 1),
            ("Sony A", 1, 1, 1),
            ("Sony E", 1, 1, 1),
        ]
    );
    // A lens with an identifier alone is a lens.
    assert_eq!(tally.lens, 6);
}

#[test]
fn the_metadata_tally_counts_the_menu_settings_and_their_bodies() {
    // The bank, named, then the flash sync speed, not named.
    let bank = MenuSetting::new(
        MenuItem::ShootingMenuBank,
        1,
        MenuSettingOrigin::SettingsRecord,
    )
    .with_value_name("A");
    let speed = MenuSetting::new(
        MenuItem::FlashSyncSpeed,
        4,
        MenuSettingOrigin::SettingsRecord,
    );
    let settings = |count: usize| {
        [bank.clone(), speed.clone()]
            .into_iter()
            .take(count)
            .fold(MenuSettings::default(), MenuSettings::with_setting)
    };
    let files = [("D6", 2), ("D6", 2), ("Z 6", 1), ("Z 9", 0)];
    let mut tally = MetadataTally::default();
    for (model, count) in files {
        tally.record(
            &Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_menu_settings(settings(count)),
        );
    }
    let menu = &tally.menu_settings;
    assert_eq!((menu.files, menu.bodies.len()), (3, 2));
    assert_eq!((menu.settings, menu.named), (5, 3));
    assert_eq!(menu.by_settings, BTreeMap::from([(1, 1), (2, 2)]));
    assert_eq!(
        menu.by_origin,
        BTreeMap::from([(MenuSettingOrigin::SettingsRecord, 3)])
    );
    assert_eq!(menu.two_origins, 0);
}

#[test]
fn the_metadata_tally_counts_the_menu_settings_by_origin_and_a_list_of_two_origins() {
    let setting = |item, origin| MenuSetting::new(item, 0, origin);
    let list = |origins: &[MenuSettingOrigin]| {
        let items = [MenuItem::ShootingMenuBank, MenuItem::FlashSyncSpeed];
        items
            .into_iter()
            .zip(origins)
            .fold(MenuSettings::default(), |list, (item, &origin)| {
                list.with_setting(setting(item, origin))
            })
    };
    let record = MenuSettingOrigin::SettingsRecord;
    let block = MenuSettingOrigin::MenuBlock;
    // A record's list, two block's lists, and a list of both, which the
    // corpus check refuses.
    let lists = [
        list(&[record, record]),
        list(&[block, block]),
        list(&[block]),
        list(&[record, block]),
    ];
    let mut tally = MetadataTally::default();
    for settings in lists {
        tally.record(&Metadata::default().with_menu_settings(settings));
    }
    let menu = &tally.menu_settings;
    assert_eq!(menu.files, 4);
    assert_eq!(menu.by_origin, BTreeMap::from([(record, 1), (block, 2)]));
    assert_eq!(menu.two_origins, 1);
    let mut output = String::new();
    let tally = Tally {
        metadata: tally,
        ..Tally::default()
    };
    report(&mut output, &BTreeMap::from([(Format::Nef, tally)]), 0, 0)
        .expect("writing to a String never fails");
    let line = "files with menu settings, by origin: {Settings record: 1, Menu block: 2}, \
                files whose menu settings have two origins: 1";
    assert!(output.contains(line), "{output}");
}

#[test]
fn the_metadata_tally_counts_the_menu_blocks_and_their_bodies_and_firmware() {
    let one = MenuSettings::default().with_setting(MenuSetting::new(
        MenuItem::ShootingMenuBank,
        0,
        MenuSettingOrigin::MenuBlock,
    ));
    let files = [
        // Read, refused, read at a measured firmware; one left out; one
        // read on another body; a body that writes no block.
        ("NIKON Z 9", "Ver.05.30", true),
        ("NIKON Z 9", "Ver.05.30", false),
        ("NIKON Z 9", "Ver.05.30", true),
        ("NIKON Z 9", "Ver.05.20", false),
        ("NIKON Z 8", "Ver.01.00", true),
        ("NIKON Z 6_2", "Ver.01.00", true),
    ];
    let mut tally = MetadataTally::default();
    for (model, software, read) in files {
        let settings = if read {
            one.clone()
        } else {
            MenuSettings::default()
        };
        tally.record(
            &Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_software(software)
                .with_menu_settings(settings),
        );
    }
    let menu = &tally.menu_settings;
    assert_eq!(menu.menu_blocks, [3, 1, 1]);
    assert_eq!(menu.menu_block_firmware.len(), 3);
}

#[test]
fn the_metadata_tally_counts_diffraction_compensation_and_where_it_disagrees() {
    let item = |value: i64| {
        MenuSettings::default().with_setting(MenuSetting::new(
            MenuItem::DiffractionCompensation,
            value,
            MenuSettingOrigin::MenuBlock,
        ))
    };
    let set = |setting: DiffractionCompensation| {
        CameraSettings::default().with_diffraction_compensation(setting)
    };
    let files = [
        // On twice and off once, each from its item; a code that gives
        // none; then an "off" with no list, an "on" beside a 0 and no
        // value beside a 1, which disagree.
        ("NIKON Z 9", item(1), set(DiffractionCompensation::On)),
        ("NIKON Z 9", item(1), set(DiffractionCompensation::On)),
        ("NIKON Z 8", item(0), set(DiffractionCompensation::Off)),
        ("NIKON Z 8", item(2), CameraSettings::default()),
        (
            "NIKON D6",
            MenuSettings::default(),
            set(DiffractionCompensation::Off),
        ),
        ("NIKON Z6_3", item(0), set(DiffractionCompensation::On)),
        ("NIKON Z6_3", item(1), CameraSettings::default()),
        // A 1 of another place, which counts its codes apart, and no
        // value: they agree, since the setting is read from a block alone.
        (
            "NIKON D6",
            MenuSettings::default().with_setting(MenuSetting::new(
                MenuItem::DiffractionCompensation,
                1,
                MenuSettingOrigin::SettingsRecord,
            )),
            CameraSettings::default(),
        ),
    ];
    let mut tally = MetadataTally::default();
    for (model, menu, settings) in files {
        tally.record(
            &Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_menu_settings(menu)
                .with_camera_settings(settings),
        );
    }
    let menu = &tally.menu_settings;
    let counts: Vec<_> = menu
        .diffraction
        .iter()
        .map(|(setting, &files)| (setting.name(), files))
        .collect();
    assert_eq!(counts, [("Off", 2), ("On", 3)]);
    assert_eq!(menu.diffraction_bodies.len(), 4);
    assert_eq!(menu.diffraction_disagrees, 3);
}

#[test]
fn the_metadata_tally_counts_the_named_lenses_by_maker() {
    let files = [
        // A lens the table names, twice; a Sigma it names; one it does not.
        LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]),
        LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]),
        LensIdentifier::NikonF([0x9E, 0x38, 0x11, 0x29, 0x34, 0x3C, 0x4B, 0x06]),
        LensIdentifier::NikonF([1; 8]),
        // An E-mount lens it names, and an A-mount number, which it never
        // names.
        LensIdentifier::SonyE(32824),
        LensIdentifier::SonyA(32824),
    ];
    let mut tally = MetadataTally::default();
    for identifier in files {
        tally.record(&Metadata::default().with_lens(Lens::default().with_identifier(identifier)));
    }
    let makers: Vec<_> = tally
        .lens_makers
        .iter()
        .map(|(&maker, &files)| (maker, files))
        .collect();
    assert_eq!(makers, [("Nikon", 2), ("Sigma", 1), ("Sony", 1)]);
    let without_name: Vec<_> = tally
        .lens_identifiers
        .iter()
        .map(|(&kind, count)| (kind, count.without_name()))
        .collect();
    // Of the three F-mount identifiers that differ, one has no name.
    assert_eq!(without_name, [("Nikon F", 1), ("Sony A", 1), ("Sony E", 0)]);
}

/// A 50 mm f/1.4 lens's range, with the identifier and model given.
fn fifty(identifier: Option<LensIdentifier>, model: Option<&str>) -> Lens {
    let fraction = |n, d| Rational::new(n, d).unwrap();
    let mut lens = Lens::default()
        .with_min_focal_length(fraction(500, 10))
        .with_max_focal_length(fraction(500, 10))
        .with_f_number_at_min_focal_length(fraction(14, 10))
        .with_f_number_at_max_focal_length(fraction(14, 10));
    if let Some(identifier) = identifier {
        lens = lens.with_identifier(identifier);
    }
    if let Some(model) = model {
        lens = lens.with_recorded_model(model);
    }
    lens
}

#[test]
fn the_metadata_tally_counts_where_each_lens_text_comes_from() {
    let named = LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]);
    let unnamed = LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA3, 0x06]);
    let nikon = Camera::default().with_recorded_make("NIKON CORPORATION");
    let sony = Camera::default().with_recorded_make("SONY");
    let files = [
        // A named lens, with and without a model; a model; a built text;
        // and nothing.
        (nikon.clone(), fifty(Some(named), Some("50mm f/1.4G"))),
        (nikon.clone(), fifty(Some(named), None)),
        (nikon.clone(), fifty(Some(unnamed), Some("50mm f/1.4G"))),
        (nikon.clone(), fifty(Some(unnamed), None)),
        (nikon.clone(), Lens::default()),
        // A Sony body's fixed lens, and an A-mount number alone; a body
        // whose maker the library does not recognize.
        (sony.clone(), fifty(None, None)),
        (
            sony,
            Lens::default().with_identifier(LensIdentifier::SonyA(24)),
        ),
        (Camera::default(), fifty(None, Some("x"))),
    ];
    let mut tally = MetadataTally::default();
    for (camera, lens) in files {
        tally.record(&Metadata::default().with_camera(camera).with_lens(lens));
    }
    assert_eq!(
        tally.lens_texts,
        BTreeMap::from([
            ("Nikon", [2, 1, 1, 1]),
            ("Sony", [0, 0, 1, 1]),
            (NO_MAKER, [0, 1, 0, 0]),
        ])
    );
    // The two F-mount files with a model: the named lens's is compared
    // too, and both agree.
    assert_eq!(tally.lens_built_text_compared, 2);
    assert_eq!(tally.lens_built_text_differs, 0);
}

#[test]
fn the_metadata_tally_counts_a_built_text_that_differs_from_the_model() {
    let mut tally = MetadataTally::default();
    let files = [
        // Lens type 6 builds `50mm f/1.4G`; type 2 builds a D.
        fifty(
            Some(LensIdentifier::NikonF([1, 0, 0, 0, 0, 0, 0, 6])),
            Some("50mm f/1.4G"),
        ),
        fifty(
            Some(LensIdentifier::NikonF([1, 0, 0, 0, 0, 0, 0, 2])),
            Some("50mm f/1.4G"),
        ),
        // A model with another identifier, or none, is not compared.
        fifty(Some(LensIdentifier::NikonZ(1)), Some("x")),
        fifty(None, Some("x")),
        // Nor is an F-mount lens with no whole range.
        Lens::default()
            .with_identifier(LensIdentifier::NikonF([1; 8]))
            .with_recorded_model("x"),
    ];
    for lens in files {
        tally.record(&Metadata::default().with_lens(lens));
    }
    assert_eq!(
        (
            tally.lens_built_text_compared,
            tally.lens_built_text_differs
        ),
        (2, 1)
    );
}

#[test]
fn the_metadata_tally_counts_each_authorship_text() {
    // Each text alone, the owner among them; a file with all eight; and a
    // file with none.
    let alone = [
        Authorship::default().with_artist("Claude Monet"),
        Authorship::default().with_copyright("Copyright Claude Monet"),
        Authorship::default().with_photographer("Camille Pissarro"),
        Authorship::default().with_editor("Alfred Sisley"),
        Authorship::default().with_title("Impression, soleil levant"),
        Authorship::default().with_description("The port of Le Havre"),
        Authorship::default().with_comment("Painted at dawn"),
    ];
    let all = Authorship::default()
        .with_artist("Claude Monet")
        .with_copyright("Copyright Claude Monet")
        .with_photographer("Camille Pissarro")
        .with_editor("Alfred Sisley")
        .with_title("Impression, soleil levant")
        .with_description("The port of Le Havre")
        .with_comment("Painted at dawn");
    let owner = Camera::default().with_owner_name("Paul Cézanne");
    let mut tally = MetadataTally::default();
    for authorship in alone {
        tally.record(&Metadata::default().with_authorship(authorship));
    }
    tally.record(&Metadata::default().with_camera(owner.clone()));
    tally.record(&Metadata::default().with_authorship(all).with_camera(owner));
    tally.record(&Metadata::default());
    assert_eq!(tally.authorship, [2; 8]);
}

#[test]
fn the_metadata_tally_counts_a_location_and_each_of_its_parts() {
    // A made-up position: the Eiffel Tower's.
    let fraction = |numerator, denominator| Rational::new(numerator, denominator).unwrap();
    let position = Location::new(
        Latitude::north(fraction(48, 1), fraction(514_933, 10_000), fraction(0, 1)).unwrap(),
        Longitude::east(fraction(2, 1), fraction(176_700, 10_000), fraction(0, 1)).unwrap(),
    );
    let altitude = Altitude::above(fraction(35, 1)).unwrap();
    let time = DateTime::new(2024, 5, 1, 8, 20, 30)
        .and_then(|time| time.with_offset_minutes(0))
        .unwrap();
    let direction = Direction::new(fraction(275, 1), North::Magnetic).unwrap();
    // A different number of files for each part, so that a part counted
    // in another's place shows: the datum on four files, the direction on
    // three, the time on two, the altitude on one; then the position alone
    // and a file without a location.
    let with_datum = position.with_map_datum("WGS-84");
    let with_direction = with_datum.clone().with_image_direction(direction);
    let with_time = with_direction.clone().with_time(time);
    let with_altitude = with_time.clone().with_altitude(altitude);
    let mut tally = MetadataTally::default();
    for location in [
        with_altitude,
        with_time,
        with_direction,
        with_datum,
        Location::new(
            Latitude::south(fraction(33, 1), fraction(51, 1), fraction(25, 1)).unwrap(),
            Longitude::east(fraction(151, 1), fraction(12, 1), fraction(55, 1)).unwrap(),
        ),
    ] {
        tally.record(&Metadata::default().with_location(location));
    }
    tally.record(&Metadata::default());
    assert_eq!(tally.location, [5, 1, 2, 3, 4]);
}

#[test]
fn the_metadata_tally_counts_the_digitized_times_and_those_that_differ() {
    // A digitized time equal to the capture time; one later; one on a file
    // without a capture time; and a file with a capture time alone.
    let taken = DateTime::new(2020, 7, 28, 16, 57, 7).unwrap();
    let stored = DateTime::new(2020, 8, 7, 16, 27, 4).unwrap();
    let mut tally = MetadataTally::default();
    for metadata in [
        Metadata::default()
            .with_capture_time(taken)
            .with_digitized_time(taken),
        Metadata::default()
            .with_capture_time(taken)
            .with_digitized_time(stored),
        Metadata::default().with_digitized_time(stored),
        Metadata::default().with_capture_time(taken),
    ] {
        tally.record(&metadata);
    }
    assert_eq!((tally.digitized_time, tally.digitized_time_differs), (3, 2));
}
