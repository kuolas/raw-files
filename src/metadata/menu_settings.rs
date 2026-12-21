// SPDX-License-Identifier: GPL-3.0-or-later

//! The settings of a camera's menus, as the file records them.
//!
//! Nikon records many of a body's menu settings, its custom settings among
//! them, as numbers with no names. raw-files gives them as one list:
//!
//! - [`MenuSettings`]: every setting a file records, in a fixed order.
//! - [`MenuSetting`]: one setting, its value as recorded and the value's
//!   name.
//! - [`MenuSettingOrigin`]: the place of the file a setting's value comes
//!   from.
//! - [`MenuItem`]: which setting, named as the maker's guide names it.
//! - [`Menu`]: the menu a setting belongs to.
//!
//! The settings are Nikon's alone so far. They come from the plain record
//! 0x004E of the MakerNote, which the D6, D7500, D780 and D850 and eight
//! Z bodies write, or from the menu block of the encrypted record
//! ShotInfo, which the Z 8, Z 9 and Z6III write and which is read at the
//! firmware whose files were measured. The two count their codes apart, so
//! each setting says which one its value comes from. The notes on menu
//! settings give each setting, its value's names and where the file holds
//! it
//! ([menu-settings.md](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/menu-settings.md)).
//!
//! Every value can be built without a file, for a caller's tests, as every
//! record of raw-files can.

use std::borrow::Cow;
use std::fmt;

/// The settings of the camera's menus, as the file records them: one
/// [`MenuSetting`] for each item the file records, in the order of
/// [`MenuItem`].
///
/// [`Metadata::menu_settings`](crate::Metadata::menu_settings) gives a
/// file's list. [`setting`](Self::setting) gives one setting by its item,
/// and [`iter`](Self::iter) every one, as [`Entries`](crate::Entries)
/// gives a file's entries.
///
/// The list holds at most one setting per item, and only what the file
/// records: a setting the file does not record is missing, never "off".
/// A setting the file records may be missing too, where its reader cannot
/// tell its value: Nikon's
/// [notes on menu settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#812-menu-settings)
/// name each such case, such as a setting recorded twice with two values.
///
/// A list read from a file comes from one place of the file, so its
/// settings have one [`origin`](MenuSetting::origin); a list a caller
/// builds may mix them.
///
/// `MenuSettings::default()` is a list with no setting. A caller's tests
/// start from it and add settings with [`with_setting`](Self::with_setting).
/// `MenuSettings` has no `FromIterator` or `Extend`, as
/// [`Xmp`](crate::Xmp) has none: it is a record, built as every record of
/// raw-files is.
///
/// # Examples
///
/// Look up a setting, and list them all. Two settings may share a name, as
/// two of the three here do, so each is listed after its menu and the items
/// above it:
///
/// ```
/// use raw_files::{MenuItem, MenuSetting, MenuSettingOrigin, MenuSettings};
///
/// let block = MenuSettingOrigin::MenuBlock;
/// let settings = MenuSettings::default()
///     .with_setting(MenuSetting::new(MenuItem::PhotoFlickerReduction, 0, block).with_value_name("OFF"))
///     .with_setting(MenuSetting::new(MenuItem::AutoBracketingNumberOfShots, 0, block).with_value_name("0F"))
///     .with_setting(MenuSetting::new(MenuItem::MultipleExposureNumberOfShots, 2, block));
/// let bracket = settings.setting(MenuItem::AutoBracketingNumberOfShots);
/// assert_eq!(bracket.and_then(|setting| setting.value_name()), Some("0F"));
/// assert_eq!(settings.len(), 3);
///
/// let mut lines = Vec::new();
/// for setting in &settings {
///     let path = setting.item().path().join(" > ");
///     let value = setting.value().to_string();
///     lines.push(format!("{path}: {}", setting.value_name().unwrap_or(&value)));
/// }
/// assert_eq!(lines, [
///     "Photo shooting menu > Photo flicker reduction: OFF",
///     "Photo shooting menu > Auto bracketing > Number of shots: 0F",
///     "Photo shooting menu > Multiple exposure > Number of shots: 2",
/// ]);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct MenuSettings {
    /// One setting per item, in the order of [`MenuItem`].
    settings: Vec<MenuSetting>,
}

impl MenuSettings {
    /// A list of `settings`, already in the order of [`MenuItem`] with one
    /// setting per item, as the readers build it.
    pub(crate) fn from_sorted(settings: Vec<MenuSetting>) -> Self {
        debug_assert!(settings.windows(2).all(|pair| pair[0].item < pair[1].item));
        MenuSettings { settings }
    }

    /// Every setting, in the order of [`MenuItem`].
    pub fn iter(&self) -> std::slice::Iter<'_, MenuSetting> {
        self.settings.iter()
    }

    /// The number of settings.
    #[must_use]
    pub fn len(&self) -> usize {
        self.settings.len()
    }

    /// Whether the list holds no setting.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.settings.is_empty()
    }

    /// The setting of `item`, or `None` when the file does not record it
    /// or its value cannot be told, as the [type's docs](MenuSettings)
    /// say.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{MenuItem, MenuSetting, MenuSettingOrigin, MenuSettings};
    ///
    /// let delay = MenuSetting::new(MenuItem::SelfTimerDelay, 3, MenuSettingOrigin::SettingsRecord);
    /// let settings = MenuSettings::default().with_setting(delay.with_value_name("10 s"));
    /// let delay = settings.setting(MenuItem::SelfTimerDelay).map(|setting| setting.value());
    /// assert_eq!(delay, Some(3));
    /// assert!(settings.setting(MenuItem::FlashSyncSpeed).is_none());
    /// ```
    #[must_use]
    pub fn setting(&self, item: MenuItem) -> Option<&MenuSetting> {
        let at = self
            .settings
            .binary_search_by(|setting| setting.item.cmp(&item))
            .ok()?;
        self.settings.get(at)
    }

    /// Sets `setting`, in place of the setting of the same item if the
    /// list holds one, and in the order of [`MenuItem`].
    ///
    /// For a caller's tests, as the `with_…` methods of every record.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{MenuItem, MenuSetting, MenuSettingOrigin, MenuSettings};
    ///
    /// let record = MenuSettingOrigin::SettingsRecord;
    /// let settings = MenuSettings::default()
    ///     .with_setting(MenuSetting::new(MenuItem::MaximumShotsPerBurst, 100, record))
    ///     .with_setting(MenuSetting::new(MenuItem::MaximumShotsPerBurst, 200, record));
    /// assert_eq!(settings.len(), 1);
    /// let shots = settings.setting(MenuItem::MaximumShotsPerBurst).map(|setting| setting.value());
    /// assert_eq!(shots, Some(200));
    /// ```
    #[must_use]
    pub fn with_setting(mut self, setting: MenuSetting) -> Self {
        match self
            .settings
            .binary_search_by(|held| held.item.cmp(&setting.item))
        {
            Ok(at) => {
                if let Some(held) = self.settings.get_mut(at) {
                    *held = setting;
                }
            }
            Err(at) => self.settings.insert(at, setting),
        }
        self
    }
}

impl<'a> IntoIterator for &'a MenuSettings {
    type Item = &'a MenuSetting;
    type IntoIter = std::slice::Iter<'a, MenuSetting>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// One setting of the camera's menus: which, the number the file records
/// for it, the place of the file that number comes from, and the number's
/// name where the maker's guide gives one.
///
/// The number is the file's own, and each place counts its codes its own
/// way: the same setting may be 1 in one place a camera records it and 0
/// in another. [`origin`](Self::origin) names the place. Within one place
/// the codes may differ by body too: in Nikon's plain record,
/// Center-weighted area set to Standard is 2 on the D6 and 1 on the Z 6.
/// So two numbers compare where they have one origin and come from one
/// body. Settings of two origins, or of two bodies, are compared by
/// [`value_name`](Self::value_name), where both have one. On every
/// measured file, a body records its settings in one place. A few codes
/// share a name: where a guide names a role but not its second step, such
/// as the rating that a button's role Rating gives, each code is named
/// Rating, and [`value`](Self::value) tells them apart.
///
/// Two settings are equal only when their origins are equal too, so a 1
/// of one place never equals a 1 of the other. `MenuSetting` has no
/// `Default`, since it has no empty state, and is `Clone`, not `Copy`,
/// since the value's name may be a text the caller built.
///
/// # Examples
///
/// ```
/// use raw_files::{MenuItem, MenuSetting, MenuSettingOrigin};
///
/// let item = MenuItem::PhotoFlickerReduction;
/// let setting = MenuSetting::new(item, 2, MenuSettingOrigin::SettingsRecord).with_value_name("OFF");
/// assert_eq!(setting.name(), "Photo flicker reduction");
/// assert_eq!((setting.value(), setting.value_name()), (2, Some("OFF")));
/// assert_eq!(setting.origin(), MenuSettingOrigin::SettingsRecord);
///
/// // A Z body's menu block counts from 0: the same setting, off, is 0
/// // there. The two are not equal, and their names compare.
/// let block = MenuSetting::new(item, 0, MenuSettingOrigin::MenuBlock).with_value_name("OFF");
/// assert_ne!(block, setting);
/// assert_eq!(block.value_name(), setting.value_name());
///
/// // The same number from the two places is not the same setting either.
/// let record = MenuSetting::new(item, 1, MenuSettingOrigin::SettingsRecord);
/// assert_ne!(record, MenuSetting::new(item, 1, MenuSettingOrigin::MenuBlock));
///
/// // A name built at run time, as a caller restoring a stored list has it.
/// let stored = String::from("OFF");
/// let restored = MenuSetting::new(item, 2, MenuSettingOrigin::SettingsRecord).with_value_name(&stored);
/// assert_eq!(restored, setting);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MenuSetting {
    item: MenuItem,
    value: i64,
    origin: MenuSettingOrigin,
    /// Borrowed from the readers' tables, or owned where a caller gave it.
    /// The two are equal, and hash alike, where the texts are.
    value_name: Option<Cow<'static, str>>,
}

