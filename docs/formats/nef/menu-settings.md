# Nikon's menu settings

Nikon records many of a body's menu settings as numbers with no names.
They are in the plain record 0x004E and in a block of a Z body's
encrypted ShotInfo
([the NEF notes, section 8.12](makernote-and-metadata.md#812-menu-settings)).
raw-files will give them as one list of settings
([ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)).
Each setting and each of its values is named in the words of Nikon's
own guide
([ADR022](../../architecture-decisions/adr022-names-as-their-makers-write-them.md)).
This page records every setting of that list, in the list's order, and
where each fact comes from:

- the place each source holds it, which ExifTool's documentation gives;
- the item of a Nikon guide that names it, and the words of the other
  guides read;
- each value's name, and whether files hold it.

It also counts the documented settings that are not in the list, and
why (§5). The code is written from this page.

The page holds the settings of the photo shooting, video recording,
playback, setup and network menus, and the custom settings a to e. The
custom settings f and g will be added in a further part (#270).

Where this page says *I* or *my own* files, it is me, Alvaro Kuolas,
who maintains raw-files. My own cameras and shots stay private, and are
cited by counts.

## Contents

- [1. How the facts were gathered](#1-how-the-facts-were-gathered)
- [2. The guides](#2-the-guides)
- [3. The settings](#3-the-settings)
- [4. The values](#4-the-values)
- [5. Documented settings not in the list](#5-documented-settings-not-in-the-list)
- [6. How to send a correction](#6-how-to-send-a-correction)

## 1. How the facts were gathered

**The places.** ExifTool's documentation says which tag of 0x004E holds
which setting, and which byte of a menu block [S]. Its NikonSettings
and Nikon tag pages were read as documentation: sources [30] and [1] of
the NEF notes. A menu block is read only on the four pairs of body and
firmware the NEF notes list, at the places they give
([section 7](makernote-and-metadata.md#7-lensdata-and-shotinfo)). On my
Z 9 at 05.30, every place from byte 156 on is 4 bytes after the
documented one. A byte number counts from the settings' start.

A menu block keeps its custom settings in a table, which starts at the
byte its layout gives:

- 799 on the Z 9 at 01.00;
- 847 on the Z 9 at 05.30, and 851 on my files, 4 bytes later;
- 943 on the Z 8;
- 1,255 on the Z6III.

The 37 files hold 3,000 values in the table's fields that have a
documented list, and every one is on its list. Read 4 bytes
earlier on my Z 9, 243 of its 1,710 values are not.

**The names.** Each name is a Nikon guide's, read on 4 December 2026 in
Nikon's online guides at onlinemanual.nikonimglib.com, which were
fetched and read as text [P]. A name is written as the guide quotes the
camera's menu, in brackets and in sentence case, such as "ISO
sensitivity settings". A row takes the words of the Z 9's guide where it
has the item. Else it takes the Z 8's, then the Z6III's, then those of
the bodies that write 0x004E, newest first. Each row also gives the item
above it in the menu, under "Under". Where another guide words the same
setting differently, the row records its words beside. Every guide read
shows Nikon's flash icon in two names: Maximum sensitivity with flash
and Auto flash ISO sensitivity control. They show it in a role of the
remote's Fn button too. This page writes the icon as the word "flash".
The Z 9's guide also shows an arrow between the steps of a bracketing
order. This page writes it ">", as the Z 8's guide prints it. Only names
were taken from the guides; no sentence of theirs is copied.

A custom setting also has a number, such as a1, and the number differs
between bodies. The row gives its guide's number, and the other guides'
numbers where they differ.

**What a setting needs.** A documented setting enters the list when:

- the documentation states its place without doubt: a row it marks
  "?" does not enter (§5);
- the guide of a body that records it has a menu item for it;
- a measured file holds it, and no file contradicts its documented
  name;
- raw-files does not already give it from a plain value. The image area,
  for one, comes from tag 0x001B, so the menu block's copy of it is no
  setting of the list. It is the block's check instead
  ([section 7](makernote-and-metadata.md#7-lensdata-and-shotinfo)).

**The files.** Each value was read on 4 December 2026 by a walker of my
own over raw-files' raw view and its second read. It read the 289
public NEF and NRW files of raw.pixls.us **[F]**. It also read, as
counts only, the 238 Nikon files of my corpus subset, 19 of them from my
Z 9 at 05.30. Of the public files, 68 of 12 bodies hold 0x004E. 18, all
at 01.00, hold a menu block that is read: 3 Z 9, 3 Z 8 and 12 Z6III
files.

Each value carries a mark, as in the NEF notes
([section 8.10](makernote-and-metadata.md#810-more-capture-settings)):

- **observed**: the documentation names it, and measured files hold it.
  The table gives the files per body, "of mine" for my own;
- **documented only**: the documentation names it, and no measured file
  holds it.

No value is **confirmed**: no frame was shot in a known setting.

## 2. The guides

Each guide is Nikon's online guide in English, the edition online on
4 December 2026, at onlinemanual.nikonimglib.com [P]. Of each guide,
the pages of the menus that hold a setting below were read. So were the
pages of other chapters that those pages send the reader to. The table
lists the guides in the order whose words a row takes. The Z 9's comes
first, then the Z 8's and the Z6III's, then the others newest first.

| Guide | Address | Bodies whose files hold a source read |
|---|---|---|
| Z 9 Reference Guide | [z9/en](https://onlinemanual.nikonimglib.com/z9/en/) | Z 9, menu block |
| Z 8 Reference Guide | [z8/en](https://onlinemanual.nikonimglib.com/z8/en/) | Z 8, menu block |
| Z6III Reference Guide | [z6III/en](https://onlinemanual.nikonimglib.com/z6III/en/) | Z6III, menu block |
| Z 30 Reference Guide | [z30/en](https://onlinemanual.nikonimglib.com/z30/en/) | Z 30, 0x004E |
| Z fc Reference Guide | [zfc/en](https://onlinemanual.nikonimglib.com/zfc/en/) | Z fc, 0x004E |
| Z 7II/Z 6II Online Manual | [z7II_z6II/en](https://onlinemanual.nikonimglib.com/z7II_z6II/en/) | Z 7II and Z 6II, 0x004E |
| Z 5 Online Manual | [z5/en](https://onlinemanual.nikonimglib.com/z5/en/) | Z 5, 0x004E |
| D6 Online Manual | [d6/en](https://onlinemanual.nikonimglib.com/d6/en/) | D6, 0x004E |
| D780 Online Manual | [d780/en](https://onlinemanual.nikonimglib.com/d780/en/) | D780, 0x004E |
| Z 50 Online Manual | [z50/en](https://onlinemanual.nikonimglib.com/z50/en/) | Z 50, 0x004E |
| Z 7/Z 6 Online Manual | [z7_z6/en](https://onlinemanual.nikonimglib.com/z7_z6/en/) | Z 7 and Z 6, 0x004E |
| D850 Online Manual | [d850/en](https://onlinemanual.nikonimglib.com/d850/en/) | D850, 0x004E |
| D7500 Online Manual | [d7500/en](https://onlinemanual.nikonimglib.com/d7500/en/) | D7500, 0x004E |

27 rows take another guide's words, since the Z 9's lacks the item.
Thirteen take the D6's, six the Z 8's, four the Z 30's, three the
Z 7II/Z 6II's and one the Z6III's. In each case the guide of a
body that records the setting has the item. A body whose guide lacks an
item changes nothing. The Z 30, Z 50 and Z fc record a role for the card
in Slot 2, and their guides have no such item.

The Z 30's Apply settings to live view is not the Z 9's View mode (photo
Lv). The Z 9's item offers two levels of choices, and the documentation
gives it a place of its own, marked "?".

## 3. The settings

The list holds 122 settings, in this order. 33 are of the photo
shooting menu, 6 of the video recording menu, 71 of the custom settings
menu and 12 of the setup menu. No setting of the playback or network
menus is in a source read. 46 come from 0x004E alone, 28 from a menu
block alone and 48 from both. The custom settings menu comes after the
video recording menu, as in every guide. Its bank comes first, then its
settings by letter.

The columns:

- **Number**, in the custom settings menu: the setting's number in the
  row's guide, then the other guides' numbers where they differ. The
  letter is the group: a Focus, b Metering/exposure, c Timers/AE lock,
  d Shooting/display, e Bracketing/flash, in the Z 9's words.
- **Name**, **Under**: the setting's name, and the items above it in the
  menu, joined by ">". Maximum sensitivity is in both the photo
  shooting and the video recording menus, under the same item. The
  menu tells the two apart.
- **Guide**: the guide whose words the row takes, linked to its page.
- **Other guides' words**: how other guides name the same setting,
  where they differ by more than capital letters.
- **0x004E**: the tag, and the bodies whose public files hold it.
- **Z 9 01.00** to **Z6III 01.00**: the byte of each menu block that
  holds it, counted from the settings' start. The Z 9 05.30 column gives
  where the files hold it, already 4 bytes after the documented place.
  Two or three numbers are one setting held in two or three fields.
  "No format": the documentation gives the place, and not how many bytes
  it takes.

The settings and their counts were measured on 4 December 2026.

### Photo shooting menu

| # | Name | Under | Guide | Other guides' words | 0x004E | Z 9 01.00 | Z 9 05.30 | Z 8 01.00 | Z6III 01.00 |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Shooting menu bank | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_shooting_menu_bank_86.html) | D6, D850: Photo shooting menu bank | `0x00D4`: D6, D850 | 274 | 294 | 286 | — |
| 2 | Extended menu banks | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_extended_menu_banks_87.html) | D6, D850: Extended photo menu banks | — | 276 | 296 | 288 | — |
| 3 | Primary slot selection | — | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/psm_primary_slot_selection_117.html) | — | `0x015E`: Z 6II, Z 7II | — | — | — | — |
| 4 | Role played by card in Slot 2 | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_role_played_by_card_in_slot_2_90.html) | Z 8, Z6III, Z 7II/Z 6II, D850: Secondary slot function | `0x00FB`: D6, D780, Z 30, Z 5, Z 50, Z 6II, Z 7II, Z fc | 556 | 580 | 576 | 858 |
| 5 | DX crop alert | Image area | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_image_area_91.html) | — | — | 572 | 596 | 592 | — |
| 6 | Maximum sensitivity | ISO sensitivity settings | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_iso_sensitivity_settings_95.html) | — | `0x0001`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 7 | Maximum sensitivity with flash | ISO sensitivity settings | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_iso_sensitivity_settings_95.html) | — | `0x0002`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 8 | Minimum shutter speed | ISO sensitivity settings | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_iso_sensitivity_settings_95.html) | — | `0x0003`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 334, no format | 358, no format | 350, no format | — |
| 9 | Diffraction compensation | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_diffraction_compensation_105.html) | — | — | 418 | 442 | 434 | 718 |
| 10 | Portrait impression balance | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_portrait_impression_balance_108.html) | — | — | — | — | 622 | 888 |
| 11 | Photo flicker reduction | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_photo_flicker_reduction_109.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: Flicker reduction shooting; D780, D6, D850, D7500: Flicker reduction > Flicker reduction setting | `0x000B`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 420 | 444 | 436 | 720 |
| 12 | Flicker reduction indicator | Flicker reduction | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_03_21.html) | — | `0x000C`: D6, D7500, D780, D850 | — | — | — | — |
| 13 | High-frequency flicker reduction | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_high_frequency_flicker_reduction_110.html) | — | — | — | — | 636 | — |
| 14 | AF subject detection options | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_af_subject_detection_options_115.html) | Z 8, Z6III: AF/MF subject detection options | — | 574 | 598 | 594 | 878 |
| 15 | MF subject detection area | — | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/psm_mf_subject_detection_area_148.html) | — | — | — | — | — | 1002 |
| 16 | Auto bracketing set | Auto bracketing | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_auto_bracketing_117.html) | D850, D7500: Auto bracketing set (a top-level item) | `0x0109`: D6, D780, Z 30, Z 5, Z 6II, Z 7II, Z fc | 534 | 558 | 554 | 838 |
| 17 | Number of shots | Auto bracketing | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_auto_bracketing_117.html) | — | `0x010A`: D6, D780, Z 30, Z 5, Z 6II, Z 7II, Z fc | 536 | 560 | 556 | 840 |
| 18 | Increment | Auto bracketing | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_auto_bracketing_117.html) | — | `0x010B`: D6, D780, Z 30, Z 5, Z 6II, Z 7II, Z fc | 538 | 562 | 558 | 842 |
| 19 | Amount | Auto bracketing | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/bracketing_27.html) | — | `0x010C`: D6, D780, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 20 | Number of shots | Multiple exposure | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_multiple_exposure_118.html) | — | — | 142 | 160 | 154 | 446 |
| 21 | Interval | Interval timer shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_interval_timer_shooting_120.html) | — | — | — | — | 184, 188, 192 | 476, 480, 484 |
| 22 | Intervals×shots/interval | Interval timer shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_interval_timer_shooting_120.html) | — | — | 188, 192 | 208, 212 | 200, 204 | 492, 496 |
| 23 | Exposure smoothing | Interval timer shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_interval_timer_shooting_120.html) | — | — | — | — | 208 | 500 |
| 24 | Interval priority | Interval timer shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_interval_timer_shooting_120.html) | — | — | — | — | 210 | 502 |
| 25 | No. of shots | Focus shift shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_focus_shift_shooting_122.html) | — | — | 232 | 252 | 244 | 536 |
| 26 | Focus step width | Focus shift shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_focus_shift_shooting_122.html) | — | — | 236 | 256 | 248 | 540 |
| 27 | Interval until next shot | Focus shift shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_focus_shift_shooting_122.html) | — | — | 240 | 260 | 252 | 544 |
| 28 | First-frame exposure lock | Focus shift shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_focus_shift_shooting_122.html) | — | — | — | — | — | 548 |
| 29 | Pixel shift shooting mode | Pixel shift shooting | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/psm_pixel_shift_shooting_156.html) | — | — | — | — | — | 904 |
| 30 | Number of shots | Pixel shift shooting | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/psm_pixel_shift_shooting_156.html) | — | — | — | — | — | 906 |
| 31 | Delay | Pixel shift shooting | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/psm_pixel_shift_shooting_156.html) | — | — | — | — | — | 908 |
| 32 | Interval until next shot | Pixel shift shooting | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/psm_pixel_shift_shooting_156.html) | — | — | — | — | — | 910 |
| 33 | Select user preset | Auto capture | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/psm_auto_capture_123.html) | — | — | — | 1866 | — | — |

