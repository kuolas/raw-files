// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::testing::{assert_ordered, format_notes};
use std::collections::HashSet;

/// The cells of a row of a Markdown table, trimmed.
fn cells(line: &str) -> Vec<&str> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

/// The custom settings' groups, by letter, as section 3 of the notes
/// names them in its sentence "The letter is the group: a Focus, …".
fn groups(notes: &str) -> Vec<(char, String)> {
    let text = notes.split_whitespace().collect::<Vec<_>>().join(" ");
    let lead = "The letter is the group: ";
    let start = text.find(lead).expect("the sentence naming the groups") + lead.len();
    let sentence = text[start..].split(", in the Z 9's words").next().unwrap();
    sentence
        .split(", ")
        .map(|group| {
            let (letter, name) = group.split_once(' ').unwrap();
            (letter.chars().next().unwrap(), name.to_owned())
        })
        .collect()
}

/// The rows whose menu block place section 4 of the notes marks "not
/// read", such as a setting the documentation gives no format.
fn rows_no_block_gives(notes: &str) -> HashSet<u32> {
    let start = notes.find("\n## 4. The values").unwrap();
    let end = notes.find("\n## 5. ").unwrap();
    let mut row = 0;
    let mut unread = HashSet::new();
    for line in notes[start..end].lines() {
        let cells = cells(line);
        if cells.len() < 5 {
            continue;
        }
        if let Ok(number) = cells[0].parse() {
            row = number;
        }
        if cells[2] == "menu block" && cells[3] == "—" && cells[4].starts_with("not read") {
            unread.insert(row);
        }
    }
    unread
}

/// Each row of section 3 of the notes that the list holds: its 0x004E
/// cell names a tag, or a menu block's cell gives a place that is read.
/// Its menu, the items above it (a custom setting's group first) and
/// its name.
fn rows_the_list_holds(notes: &str) -> Vec<(u32, String, Vec<String>, String)> {
    let start = notes.find("\n## 3. The settings").unwrap();
    let end = notes.find("\n## 4. The values").unwrap();
    let groups = groups(notes);
    let unread = rows_no_block_gives(notes);
    let mut menu = String::new();
    let mut rows = Vec::new();
    for line in notes[start..end].lines() {
        if let Some(heading) = line.strip_prefix("### ") {
            heading.clone_into(&mut menu);
            continue;
        }
        let row = cells(line);
        if !row
            .first()
            .is_some_and(|first| first.parse::<u32>().is_ok())
        {
            continue;
        }
        let custom = menu == "Custom settings menu";
        let (number, name, under, record) = if custom {
            (row[1], row[2], row[3], row[6])
        } else {
            ("—", row[1], row[2], row[5])
        };
        let in_a_block = row[row.len() - 4..].iter().any(|&cell| cell != "—")
            && !unread.contains(&row[0].parse().unwrap());
        if record == "—" && !in_a_block {
            continue;
        }
        let mut placed: Vec<String> = Vec::new();
        if custom && number != "—" {
            let letter = number.chars().next().unwrap();
            let (_, group) = groups.iter().find(|(l, _)| *l == letter).unwrap();
            placed.push(group.clone());
        }
        if under != "—" {
            placed.extend(under.split(" > ").map(str::to_owned));
        }
        rows.push((
            row[0].parse().unwrap(),
            menu.clone(),
            placed,
            name.to_owned(),
        ));
    }
    rows
}

#[test]
fn the_items_are_the_rows_of_the_notes_that_the_list_holds_in_their_order() {
    let Some(notes) = format_notes("nef/menu-settings.md") else {
        return;
    };
    let listed = rows_the_list_holds(&notes);
    let items: Vec<(u32, String, Vec<String>, String)> = ALL_ITEMS
        .iter()
        .map(|&(row, item)| {
            let under = item.under().iter().map(|&step| step.to_owned()).collect();
            (
                row,
                item.menu().name().to_owned(),
                under,
                item.name().to_owned(),
            )
        })
        .collect();
    // Both ways, and in order: every row of the notes that 0x004E or
    // a menu block holds is an item with its menu, its place and its
    // name, and every item a row.
    assert_eq!(items, listed);
}

#[test]
fn the_groups_are_the_ones_the_notes_name() {
    let Some(notes) = format_notes("nef/menu-settings.md") else {
        return;
    };
    let names: Vec<String> = groups(&notes).into_iter().map(|(_, name)| name).collect();
    assert_eq!(
        names,
        [
            "Focus",
            "Metering/exposure",
            "Timers/AE lock",
            "Shooting/display",
            "Bracketing/flash",
            "Controls",
            "Video",
        ]
    );
}

#[test]
fn every_item_is_told_apart_by_its_menu_its_place_and_its_name() {
    let items: Vec<MenuItem> = ALL_ITEMS.iter().map(|&(_, item)| item).collect();
    assert_ordered(&items);
    let mut seen = HashSet::new();
    let mut paths = HashSet::new();
    for &item in &items {
        assert!(
            seen.insert((item.menu(), item.under(), item.name())),
            "{item:?}"
        );
        assert!(paths.insert(item.path()), "{item:?}");
        assert_eq!(item.to_string(), item.name(), "{item:?}");
        assert_eq!(item.name().trim(), item.name(), "{item:?}");
        assert!(!item.name().is_empty(), "{item:?}");
        assert!(item.under().iter().all(|step| !step.is_empty()), "{item:?}");
    }
    // Names repeat: the place tells such items apart.
    let shots = items
        .iter()
        .filter(|item| item.name() == "Number of shots")
        .count();
    assert_eq!(shots, 4);
}