impl MenuSetting {
    /// The setting of `item` to `value`, the number as the file records
    /// it in the place `origin` names, with no name for the value.
    ///
    /// This is how the readers start every setting they return, and how a
    /// caller starts one for its tests. The origin is given here, and only
    /// here, so that every setting says where its number comes from as
    /// soon as it is built.
    #[must_use]
    pub fn new(item: MenuItem, value: i64, origin: MenuSettingOrigin) -> Self {
        MenuSetting {
            item,
            value,
            origin,
            value_name: None,
        }
    }

    /// The setting with `name` as its value's name, the maker's words for
    /// the value, such as `OFF` or `10 s`.
    #[must_use]
    pub fn with_value_name(mut self, name: impl Into<String>) -> Self {
        self.value_name = Some(Cow::Owned(name.into()));
        self
    }

    /// As [`with_value_name`](Self::with_value_name), with a name of the
    /// readers' tables, which is borrowed: naming the values of a file's
    /// settings allocates nothing.
    #[must_use]
    pub(crate) fn with_borrowed_value_name(mut self, name: &'static str) -> Self {
        self.value_name = Some(Cow::Borrowed(name));
        self
    }

    /// Whether the value's name is borrowed, as the readers' tests check.
    #[cfg(test)]
    pub(crate) fn borrows_value_name(&self) -> bool {
        matches!(self.value_name, Some(Cow::Borrowed(_)))
    }

    /// Which setting this is.
    #[must_use]
    pub fn item(&self) -> MenuItem {
        self.item
    }

    /// The maker's words for the setting, as
    /// [`item().name()`](MenuItem::name) gives them.
    #[must_use]
    pub fn name(&self) -> &'static str {
        self.item.name()
    }

    /// The number the file records for the setting, as recorded in the
    /// place [`origin`](Self::origin) names.
    ///
    /// An `i64` holds every number the readers give: a signed field gives a
    /// negative number, such as a fine-tuning of the metering below zero,
    /// and a field the maker records in fixed point gives its stored bits
    /// unscaled.
    #[must_use]
    pub fn value(&self) -> i64 {
        self.value
    }

    /// The place of the file the setting's number comes from, as
    /// [`new`](Self::new) was given it. The readers give
    /// [`SettingsRecord`](MenuSettingOrigin::SettingsRecord) for every
    /// setting read from Nikon's plain record 0x004E, and
    /// [`MenuBlock`](MenuSettingOrigin::MenuBlock) for every one read from
    /// a Z body's menu block.
    #[must_use]
    pub fn origin(&self) -> MenuSettingOrigin {
        self.origin
    }

    /// The maker's words for the value, such as `OFF` or `10 s`.
    ///
    /// `None` when the maker's guides give the number no name: a value
    /// that is a count, such as the shots of a burst, a code no guide
    /// offers, or a code off the documented list. Where the documentation
    /// gives a list per group of bodies, also `None` for a code the body's
    /// own list does not name; a body in no group takes a name only where
    /// every list gives the code the same one. A button's role has no name
    /// on a body the notes do not name. A name that holds a unit, such as
    /// `10 s`, is a name like any other.
    #[must_use]
    pub fn value_name(&self) -> Option<&str> {
        self.value_name.as_deref()
    }
}

/// The place of the file a menu setting's number comes from.
///
/// A camera may record its menu settings in more than one place, and each
/// place counts its codes its own way: Nikon's plain record usually counts
/// from 1 and a Z body's menu block from 0, so Photo flicker reduction off
/// is 2 in the one and 0 in the other. A caller reads a setting's
/// [`value`](MenuSetting::value) together with its
/// [`origin`](MenuSetting::origin): two numbers compare where they have one
/// origin and come from one body, and settings of two origins, or of two
/// bodies, are compared by [`value_name`](MenuSetting::value_name). The
/// [notes on menu settings](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/menu-settings.md#4-the-values)
/// give each place's codes.
///
/// `MenuSettingOrigin` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm: another maker's settings, or another place a camera
/// records them in, add a variant. It orders as its variants are listed,
/// and a new variant is added after the existing ones, so an order once
/// observed holds. Its [`name`](Self::name)s, which `Display` writes too,
/// are "Settings record" and "Menu block".
///
/// # Examples
///
/// ```
/// use raw_files::MenuSettingOrigin;
///
/// assert_eq!(MenuSettingOrigin::SettingsRecord.name(), "Settings record");
/// assert_eq!(MenuSettingOrigin::MenuBlock.to_string(), "Menu block");
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MenuSettingOrigin {
    /// Nikon's plain record of settings, tag 0x004E of the MakerNote,
    /// which the D6, D7500, D780 and D850 and eight Z bodies write.
    SettingsRecord,
    /// A Nikon Z body's menu block, inside the encrypted record ShotInfo
    /// of the MakerNote, which the Z 8, Z 9 and Z6III write. It is read at
    /// the firmware whose files were measured.
    MenuBlock,
}

impl MenuSettingOrigin {
    /// The origin's name, for an information panel, such as "Menu block";
    /// the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            MenuSettingOrigin::SettingsRecord => "Settings record",
            MenuSettingOrigin::MenuBlock => "Menu block",
        }
    }
}

impl fmt::Display for MenuSettingOrigin {
    /// Writes [`name`](MenuSettingOrigin::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The menu a setting belongs to, in the maker's words.
///
/// `Menu` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as the guides order the menus.
///
/// # Examples
///
/// ```
/// use raw_files::{Menu, MenuItem};
///
/// assert_eq!(MenuItem::FlashSyncSpeed.menu(), Menu::CustomSettings);
/// assert_eq!(Menu::CustomSettings.to_string(), "Custom settings menu");
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Menu {
    /// The photo shooting menu.
    PhotoShooting,
    /// The video recording menu, which older guides call the movie
    /// shooting menu.
    VideoRecording,
    /// The custom settings menu.
    CustomSettings,
    /// The setup menu.
    Setup,
}

impl Menu {
    /// The menu's name, as the guides write it: `Photo shooting menu`,
    /// `Video recording menu`, `Custom settings menu`, `Setup menu`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Menu::PhotoShooting => "Photo shooting menu",
            Menu::VideoRecording => "Video recording menu",
            Menu::CustomSettings => "Custom settings menu",
            Menu::Setup => "Setup menu",
        }
    }
}