### Video recording menu

| # | Name | Under | Guide | Other guides' words | 0x004E | Z 9 01.00 | Z 9 05.30 | Z 8 01.00 | Z6III 01.00 |
|---|---|---|---|---|---|---|---|---|---|
| 34 | Video file type | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/vrm_video_file_type_131.html) | Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6, D780, D6, D850, D7500: Movie shooting menu: Movie file type | — | — | — | — | 1050 |
| 35 | Maximum sensitivity | ISO sensitivity settings | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/vrm_iso_sensitivity_settings_136.html) | Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6, D780, D6, D850, D7500: Movie shooting menu: ISO sensitivity settings > Maximum sensitivity | `0x000D`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 36 | Auto ISO control (mode M) | ISO sensitivity settings | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/vrm_iso_sensitivity_settings_136.html) | Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6, D780, D6, D850, D7500: Movie shooting menu: ISO sensitivity settings > Auto ISO control (mode M) | `0x000E`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 37 | Video flicker reduction | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/vrm_video_flicker_reduction_148.html) | Z6III: Video flicker reduction > Frequency; Z 30, Z fc: Flicker reduction; Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6, D780, D6, D850, D7500: Movie shooting menu: Flicker reduction | — | 704 | 748 | 828 | — |
| 38 | AF-area mode | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/vrm_af-area_mode_152.html) | Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6, D780, D6, D850, D7500: Movie shooting menu: AF-area mode | `0x016F`: Z 6II, Z 7II | 710 | 754 | 834 | — |
| 39 | External rec. cntrl (HDMI) | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/vrm_external_rec_cntrl_hdmi_163.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, Z 7/Z 6, D780, D6: Setup menu: HDMI > Advanced > External recording control; D850: Setup menu: HDMI > External recording control | `0x0092`: D6, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |

### Custom settings menu