#[test]
fn every_path_is_the_menus_name_the_items_above_and_the_name() {
    for &(_, item) in ALL_ITEMS {
        let mut parts = vec![item.menu().name()];
        parts.extend(item.under());
        parts.push(item.name());
        assert_eq!(item.path(), parts, "{item:?}");
        assert!(item.path().len() >= 2, "{item:?}");
        assert!(item.path().iter().all(|part| !part.is_empty()), "{item:?}");
    }
}

#[test]
fn the_menus_have_the_guides_names() {
    let all = [
        Menu::PhotoShooting,
        Menu::VideoRecording,
        Menu::CustomSettings,
        Menu::Setup,
    ];
    for menu in all {
        match menu {
            Menu::PhotoShooting | Menu::VideoRecording | Menu::CustomSettings | Menu::Setup => {}
        }
    }
    crate::testing::assert_names(
        &all,
        |menu| menu.name(),
        &[
            "Photo shooting menu",
            "Video recording menu",
            "Custom settings menu",
            "Setup menu",
        ],
    );
    assert_ordered(&all);
}

#[test]
fn the_origins_have_their_names_and_order() {
    let all = [
        MenuSettingOrigin::SettingsRecord,
        MenuSettingOrigin::MenuBlock,
    ];
    for origin in all {
        match origin {
            MenuSettingOrigin::SettingsRecord | MenuSettingOrigin::MenuBlock => {}
        }
    }
    crate::testing::assert_names(
        &all,
        MenuSettingOrigin::name,
        &["Settings record", "Menu block"],
    );
    assert_ordered(&all);
}

#[test]
fn the_same_item_and_value_from_two_origins_are_two_settings() {
    let item = MenuItem::ShootingMenuBank;
    let record = MenuSetting::new(item, 1, MenuSettingOrigin::SettingsRecord);
    let block = MenuSetting::new(item, 1, MenuSettingOrigin::MenuBlock);
    assert_eq!(record.origin(), MenuSettingOrigin::SettingsRecord);
    assert_eq!(block.origin(), MenuSettingOrigin::MenuBlock);
    assert_eq!(
        (record.item(), record.value()),
        (block.item(), block.value())
    );
    assert_ne!(record, block);
    let set: HashSet<MenuSetting> = [record.clone(), block, record].into_iter().collect();
    assert_eq!(set.len(), 2);
}

#[test]
fn a_setting_is_found_by_its_item_and_missing_when_not_recorded() {
    let settings = MenuSettings::default()
        .with_setting(MenuSetting::new(
            MenuItem::FlashSyncSpeed,
            4,
            MenuSettingOrigin::SettingsRecord,
        ))
        .with_setting(
            MenuSetting::new(
                MenuItem::ShootingMenuBank,
                1,
                MenuSettingOrigin::SettingsRecord,
            )
            .with_value_name("A"),
        );
    let bank = settings.setting(MenuItem::ShootingMenuBank).unwrap();
    assert_eq!((bank.value(), bank.value_name()), (1, Some("A")));
    assert_eq!(bank.name(), "Shooting menu bank");
    assert_eq!(
        settings
            .setting(MenuItem::FlashSyncSpeed)
            .unwrap()
            .value_name(),
        None
    );
    assert!(settings.setting(MenuItem::Language).is_none());
    assert!(MenuSettings::default().is_empty());
    assert!(
        MenuSettings::default()
            .setting(MenuItem::Language)
            .is_none()
    );
}

#[test]
fn a_setting_replaces_its_items_earlier_one_and_keeps_the_items_order() {
    let settings = MenuSettings::default()
        .with_setting(MenuSetting::new(
            MenuItem::Language,
            1,
            MenuSettingOrigin::SettingsRecord,
        ))
        .with_setting(MenuSetting::new(
            MenuItem::ShootingMenuBank,
            1,
            MenuSettingOrigin::SettingsRecord,
        ))
        .with_setting(MenuSetting::new(
            MenuItem::FlashSyncSpeed,
            4,
            MenuSettingOrigin::SettingsRecord,
        ))
        .with_setting(
            MenuSetting::new(
                MenuItem::ShootingMenuBank,
                2,
                MenuSettingOrigin::SettingsRecord,
            )
            .with_value_name("B"),
        );
    let listed: Vec<(MenuItem, i64, Option<&str>)> = settings
        .iter()
        .map(|setting| (setting.item(), setting.value(), setting.value_name()))
        .collect();
    assert_eq!(
        listed,
        [
            (MenuItem::ShootingMenuBank, 2, Some("B")),
            (MenuItem::FlashSyncSpeed, 4, None),
            (MenuItem::Language, 1, None),
        ]
    );
    assert_eq!(settings.len(), 3);
    assert_eq!((&settings).into_iter().count(), 3);
}

#[test]
fn a_value_name_a_caller_gives_equals_the_same_name_borrowed_by_a_reader() {
    let setting = MenuSetting::new(MenuItem::Language, 1, MenuSettingOrigin::SettingsRecord);
    let borrowed = setting.clone().with_borrowed_value_name("English");
    assert!(borrowed.borrows_value_name());
    let stored = String::from("English");
    for given in [
        setting.clone().with_value_name(stored.as_str()),
        setting.with_value_name(stored.clone()),
    ] {
        assert!(!given.borrows_value_name());
        assert_eq!(given.value_name(), Some("English"));
        assert_eq!(given, borrowed);
        assert_eq!(HashSet::from([given, borrowed.clone()]).len(), 1);
    }
}