impl fmt::Display for Menu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// A setting of a camera's menus, named as its maker's guide names it.
///
/// One variant per setting, whatever the place in the file that records it.
/// Each variant's documentation gives its row of the settings page, the
/// notes on menu settings that record every setting
/// ([menu-settings.md](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/menu-settings.md),
/// section 3). The order is the page's: the menus as the guides order
/// them, and each menu's settings in the order of the Z 9's guide.
///
/// `MenuItem` is `#[non_exhaustive]`, so match on it with a wildcard arm.
/// A new item takes its place in its menu, between existing ones, and
/// two existing items keep their order. [`MenuSettings`] lists its
/// settings in this order.
///
/// [`name`](Self::name) gives Nikon's words for the setting, and
/// [`menu`](Self::menu) and [`under`](Self::under) where it sits. The
/// words and the place are those of one guide, the Z 9's where it has the
/// item, else the first of a fixed list of others: another body may word
/// the setting otherwise or put it elsewhere. Several settings share a
/// name, such as Number of shots: [`path`](Self::path), the menu's name,
/// the items above and the name, tells them apart.
///
/// # Examples
///
/// ```
/// use raw_files::{Menu, MenuItem};
///
/// let item = MenuItem::AutoBracketingNumberOfShots;
/// assert_eq!(item.name(), "Number of shots");
/// assert_eq!(item.menu(), Menu::PhotoShooting);
/// assert_eq!(item.under(), ["Auto bracketing"]);
/// assert_eq!(item.path().join(" > "), "Photo shooting menu > Auto bracketing > Number of shots");
/// assert_eq!(item.to_string(), "Number of shots");
///
/// // A custom setting sits first under its group.
/// let item = MenuItem::VideoPreviewButton;
/// assert_eq!(item.under(), ["Video", "Custom controls"]);
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MenuItem {
    /// Shooting menu bank, in the photo shooting menu (row 1 of the settings
    /// page).
    ShootingMenuBank,
    /// Extended menu banks, in the photo shooting menu (row 2 of the settings
    /// page).
    ExtendedMenuBanks,
    /// Primary slot selection, in the photo shooting menu (row 3 of the
    /// settings page).
    PrimarySlotSelection,
    /// Role played by card in Slot 2, in the photo shooting menu (row 4 of the
    /// settings page).
    RolePlayedByCardInSlot2,
    /// DX crop alert, under Image area, in the photo shooting menu (row 5 of
    /// the settings page).
    DxCropAlert,
    /// Maximum sensitivity, under ISO sensitivity settings, in the photo
    /// shooting menu (row 6 of the settings page).
    MaximumSensitivity,
    /// Maximum sensitivity with flash, under ISO sensitivity settings, in the
    /// photo shooting menu (row 7 of the settings page).
    MaximumSensitivityWithFlash,
    /// Minimum shutter speed, under ISO sensitivity settings, in the photo
    /// shooting menu (row 8 of the settings page).
    MinimumShutterSpeed,
    /// Diffraction compensation, in the photo shooting menu (row 9 of the
    /// settings page).
    DiffractionCompensation,
    /// Portrait impression balance, in the photo shooting menu (row 10 of the
    /// settings page).
    PortraitImpressionBalance,
    /// Photo flicker reduction, in the photo shooting menu (row 11 of the
    /// settings page).
    PhotoFlickerReduction,
    /// Flicker reduction indicator, under Flicker reduction, in the photo
    /// shooting menu (row 12 of the settings page).
    FlickerReductionIndicator,
    /// High-frequency flicker reduction, in the photo shooting menu (row 13 of
    /// the settings page).
    HighFrequencyFlickerReduction,
    /// AF subject detection options, in the photo shooting menu (row 14 of the
    /// settings page).
    AfSubjectDetectionOptions,
    /// MF subject detection area, in the photo shooting menu (row 15 of the
    /// settings page).
    MfSubjectDetectionArea,
    /// Auto bracketing set, under Auto bracketing, in the photo shooting menu
    /// (row 16 of the settings page).
    AutoBracketingSet,
    /// Number of shots, under Auto bracketing, in the photo shooting menu (row
    /// 17 of the settings page).
    AutoBracketingNumberOfShots,
    /// Increment, under Auto bracketing, in the photo shooting menu (row 18 of
    /// the settings page).
    AutoBracketingIncrement,
    /// Amount, under Auto bracketing, in the photo shooting menu (row 19 of the
    /// settings page).
    AutoBracketingAmount,
    /// Number of shots, under Multiple exposure, in the photo shooting menu
    /// (row 20 of the settings page).
    MultipleExposureNumberOfShots,
    /// Exposure smoothing, under Interval timer shooting, in the photo shooting
    /// menu (row 23 of the settings page).
    ExposureSmoothing,
    /// Interval priority, under Interval timer shooting, in the photo shooting
    /// menu (row 24 of the settings page).
    IntervalPriority,
    /// No. of shots, under Focus shift shooting, in the photo shooting menu
    /// (row 25 of the settings page).
    FocusShiftNumberOfShots,
    /// Focus step width, under Focus shift shooting, in the photo shooting menu
    /// (row 26 of the settings page).
    FocusStepWidth,
    /// Interval until next shot, under Focus shift shooting, in the photo
    /// shooting menu (row 27 of the settings page).
    FocusShiftIntervalUntilNextShot,
    /// First-frame exposure lock, under Focus shift shooting, in the photo
    /// shooting menu (row 28 of the settings page).
    FirstFrameExposureLock,
    /// Pixel shift shooting mode, under Pixel shift shooting, in the photo
    /// shooting menu (row 29 of the settings page).
    PixelShiftShootingMode,
    /// Number of shots, under Pixel shift shooting, in the photo shooting menu
    /// (row 30 of the settings page).
    PixelShiftNumberOfShots,
    /// Delay, under Pixel shift shooting, in the photo shooting menu (row 31 of
    /// the settings page).
    PixelShiftDelay,
    /// Interval until next shot, under Pixel shift shooting, in the photo
    /// shooting menu (row 32 of the settings page).
    PixelShiftIntervalUntilNextShot,
    /// Select user preset, under Auto capture, in the photo shooting menu (row
    /// 33 of the settings page).
    SelectUserPreset,
    /// Video file type, in the video recording menu (row 34 of the settings
    /// page).
    VideoFileType,
    /// Maximum sensitivity, under ISO sensitivity settings, in the video
    /// recording menu (row 35 of the settings page).
    VideoMaximumSensitivity,
    /// Auto ISO control (mode M), under ISO sensitivity settings, in the video
    /// recording menu (row 36 of the settings page).
    VideoAutoIsoControlModeM,
    /// Video flicker reduction, in the video recording menu (row 37 of the
    /// settings page).
    VideoFlickerReduction,
    /// AF-area mode, in the video recording menu (row 38 of the settings page).
    VideoAfAreaMode,
    /// External rec. cntrl (HDMI), in the video recording menu (row 39 of the
    /// settings page).
    ExternalRecCntrlHdmi,
    /// Custom Settings bank, in the custom settings menu (row 40 of the
    /// settings page).
    CustomSettingsBank,
    /// AF-C priority selection, under Focus, in the custom settings menu (row
    /// 41 of the settings page).
    AfCPrioritySelection,
    /// AF-S priority selection, under Focus, in the custom settings menu (row
    /// 42 of the settings page).
    AfSPrioritySelection,
    /// Blocked shot AF response, under Focus > Focus tracking with lock-on, in
    /// the custom settings menu (row 43 of the settings page).
    BlockedShotAfResponse,
    /// Subject motion, under Focus > Focus tracking with lock-on, in the custom
    /// settings menu (row 44 of the settings page).
    SubjectMotion,
    /// Focus points used, under Focus, in the custom settings menu (row 45 of
    /// the settings page).
    FocusPointsUsed,
    /// Store points by orientation, under Focus, in the custom settings menu
    /// (row 46 of the settings page).
    StorePointsByOrientation,
    /// AF activation, under Focus, in the custom settings menu (row 47 of the
    /// settings page).
    AfActivation,
    /// 3D-tracking face-detection, under Focus, in the custom settings menu
    /// (row 48 of the settings page).
    ThreeDTrackingFaceDetection,
    /// Group-area AF (C1), under Focus > Custom groupings (C1/C2), in the
    /// custom settings menu (row 49 of the settings page).
    GroupAreaAfC1,
    /// Auto-area AF starting point, under Focus, in the custom settings menu
    /// (row 50 of the settings page).
    AutoAreaAfStartingPoint,
    /// Focus point persistence, under Focus, in the custom settings menu (row
    /// 51 of the settings page).
    FocusPointPersistence,
    /// Focus mode restrictions, under Focus, in the custom settings menu (row
    /// 52 of the settings page).
    FocusModeRestrictions,
    /// Focus point wrap-around, under Focus, in the custom settings menu (row
    /// 53 of the settings page).
    FocusPointWrapAround,
    /// Manual focus mode, under Focus > Focus point display, in the custom
    /// settings menu (row 54 of the settings page).
    ManualFocusModePointDisplay,
    /// Focus point brightness, under Focus > Focus point options, in the custom
    /// settings menu (row 55 of the settings page).
    FocusPointBrightness,
    /// Dynamic-area AF assist, under Focus > Focus point display, in the custom
    /// settings menu (row 56 of the settings page).
    DynamicAreaAfAssist,
    /// AF-C in-focus display, under Focus > Focus point display, in the custom
    /// settings menu (row 57 of the settings page).
    AfCInFocusDisplay,
    /// Low-light AF, under Focus, in the custom settings menu (row 58 of the
    /// settings page).
    LowLightAf,
    /// Built-in AF-assist illuminator, under Focus, in the custom settings menu
    /// (row 59 of the settings page).
    BuiltInAfAssistIlluminator,
    /// Focus peaking sensitivity, under Focus > Focus peaking, in the custom
    /// settings menu (row 60 of the settings page).
    FocusPeakingSensitivity,
    /// Focus peaking highlight color, under Focus > Focus peaking, in the
    /// custom settings menu (row 61 of the settings page).
    FocusPeakingHighlightColor,
    /// Manual focus ring in AF mode, under Focus, in the custom settings menu
    /// (row 62 of the settings page).
    ManualFocusRingInAfMode,
    /// ISO sensitivity step value, under Metering/exposure, in the custom
    /// settings menu (row 63 of the settings page).
    IsoSensitivityStepValue,
    /// EV steps for exposure cntrl, under Metering/exposure, in the custom
    /// settings menu (row 64 of the settings page).
    EvStepsForExposureCntrl,
    /// Exp./flash comp. step value, under Metering/exposure, in the custom
    /// settings menu (row 65 of the settings page).
    ExpFlashCompStepValue,
    /// Easy exposure compensation, under Metering/exposure, in the custom
    /// settings menu (row 66 of the settings page).
    EasyExposureCompensation,
    /// Matrix metering face detection, under Metering/exposure, in the custom
    /// settings menu (row 67 of the settings page).
    MatrixMeteringFaceDetection,
    /// Center-weighted area, under Metering/exposure, in the custom settings
    /// menu (row 68 of the settings page).
    CenterWeightedArea,
    /// Matrix metering, under Metering/exposure > Fine-tune optimal exposure,
    /// in the custom settings menu (row 69 of the settings page).
    FineTuneMatrixMetering,
    /// Center-weighted metering, under Metering/exposure > Fine-tune optimal
    /// exposure, in the custom settings menu (row 70 of the settings page).
    FineTuneCenterWeightedMetering,
    /// Spot metering, under Metering/exposure > Fine-tune optimal exposure, in
    /// the custom settings menu (row 71 of the settings page).
    FineTuneSpotMetering,
    /// Highlight-weighted metering, under Metering/exposure > Fine-tune optimal
    /// exposure, in the custom settings menu (row 72 of the settings page).
    FineTuneHighlightWeightedMetering,
    /// Keep exp. when f/ changes, under Metering/exposure, in the custom
    /// settings menu (row 73 of the settings page).
    KeepExpWhenFChanges,
    /// Shutter-release button AE-L, under Timers/AE lock, in the custom
    /// settings menu (row 74 of the settings page).
    ShutterReleaseButtonAeL,
    /// Self-timer delay, under Timers/AE lock > Self-timer, in the custom
    /// settings menu (row 75 of the settings page).
    SelfTimerDelay,
    /// Number of shots, under Timers/AE lock > Self-timer, in the custom
    /// settings menu (row 76 of the settings page).
    SelfTimerNumberOfShots,
    /// Interval between shots, under Timers/AE lock > Self-timer, in the custom
    /// settings menu (row 77 of the settings page).
    SelfTimerIntervalBetweenShots,
    /// Playback, under Timers/AE lock > Power off delay, in the custom settings
    /// menu (row 78 of the settings page).
    PowerOffDelayPlayback,
    /// Menus, under Timers/AE lock > Power off delay, in the custom settings
    /// menu (row 79 of the settings page).
    PowerOffDelayMenus,
    /// Information display, under Timers/AE lock > Monitor off delay, in the
    /// custom settings menu (row 80 of the settings page).
    MonitorOffDelayInformationDisplay,
    /// Live view, under Timers/AE lock > Monitor off delay, in the custom
    /// settings menu (row 81 of the settings page).
    MonitorOffDelayLiveView,
    /// Picture review, under Timers/AE lock > Power off delay, in the custom
    /// settings menu (row 82 of the settings page).
    PowerOffDelayPictureReview,
    /// Standby timer, under Timers/AE lock > Power off delay, in the custom
    /// settings menu (row 83 of the settings page).
    StandbyTimer,
    /// Continuous high-speed, under Shooting/display > Continuous shooting
    /// speed, in the custom settings menu (row 84 of the settings page).
    ContinuousHighSpeed,
    /// Continuous low-speed, under Shooting/display > Continuous shooting
    /// speed, in the custom settings menu (row 85 of the settings page).
    ContinuousLowSpeed,
    /// Quiet shutter release, under Shooting/display > Continuous shooting
    /// speed, in the custom settings menu (row 86 of the settings page).
    QuietShutterRelease,
    /// Maximum shots per burst, under Shooting/display, in the custom settings
    /// menu (row 87 of the settings page).
    MaximumShotsPerBurst,
    /// Pre-release burst, under Shooting/display > Pre-Release Capture options,
    /// in the custom settings menu (row 88 of the settings page).
    PreReleaseBurst,
    /// Post-release burst, under Shooting/display > Pre-Release Capture
    /// options, in the custom settings menu (row 89 of the settings page).
    PostReleaseBurst,
    /// Sync. release mode options, under Shooting/display, in the custom
    /// settings menu (row 90 of the settings page).
    SyncReleaseModeOptions,
    /// Exposure delay mode, under Shooting/display, in the custom settings menu
    /// (row 91 of the settings page).
    ExposureDelayMode,
    /// Electronic front-curtain shutter, under Shooting/display, in the custom
    /// settings menu (row 92 of the settings page).
    ElectronicFrontCurtainShutter,
    /// Shutter type, under Shooting/display, in the custom settings menu (row
    /// 93 of the settings page).
    ShutterType,
    /// Extended shutter speeds (M), under Shooting/display, in the custom
    /// settings menu (row 94 of the settings page).
    ExtendedShutterSpeedsM,
    /// File number sequence, under Shooting/display, in the custom settings
    /// menu (row 95 of the settings page).
    FileNumberSequence,
    /// Apply settings to live view, under Shooting/display, in the custom
    /// settings menu (row 96 of the settings page).
    ApplySettingsToLiveView,
    /// Framing grid display, under Shooting/display, in the custom settings
    /// menu (row 97 of the settings page).
    FramingGridDisplay,
    /// Rear control panel, under Shooting/display, in the custom settings menu
    /// (row 98 of the settings page).
    RearControlPanel,
    /// LCD illumination, under Shooting/display, in the custom settings menu
    /// (row 99 of the settings page).
    LcdIllumination,
    /// Display on during burst, under Shooting/display, in the custom settings
    /// menu (row 100 of the settings page).
    DisplayOnDuringBurst,
    /// Optical VR, under Shooting/display, in the custom settings menu (row 101
    /// of the settings page).
    OpticalVr,
    /// Flash sync speed, under Bracketing/flash, in the custom settings menu
    /// (row 102 of the settings page).
    FlashSyncSpeed,
    /// Flash shutter speed, under Bracketing/flash, in the custom settings menu
    /// (row 103 of the settings page).
    FlashShutterSpeed,
    /// Exposure comp. for flash, under Bracketing/flash, in the custom settings
    /// menu (row 104 of the settings page).
    ExposureCompForFlash,
    /// Auto flash ISO sensitivity control, under Bracketing/flash, in the
    /// custom settings menu (row 105 of the settings page).
    AutoFlashIsoSensitivityControl,
    /// Modeling flash, under Bracketing/flash, in the custom settings menu (row
    /// 106 of the settings page).
    ModelingFlash,
    /// Auto bracketing (mode M), under Bracketing/flash, in the custom settings
    /// menu (row 107 of the settings page).
    AutoBracketingModeM,
    /// Bracketing order, under Bracketing/flash, in the custom settings menu
    /// (row 108 of the settings page).
    BracketingOrder,
    /// Flash burst priority, under Bracketing/flash, in the custom settings
    /// menu (row 109 of the settings page).
    FlashBurstPriority,
    /// Bracketing burst options, under Bracketing/flash, in the custom settings
    /// menu (row 110 of the settings page).
    BracketingBurstOptions,
    /// Preview button, under Controls > Custom controls, in the custom settings
    /// menu (row 111 of the settings page).
    PreviewButton,
    /// Fn1 button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 112 of the settings page).
    Fn1Button,
    /// Fn2 button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 113 of the settings page).
    Fn2Button,
    /// Fn3 button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 114 of the settings page).
    Fn3Button,
    /// Fn button for vertical shooting, under Controls > Custom controls
    /// (shooting), in the custom settings menu (row 115 of the settings page).
    VerticalFnButton,
    /// Vertical ISO sensitivity button, under Controls > Custom controls
    /// (shooting), in the custom settings menu (row 116 of the settings page).
    VerticalIsoSensitivityButton,
    /// Protect/Fn4 button, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 117 of the settings page).
    ProtectFn4Button,
    /// AF-ON button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 118 of the settings page).
    AfOnButton,
    /// Sub-selector, under Controls > Custom controls, in the custom settings
    /// menu (row 119 of the settings page).
    SubSelector,
    /// Sub-selector center, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 120 of the settings page).
    SubSelectorCenter,
    /// DISP button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 121 of the settings page).
    DispButton,
    /// OK button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 122 of the settings page).
    OkButton,
    /// WB button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 123 of the settings page).
    WbButton,
    /// Playback button, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 124 of the settings page).
    PlaybackButton,
    /// Video record button, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 125 of the settings page).
    VideoRecordButton,
    /// AF-ON button for vertical shooting, under Controls > Custom controls
    /// (shooting), in the custom settings menu (row 126 of the settings page).
    VerticalAfOnButton,
    /// Metering button, under Controls > Custom controls, in the custom
    /// settings menu (row 127 of the settings page).
    MeteringButton,
    /// ISO sensitivity button, under Controls > Custom controls (shooting), in
    /// the custom settings menu (row 128 of the settings page).
    IsoSensitivityButton,
    /// Exposure compensation button, under Controls > Custom controls
    /// (shooting), in the custom settings menu (row 129 of the settings page).
    ExposureCompensationButton,
    /// Flash mode button, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 130 of the settings page).
    FlashModeButton,
    /// Lens Fn button, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 131 of the settings page).
    LensFnButton,
    /// BKT button, under Controls > Custom controls (shooting), in the custom
    /// settings menu (row 132 of the settings page).
    BktButton,
    /// Lens Fn2 button, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 133 of the settings page).
    LensFn2Button,
    /// Lens control ring, under Controls > Custom controls (shooting), in the
    /// custom settings menu (row 134 of the settings page).
    LensControlRing,
    /// Live view, under Controls > Multi selector center button, in the custom
    /// settings menu (row 135 of the settings page).
    MultiSelectorCenterLiveView,
    /// OK button, under Controls > Custom controls (playback), in the custom
    /// settings menu (row 136 of the settings page).
    PlaybackOkButton,
    /// WB button, under Controls > Custom controls (playback), in the custom
    /// settings menu (row 137 of the settings page).
    PlaybackWbButton,
    /// Playback button, under Controls > Custom controls (playback), in the
    /// custom settings menu (row 138 of the settings page).
    PlaybackPlaybackButton,
    /// Frame advance, under Controls > Custom controls (playback) > Sub-command
    /// dial, in the custom settings menu (row 139 of the settings page).
    FrameAdvance,
    /// BKT button, under Controls > Custom controls (playback), in the custom
    /// settings menu (row 140 of the settings page).
    PlaybackBktButton,
    /// Flash mode button, under Controls > Custom controls (playback), in the
    /// custom settings menu (row 141 of the settings page).
    PlaybackFlashModeButton,
    /// Lens Fn2 button, under Controls > Custom controls (playback), in the
    /// custom settings menu (row 142 of the settings page).
    PlaybackLensFn2Button,
    /// Lens Fn button, under Controls > Custom controls (playback), in the
    /// custom settings menu (row 143 of the settings page).
    PlaybackLensFnButton,
    /// Shutter speed lock, under Controls > Control lock, in the custom
    /// settings menu (row 144 of the settings page).
    ShutterSpeedLock,
    /// Aperture lock, under Controls > Control lock, in the custom settings
    /// menu (row 145 of the settings page).
    ApertureLock,
    /// Autofocus setting, under Controls > Customize command dials > Change
    /// main/sub, in the custom settings menu (row 146 of the settings page).
    ChangeMainSubAutofocusSetting,
    /// Aperture setting, under Controls > Customize command dials, in the
    /// custom settings menu (row 147 of the settings page).
    CommandDialsApertureSetting,
    /// Menus and playback, under Controls > Customize command dials, in the
    /// custom settings menu (row 148 of the settings page).
    CommandDialsMenusAndPlayback,
    /// Multi selector, under Controls, in the custom settings menu (row 149 of
    /// the settings page).
    MultiSelector,
    /// Exposure compensation, under Controls > Reverse dial rotation, in the
    /// custom settings menu (row 150 of the settings page).
    ReverseExposureCompensation,
    /// Shutter speed/aperture, under Controls > Reverse dial rotation, in the
    /// custom settings menu (row 151 of the settings page).
    ReverseShutterSpeedAperture,
    /// Release button to use dial, under Controls, in the custom settings menu
    /// (row 152 of the settings page).
    ReleaseButtonToUseDial,
    /// Reverse indicators, under Controls, in the custom settings menu (row 153
    /// of the settings page).
    ReverseIndicators,
    /// Live view button options, under Controls, in the custom settings menu
    /// (row 154 of the settings page).
    LiveViewButtonOptions,
    /// Reverse ring for focus, under Controls, in the custom settings menu (row
    /// 155 of the settings page).
    ReverseRingForFocus,
    /// Multi selector, under Controls > Assign MB-N11 buttons, in the custom
    /// settings menu (row 156 of the settings page).
    VerticalMultiSelector,
    /// Control ring response, under Controls, in the custom settings menu (row
    /// 157 of the settings page).
    ControlRingResponse,
    /// Flick up, under Controls > Full-frame playback flicks, in the custom
    /// settings menu (row 158 of the settings page).
    FlickUp,
    /// Flick down, under Controls > Full-frame playback flicks, in the custom
    /// settings menu (row 159 of the settings page).
    FlickDown,
    /// Flick advance direction, under Controls > Full-frame playback flicks, in
    /// the custom settings menu (row 160 of the settings page).
    FlickAdvanceDirection,
    /// Prefer sub-selector center, under Controls, in the custom settings menu
    /// (row 161 of the settings page).
    PreferSubSelectorCenter,
    /// Preview button, under Video > Custom controls, in the custom settings
    /// menu (row 162 of the settings page).
    VideoPreviewButton,
    /// Fn1 button, under Video > Custom controls, in the custom settings menu
    /// (row 163 of the settings page).
    VideoFn1Button,
    /// Fn2 button, under Video > Custom controls, in the custom settings menu
    /// (row 164 of the settings page).
    VideoFn2Button,
    /// Fn3 button, under Video > Custom controls, in the custom settings menu
    /// (row 165 of the settings page).
    VideoFn3Button,
    /// Fn button for vertical shooting, under Video > Custom controls, in the
    /// custom settings menu (row 166 of the settings page).
    VideoVerticalFnButton,
    /// AF-ON button, under Video > Custom controls, in the custom settings menu
    /// (row 167 of the settings page).
    VideoAfOnButton,
    /// Sub-selector center, under Video > Custom controls, in the custom
    /// settings menu (row 168 of the settings page).
    VideoSubSelectorCenter,
    /// OK button, under Video > Custom controls, in the custom settings menu
    /// (row 169 of the settings page).
    VideoOkButton,
    /// AF-ON button for vertical shooting, under Video > Custom controls, in
    /// the custom settings menu (row 170 of the settings page).
    VideoVerticalAfOnButton,
    /// Shutter-release button, under Video > Custom controls, in the custom
    /// settings menu (row 171 of the settings page).
    VideoShutterReleaseButton,
    /// Lens control ring, under Video > Custom controls, in the custom settings
    /// menu (row 172 of the settings page).
    VideoLensControlRing,
    /// AF speed, under Video, in the custom settings menu (row 173 of the
    /// settings page).
    AfSpeed,
    /// When to apply, under Video > AF speed, in the custom settings menu (row
    /// 174 of the settings page).
    AfSpeedWhenToApply,
    /// AF tracking sensitivity, under Video, in the custom settings menu (row
    /// 175 of the settings page).
    AfTrackingSensitivity,
    /// Display pattern, under Video > Highlight display, in the custom settings
    /// menu (row 176 of the settings page).
    HighlightDisplayPattern,
    /// Highlight display threshold, under Video > Highlight display, in the
    /// custom settings menu (row 177 of the settings page).
    HighlightDisplayThreshold,
    /// Language, in the setup menu (row 178 of the settings page).
    Language,
    /// Monitor brightness, in the setup menu (row 179 of the settings page).
    MonitorBrightness,
    /// Information display, in the setup menu (row 180 of the settings page).
    InformationDisplay,
    /// Save focus position, in the setup menu (row 181 of the settings page).
    SaveFocusPosition,
    /// Output resolution, under HDMI, in the setup menu (row 182 of the
    /// settings page).
    HdmiOutputResolution,
    /// Output range, under HDMI, in the setup menu (row 183 of the settings
    /// page).
    HdmiOutputRange,
    /// Output data depth, under HDMI > Advanced, in the setup menu (row 184 of
    /// the settings page).
    HdmiOutputDataDepth,
    /// N-Log/HDR (HLG) output options, under HDMI > Advanced, in the setup menu
    /// (row 185 of the settings page).
    HdmiNLogHdrOutputOptions,
    /// View assist, under HDMI > Advanced, in the setup menu (row 186 of the
    /// settings page).
    HdmiViewAssist,
    /// Assign remote (WR) Fn button, in the setup menu (row 187 of the settings
    /// page).
    RemoteFnButton,
    /// USB power delivery, in the setup menu (row 188 of the settings page).
    UsbPowerDelivery,
    /// Energy saving (photo mode), in the setup menu (row 189 of the settings
    /// page).
    EnergySavingPhotoMode,
}