| # | Number | Name | Under | Guide | Other guides' words | 0x004E | Z 9 01.00 | Z 9 05.30 | Z 8 01.00 | Z6III 01.00 |
|---|---|---|---|---|---|---|---|---|---|---|
| 40 | — | Custom Settings bank | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csm_custom_settings_bank_168.html) | — | `0x00D5`: D6, D850 | 800 | 852 | 944 | — |
| 41 | a1 | AF-C priority selection | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_af-c_priority_selection_169.html) | — | `0x001D`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 802 | 854 | 946 | 1258 |
| 42 | a2 | AF-S priority selection | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_af-s_priority_selection_170.html) | — | `0x001E`: D6, D7500, D780, D850, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II, Z fc | 804 | 856 | 948 | 1260 |
| 43 | a3 | Blocked shot AF response | Focus tracking with lock-on | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_tracking_with_lock-on_171.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, D780, Z 7/Z 6, D7500: Focus tracking with lock-on | `0x0093`: D6, D780, D850, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II, Z fc | 806 | 858 | 950 | 1262 |
| 44 | a3 | Subject motion | Focus tracking with lock-on | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_tracking_with_lock-on_171.html) | — | `0x0094`: D6, D850 | 1058 | 1132 | 1202 | — |
| 45 | a4; Z 5, Z 7/Z 6: a5; D780, D850: a6; Z 50: a3 | Focus points used | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_points_used_172.html) | D850, D7500: Number of focus points | `0x0020`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 810 | 862 | 954 | 1266 |
| 46 | a5; Z 5, Z 7/Z 6: a6; D780, D850: a7 | Store points by orientation | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_store_points_by_orientation_173.html) | D850: Store by orientation | `0x0097`: D6, D780, D850, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II, Z fc | 812 | 864 | 956 | 1268 |
| 47 | a6; Z 5, Z 7/Z 6: a7; D780, D850: a8; Z 50: a4 | AF activation | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_af_activation_174.html) | — | `0x0022`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 814 | 866 | 958 | 1270 |
| 48 | a8; D780, D850: a4 | 3D-tracking face-detection | — | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_a08.html) | — | `0x0095`: D6, D780, D850 | — | — | — | — |
| 49 | a10 | Group-area AF (C1) | Custom groupings (C1/C2) | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_a10.html) | — | `0x0116`: D6 | — | — | — | — |
| 50 | a12 | Auto-area AF starting point | — | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_a12.html) | — | `0x0117`: D6 | — | — | — | — |
| 51 | a7; D6: a13 | Focus point persistence | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_point_persistence_175.html) | — | `0x0118`: D6 | 1060 | 1134 | 1204 | 1500 |
| 52 | a9; D6: a15; D850: a10 | Focus mode restrictions | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_mode_restrictions_177.html) | D6, D850: Autofocus mode restrictions | `0x011D`: D6 | — | — | — | — |
| 53 | a10; Z6III, Z 5, D780, Z 7/Z 6: a9; Z 30, Z fc, Z 7II/Z 6II: a8; D6: a16; Z 50: a5; D850: a11; D7500: a7 | Focus point wrap-around | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_point_wrap-around_178.html) | — | `0x0023`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 54 | a11; Z6III, Z 5, D780, Z 7/Z 6: a10; Z 30, Z fc, Z 7II/Z 6II: a9; D6: a17; Z 50: a6; D850: a12; D7500: a8 | Manual focus mode | Focus point display | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_point_display_179.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, D6, D780, Z 50, Z 7/Z 6, D850, D7500: Focus point options > Manual focus mode | `0x0025`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 55 | a17 | Focus point brightness | Focus point options | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_a17.html) | — | `0x011E`: D6 | — | — | — | — |
| 56 | a11; Z6III, Z 5, D780, Z 7/Z 6: a10; Z 30, Z fc, Z 7II/Z 6II: a9; D6: a17; Z 50: a6; D850: a12 | Dynamic-area AF assist | Focus point display | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_point_display_179.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, D6, D780, Z 50, Z 7/Z 6, D850: Focus point options > Dynamic-area AF assist | `0x0099`: D6, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 57 | a11; Z6III: a10 | AF-C in-focus display | Focus point display | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_point_display_179.html) | — | — | 1363 | 1439 | 1507 | — |
| 58 | a10; Z 5, D780, Z 7/Z 6: a11; Z 50: a7 | Low-light AF | — | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-05-12.html) | — | `0x00DA`: D780, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 59 | a12; Z6III, Z fc, Z 7II/Z 6II: a11; Z 50: a8; D7500: a9 | Built-in AF-assist illuminator | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_built-in_af-assist_illuminator_180.html) | — | `0x0026`: D7500, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 824 | 876 | 968 | 1281 |
| 60 | a13; Z6III: a12; Z 30: d8; Z fc, Z 5, Z 50: d9; Z 7II/Z 6II, D780: d11; D6, Z 7/Z 6: d10 | Focus peaking sensitivity | Focus peaking | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_peaking_181.html) | Z 30, Z fc, Z 7II/Z 6II: Focus peaking > Peaking level; Z 5, D6, D780, Z 50, Z 7/Z 6: Peaking highlights > Peaking level | `0x00E0`: D6, D780, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 61 | a13; Z6III: a12; Z 30, D850: d8; Z fc, Z 5, Z 50: d9; Z 7II/Z 6II, D780: d11; D6, Z 7/Z 6: d10 | Focus peaking highlight color | Focus peaking | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_focus_peaking_181.html) | Z 30, Z fc, Z 7II/Z 6II: Focus peaking > Peaking highlight color; Z 5, D6, D780, Z 50, Z 7/Z 6: Peaking highlights > Peaking highlight color; D850: Peaking highlight color | `0x008D`: D6, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 62 | a16; Z 8: a17; Z 30: a11; Z fc, Z 7II/Z 6II, D780: a12; Z 5, Z 7/Z 6, D850: a13; D6: a18; Z 50: a9; D7500: a10 | Manual focus ring in AF mode | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csma_manual_focus_ring_in_af_mode_184.html) | — | `0x0027`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 825 | 877 | 969 | 1282 |
| 63 | b1 | ISO sensitivity step value | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_iso_sensitivity_step_value_185.html) | — | `0x0029`: D6, D7500, D850 | 1148 | 1224 | 1292 | 1588 |
| 64 | b2; Z 7II/Z 6II, Z 5, D780, Z 50, Z 7/Z 6: b1 | EV steps for exposure cntrl | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_ev_steps_for_exposure_cntrl_186.html) | — | `0x002A`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 826 | 878 | 970 | 1284 |
| 65 | b3 | Exp./flash comp. step value | — | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_b03.html) | — | `0x009A`: D6, D850 | — | — | — | — |
| 66 | b3; Z 30, Z fc: b1; Z 7II/Z 6II, Z 5, D780, Z 50, Z 7/Z 6: b2; D6, D850: b4 | Easy exposure compensation | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_easy_exposure_compensation_187.html) | — | `0x002B`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 828 | 880 | 972 | 1286 |
| 67 | b4; D6, D850: b5; D780: b3 | Matrix metering face detection | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_matrix_metering_face_detection_188.html) | D6, D780, D850, D7500: Matrix metering | `0x002C`: D6, D7500, D780, D850 | — | — | — | — |
| 68 | b5; Z 30, Z fc: b2; Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: b3; D6, D850: b6; D780: b4 | Center-weighted area | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_center-weighted_area_189.html) | — | `0x002D`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 830 | 882 | 974 | 1288 |
| 69 | b6; Z 30, Z fc: b3; Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: b4; D6, D850: b7; D780: b5 | Matrix metering | Fine-tune optimal exposure | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_fine-tune_optimal_exposure_190.html) | — | `0x002F`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 832 | 884 | 976 | 1290 |
| 70 | b6; Z 30, Z fc: b3; Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: b4; D6, D850: b7; D780: b5 | Center-weighted metering | Fine-tune optimal exposure | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_fine-tune_optimal_exposure_190.html) | — | `0x0030`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 834 | 886 | 978 | 1292 |
| 71 | b6; Z 30, Z fc: b3; Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: b4; D6, D850: b7; D780: b5 | Spot metering | Fine-tune optimal exposure | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_fine-tune_optimal_exposure_190.html) | — | `0x0031`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 836 | 888 | 980 | 1294 |
| 72 | b6; Z 30, Z fc: b3; Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: b4; D6, D850: b7; D780: b5 | Highlight-weighted metering | Fine-tune optimal exposure | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_fine-tune_optimal_exposure_190.html) | — | `0x0032`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 838 | 890 | 982 | 1296 |
| 73 | b7; D6: b8 | Keep exp. when f/ changes | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmb_keep_exp_when_f_changes_191.html) | — | — | 1366 | 1442 | 1510 | — |
| 74 | c1 | Shutter-release button AE-L | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_shutter-release_button_ae-l_192.html) | — | `0x0033`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 840 | 892 | 984 | 1298 |
| 75 | c2; D6, D780, D850, D7500: c3 | Self-timer delay | Self-timer | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_self-timer_193.html) | — | `0x0035`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 842 | 894 | 986 | 1300 |
| 76 | c2; D6, D780, D850, D7500: c3 | Number of shots | Self-timer | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_self-timer_193.html) | — | `0x0036`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 844 | 896 | 988 | 1304 |
| 77 | c2; D6, D780, D850, D7500: c3 | Interval between shots | Self-timer | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_self-timer_193.html) | — | `0x0037`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 848 | 900 | 992 | 1308 |
| 78 | c3; D6, D780, D850, D7500: c4 | Playback | Power off delay | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_power_off_delay_194.html) | D6, D780, D850, D7500: Monitor off delay > Playback | `0x0038`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 850 | 902 | 994 | 1310 |
| 79 | c3; D6, D780, D850, D7500: c4 | Menus | Power off delay | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_power_off_delay_194.html) | D6, D780, D850, D7500: Monitor off delay > Menus | `0x0039`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 852 | 904 | 996 | 1312 |
| 80 | c4 | Information display | Monitor off delay | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_c04.html) | — | `0x003A`: D6, D7500, D780, D850 | — | — | — | — |
| 81 | c4 | Live view | Monitor off delay | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_c04.html) | — | `0x003C`: D6, D7500, D780, D850 | — | — | — | — |
| 82 | c3; D6, D780, D850, D7500: c4 | Picture review | Power off delay | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_power_off_delay_194.html) | Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: Power off delay > Image review; D6, D780, D850, D7500: Monitor off delay > Image review | `0x003B`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | 1314 |
| 83 | c3; D6, D780, D850, D7500: c2 | Standby timer | Power off delay | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmc_power_off_delay_194.html) | D6, D780, D850, D7500: Standby timer | `0x0034`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 84 | d1 | Continuous high-speed | Continuous shooting speed | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_continuous_shooting_speed_195.html) | — | `0x011F`: D6 | 1066 | 1140 | 1210 | — |
| 85 | d1 | Continuous low-speed | Continuous shooting speed | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_continuous_shooting_speed_195.html) | Z6III, Z 30, Z fc, Z 7II/Z 6II, Z 5, D780, Z 50, Z 7/Z 6, D850, D7500: CL mode shooting speed | `0x003E`: D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc; `0x0120`: D6 | 858 | 910 | 1002 | 1318 |
| 86 | d1 | Quiet shutter release | Continuous shooting speed | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_d01.html) | — | `0x0121`: D6 | — | — | — | — |
| 87 | d2 | Maximum shots per burst | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_maximum_shots_per_burst_196.html) | Z 7II/Z 6II, Z 5, D6, D780, Z 50, Z 7/Z 6, D850, D7500: Max. continuous release | `0x003F`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 860, no format | 912, no format | 1004, no format | 1320, no format |
| 88 | d4; Z 8, Z6III: d3 | Pre-release burst | Pre-Release Capture options | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_pre-release_capture_options_198.html) | — | — | — | 1926 | 1590 | — |
| 89 | d4; Z 8, Z6III: d3 | Post-release burst | Pre-Release Capture options | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_pre-release_capture_options_198.html) | — | — | — | 1928 | 1592 | — |
| 90 | d5; Z 8, Z6III, D6, D850: d4; Z 7II/Z 6II, Z 5, D780, Z 7/Z 6: d3 | Sync. release mode options | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_sync_release_mode_options_199.html) | — | `0x009B`: D6, D780, D850, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 91 | d6; Z 8, Z6III, D6, D850: d5; Z 30, Z fc, Z 50, D7500: d3; Z 7II/Z 6II, Z 5, D780, Z 7/Z 6: d4 | Exposure delay mode | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_exposure_delay_mode_200.html) | — | `0x0040`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | 2052 | 1696 | — |
| 92 | d6; D780: d5; D7500: d4 | Electronic front-curtain shutter | — | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_d06.html) | — | `0x0041`: D6, D7500, D780, D850, Z 7 | — | — | — | — |
| 93 | d6; Z 30, Z fc, Z 50: d4; Z 7II/Z 6II, Z 5, Z 7/Z 6: d5 | Shutter type | — | [Z6III](https://onlinemanual.nikonimglib.com/z6III/en/csmd_shutter_type_245.html) | — | `0x0150`: Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7II, Z fc | — | — | — | — |
| 94 | d7; Z 8, Z 7II/Z 6II, D780: d6; Z fc: d5 | Extended shutter speeds (M) | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_extended_shutter_speeds_m_201.html) | — | `0x00FD`: D6, D780, Z 30, Z 50, Z 6II, Z 7II, Z fc | 1057 | 1131 | 1201 | 1497 |
| 95 | d9; Z 8, Z 7II/Z 6II: d8; Z 30, D7500: d5; Z fc, Z 5, Z 50: d6; D780, Z 7/Z 6, D850: d7 | File number sequence | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_file_number_sequence_203.html) | — | `0x0042`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 871 | 923 | 1015 | 1333 |
| 96 | d6; Z fc, Z 5, Z 50: d7; Z 7II/Z 6II: d9; Z 7/Z 6: d8 | Apply settings to live view | — | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-05-28.html) | — | `0x00DF`: Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 97 | d7; Z fc, Z 5, Z 50: d8; Z 7II/Z 6II, D780: d10; D6: d11; Z 7/Z 6, D850: d9; D7500: d6 | Framing grid display | — | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-05-29.html) | D850, D7500: Viewfinder grid display | `0x0043`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | — | — | — | — |
| 98 | d12 | Rear control panel | — | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_d12.html) | — | `0x0128`: D6 | — | — | — | — |
| 99 | d13; Z 8, D780: d12; D850: d10; D7500: d8 | LCD illumination | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_lcd__illumination_207.html) | — | `0x0045`: D6, D7500, D780, D850 | — | — | — | — |
| 100 | d14; Z 8, D780: d13; Z 30: d9; Z fc, Z 5, Z 50: d10; Z 7II/Z 6II: d12; Z 7/Z 6, D850: d11 | Display on during burst | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmd_view_all_in_continuous_mode_208.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, Z 50, Z 7/Z 6: View all in continuous mode; D6, D780, D850: Live view in continuous mode | `0x008E`: D6, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 880 | 932 | 1024 | 1340 |
| 101 | d15; D780: d14; D850: d12; D7500: d9 | Optical VR | — | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_d15.html) | — | `0x0046`: D6, D7500, D780, D850 | — | — | — | — |
| 102 | e1 | Flash sync speed | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_flash_sync_speed_217.html) | — | `0x0047`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 882, no format | 934, no format | 1026, no format | 1342, no format |
| 103 | e2 | Flash shutter speed | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_flash_shutter_speed_218.html) | — | `0x0048`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 886, no format | 938, no format | 1030, no format | 1346, no format |
| 104 | e3 | Exposure comp. for flash | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_exposure_comp_for_flash_219.html) | — | `0x0049`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 888 | 940 | 1032 | 1348 |
| 105 | e4 | Auto flash ISO sensitivity control | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_auto_flash_iso_sensitivity_control_220.html) | — | `0x004A`: D6, D7500, D780, D850, Z 30, Z 5, Z 50, Z 6, Z 6II, Z 7, Z 7II, Z fc | 890 | 942 | 1034 | 1350 |
| 106 | e5; D6: e6 | Modeling flash | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_modeling_flash_221.html) | — | `0x009C`: D6, D780, D850, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II, Z fc | 892 | 944 | 1036 | 1352 |
| 107 | e6; Z 30, Z fc: e5; D6: e7 | Auto bracketing (mode M) | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_auto_bracketing_mode_m_222.html) | — | `0x009D`: D6, D850, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II, Z fc | 894 | 946 | 1038 | 1354 |
| 108 | e7; Z 30, Z fc, D780: e6; D6: e8; Z 50, D7500: e5 | Bracketing order | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_bracketing_order_223.html) | — | — | 896 | 948 | 1040 | 1356 |
| 109 | e8; D6: e5 | Flash burst priority | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csme_flash_burst_priority_224.html) | — | `0x0129`: D6 | — | — | — | — |
| 110 | e9 | Bracketing burst options | — | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_e09.html) | — | `0x015C`: D6 | — | — | — | — |

### Setup menu

| # | Name | Under | Guide | Other guides' words | 0x004E | Z 9 01.00 | Z 9 05.30 | Z 8 01.00 | Z6III 01.00 |
|---|---|---|---|---|---|---|---|---|---|
| 111 | Language | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_language_280.html) | — | `0x0063`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 112 | Monitor brightness | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_monitor_brightness_282.html) | — | `0x010E`: D6, D780, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 113 | Information display | — | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-06-11.html) | — | `0x006C`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 114 | Save focus position | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_save_focus_position_292.html) | — | `0x016D`: Z 30, Z 6II, Z 7II, Z fc | — | — | — | — |
| 115 | Output resolution | HDMI | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_hdmi_306.html) | — | `0x0075`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | 1552 | 1708 | 1808 | — |
| 116 | Output range | HDMI | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_hdmi_306.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, Z 7/Z 6, D780, D6, D850, D7500: HDMI > Advanced > Output range | `0x0077`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 117 | Output data depth | HDMI > Advanced | [Z 7II/Z 6II](https://onlinemanual.nikonimglib.com/z7II_z6II/en/11_connecting_to_computers_and_hdmi_devices_02.html) | — | `0x0102`: D6, D780, Z 50, Z 6II, Z 7II | — | — | — | — |
| 118 | N-Log/HDR (HLG) output options | HDMI > Advanced | [Z 7II/Z 6II](https://onlinemanual.nikonimglib.com/z7II_z6II/en/11_connecting_to_computers_and_hdmi_devices_02.html) | Z 7/Z 6: HDMI > Advanced > N-Log setting; D780: HDMI > Advanced > N-Log/HDR output options | `0x0103`: D6, D780, Z 50, Z 6II, Z 7II | — | — | — | — |
| 119 | View assist | HDMI > Advanced | [Z 7II/Z 6II](https://onlinemanual.nikonimglib.com/z7II_z6II/en/11_connecting_to_computers_and_hdmi_devices_02.html) | — | `0x0104`: D6, D780, Z 6II, Z 7II | — | — | — | — |
| 120 | Assign remote (WR) Fn button | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_assign_remote_wr_fn_button_310.html) | — | `0x0080`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 121 | USB power delivery | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_usb_power_delivery_313.html) | — | `0x0158`: Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 122 | Energy saving (photo mode) | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_energy_saving_photo_mode_314.html) | Z 5, Z 50: Energy saving | `0x0159`: Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |

## 4. The values

Each value is given as its code, then its name. Codes differ between
the two sources: 0x004E usually counts from 1, a menu block from 0.
A setting whose value is a number gives the number, with no name.

For some tags of 0x004E the documentation gives two lists: one for the
D6, one for the Z bodies up to November 2021. Those are the Z 5, Z 50,
Z 6, Z 6II, Z 7, Z 7II and Z fc. The column Source then says which list
a row takes. For the D7500, D780, D850 and Z 30, which neither list
names, a code is named only where both lists name it alike. A code whose
documented meaning is none of the recording body's own choices has no
name, and its row says why. A value chosen in two steps is written as
its path, joined by ">" as under Under: Manual > Dark on light.