/// Where a [`MenuItem`] sits and how it is named. The path holds each
/// text once: the items above the setting and its name are parts of it.
struct Facts {
    menu: Menu,
    /// The menu's name, the items above the setting, then its name.
    path: &'static [&'static str],
    /// The items above the setting: the path without its first and last
    /// parts.
    under: &'static [&'static str],
    /// The setting's name: the path's last part.
    name: &'static str,
}

impl Facts {
    /// The facts of a setting of `menu` whose path is `path`.
    ///
    /// It is called in a `const` block only, as `facts!` calls it, so a
    /// path of fewer than two parts stops the build, never a program.
    const fn new(menu: Menu, path: &'static [&'static str]) -> Self {
        let Some((_, below_menu)) = path.split_first() else {
            panic!("a menu setting's path starts with its menu's name");
        };
        let Some((name, under)) = below_menu.split_last() else {
            panic!("a menu setting's path ends with its name");
        };
        Facts {
            menu,
            path,
            under,
            name,
        }
    }
}

/// The [`Facts`] of a setting, from its menu, the items above it and its
/// name, built when the crate is compiled. Its path starts with the
/// menu's name, so the path, the items and the name cannot disagree.
macro_rules! facts {
    ($menu:expr, &[$($under:expr),* $(,)?], $name:expr $(,)?) => {
        const {
            const PATH: &[&str] = &[$menu.name(), $($under,)* $name];
            Facts::new($menu, PATH)
        }
    };
}