| # | Setting | Source | Code | Name | Files that hold it |
|---|---|---|---|---|---|
| 1 | Shooting menu bank | 0x004E | 1 | A | D6: 8, D850: 8 |
|  |  | 0x004E | 2 | B | documented only |
|  |  | 0x004E | 3 | C | documented only |
|  |  | 0x004E | 4 | D | documented only |
|  |  | menu block | 0 | A | Z 8 at 01.00: 3, Z 9 at 01.00: 3 |
|  |  | menu block | 1 | B | documented only |
|  |  | menu block | 2 | C | Z 9 at 05.30: 19 of mine |
|  |  | menu block | 3 | D | documented only |
| 2 | Extended menu banks | menu block | 0 | OFF | Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3 |
| 3 | Primary slot selection | 0x004E | 1 | CFexpress/XQD card slot | Z 6II: 6, Z 7II: 6 |
|  |  | 0x004E | 2 | SD card slot | documented only |
| 4 | Role played by card in Slot 2 | 0x004E | 1 | Overflow | D780: 4, Z 30: 4, Z 50: 2, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Backup | Z 5: 4 |
|  |  | 0x004E | 3 | RAW Slot 1 - JPEG Slot 2 | D6: 8, Z 6II: 6 |
|  |  | 0x004E | 4 | JPEG Slot 1 - JPEG Slot 2 | documented only |
|  |  | menu block | 0 | Overflow | Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Backup | Z 8 at 01.00: 3 |
|  |  | menu block | 2 | RAW Slot 1 - JPEG Slot 2 | documented only |
|  |  | menu block | 3 | JPEG Slot 1 - JPEG Slot 2 | documented only |
| 5 | DX crop alert | menu block | 0 | OFF | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | ON | documented only |
| 6 | Maximum sensitivity | 0x004E | 17 | no name | Z 30: 2 |
|  |  | 0x004E | 21 | by the rule below | Z 7II: 6 |
|  |  | 0x004E | 22 | no name | Z 5: 4 |
|  |  | 0x004E | 25 | by the rule below | Z 7: 8 |
|  |  | 0x004E | 33 | no name | D7500: 4, D780: 4, Z 30: 2, Z 50: 2, Z 6II: 6, Z fc: 6 |
|  |  | 0x004E | 35 | no name | D850: 8 |
|  |  | 0x004E | 37 | by the rule below | D6: 8, Z 6: 8 |
|  |  | 0x004E | other | An ISO sensitivity, as the guide writes it: 25600, or Hi 0.3 to Hi 2.0. Named by the documentation's lists for the D6, and for the Z 7 and Z 7II. Elsewhere, no name | — |
| 7 | Maximum sensitivity with flash | 0x004E | 1 | Same as without flash | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 6 | no name | Z 6II: 6 |
|  |  | 0x004E | other | Else an ISO sensitivity, as the guide writes it: 25600, or Hi 0.3 to Hi 2.0. Named by the documentation's lists for the D6, and for the Z 7 and Z 7II. Elsewhere, no name | — |
| 8 | Minimum shutter speed | menu block | — | not read: the documentation gives no format | — |
|  |  | 0x004E | 1 | no name | Z 6: 8 |
|  |  | 0x004E | 2 | no name | Z 6II: 6 |
|  |  | 0x004E | 3 | Auto | D6: 8, D7500: 4, D780: 4, Z 30: 2, Z 5: 4, Z 50: 2, Z 7II: 6, Z fc: 4 |
|  |  | 0x004E | 20 | by the rule below | Z 7: 8 |
|  |  | 0x004E | 24 | by the rule below | D850: 8 |
|  |  | 0x004E | 25 | by the rule below | Z 30: 2 |
|  |  | 0x004E | 30 | by the rule below | Z fc: 2 |
|  |  | 0x004E | other | Else a shutter speed, as the guide writes it: 1/4000 s, 30 s. Codes 1, 2, 4 and 5, Auto made slower or faster, have no name: the guide shows a scale | — |
| 9 | Diffraction compensation | menu block | 0 | OFF | documented only |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
| 10 | Portrait impression balance | menu block | 0 | Off | Z 8 at 01.00: 3, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Mode 1 | documented only |
|  |  | menu block | 2 | Mode 2 | documented only |
|  |  | menu block | 3 | Mode 3 | documented only |
| 11 | Photo flicker reduction | 0x004E | 1 | ON | Z 7: 8 |
|  |  | 0x004E | 2 | OFF | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | menu block | 0 | OFF | Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3, Z 9 at 01.00: 3 |
| 12 | Flicker reduction indicator | 0x004E | 1 | On | D6: 8, D7500: 4, D780: 4, D850: 8 |
|  |  | 0x004E | 2 | no name | documented only |
| 13 | High-frequency flicker reduction | menu block | 0 | Off | Z 8 at 01.00: 3 |
|  |  | menu block | 1 | On (shutter speed fine-tuning) | documented only |
| 14 | AF subject detection options | menu block | 0 | Subject detection off | Z6III at 01.00: 12 |
|  |  | menu block | 1 | Auto | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 2 | People | documented only |
|  |  | menu block | 3 | Animal | documented only |
|  |  | menu block | 4 | Vehicle | documented only |
|  |  | menu block | 5 | Birds | documented only |
|  |  | menu block | 6 | Airplanes | documented only |
|  |  | menu block | 7 | no name | documented only |
| 15 | MF subject detection area | menu block | 0 | MF subject detection off | Z6III at 01.00: 12 |
|  |  | menu block | 1 | All | documented only |
|  |  | menu block | 2 | Wide (L) | documented only |
|  |  | menu block | 3 | Wide (S) | documented only |
| 16 | Auto bracketing set | 0x004E | 1 | AE & flash bracketing | D6: 8, D780: 4, Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | AE bracketing | documented only |
|  |  | 0x004E | 3 | Flash bracketing | documented only |
|  |  | 0x004E | 4 | WB bracketing | documented only |
|  |  | 0x004E | 5 | ADL bracketing | documented only |
|  |  | menu block | 0 | AE & flash bracketing | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | AE bracketing | documented only |
|  |  | menu block | 2 | Flash bracketing | documented only |
|  |  | menu block | 3 | WB bracketing | documented only |
|  |  | menu block | 4 | ADL bracketing | documented only |
| 17 | Number of shots | 0x004E | 19 | by the rule below | D6: 8, D780: 4, Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | The list depends on the bracketing set, by the documentation. Names as the Z 30's guide writes them: +3F, -3F, +2F, -2F, 3F, 5F, 7F, 9F; B3F, A3F, B2F, A2F for white balance; 0F for disabled | — |
|  |  | menu block | 0 | 0F | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 3 | 3F | Z6III at 01.00: 12 |
|  |  | menu block | 5 | 5F | documented only |
|  |  | menu block | 7 | 7F | documented only |
|  |  | menu block | 9 | 9F | documented only |
|  |  | menu block | other | The number of shots, then F. 2 and 4 have no name: the guides print 2F only for ADL bracketing | — |
| 18 | Increment | 0x004E | 1 | 0.3 | documented only |
|  |  | 0x004E | 4 | 1.0 | D6: 8, D780: 4, Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 5 | 2.0 | documented only |
|  |  | 0x004E | 6 | 3.0 | documented only |
|  |  | 0x004E | other | By the documentation's list for AE and flash bracketing. 0.5, code 3, is printed by no guide read. Its list for white balance bracketing is written 1, 2, 3 in the Z 30's guide | — |
|  |  | menu block | 3 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | The same, by the menu block's list. 0.5, 1.5 and 2.5 have no name | — |
| 19 | Amount | 0x004E | 0 | no name | D6: 8, D780: 4, Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | A sequence of amounts by the documentation's list, such as off, low, normal. The guides name single amounts (L, N, H, H1, H2, AUTO), not sequences: no name | — |
| 20 | Number of shots | menu block | 2 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | The number of shots, 2 to 10 in the Z 9's guide | — |
| 21 | Interval | menu block | other | Three numbers, hours, minutes and seconds | — |
| 22 | Intervals×shots/interval | menu block | other | Two numbers, the intervals and the shots per interval | — |
| 23 | Exposure smoothing | menu block | 0 | OFF | documented only |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3, Z6III at 01.00: 12 |
| 24 | Interval priority | menu block | 0 | OFF | Z 8 at 01.00: 3, Z6III at 01.00: 12 |
|  |  | menu block | 1 | ON | documented only |
| 25 | No. of shots | menu block | 100 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | The number of shots | — |
| 26 | Focus step width | menu block | 5 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | The step's number | — |
| 27 | Interval until next shot | menu block | 0 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | Seconds | — |
| 28 | First-frame exposure lock | menu block | 0 | OFF | documented only |
|  |  | menu block | 1 | ON | Z6III at 01.00: 12 |
| 29 | Pixel shift shooting mode | menu block | 0 | Off | Z6III at 01.00: 12 |
|  |  | menu block | 2 | On (series) | documented only |
|  |  | menu block | other | Code 1, on in the documentation, is neither On (series) nor On (single photo): no name | — |
| 30 | Number of shots | menu block | 2 | 16 | Z6III at 01.00: 12 |
|  |  | menu block | other | 4, 8, 16 or 32 shots by the documentation; the guides print 16 alone | — |
| 31 | Delay | menu block | 2 | by the rule below | Z6III at 01.00: 12 |
|  |  | menu block | other | Seconds | — |
| 32 | Interval until next shot | menu block | 0 | by the rule below | Z6III at 01.00: 12 |
|  |  | menu block | other | Seconds | — |
| 33 | Select user preset | menu block | 0 | User preset 1 | Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | User preset 2 | documented only |
|  |  | menu block | 2 | User preset 3 | documented only |
|  |  | menu block | 3 | User preset 4 | documented only |
|  |  | menu block | 4 | User preset 5 | documented only |
| 34 | Video file type | menu block | 1 | H.264 8-bit (MP4) | documented only |
|  |  | menu block | 2 | H.265 8-bit (MOV) | Z6III at 01.00: 12 |
|  |  | menu block | 3 | H.265 10-bit (MOV) | documented only |
|  |  | menu block | 4 | ProRes 422 HQ 10-bit (MOV) | documented only |
|  |  | menu block | 5 | ProRes RAW HQ 12-bit (MOV) | documented only |
|  |  | menu block | 6 | N-RAW 12-bit (NEV) | documented only |
| 35 | Maximum sensitivity | 0x004E | 29 | by the rule below | D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 33 | no name | D7500: 4, D780: 4, Z 6: 8 |
|  |  | 0x004E | 37 | by the rule below | D6: 8 |
|  |  | 0x004E | other | An ISO sensitivity, as the guide writes it: 25600, or Hi 0.3 to Hi 2.0. Named by the documentation's lists for the D6, and for the Z 7 and Z 7II. Elsewhere, no name | — |
| 36 | Auto ISO control (mode M) | 0x004E | 1 | ON | D780: 4, Z 30: 2, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | D6: 8, D7500: 4, D850: 8, Z 30: 2 |
| 37 | Video flicker reduction | menu block | 0 | Auto | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | 50 Hz | documented only |
|  |  | menu block | 2 | 60 Hz | documented only |
| 38 | AF-area mode | 0x004E | 1 | Single-point AF | documented only |
|  |  | 0x004E | 2 | Wide-area AF (S) | documented only |
|  |  | 0x004E | 3 | Wide-area AF (L) | documented only |
|  |  | 0x004E | 4 | Wide-area AF (L-people) | documented only |
|  |  | 0x004E | 5 | Wide-area AF (L-animals) | documented only |
|  |  | 0x004E | 6 | Auto-area AF | documented only |
|  |  | 0x004E | 7 | Auto-area AF (people) | Z 6II: 6 |
|  |  | 0x004E | 8 | Auto-area AF (animals) | Z 7II: 6 |
|  |  | 0x004E | other | Codes 4, 5, 7 and 8 take the Z 7II/Z 6II guide's words, which the Z 9's lacks | — |
|  |  | menu block | 0 | Pinpoint AF | documented only |
|  |  | menu block | 1 | Single-point AF | Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 3 | Wide-area AF (S) | documented only |
|  |  | menu block | 4 | Wide-area AF (L) | Z 8 at 01.00: 3 |
|  |  | menu block | 5 | 3D-tracking | documented only |
|  |  | menu block | 6 | Auto-area AF | documented only |
|  |  | menu block | 11 | Subject-tracking AF | documented only |
|  |  | menu block | 12 | Wide-area AF (C1) | documented only |
|  |  | menu block | 13 | Wide-area AF (C2) | documented only |
|  |  | menu block | other | Code 2, dynamic-area AF, has three sizes in the guide: no name | — |
| 39 | External rec. cntrl (HDMI) | 0x004E | 1 | ON | Z 6II: 6 |
|  |  | 0x004E | 2 | OFF | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 7II: 6, Z fc: 6 |
| 40 | Custom Settings bank | 0x004E | 1 | A | D6: 8, D850: 8 |
|  |  | 0x004E | 2 | B | documented only |
|  |  | 0x004E | 3 | C | documented only |
|  |  | 0x004E | 4 | D | documented only |
|  |  | menu block | 0 | A | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | B | documented only |
|  |  | menu block | 2 | C | documented only |
|  |  | menu block | 3 | D | documented only |
| 41 | AF-C priority selection | 0x004E, D6 | 1 | Release | D6: 8 |
|  |  | 0x004E, D6 | 2 | Release + focus (D6) | documented only |
|  |  | 0x004E, D6 | 3 | Focus + release | documented only |
|  |  | 0x004E, D6 | 4 | Focus | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 1 | Release | Z 5: 4, Z 6: 8, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E, Z bodies to November 2021 | 2 | Focus | Z 50: 2, Z 6II: 6 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 1 | Release | D7500: 4, D780: 4, Z 30: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 4 | no name | D850: 8 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021. For these bodies a code is named where both lists name it alike | — |
|  |  | menu block, Z 9 and Z 8 | 0 | Release | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 15 of mine |
|  |  | menu block, Z 9 and Z 8 | 1 | no name | Z 9 at 05.30: 4 of mine |
|  |  | menu block, Z 9 and Z 8 | 3 | Focus | documented only |
|  |  | menu block, Z 9 and Z 8 | other | Code 1 is release + focus in the documentation. The Z 9's and Z 8's guides offer Release, Focus + release and Focus, and the D6's makes release + focus another mode: no name. The Z6III's layout numbers the choices the other way | — |
|  |  | menu block, Z6III | 0 | Release | Z6III at 01.00: 12 |
|  |  | menu block, Z6III | 1 | Focus | documented only |
|  |  | menu block, Z6III | other | Code 3 is release + focus in the documentation. The Z6III's guide offers Release, Focus + release and Focus: no name. The documentation gives focus as 1 here and 3 on the Z 9 and Z 8, for one menu | — |
| 42 | AF-S priority selection | 0x004E | 1 | Release | Z 5: 4 |
|  |  | 0x004E | 2 | Focus | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | menu block | 0 | Release | documented only |
|  |  | menu block | 1 | Focus | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
| 43 | Blocked shot AF response | 0x004E | 1 | 1 (Quick) | documented only |
|  |  | 0x004E | 2 | 2 | Z 5: 4, Z 6II: 6 |
|  |  | 0x004E | 3 | 3 | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 6: 8, Z 7: 8, Z fc: 6 |
|  |  | 0x004E | 4 | 4 (D6) | documented only |
|  |  | 0x004E | 5 | 5 (Delayed) | Z 7II: 6 |
|  |  | menu block | 1 | 1 (Quick) | documented only |
|  |  | menu block | 2 | 2 | documented only |
|  |  | menu block | 3 | 3 | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 4 | 4 (D6) | documented only |
|  |  | menu block | 5 | 5 (Delayed) | documented only |
| 44 | Subject motion | 0x004E | 1 | Erratic | documented only |
|  |  | 0x004E | 2 | Steady | D6: 8, D850: 8 |
|  |  | menu block | 0 | Erratic | documented only |
|  |  | menu block | 1 | Steady | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 45 | Focus points used | 0x004E, D6 | 1 | 105 points (D6) | D6: 8 |
|  |  | 0x004E, D6 | 2 | 27 points (D6) | documented only |
|  |  | 0x004E, D6 | 3 | 15 points (D6) | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 1 | All points | Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E, Z bodies to November 2021 | 2 | Alternating points | documented only |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 1 | no name | D7500: 4, D780: 4, D850: 8, Z 30: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021. For these bodies a code is named where both lists name it alike, and none is | — |
|  |  | menu block | 0 | All points | Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Alternating points | Z 8 at 01.00: 3 |
| 46 | Store points by orientation | 0x004E, D6 | 1 | Focus point | documented only |
|  |  | 0x004E, D6 | 2 | Focus point and AF-area mode | documented only |
|  |  | 0x004E, D6 | 3 | Off | D6: 8 |
|  |  | 0x004E, Z bodies to November 2021 | 1 | Focus point | Z 6II: 6, Z 7: 8, Z 7II: 6 |
|  |  | 0x004E, Z bodies to November 2021 | 2 | Off | Z 5: 4, Z 6: 8, Z fc: 6 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 1 | Focus point | documented only |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 2 | no name | D780: 4, Z 30: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 3 | no name | D850: 8 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021. For these bodies a code is named where both lists name it alike | — |
|  |  | menu block | 0 | Off | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Focus point | documented only |
|  |  | menu block | 2 | Focus point and AF-area mode | documented only |
| 47 | AF activation | 0x004E | 1 | Shutter/AF-ON | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6II: 6, Z 7: 8, Z fc: 6 |
|  |  | 0x004E | 2 | AF-ON only | Z 6: 8, Z 7II: 6 |
|  |  | menu block | 0 | AF-ON only | documented only |
|  |  | menu block | 1 | Shutter/AF-ON | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
| 48 | 3D-tracking face-detection | 0x004E | 1 | On | D6: 8, D780: 4 |
|  |  | 0x004E | 2 | Off (D850) | D850: 8 |
| 49 | Group-area AF (C1) | 0x004E | 17 | no name | D6: 8 |
|  |  | 0x004E | other | A group's size in focus points, such as 15×1, which the guide shows only in pictures: no name. Code 17, on every D6 file, is not documented | — |
| 50 | Auto-area AF starting point | 0x004E | 1 | Enable | D6: 8 |
|  |  | 0x004E | 2 | Disable | documented only |
| 51 | Focus point persistence | 0x004E | 1 | Auto | D6: 8 |
|  |  | 0x004E | 2 | Off | documented only |
|  |  | menu block | 0 | Auto | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Off | documented only |
| 52 | Focus mode restrictions | 0x004E | 1 | AF-S (D6) | documented only |
|  |  | 0x004E | 2 | AF-C (D6) | documented only |
|  |  | 0x004E | 3 | No restrictions | D6: 8 |
| 53 | Focus point wrap-around | 0x004E | 1 | ON | D850: 8, Z 5: 4, Z 6II: 6, Z 7II: 6 |
|  |  | 0x004E | 2 | OFF | D6: 8, D7500: 4, D780: 4, Z 30: 4, Z 50: 2, Z 6: 8, Z 7: 8, Z fc: 6 |
| 54 | Manual focus mode | 0x004E | 1 | ON | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | documented only |
|  |  | 0x004E | other | Code 2, on during focus point selection only in the documentation, is the guide's OFF: the point shows only while it is selected | — |
| 55 | Focus point brightness | 0x004E | 3 | Normal | D6: 8 |
|  |  | 0x004E | other | Codes 1, 2 and 4, extra high, high and low in the documentation, are printed by no guide read | — |
| 56 | Dynamic-area AF assist | 0x004E | 1 | ON | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | documented only |
| 57 | AF-C in-focus display | menu block | 0 | OFF | Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3 |
| 58 | Low-light AF | 0x004E | 1 | On | Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Off (Z 7II/Z 6II) | D780: 4, Z 7: 8, Z 7II: 6 |
| 59 | Built-in AF-assist illuminator | 0x004E | 1 | ON | Z 30: 4, Z 5: 4, Z 50: 2, Z fc: 5 |
|  |  | 0x004E | 2 | OFF | D7500: 4, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 1 |
|  |  | menu block | 0 | OFF | Z 8 at 01.00: 3, Z 9 at 05.30: 15 of mine |
|  |  | menu block | 1 | ON | Z 9 at 01.00: 3, Z 9 at 05.30: 4 of mine, Z6III at 01.00: 12 |
| 60 | Focus peaking sensitivity | 0x004E | 1 | 3 (high sensitivity) | Z 5: 4, Z 7: 8, Z 7II: 6 |
|  |  | 0x004E | 2 | 2 (standard) | Z 30: 2, Z 6: 8 |
|  |  | 0x004E | 3 | 1 (low sensitivity) | Z 6II: 6, Z fc: 6 |
|  |  | 0x004E | 4 | Off (Z 30) | D6: 8, D780: 4, Z 30: 2, Z 50: 2 |
| 61 | Focus peaking highlight color | 0x004E | 1 | Red | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 6: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Yellow (D6) | documented only |
|  |  | 0x004E | 3 | Blue (D6) | Z 5: 4, Z 6II: 6, Z 7: 8 |
|  |  | 0x004E | 4 | White (D6) | Z 50: 2 |
| 62 | Manual focus ring in AF mode | 0x004E | 1 | ON | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | documented only |
|  |  | menu block | 0 | OFF | documented only |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
| 63 | ISO sensitivity step value | 0x004E | 1 | 1/3 step | D6: 8, D7500: 4, D850: 8 |
|  |  | 0x004E | 3 | 1 EV | documented only |
|  |  | 0x004E | other | 1/2 EV in the documentation is printed by no guide read | — |
|  |  | menu block | 0 | 1/3 step | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 2 | 1 EV | documented only |
|  |  | menu block | other | 1/2 EV in the documentation is printed by no guide read | — |
| 64 | EV steps for exposure cntrl | 0x004E | 1 | 1/3 step (Z 7II/Z 6II) | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | no name | Z 6: 8 |
|  |  | 0x004E | other | The Z 9's names hold the step of exposure compensation, which the D6 and D850 set apart. Code 1 is named as the Z 7II/Z 6II's guide prints it. 1/2 EV and 1 EV are printed by no guide of a body that writes 0x004E | — |
|  |  | menu block | 0 | 1/3 EV steps (comp. 1/3 EV) | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 2 | 1 EV steps (comp. 1/3 EV) | documented only |
|  |  | menu block | other | Code 1, 1/2 EV in the documentation, is printed by no guide read | — |
| 65 | Exp./flash comp. step value | 0x004E | 1 | 1/3 step | D6: 8, D850: 8 |
|  |  | 0x004E | other | 1/2 EV and 1 EV in the documentation are printed by no guide read | — |
| 66 | Easy exposure compensation | 0x004E | 1 | On (Auto reset) | D7500: 4 |
|  |  | 0x004E | 2 | On | Z fc: 6 |
|  |  | 0x004E | 3 | Off | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6 |
|  |  | menu block | 0 | Off | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | On | documented only |
|  |  | menu block | 2 | On (Auto reset) | documented only |
| 67 | Matrix metering face detection | 0x004E | 1 | ON | D6: 8, D780: 4, D850: 8 |
|  |  | 0x004E | 2 | OFF | D7500: 4 |
| 68 | Center-weighted area | 0x004E, D6 | 1 | Small | documented only |
|  |  | 0x004E, D6 | 2 | Standard | D6: 8 |
|  |  | 0x004E, D6 | 5 | Average | documented only |
|  |  | 0x004E, D6 | other | The documentation gives sizes: 8 mm is the Z 9's Small, 12 mm its Standard. 15 mm and 20 mm, codes 3 and 4 of the D6's list, are printed by no guide read | — |
|  |  | 0x004E, Z bodies to November 2021 | 1 | Standard | Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E, Z bodies to November 2021 | 2 | Average | Z 7: 8 |
|  |  | 0x004E, Z bodies to November 2021 | other | The documentation gives sizes: 8 mm is the Z 9's Small, 12 mm its Standard. 15 mm and 20 mm, codes 3 and 4 of the D6's list, are printed by no guide read | — |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 1 | no name | D850: 8, Z 30: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 2 | no name | D7500: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 3 | no name | D780: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021. For these bodies a code is named where both lists name it alike, and none is | — |
|  |  | menu block | 0 | Small | documented only |
|  |  | menu block | 1 | Standard | Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 4 | Average | Z 8 at 01.00: 3 |
| 69 | Matrix metering | 0x004E | 7 | no name | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | A number with no documented list. Every file holds 7, where every guide's default is 0, so the number is not the guides' value | — |
|  |  | menu block | 0 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | A number. The guides fine-tune from -1 to +1 EV in steps of 1/6 EV; the files hold 0, the default | — |
| 70 | Center-weighted metering | 0x004E | 7 | no name | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | A number with no documented list. Every file holds 7, where every guide's default is 0, so the number is not the guides' value | — |
|  |  | menu block | 0 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | A number. The guides fine-tune from -1 to +1 EV in steps of 1/6 EV; the files hold 0, the default | — |
| 71 | Spot metering | 0x004E | 7 | no name | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | A number with no documented list. Every file holds 7, where every guide's default is 0, so the number is not the guides' value | — |
|  |  | menu block | 0 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | A number. The guides fine-tune from -1 to +1 EV in steps of 1/6 EV; the files hold 0, the default | — |
| 72 | Highlight-weighted metering | 0x004E | 7 | no name | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | A number with no documented list. Every file holds 7, where every guide's default is 0, so the number is not the guides' value | — |
|  |  | menu block | 0 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | A number. The guides fine-tune from -1 to +1 EV in steps of 1/6 EV; the files hold 0, the default | — |
| 73 | Keep exp. when f/ changes | menu block | 0 | Exposure maintenance off | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | Shutter speed | documented only |
|  |  | menu block | 2 | ISO sensitivity | documented only |
| 74 | Shutter-release button AE-L | 0x004E | 1 | On (half press) | documented only |
|  |  | 0x004E | 2 | On (burst mode) | D850: 8 |
|  |  | 0x004E | 3 | Off | D6: 8, D7500: 4, D780: 4, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | menu block | 0 | Off | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | On (half press) | documented only |
|  |  | menu block | 2 | On (burst mode) | documented only |
| 75 | Self-timer delay | 0x004E | 1 | no name | Z 5: 4, Z 7: 8, Z fc: 4 |
|  |  | 0x004E | 2 | no name | Z fc: 1 |
|  |  | 0x004E | 3 | 10 s | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7II: 6, Z fc: 1 |
|  |  | 0x004E | other | 2 s, 5 s and 20 s in the documentation are printed by no guide read | — |
|  |  | menu block | 0 | no name | Z 8 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | no name | Z 9 at 01.00: 3 |
|  |  | menu block | 2 | 10 s | Z6III at 01.00: 12 |
|  |  | menu block | other | 2 s, 5 s and 20 s in the documentation are printed by no guide read | — |
| 76 | Number of shots | 0x004E | 1 | no name | D7500: 4 |
|  |  | 0x004E | 3 | no name | Z 7: 8 |
|  |  | 0x004E | 7 | no name | Z 6: 8 |
|  |  | 0x004E | 9 | no name | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | A number. The guides allow 1 to 9 shots, 1 by default. The files hold 9, 7, 3 or 1, so the number may not be the count | — |
|  |  | menu block | 1 | by the rule below | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | The number of shots, 1 to 9 | — |
| 77 | Interval between shots | 0x004E | 1 | 0.5 s | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | no name | Z 6: 8 |
|  |  | 0x004E | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
|  |  | menu block, Z 9 | 0 | 0.5 s | Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block, Z 9 | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
|  |  | menu block, Z 8 and Z6III | 0 | no name | Z 8 at 01.00: 3, Z6III at 01.00: 12 |
|  |  | menu block, Z 8 and Z6III | other | The documentation gives 0 as 0.5 s and 4 as minimum. The Z 8's and Z6III's guides give Minimum as the default, and all 15 of their files hold 0: no name | — |
| 78 | Playback | 0x004E | 2 | 10 s | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
|  |  | menu block | 3 | 10 s | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
| 79 | Menus | 0x004E | 4 | 1 min | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
|  |  | menu block | 6 | 1 min | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
| 80 | Information display | 0x004E | 1 | 4 s (D7500) | D7500: 4 |
|  |  | 0x004E | 2 | 10 s | D6: 8, D780: 4, D850: 8 |
|  |  | 0x004E | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
| 81 | Live view | 0x004E | 2 | 10 min | D6: 8, D7500: 4, D780: 4, D850: 8 |
|  |  | 0x004E | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
| 82 | Picture review | 0x004E | 2 | 4 s | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
|  |  | menu block | 1 | 4 s | Z6III at 01.00: 12 |
|  |  | menu block | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
| 83 | Standby timer | 0x004E, D6 | 2 | 6 s (D6) | D6: 8 |
|  |  | 0x004E, D6 | 3 | 10 s | documented only |
|  |  | 0x004E, D6 | 4 | 30 s | documented only |
|  |  | 0x004E, D6 | 9 | No limit | documented only |
|  |  | 0x004E, D6 | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
|  |  | 0x004E, Z bodies to November 2021 | 1 | 10 s | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 3 | 30 s | Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E, Z bodies to November 2021 | other | The other delays in the documentation are printed by no guide read: the guides show them in a picture | — |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 2 | no name | D7500: 4, D780: 4, D850: 8 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 3 | no name | Z 30: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021. For these bodies a code is named where both lists name it alike, and none is | — |
| 84 | Continuous high-speed | 0x004E | 1 | no name | D6: 8 |
|  |  | 0x004E | other | A number with no documented list: no name | — |
|  |  | menu block | 14 | no name | Z 9 at 01.00: 3, Z 9 at 05.30: 4 of mine |
|  |  | menu block | 19 | no name | Z 8 at 01.00: 3, Z 9 at 05.30: 15 of mine |
|  |  | menu block | other | A number with no documented list. The files hold 14 and 19, where the Z 9's guide offers 10 to 20 fps: no name | — |
| 85 | Continuous low-speed | 0x004E | 1 | no name | Z 6II: 6, Z 7II: 6, Z fc: 4 |
|  |  | 0x004E | 2 | no name | Z 30: 4, Z 50: 2, Z fc: 2 |
|  |  | 0x004E | 3 | no name | Z 5: 4, Z 6: 8, Z 7: 8 |
|  |  | 0x004E | 4 | no name | D780: 4, D850: 8 |
|  |  | 0x004E | 5 | no name | D7500: 4 |
|  |  | 0x004E | 6 | no name | D6: 8 |
|  |  | 0x004E | other | A number with no documented list: no name | — |
|  |  | menu block | 1 | no name | Z 9 at 05.30: 3 of mine |
|  |  | menu block | 2 | no name | Z 8 at 01.00: 3, Z 9 at 05.30: 4 of mine |
|  |  | menu block | 3 | no name | Z 9 at 05.30: 1 of mine |
|  |  | menu block | 4 | no name | Z 9 at 05.30: 8 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 9 | no name | Z 9 at 01.00: 3, Z 9 at 05.30: 3 of mine |
|  |  | menu block | other | A number with no documented list: no name | — |
| 86 | Quiet shutter release | 0x004E | 1 | Single frame | D6: 8 |
|  |  | 0x004E | 2 | 5 fps | documented only |
|  |  | 0x004E | 6 | 1 fps | documented only |
|  |  | 0x004E | other | 4, 3 and 2 fps in the documentation are printed by no guide read | — |
| 87 | Maximum shots per burst | 0x004E | 100 | by the rule below | D7500: 4, D780: 4, Z 30: 4, Z 5: 4, Z 50: 2, Z fc: 6 |
|  |  | 0x004E | 200 | by the rule below | D6: 8, D850: 8, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6 |
|  |  | 0x004E | other | The number of shots, as recorded | — |
|  |  | menu block | — | not read: the documentation gives no format | — |
| 88 | Pre-release burst | menu block | 0 | None | Z 8 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | other | 0.3 s, 0.5 s and 1 s in the documentation are printed by no guide read | — |
| 89 | Post-release burst | menu block | 0 | 1 s | documented only |
|  |  | menu block | 1 | 2 s | Z 8 at 01.00: 3 |
|  |  | menu block | 2 | 3 s | documented only |
|  |  | menu block | 3 | Max. | Z 9 at 05.30: 19 of mine |
| 90 | Sync. release mode options | 0x004E | 1 | Sync | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 6: 8, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | no name | Z 6II: 6 |
|  |  | 0x004E | other | Code 2, no sync in the documentation, is printed by no guide read | — |
| 91 | Exposure delay mode | 0x004E | 1 | 3 s (D7500) | documented only |
|  |  | 0x004E | 2 | 2 s (D7500) | documented only |
|  |  | 0x004E | 3 | 1 s (D7500) | Z 6: 8 |
|  |  | 0x004E | 4 | no name | D7500: 4 |
|  |  | 0x004E | 6 | Off | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | 0.5 s and 0.2 s in the documentation are printed by no guide read. The D7500's files hold 0.5 s, which its guide does not offer | — |
|  |  | menu block | 0 | no name | Z 8 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | other | A number with no documented list: no name | — |
| 92 | Electronic front-curtain shutter | 0x004E | 1 | Enable | documented only |
|  |  | 0x004E | 2 | Disable | D6: 8, D7500: 4, D780: 4, D850: 8, Z 7: 8 |
| 93 | Shutter type | 0x004E | 1 | Auto | Z 30: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Mechanical shutter | Z 5: 4 |
|  |  | 0x004E | 3 | Electronic front-curtain shutter | documented only |
| 94 | Extended shutter speeds (M) | 0x004E | 1 | ON | Z 6II: 6 |
|  |  | 0x004E | 2 | OFF | D6: 8, D780: 4, Z 30: 4, Z 50: 2, Z 7II: 6, Z fc: 6 |
|  |  | menu block | 0 | OFF | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | ON | documented only |
| 95 | File number sequence | 0x004E | 1 | On | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Off | D7500: 4 |
|  |  | menu block | 0 | Off | documented only |
|  |  | menu block | 1 | On | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
| 96 | Apply settings to live view | 0x004E | 1 | On | Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Off | documented only |
| 97 | Framing grid display | 0x004E | 1 | On (Z 50) | D850: 8, Z 30: 2, Z fc: 6 |
|  |  | 0x004E | 2 | Off | D6: 8, D7500: 4, D780: 4, Z 30: 2, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6 |
|  |  | 0x004E | other | The Z 30's and Z fc's guides offer two grids, 3×3 and 4×4; the documentation gives on alone | — |
| 98 | Rear control panel | 0x004E | 1 | Release mode | documented only |
|  |  | 0x004E | 2 | Frame count | D6: 8 |
| 99 | LCD illumination | 0x004E | 1 | ON | documented only |
|  |  | 0x004E | 2 | OFF | D6: 8, D7500: 4, D780: 4, D850: 8 |
| 100 | Display on during burst | 0x004E | 1 | ON | D6: 8, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | documented only |
|  |  | menu block | 0 | OFF | documented only |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
| 101 | Optical VR | 0x004E | 1 | On | D6: 8, D7500: 4, D780: 4, D850: 8 |
|  |  | 0x004E | 2 | Off | documented only |
| 102 | Flash sync speed | 0x004E, D6 | 1 | 1/250 s (Auto FP) | documented only |
|  |  | 0x004E, D6 | 2 | 1/250 s (D6) | D6: 8 |
|  |  | 0x004E, D6 | 3 | 1/200 s | documented only |
|  |  | 0x004E, D6 | 4 | 1/160 s | documented only |
|  |  | 0x004E, D6 | 5 | 1/125 s | documented only |
|  |  | 0x004E, D6 | 6 | 1/100 s | documented only |
|  |  | 0x004E, D6 | 7 | 1/80 s | documented only |
|  |  | 0x004E, D6 | 8 | 1/60 s | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 1 | 1/200 s (Auto FP) | Z 6II: 6 |
|  |  | 0x004E, Z bodies to November 2021 | 2 | 1/200 s | Z 5: 4, Z 50: 2, Z 6: 8, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E, Z bodies to November 2021 | 3 | 1/160 s | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 4 | 1/125 s | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 5 | 1/100 s | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 6 | 1/80 s | documented only |
|  |  | 0x004E, Z bodies to November 2021 | 7 | 1/60 s | documented only |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 2 | no name | D780: 4, D850: 8, Z 30: 2 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 3 | no name | D7500: 4 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 4 | no name | Z 30: 2 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021. For these bodies a code is named where both lists name it alike, and none is | — |
|  |  | menu block | — | not read: the documentation gives no format | — |
| 103 | Flash shutter speed | 0x004E | 1 | 1/60 s | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | other | The other speeds in the documentation are printed by no guide read | — |
|  |  | menu block | — | not read: the documentation gives no format | — |
| 104 | Exposure comp. for flash | 0x004E | 1 | Entire frame | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Background only | documented only |
|  |  | menu block | 0 | Entire frame | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Background only | documented only |
| 105 | Auto flash ISO sensitivity control | 0x004E | 1 | Subject and background | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Subject only | documented only |
|  |  | menu block | 0 | Subject and background | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Subject only | documented only |
| 106 | Modeling flash | 0x004E | 1 | ON | D6: 8, D780: 4, D850: 8, Z 5: 4, Z 6: 8, Z 6II: 6, Z 7II: 6 |
|  |  | 0x004E | 2 | Off (Z 7/Z 6) | Z 30: 4, Z 7: 8, Z fc: 6 |
|  |  | menu block | 0 | Off (Z 7/Z 6) | Z6III at 01.00: 12 |
|  |  | menu block | 1 | ON | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 107 | Auto bracketing (mode M) | 0x004E | 1 | Flash/speed | D6: 8, D850: 8, Z 30: 4, Z 5: 4, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Flash/speed/aperture | documented only |
|  |  | 0x004E | 3 | Flash/aperture | documented only |
|  |  | 0x004E | 4 | Flash only | documented only |
|  |  | menu block | 0 | Flash/speed | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Flash/speed/aperture | documented only |
|  |  | menu block | 2 | Flash/aperture | documented only |
|  |  | menu block | 3 | Flash only | documented only |
|  |  | menu block | 4 | Flash/ISO sensitivity | documented only |
| 108 | Bracketing order | menu block | 0 | MTR > under > over (Z 8) | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine, Z6III at 01.00: 12 |
|  |  | menu block | 1 | Under > MTR > over (Z 8) | documented only |
|  |  | menu block | other | The Z 9's guide shows an arrow where the Z 8's prints > | — |
| 109 | Flash burst priority | 0x004E | 1 | Prioritize frame advance rate | documented only |
|  |  | 0x004E | 2 | Prioritize precise flash control | D6: 8 |
| 110 | Bracketing burst options | 0x004E | 1 | Enable | documented only |
|  |  | 0x004E | 2 | Disable | D6: 8 |
| 111 | Language | 0x004E | 4 | no name | D6: 8, Z 5: 4, Z fc: 2 |
|  |  | 0x004E | 5 | no name | D7500: 4, D780: 4, Z 30: 2, Z 6II: 6, Z 7II: 6, Z fc: 4 |
|  |  | 0x004E | 8 | no name | D850: 8, Z 30: 2 |
|  |  | 0x004E | other | No guide names the languages as values: no name | — |
| 112 | Monitor brightness | 0x004E | 3 | no name | Z 6II: 6 |
|  |  | 0x004E | 6 | no name | D6: 8, D780: 4, Z 30: 4, Z 5: 4, Z 7II: 6, Z fc: 2 |
|  |  | 0x004E | 9 | no name | Z fc: 4 |
|  |  | 0x004E | other | The documentation gives no list: no name | — |
| 113 | Information display | 0x004E, D6 | 1 | Auto (D6) | D6: 8 |
|  |  | 0x004E, D6 | 2 | Manual > Dark on light (D6) | documented only |
|  |  | 0x004E, D6 | other | Code 3, manual light on dark in the documentation: no guide prints Manual with Light on dark | — |
|  |  | 0x004E, Z bodies to November 2021 | 1 | Dark on light | Z 5: 4, Z 7II: 6, Z fc: 5 |
|  |  | 0x004E, Z bodies to November 2021 | 2 | Light on dark | Z 6II: 6, Z fc: 1 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 1 | no name | D7500: 4, D780: 4, D850: 8, Z 30: 2 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 2 | no name | Z 30: 2 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021, and they name no code alike | — |
| 114 | Save focus position | 0x004E | 1 | ON | documented only |
|  |  | 0x004E | 2 | OFF | Z 30: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
| 115 | Output resolution | 0x004E | 1 | Auto | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | 2160p (progressive) | documented only |
|  |  | 0x004E | 3 | 1080p (progressive) | documented only |
|  |  | 0x004E | 4 | 1080i (interlaced) | documented only |
|  |  | 0x004E | 5 | 720p (progressive) | documented only |
|  |  | 0x004E | 6, 7 | no name | documented only |
|  |  | menu block | 0 | Auto | Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
|  |  | menu block | 1 | 4320p (progressive) | documented only |
|  |  | menu block | 2 | 2160p (progressive) | documented only |
|  |  | menu block | 3 | 1080p (progressive) | documented only |
|  |  | menu block | 4 | 1080i (interlaced) | documented only |
|  |  | menu block | 5 | 720p (progressive) | documented only |
| 116 | Output range | 0x004E | 1 | Auto | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Limited range | documented only |
|  |  | 0x004E | 3 | Full range | Z 6II: 6 |
| 117 | Output data depth | 0x004E | 1 | 8 bit | D6: 8, D780: 4, Z 7II: 6 |
|  |  | 0x004E | 2 | 10 bit | Z 6II: 6 |
|  |  | 0x004E | 5 | no name | D780: 4, Z 50: 2 |
|  |  | 0x004E | other | Each D780 file records the tag twice, 5 and then 1. Code 5 is not documented | — |
| 118 | N-Log/HDR (HLG) output options | 0x004E | 1 | no name | Z 50: 2, Z 6II: 6 |
|  |  | 0x004E | 3 | Off | D6: 8, D780: 4, Z 7II: 6 |
|  |  | 0x004E | other | Code 2, on in the documentation, may be N-Log or HDR (HLG): no name. Code 1 is not documented | — |
| 119 | View assist | 0x004E | 1 | On | documented only |
|  |  | 0x004E | 2 | Off | D6: 8, D780: 4, Z 6II: 6, Z 7II: 6 |
| 120 | Assign remote (WR) Fn button | 0x004E | 10 | by the rule below | Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 11 | no name | D850: 8 |
|  |  | 0x004E | 12 | by the rule below | D6: 8, D780: 4 |
|  |  | 0x004E | 13 | no name | D7500: 4 |
|  |  | 0x004E | other | A role of the remote's Fn button, by the documentation's lists for the D6 and for Z bodies up to November 2021. Names as the Z 9's guide writes roles, such as AF-ON. On the D7500, D780, D850 and Z 30, no name | — |
| 121 | USB power delivery | 0x004E | 1 | ON | Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | documented only |
| 122 | Energy saving (photo mode) | 0x004E | 1 | ON | Z 30: 4, Z 5: 4, Z 6II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | Z 7II: 6 |