impl MenuItem {
    /// The maker's words for the setting, as its guide quotes the
    /// camera's menu, such as `Photo flicker reduction`.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.facts().name
    }

    /// The menu the setting belongs to.
    #[must_use]
    pub fn menu(self) -> Menu {
        self.facts().menu
    }

    /// The items above the setting in its menu, the outermost first, such
    /// as `["ISO sensitivity settings"]` for Maximum sensitivity; empty
    /// for a setting at the top of its menu.
    ///
    /// A custom setting starts with its group, in the Z 9's guide's words:
    /// `Focus`, `Metering/exposure`, `Timers/AE lock`, `Shooting/display`,
    /// `Bracketing/flash`, `Controls` or `Video`.
    ///
    /// Two settings may share a name and the items above it, in two menus,
    /// as Maximum sensitivity does in the photo shooting and the video
    /// recording menu. [`path`](Self::path) gives the menu's name too,
    /// which tells every setting apart.
    #[must_use]
    pub fn under(self) -> &'static [&'static str] {
        self.facts().under
    }

    /// The setting's whole path: its menu's name, as [`Menu::name`] gives
    /// it, then the items above the setting, as [`under`](Self::under)
    /// gives them, then the setting's name. So it has at least two parts.
    ///
    /// Two settings may share a name, but no two share a path. A caller
    /// joins the parts with its own separator, as the example does.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::MenuItem;
    ///
    /// let item = MenuItem::AutoBracketingNumberOfShots;
    /// assert_eq!(item.path(), ["Photo shooting menu", "Auto bracketing", "Number of shots"]);
    /// assert_eq!(
    ///     item.path().join(" > "),
    ///     "Photo shooting menu > Auto bracketing > Number of shots"
    /// );
    /// ```
    #[must_use]
    pub fn path(self) -> &'static [&'static str] {
        self.facts().path
    }

    /// Where the setting sits and how it is named, as the notes give it.
    fn facts(self) -> Facts {
        match self {
            MenuItem::ShootingMenuBank => {
                facts!(Menu::PhotoShooting, &[], "Shooting menu bank")
            }
            MenuItem::ExtendedMenuBanks => {
                facts!(Menu::PhotoShooting, &[], "Extended menu banks")
            }
            MenuItem::PrimarySlotSelection => {
                facts!(Menu::PhotoShooting, &[], "Primary slot selection")
            }
            MenuItem::RolePlayedByCardInSlot2 => {
                facts!(Menu::PhotoShooting, &[], "Role played by card in Slot 2")
            }
            MenuItem::DxCropAlert => {
                facts!(Menu::PhotoShooting, &["Image area"], "DX crop alert")
            }
            MenuItem::MaximumSensitivity => facts!(
                Menu::PhotoShooting,
                &["ISO sensitivity settings"],
                "Maximum sensitivity",
            ),
            MenuItem::MaximumSensitivityWithFlash => facts!(
                Menu::PhotoShooting,
                &["ISO sensitivity settings"],
                "Maximum sensitivity with flash",
            ),
            MenuItem::MinimumShutterSpeed => facts!(
                Menu::PhotoShooting,
                &["ISO sensitivity settings"],
                "Minimum shutter speed",
            ),
            MenuItem::DiffractionCompensation => {
                facts!(Menu::PhotoShooting, &[], "Diffraction compensation")
            }
            MenuItem::PortraitImpressionBalance => {
                facts!(Menu::PhotoShooting, &[], "Portrait impression balance")
            }
            MenuItem::PhotoFlickerReduction => {
                facts!(Menu::PhotoShooting, &[], "Photo flicker reduction")
            }
            MenuItem::FlickerReductionIndicator => facts!(
                Menu::PhotoShooting,
                &["Flicker reduction"],
                "Flicker reduction indicator",
            ),
            MenuItem::HighFrequencyFlickerReduction => {
                facts!(Menu::PhotoShooting, &[], "High-frequency flicker reduction")
            }
            MenuItem::AfSubjectDetectionOptions => {
                facts!(Menu::PhotoShooting, &[], "AF subject detection options")
            }
            MenuItem::MfSubjectDetectionArea => {
                facts!(Menu::PhotoShooting, &[], "MF subject detection area")
            }
            MenuItem::AutoBracketingSet => facts!(
                Menu::PhotoShooting,
                &["Auto bracketing"],
                "Auto bracketing set",
            ),
            MenuItem::AutoBracketingNumberOfShots => {
                facts!(Menu::PhotoShooting, &["Auto bracketing"], "Number of shots")
            }
            MenuItem::AutoBracketingIncrement => {
                facts!(Menu::PhotoShooting, &["Auto bracketing"], "Increment")
            }
            MenuItem::AutoBracketingAmount => {
                facts!(Menu::PhotoShooting, &["Auto bracketing"], "Amount")
            }
            MenuItem::MultipleExposureNumberOfShots => facts!(
                Menu::PhotoShooting,
                &["Multiple exposure"],
                "Number of shots",
            ),
            MenuItem::ExposureSmoothing => facts!(
                Menu::PhotoShooting,
                &["Interval timer shooting"],
                "Exposure smoothing",
            ),
            MenuItem::IntervalPriority => facts!(
                Menu::PhotoShooting,
                &["Interval timer shooting"],
                "Interval priority",
            ),
            MenuItem::FocusShiftNumberOfShots => facts!(
                Menu::PhotoShooting,
                &["Focus shift shooting"],
                "No. of shots",
            ),
            MenuItem::FocusStepWidth => facts!(
                Menu::PhotoShooting,
                &["Focus shift shooting"],
                "Focus step width",
            ),
            MenuItem::FocusShiftIntervalUntilNextShot => facts!(
                Menu::PhotoShooting,
                &["Focus shift shooting"],
                "Interval until next shot",
            ),
            MenuItem::FirstFrameExposureLock => facts!(
                Menu::PhotoShooting,
                &["Focus shift shooting"],
                "First-frame exposure lock",
            ),
            MenuItem::PixelShiftShootingMode => facts!(
                Menu::PhotoShooting,
                &["Pixel shift shooting"],
                "Pixel shift shooting mode",
            ),
            MenuItem::PixelShiftNumberOfShots => facts!(
                Menu::PhotoShooting,
                &["Pixel shift shooting"],
                "Number of shots",
            ),
            MenuItem::PixelShiftDelay => {
                facts!(Menu::PhotoShooting, &["Pixel shift shooting"], "Delay")
            }
            MenuItem::PixelShiftIntervalUntilNextShot => facts!(
                Menu::PhotoShooting,
                &["Pixel shift shooting"],
                "Interval until next shot",
            ),
            MenuItem::SelectUserPreset => {
                facts!(Menu::PhotoShooting, &["Auto capture"], "Select user preset")
            }
            MenuItem::VideoFileType => facts!(Menu::VideoRecording, &[], "Video file type"),
            MenuItem::VideoMaximumSensitivity => facts!(
                Menu::VideoRecording,
                &["ISO sensitivity settings"],
                "Maximum sensitivity",
            ),
            MenuItem::VideoAutoIsoControlModeM => facts!(
                Menu::VideoRecording,
                &["ISO sensitivity settings"],
                "Auto ISO control (mode M)",
            ),
            MenuItem::VideoFlickerReduction => {
                facts!(Menu::VideoRecording, &[], "Video flicker reduction")
            }
            MenuItem::VideoAfAreaMode => facts!(Menu::VideoRecording, &[], "AF-area mode"),
            MenuItem::ExternalRecCntrlHdmi => {
                facts!(Menu::VideoRecording, &[], "External rec. cntrl (HDMI)")
            }
            MenuItem::CustomSettingsBank => {
                facts!(Menu::CustomSettings, &[], "Custom Settings bank")
            }
            MenuItem::AfCPrioritySelection => {
                facts!(Menu::CustomSettings, &["Focus"], "AF-C priority selection")
            }
            MenuItem::AfSPrioritySelection => {
                facts!(Menu::CustomSettings, &["Focus"], "AF-S priority selection")
            }
            MenuItem::BlockedShotAfResponse => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus tracking with lock-on"],
                "Blocked shot AF response",
            ),
            MenuItem::SubjectMotion => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus tracking with lock-on"],
                "Subject motion",
            ),
            MenuItem::FocusPointsUsed => {
                facts!(Menu::CustomSettings, &["Focus"], "Focus points used")
            }
            MenuItem::StorePointsByOrientation => facts!(
                Menu::CustomSettings,
                &["Focus"],
                "Store points by orientation",
            ),
            MenuItem::AfActivation => facts!(Menu::CustomSettings, &["Focus"], "AF activation"),
            MenuItem::ThreeDTrackingFaceDetection => facts!(
                Menu::CustomSettings,
                &["Focus"],
                "3D-tracking face-detection",
            ),
            MenuItem::GroupAreaAfC1 => facts!(
                Menu::CustomSettings,
                &["Focus", "Custom groupings (C1/C2)"],
                "Group-area AF (C1)",
            ),
            MenuItem::AutoAreaAfStartingPoint => facts!(
                Menu::CustomSettings,
                &["Focus"],
                "Auto-area AF starting point",
            ),
            MenuItem::FocusPointPersistence => {
                facts!(Menu::CustomSettings, &["Focus"], "Focus point persistence")
            }
            MenuItem::FocusModeRestrictions => {
                facts!(Menu::CustomSettings, &["Focus"], "Focus mode restrictions")
            }
            MenuItem::FocusPointWrapAround => {
                facts!(Menu::CustomSettings, &["Focus"], "Focus point wrap-around")
            }
            MenuItem::ManualFocusModePointDisplay => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus point display"],
                "Manual focus mode",
            ),
            MenuItem::FocusPointBrightness => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus point options"],
                "Focus point brightness",
            ),
            MenuItem::DynamicAreaAfAssist => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus point display"],
                "Dynamic-area AF assist",
            ),
            MenuItem::AfCInFocusDisplay => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus point display"],
                "AF-C in-focus display",
            ),
            MenuItem::LowLightAf => facts!(Menu::CustomSettings, &["Focus"], "Low-light AF"),
            MenuItem::BuiltInAfAssistIlluminator => facts!(
                Menu::CustomSettings,
                &["Focus"],
                "Built-in AF-assist illuminator",
            ),
            MenuItem::FocusPeakingSensitivity => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus peaking"],
                "Focus peaking sensitivity",
            ),
            MenuItem::FocusPeakingHighlightColor => facts!(
                Menu::CustomSettings,
                &["Focus", "Focus peaking"],
                "Focus peaking highlight color",
            ),
            MenuItem::ManualFocusRingInAfMode => facts!(
                Menu::CustomSettings,
                &["Focus"],
                "Manual focus ring in AF mode",
            ),
            MenuItem::IsoSensitivityStepValue => facts!(
                Menu::CustomSettings,
                &["Metering/exposure"],
                "ISO sensitivity step value",
            ),
            MenuItem::EvStepsForExposureCntrl => facts!(
                Menu::CustomSettings,
                &["Metering/exposure"],
                "EV steps for exposure cntrl",
            ),
            MenuItem::ExpFlashCompStepValue => facts!(
                Menu::CustomSettings,
                &["Metering/exposure"],
                "Exp./flash comp. step value",
            ),
            MenuItem::EasyExposureCompensation => facts!(
                Menu::CustomSettings,
                &["Metering/exposure"],
                "Easy exposure compensation",
            ),
            MenuItem::MatrixMeteringFaceDetection => facts!(
                Menu::CustomSettings,
                &["Metering/exposure"],
                "Matrix metering face detection",
            ),
            MenuItem::CenterWeightedArea => facts!(
                Menu::CustomSettings,
                &["Metering/exposure"],
                "Center-weighted area",
            ),
            MenuItem::FineTuneMatrixMetering => facts!(
                Menu::CustomSettings,
                &["Metering/exposure", "Fine-tune optimal exposure"],
                "Matrix metering",
            ),
            MenuItem::FineTuneCenterWeightedMetering => facts!(
                Menu::CustomSettings,
                &["Metering/exposure", "Fine-tune optimal exposure"],
                "Center-weighted metering",
            ),
            MenuItem::FineTuneSpotMetering => facts!(
                Menu::CustomSettings,
                &["Metering/exposure", "Fine-tune optimal exposure"],
                "Spot metering",
            ),
            MenuItem::FineTuneHighlightWeightedMetering => facts!(
                Menu::CustomSettings,
                &["Metering/exposure", "Fine-tune optimal exposure"],
                "Highlight-weighted metering",
            ),
            MenuItem::KeepExpWhenFChanges => facts!(
                Menu::CustomSettings,
                &["Metering/exposure"],
                "Keep exp. when f/ changes",
            ),
            MenuItem::ShutterReleaseButtonAeL => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock"],
                "Shutter-release button AE-L",
            ),
            MenuItem::SelfTimerDelay => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Self-timer"],
                "Self-timer delay",
            ),
            MenuItem::SelfTimerNumberOfShots => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Self-timer"],
                "Number of shots",
            ),
            MenuItem::SelfTimerIntervalBetweenShots => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Self-timer"],
                "Interval between shots",
            ),
            MenuItem::PowerOffDelayPlayback => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Power off delay"],
                "Playback",
            ),
            MenuItem::PowerOffDelayMenus => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Power off delay"],
                "Menus",
            ),
            MenuItem::MonitorOffDelayInformationDisplay => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Monitor off delay"],
                "Information display",
            ),
            MenuItem::MonitorOffDelayLiveView => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Monitor off delay"],
                "Live view",
            ),
            MenuItem::PowerOffDelayPictureReview => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Power off delay"],
                "Picture review",
            ),
            MenuItem::StandbyTimer => facts!(
                Menu::CustomSettings,
                &["Timers/AE lock", "Power off delay"],
                "Standby timer",
            ),
            MenuItem::ContinuousHighSpeed => facts!(
                Menu::CustomSettings,
                &["Shooting/display", "Continuous shooting speed"],
                "Continuous high-speed",
            ),
            MenuItem::ContinuousLowSpeed => facts!(
                Menu::CustomSettings,
                &["Shooting/display", "Continuous shooting speed"],
                "Continuous low-speed",
            ),
            MenuItem::QuietShutterRelease => facts!(
                Menu::CustomSettings,
                &["Shooting/display", "Continuous shooting speed"],
                "Quiet shutter release",
            ),
            MenuItem::MaximumShotsPerBurst => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Maximum shots per burst",
            ),
            MenuItem::PreReleaseBurst => facts!(
                Menu::CustomSettings,
                &["Shooting/display", "Pre-Release Capture options"],
                "Pre-release burst",
            ),
            MenuItem::PostReleaseBurst => facts!(
                Menu::CustomSettings,
                &["Shooting/display", "Pre-Release Capture options"],
                "Post-release burst",
            ),
            MenuItem::SyncReleaseModeOptions => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Sync. release mode options",
            ),
            MenuItem::ExposureDelayMode => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Exposure delay mode",
            ),
            MenuItem::ElectronicFrontCurtainShutter => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Electronic front-curtain shutter",
            ),
            MenuItem::ShutterType => {
                facts!(Menu::CustomSettings, &["Shooting/display"], "Shutter type")
            }
            MenuItem::ExtendedShutterSpeedsM => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Extended shutter speeds (M)",
            ),
            MenuItem::FileNumberSequence => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "File number sequence",
            ),
            MenuItem::ApplySettingsToLiveView => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Apply settings to live view",
            ),
            MenuItem::FramingGridDisplay => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Framing grid display",
            ),
            MenuItem::RearControlPanel => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Rear control panel",
            ),
            MenuItem::LcdIllumination => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "LCD illumination",
            ),
            MenuItem::DisplayOnDuringBurst => facts!(
                Menu::CustomSettings,
                &["Shooting/display"],
                "Display on during burst",
            ),
            MenuItem::OpticalVr => {
                facts!(Menu::CustomSettings, &["Shooting/display"], "Optical VR")
            }
            MenuItem::FlashSyncSpeed => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Flash sync speed",
            ),
            MenuItem::FlashShutterSpeed => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Flash shutter speed",
            ),
            MenuItem::ExposureCompForFlash => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Exposure comp. for flash",
            ),
            MenuItem::AutoFlashIsoSensitivityControl => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Auto flash ISO sensitivity control",
            ),
            MenuItem::ModelingFlash => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Modeling flash",
            ),
            MenuItem::AutoBracketingModeM => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Auto bracketing (mode M)",
            ),
            MenuItem::BracketingOrder => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Bracketing order",
            ),
            MenuItem::FlashBurstPriority => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Flash burst priority",
            ),
            MenuItem::BracketingBurstOptions => facts!(
                Menu::CustomSettings,
                &["Bracketing/flash"],
                "Bracketing burst options",
            ),
            MenuItem::PreviewButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls"],
                "Preview button",
            ),
            MenuItem::Fn1Button => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Fn1 button",
            ),
            MenuItem::Fn2Button => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Fn2 button",
            ),
            MenuItem::Fn3Button => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Fn3 button",
            ),
            MenuItem::VerticalFnButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Fn button for vertical shooting",
            ),
            MenuItem::VerticalIsoSensitivityButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Vertical ISO sensitivity button",
            ),
            MenuItem::ProtectFn4Button => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Protect/Fn4 button",
            ),
            MenuItem::AfOnButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "AF-ON button",
            ),
            MenuItem::SubSelector => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls"],
                "Sub-selector",
            ),
            MenuItem::SubSelectorCenter => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Sub-selector center",
            ),
            MenuItem::DispButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "DISP button",
            ),
            MenuItem::OkButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "OK button",
            ),
            MenuItem::WbButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "WB button",
            ),
            MenuItem::PlaybackButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Playback button",
            ),
            MenuItem::VideoRecordButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Video record button",
            ),
            MenuItem::VerticalAfOnButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "AF-ON button for vertical shooting",
            ),
            MenuItem::MeteringButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls"],
                "Metering button",
            ),
            MenuItem::IsoSensitivityButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "ISO sensitivity button",
            ),
            MenuItem::ExposureCompensationButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Exposure compensation button",
            ),
            MenuItem::FlashModeButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Flash mode button",
            ),
            MenuItem::LensFnButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Lens Fn button",
            ),
            MenuItem::BktButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "BKT button",
            ),
            MenuItem::LensFn2Button => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Lens Fn2 button",
            ),
            MenuItem::LensControlRing => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (shooting)"],
                "Lens control ring",
            ),
            MenuItem::MultiSelectorCenterLiveView => facts!(
                Menu::CustomSettings,
                &["Controls", "Multi selector center button"],
                "Live view",
            ),
            MenuItem::PlaybackOkButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)"],
                "OK button",
            ),
            MenuItem::PlaybackWbButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)"],
                "WB button",
            ),
            MenuItem::PlaybackPlaybackButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)"],
                "Playback button",
            ),
            MenuItem::FrameAdvance => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)", "Sub-command dial"],
                "Frame advance",
            ),
            MenuItem::PlaybackBktButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)"],
                "BKT button",
            ),
            MenuItem::PlaybackFlashModeButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)"],
                "Flash mode button",
            ),
            MenuItem::PlaybackLensFn2Button => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)"],
                "Lens Fn2 button",
            ),
            MenuItem::PlaybackLensFnButton => facts!(
                Menu::CustomSettings,
                &["Controls", "Custom controls (playback)"],
                "Lens Fn button",
            ),
            MenuItem::ShutterSpeedLock => facts!(
                Menu::CustomSettings,
                &["Controls", "Control lock"],
                "Shutter speed lock",
            ),
            MenuItem::ApertureLock => facts!(
                Menu::CustomSettings,
                &["Controls", "Control lock"],
                "Aperture lock",
            ),
            MenuItem::ChangeMainSubAutofocusSetting => facts!(
                Menu::CustomSettings,
                &["Controls", "Customize command dials", "Change main/sub"],
                "Autofocus setting",
            ),
            MenuItem::CommandDialsApertureSetting => facts!(
                Menu::CustomSettings,
                &["Controls", "Customize command dials"],
                "Aperture setting",
            ),
            MenuItem::CommandDialsMenusAndPlayback => facts!(
                Menu::CustomSettings,
                &["Controls", "Customize command dials"],
                "Menus and playback",
            ),
            MenuItem::MultiSelector => {
                facts!(Menu::CustomSettings, &["Controls"], "Multi selector")
            }
            MenuItem::ReverseExposureCompensation => facts!(
                Menu::CustomSettings,
                &["Controls", "Reverse dial rotation"],
                "Exposure compensation",
            ),
            MenuItem::ReverseShutterSpeedAperture => facts!(
                Menu::CustomSettings,
                &["Controls", "Reverse dial rotation"],
                "Shutter speed/aperture",
            ),
            MenuItem::ReleaseButtonToUseDial => facts!(
                Menu::CustomSettings,
                &["Controls"],
                "Release button to use dial",
            ),
            MenuItem::ReverseIndicators => {
                facts!(Menu::CustomSettings, &["Controls"], "Reverse indicators")
            }
            MenuItem::LiveViewButtonOptions => facts!(
                Menu::CustomSettings,
                &["Controls"],
                "Live view button options",
            ),
            MenuItem::ReverseRingForFocus => facts!(
                Menu::CustomSettings,
                &["Controls"],
                "Reverse ring for focus",
            ),
            MenuItem::VerticalMultiSelector => facts!(
                Menu::CustomSettings,
                &["Controls", "Assign MB-N11 buttons"],
                "Multi selector",
            ),
            MenuItem::ControlRingResponse => {
                facts!(Menu::CustomSettings, &["Controls"], "Control ring response")
            }
            MenuItem::FlickUp => facts!(
                Menu::CustomSettings,
                &["Controls", "Full-frame playback flicks"],
                "Flick up",
            ),
            MenuItem::FlickDown => facts!(
                Menu::CustomSettings,
                &["Controls", "Full-frame playback flicks"],
                "Flick down",
            ),
            MenuItem::FlickAdvanceDirection => facts!(
                Menu::CustomSettings,
                &["Controls", "Full-frame playback flicks"],
                "Flick advance direction",
            ),
            MenuItem::PreferSubSelectorCenter => facts!(
                Menu::CustomSettings,
                &["Controls"],
                "Prefer sub-selector center",
            ),
            MenuItem::VideoPreviewButton => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Preview button",
            ),
            MenuItem::VideoFn1Button => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Fn1 button",
            ),
            MenuItem::VideoFn2Button => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Fn2 button",
            ),
            MenuItem::VideoFn3Button => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Fn3 button",
            ),
            MenuItem::VideoVerticalFnButton => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Fn button for vertical shooting",
            ),
            MenuItem::VideoAfOnButton => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "AF-ON button",
            ),
            MenuItem::VideoSubSelectorCenter => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Sub-selector center",
            ),
            MenuItem::VideoOkButton => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "OK button",
            ),
            MenuItem::VideoVerticalAfOnButton => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "AF-ON button for vertical shooting",
            ),
            MenuItem::VideoShutterReleaseButton => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Shutter-release button",
            ),
            MenuItem::VideoLensControlRing => facts!(
                Menu::CustomSettings,
                &["Video", "Custom controls"],
                "Lens control ring",
            ),
            MenuItem::AfSpeed => facts!(Menu::CustomSettings, &["Video"], "AF speed"),
            MenuItem::AfSpeedWhenToApply => facts!(
                Menu::CustomSettings,
                &["Video", "AF speed"],
                "When to apply",
            ),
            MenuItem::AfTrackingSensitivity => {
                facts!(Menu::CustomSettings, &["Video"], "AF tracking sensitivity")
            }
            MenuItem::HighlightDisplayPattern => facts!(
                Menu::CustomSettings,
                &["Video", "Highlight display"],
                "Display pattern",
            ),
            MenuItem::HighlightDisplayThreshold => facts!(
                Menu::CustomSettings,
                &["Video", "Highlight display"],
                "Highlight display threshold",
            ),
            MenuItem::Language => facts!(Menu::Setup, &[], "Language"),
            MenuItem::MonitorBrightness => facts!(Menu::Setup, &[], "Monitor brightness"),
            MenuItem::InformationDisplay => facts!(Menu::Setup, &[], "Information display"),
            MenuItem::SaveFocusPosition => facts!(Menu::Setup, &[], "Save focus position"),
            MenuItem::HdmiOutputResolution => {
                facts!(Menu::Setup, &["HDMI"], "Output resolution")
            }
            MenuItem::HdmiOutputRange => facts!(Menu::Setup, &["HDMI"], "Output range"),
            MenuItem::HdmiOutputDataDepth => {
                facts!(Menu::Setup, &["HDMI", "Advanced"], "Output data depth")
            }
            MenuItem::HdmiNLogHdrOutputOptions => facts!(
                Menu::Setup,
                &["HDMI", "Advanced"],
                "N-Log/HDR (HLG) output options",
            ),
            MenuItem::HdmiViewAssist => {
                facts!(Menu::Setup, &["HDMI", "Advanced"], "View assist")
            }
            MenuItem::RemoteFnButton => {
                facts!(Menu::Setup, &[], "Assign remote (WR) Fn button")
            }
            MenuItem::UsbPowerDelivery => facts!(Menu::Setup, &[], "USB power delivery"),
            MenuItem::EnergySavingPhotoMode => {
                facts!(Menu::Setup, &[], "Energy saving (photo mode)")
            }
        }
    }
}

impl fmt::Display for MenuItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Every variant of [`MenuItem`], in the order of its declaration, each
/// with its row of the settings page.
#[cfg(test)]
pub(crate) const ALL_ITEMS: &[(u32, MenuItem)] = &[
    (1, MenuItem::ShootingMenuBank),
    (2, MenuItem::ExtendedMenuBanks),
    (3, MenuItem::PrimarySlotSelection),
    (4, MenuItem::RolePlayedByCardInSlot2),
    (5, MenuItem::DxCropAlert),
    (6, MenuItem::MaximumSensitivity),
    (7, MenuItem::MaximumSensitivityWithFlash),
    (8, MenuItem::MinimumShutterSpeed),
    (9, MenuItem::DiffractionCompensation),
    (10, MenuItem::PortraitImpressionBalance),
    (11, MenuItem::PhotoFlickerReduction),
    (12, MenuItem::FlickerReductionIndicator),
    (13, MenuItem::HighFrequencyFlickerReduction),
    (14, MenuItem::AfSubjectDetectionOptions),
    (15, MenuItem::MfSubjectDetectionArea),
    (16, MenuItem::AutoBracketingSet),
    (17, MenuItem::AutoBracketingNumberOfShots),
    (18, MenuItem::AutoBracketingIncrement),
    (19, MenuItem::AutoBracketingAmount),
    (20, MenuItem::MultipleExposureNumberOfShots),
    (23, MenuItem::ExposureSmoothing),
    (24, MenuItem::IntervalPriority),
    (25, MenuItem::FocusShiftNumberOfShots),
    (26, MenuItem::FocusStepWidth),
    (27, MenuItem::FocusShiftIntervalUntilNextShot),
    (28, MenuItem::FirstFrameExposureLock),
    (29, MenuItem::PixelShiftShootingMode),
    (30, MenuItem::PixelShiftNumberOfShots),
    (31, MenuItem::PixelShiftDelay),
    (32, MenuItem::PixelShiftIntervalUntilNextShot),
    (33, MenuItem::SelectUserPreset),
    (34, MenuItem::VideoFileType),
    (35, MenuItem::VideoMaximumSensitivity),
    (36, MenuItem::VideoAutoIsoControlModeM),
    (37, MenuItem::VideoFlickerReduction),
    (38, MenuItem::VideoAfAreaMode),
    (39, MenuItem::ExternalRecCntrlHdmi),
    (40, MenuItem::CustomSettingsBank),
    (41, MenuItem::AfCPrioritySelection),
    (42, MenuItem::AfSPrioritySelection),
    (43, MenuItem::BlockedShotAfResponse),
    (44, MenuItem::SubjectMotion),
    (45, MenuItem::FocusPointsUsed),
    (46, MenuItem::StorePointsByOrientation),
    (47, MenuItem::AfActivation),
    (48, MenuItem::ThreeDTrackingFaceDetection),
    (49, MenuItem::GroupAreaAfC1),
    (50, MenuItem::AutoAreaAfStartingPoint),
    (51, MenuItem::FocusPointPersistence),
    (52, MenuItem::FocusModeRestrictions),
    (53, MenuItem::FocusPointWrapAround),
    (54, MenuItem::ManualFocusModePointDisplay),
    (55, MenuItem::FocusPointBrightness),
    (56, MenuItem::DynamicAreaAfAssist),
    (57, MenuItem::AfCInFocusDisplay),
    (58, MenuItem::LowLightAf),
    (59, MenuItem::BuiltInAfAssistIlluminator),
    (60, MenuItem::FocusPeakingSensitivity),
    (61, MenuItem::FocusPeakingHighlightColor),
    (62, MenuItem::ManualFocusRingInAfMode),
    (63, MenuItem::IsoSensitivityStepValue),
    (64, MenuItem::EvStepsForExposureCntrl),
    (65, MenuItem::ExpFlashCompStepValue),
    (66, MenuItem::EasyExposureCompensation),
    (67, MenuItem::MatrixMeteringFaceDetection),
    (68, MenuItem::CenterWeightedArea),
    (69, MenuItem::FineTuneMatrixMetering),
    (70, MenuItem::FineTuneCenterWeightedMetering),
    (71, MenuItem::FineTuneSpotMetering),
    (72, MenuItem::FineTuneHighlightWeightedMetering),
    (73, MenuItem::KeepExpWhenFChanges),
    (74, MenuItem::ShutterReleaseButtonAeL),
    (75, MenuItem::SelfTimerDelay),
    (76, MenuItem::SelfTimerNumberOfShots),
    (77, MenuItem::SelfTimerIntervalBetweenShots),
    (78, MenuItem::PowerOffDelayPlayback),
    (79, MenuItem::PowerOffDelayMenus),
    (80, MenuItem::MonitorOffDelayInformationDisplay),
    (81, MenuItem::MonitorOffDelayLiveView),
    (82, MenuItem::PowerOffDelayPictureReview),
    (83, MenuItem::StandbyTimer),
    (84, MenuItem::ContinuousHighSpeed),
    (85, MenuItem::ContinuousLowSpeed),
    (86, MenuItem::QuietShutterRelease),
    (87, MenuItem::MaximumShotsPerBurst),
    (88, MenuItem::PreReleaseBurst),
    (89, MenuItem::PostReleaseBurst),
    (90, MenuItem::SyncReleaseModeOptions),
    (91, MenuItem::ExposureDelayMode),
    (92, MenuItem::ElectronicFrontCurtainShutter),
    (93, MenuItem::ShutterType),
    (94, MenuItem::ExtendedShutterSpeedsM),
    (95, MenuItem::FileNumberSequence),
    (96, MenuItem::ApplySettingsToLiveView),
    (97, MenuItem::FramingGridDisplay),
    (98, MenuItem::RearControlPanel),
    (99, MenuItem::LcdIllumination),
    (100, MenuItem::DisplayOnDuringBurst),
    (101, MenuItem::OpticalVr),
    (102, MenuItem::FlashSyncSpeed),
    (103, MenuItem::FlashShutterSpeed),
    (104, MenuItem::ExposureCompForFlash),
    (105, MenuItem::AutoFlashIsoSensitivityControl),
    (106, MenuItem::ModelingFlash),
    (107, MenuItem::AutoBracketingModeM),
    (108, MenuItem::BracketingOrder),
    (109, MenuItem::FlashBurstPriority),
    (110, MenuItem::BracketingBurstOptions),
    (111, MenuItem::PreviewButton),
    (112, MenuItem::Fn1Button),
    (113, MenuItem::Fn2Button),
    (114, MenuItem::Fn3Button),
    (115, MenuItem::VerticalFnButton),
    (116, MenuItem::VerticalIsoSensitivityButton),
    (117, MenuItem::ProtectFn4Button),
    (118, MenuItem::AfOnButton),
    (119, MenuItem::SubSelector),
    (120, MenuItem::SubSelectorCenter),
    (121, MenuItem::DispButton),
    (122, MenuItem::OkButton),
    (123, MenuItem::WbButton),
    (124, MenuItem::PlaybackButton),
    (125, MenuItem::VideoRecordButton),
    (126, MenuItem::VerticalAfOnButton),
    (127, MenuItem::MeteringButton),
    (128, MenuItem::IsoSensitivityButton),
    (129, MenuItem::ExposureCompensationButton),
    (130, MenuItem::FlashModeButton),
    (131, MenuItem::LensFnButton),
    (132, MenuItem::BktButton),
    (133, MenuItem::LensFn2Button),
    (134, MenuItem::LensControlRing),
    (135, MenuItem::MultiSelectorCenterLiveView),
    (136, MenuItem::PlaybackOkButton),
    (137, MenuItem::PlaybackWbButton),
    (138, MenuItem::PlaybackPlaybackButton),
    (139, MenuItem::FrameAdvance),
    (140, MenuItem::PlaybackBktButton),
    (141, MenuItem::PlaybackFlashModeButton),
    (142, MenuItem::PlaybackLensFn2Button),
    (143, MenuItem::PlaybackLensFnButton),
    (144, MenuItem::ShutterSpeedLock),
    (145, MenuItem::ApertureLock),
    (146, MenuItem::ChangeMainSubAutofocusSetting),
    (147, MenuItem::CommandDialsApertureSetting),
    (148, MenuItem::CommandDialsMenusAndPlayback),
    (149, MenuItem::MultiSelector),
    (150, MenuItem::ReverseExposureCompensation),
    (151, MenuItem::ReverseShutterSpeedAperture),
    (152, MenuItem::ReleaseButtonToUseDial),
    (153, MenuItem::ReverseIndicators),
    (154, MenuItem::LiveViewButtonOptions),
    (155, MenuItem::ReverseRingForFocus),
    (156, MenuItem::VerticalMultiSelector),
    (157, MenuItem::ControlRingResponse),
    (158, MenuItem::FlickUp),
    (159, MenuItem::FlickDown),
    (160, MenuItem::FlickAdvanceDirection),
    (161, MenuItem::PreferSubSelectorCenter),
    (162, MenuItem::VideoPreviewButton),
    (163, MenuItem::VideoFn1Button),
    (164, MenuItem::VideoFn2Button),
    (165, MenuItem::VideoFn3Button),
    (166, MenuItem::VideoVerticalFnButton),
    (167, MenuItem::VideoAfOnButton),
    (168, MenuItem::VideoSubSelectorCenter),
    (169, MenuItem::VideoOkButton),
    (170, MenuItem::VideoVerticalAfOnButton),
    (171, MenuItem::VideoShutterReleaseButton),
    (172, MenuItem::VideoLensControlRing),
    (173, MenuItem::AfSpeed),
    (174, MenuItem::AfSpeedWhenToApply),
    (175, MenuItem::AfTrackingSensitivity),
    (176, MenuItem::HighlightDisplayPattern),
    (177, MenuItem::HighlightDisplayThreshold),
    (178, MenuItem::Language),
    (179, MenuItem::MonitorBrightness),
    (180, MenuItem::InformationDisplay),
    (181, MenuItem::SaveFocusPosition),
    (182, MenuItem::HdmiOutputResolution),
    (183, MenuItem::HdmiOutputRange),
    (184, MenuItem::HdmiOutputDataDepth),
    (185, MenuItem::HdmiNLogHdrOutputOptions),
    (186, MenuItem::HdmiViewAssist),
    (187, MenuItem::RemoteFnButton),
    (188, MenuItem::UsbPowerDelivery),
    (189, MenuItem::EnergySavingPhotoMode),
];

#[cfg(test)]
mod tests;