## 5. Documented settings not in the list

The documentation's rows that name a setting, from 0x004E and from the
four menu blocks, and are not in the list. One setting may be a row of
several sources, so the table counts both.

| Why | Rows of the documentation | Names |
|---|---|---|
| The documentation marks the place "?": its author is not sure of it | 503: 0x004E 37, Z 8 01.00 132, Z 9 01.00 114, Z 9 05.30 160, Z6III 01.00 60 | 198 |
| A custom setting of f or g: the next part of this page | 173: 0x004E 66, Z 8 01.00 24, Z 9 01.00 25, Z 9 05.30 38, Z6III 01.00 20 | 82 |
| A copy of a value raw-files already reads: the AF-area mode (AFInfo2) | 5: 0x004E 1, Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: auto ISO (bit 5 of 0x0089) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the flash's control (0x0009) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the vibration reduction (0x001F) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| No menu item found for it: part of the AF-area mode's value: Dynamic-area AF (S), (M) and (L) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the time zone (0x0024) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| No menu item found for it: an information display delay, which no guide of the Z 9, Z 8 or Z6III has | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| No menu item found for it: part of the flash sync speed's value: (Auto FP) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: multiple exposure (0x00B0) | 3: Z 8 01.00 1, Z 9 01.00 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the image area (0x001B) | 3: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1 | 1 |
| The files contradict the documented name: at the place for picture review, all 25 files hold 30 s, the standby timer's default. The place for an information display delay holds 4 s, picture review's | 3: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1 | 1 |
| A copy of a value raw-files already reads: HDR (0x0035) | 3: Z 8 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: HDR's strength (0x0035) | 3: Z 8 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| Before byte 156 of my Z 9's menu block at 05.30, where no file shows where the firmware added its four bytes | 2: Z 9 05.30 2 | 2 |
| No menu item found for it: high-speed frame capture, a release mode (C15 to C120) | 2: Z 8 01.00 1, Z6III 01.00 1 | 1 |
| No menu item found for it: one value of the video white balance, Same as photo settings; the record holds none of the others | 1: 0x004E 1 | 1 |
| A copy of a value raw-files already reads: silent photography (0x00BF) | 1: 0x004E 1 | 1 |
| No measured file holds the tag: 0x0171, the exposure kept with a teleconverter. No body is known to write it. The menu blocks give the Z 9's Keep exp. when f/ changes | 1: 0x004E 1 | 1 |
| No menu item found for it: the guides of the Z 30 and Z fc, the bodies that record it, have no such item | 1: 0x004E 1 | 1 |
| No menu item found for it: the documentation gives neither a meaning nor values | 1: Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: auto distortion control (byte 4 of 0x002B) | 1: Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the metering mode (Exif MeteringMode) | 1: Z6III 01.00 1 | 1 |
| No menu item found for it: the master flash's mode of optical AWL, set on the flash's own screens; no item in the defaults list | 1: Z6III 01.00 1 | 1 |

0x004E also holds tags with no documented meaning: 150 of the 352 that
the public files hold. They are no setting of the list, and stay in the
raw view
([the NEF notes, section 8.12](makernote-and-metadata.md#812-menu-settings)).

## 6. How to send a correction

Anyone can, with no code, by an
[issue](https://github.com/kuolas/raw-files/issues/new/choose) that says:

- which row, and what is wrong with it: a name, a value's name or a
  place;
- the Nikon guide's page that shows it right, or a published file that
  holds the setting at a value the sender knows;
- for a file, where it is published, under a license that lets it enter
  as a sample file
  ([sample-files.md](../sample-files.md#2-how-a-sample-comes-in)).

I check the page or read the file with raw-files, correct the row and
credit the sender.
