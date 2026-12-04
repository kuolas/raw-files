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
playback, setup and network menus. The custom settings menu will be
added in two further parts, a to e and then f and g (#270).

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

**The names.** Each name is a Nikon guide's, read on 4 December 2026 in
Nikon's online guides at onlinemanual.nikonimglib.com, which were
fetched and read as text [P]. A name is written as the guide quotes the
camera's menu, in brackets and in sentence case, such as "ISO
sensitivity settings". A row takes the words of the Z 9's guide where it
has the item. Else it takes the Z 8's, then the Z6III's, then those of
the bodies that write 0x004E, newest first. Each row also gives the item
above it in the menu, under "Under". Where another guide words the same
setting differently, the row records its words beside. Every guide read
shows Nikon's flash icon in the name Maximum sensitivity with flash, and
in a role of the remote's Fn button. This page writes the icon as the
word "flash". Only names were taken from the guides; no sentence of
theirs is copied.

**What a setting needs.** A documented setting enters the list when:

- the documentation states its place without doubt: a row it marks
  "?" does not enter (§5);
- the guide of a body that records it has a menu item for it;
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

Eleven rows take another guide's words, since the Z 9's lacks the item.
Six take the Z 8's, three the Z 7II/Z 6II's, one the Z 30's and one the
D6's. In each
case the guide of a body that records the setting has the item. A body
whose guide lacks an item changes nothing. The Z 30, Z 50 and Z fc
record a role for the card in Slot 2, and their guides have no such
item.

## 3. The settings

The list holds 51 settings, in this order. 33 are of the photo
shooting menu, 6 of the video recording menu and 12 of the setup menu.
No setting of the playback or network menus is in a source read. 19
come from 0x004E alone, 23 from a menu block alone and 9 from both.

The columns:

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

### Setup menu

| # | Name | Under | Guide | Other guides' words | 0x004E | Z 9 01.00 | Z 9 05.30 | Z 8 01.00 | Z6III 01.00 |
|---|---|---|---|---|---|---|---|---|---|
| 40 | Language | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_language_280.html) | — | `0x0063`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 41 | Monitor brightness | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_monitor_brightness_282.html) | — | `0x010E`: D6, D780, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 42 | Information display | — | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-06-11.html) | — | `0x006C`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 43 | Save focus position | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_save_focus_position_292.html) | — | `0x016D`: Z 30, Z 6II, Z 7II, Z fc | — | — | — | — |
| 44 | Output resolution | HDMI | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_hdmi_306.html) | — | `0x0075`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | 1552 | 1708 | 1808 | — |
| 45 | Output range | HDMI | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_hdmi_306.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, Z 7/Z 6, D780, D6, D850, D7500: HDMI > Advanced > Output range | `0x0077`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 46 | Output data depth | HDMI > Advanced | [Z 7II/Z 6II](https://onlinemanual.nikonimglib.com/z7II_z6II/en/11_connecting_to_computers_and_hdmi_devices_02.html) | — | `0x0102`: D6, D780, Z 50, Z 6II, Z 7II | — | — | — | — |
| 47 | N-Log/HDR (HLG) output options | HDMI > Advanced | [Z 7II/Z 6II](https://onlinemanual.nikonimglib.com/z7II_z6II/en/11_connecting_to_computers_and_hdmi_devices_02.html) | Z 7/Z 6: HDMI > Advanced > N-Log setting; D780: HDMI > Advanced > N-Log/HDR output options | `0x0103`: D6, D780, Z 50, Z 6II, Z 7II | — | — | — | — |
| 48 | View assist | HDMI > Advanced | [Z 7II/Z 6II](https://onlinemanual.nikonimglib.com/z7II_z6II/en/11_connecting_to_computers_and_hdmi_devices_02.html) | — | `0x0104`: D6, D780, Z 6II, Z 7II | — | — | — | — |
| 49 | Assign remote (WR) Fn button | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_assign_remote_wr_fn_button_310.html) | — | `0x0080`: D6, D7500, D780, D850, Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 50 | USB power delivery | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_usb_power_delivery_313.html) | — | `0x0158`: Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |
| 51 | Energy saving (photo mode) | — | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/sum_energy_saving_photo_mode_314.html) | Z 5, Z 50: Energy saving | `0x0159`: Z 30, Z 5, Z 6II, Z 7II, Z fc | — | — | — | — |

## 4. The values

Each value is given as its code, then its name. Codes differ between
the two sources: 0x004E usually counts from 1, a menu block from 0.
A setting whose value is a number gives the number, with no name.

For some tags of 0x004E the documentation gives two lists: one for the
D6, one for the Z bodies up to November 2021. Those are the Z 5, Z 50,
Z 6, Z 6II, Z 7, Z 7II and Z fc. The column Source then says which list
a row takes. For the D7500, D780, D850 and Z 30, which neither list
names, a code is named only where both lists name it alike. A value
chosen in two steps is written as its path, joined by ">" as under
Under: Manual > Dark on light.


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
| 40 | Language | 0x004E | 4 | no name | D6: 8, Z 5: 4, Z fc: 2 |
|  |  | 0x004E | 5 | no name | D7500: 4, D780: 4, Z 30: 2, Z 6II: 6, Z 7II: 6, Z fc: 4 |
|  |  | 0x004E | 8 | no name | D850: 8, Z 30: 2 |
|  |  | 0x004E | other | No guide names the languages as values: no name | — |
| 41 | Monitor brightness | 0x004E | 3 | no name | Z 6II: 6 |
|  |  | 0x004E | 6 | no name | D6: 8, D780: 4, Z 30: 4, Z 5: 4, Z 7II: 6, Z fc: 2 |
|  |  | 0x004E | 9 | no name | Z fc: 4 |
|  |  | 0x004E | other | The documentation gives no list: no name | — |
| 42 | Information display | 0x004E, D6 | 1 | Auto (D6) | D6: 8 |
|  |  | 0x004E, D6 | 2 | Manual > Dark on light (D6) | documented only |
|  |  | 0x004E, D6 | other | Code 3, manual light on dark in the documentation: no guide prints Manual with Light on dark | — |
|  |  | 0x004E, Z bodies to November 2021 | 1 | Dark on light | Z 5: 4, Z 7II: 6, Z fc: 5 |
|  |  | 0x004E, Z bodies to November 2021 | 2 | Light on dark | Z 6II: 6, Z fc: 1 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 1 | no name | D7500: 4, D780: 4, D850: 8, Z 30: 2 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | 2 | no name | Z 30: 2 |
|  |  | 0x004E, D7500, D780, D850, Z 30 | other | The documentation has two lists, the D6's and the Z bodies' to November 2021, and they name no code alike | — |
| 43 | Save focus position | 0x004E | 1 | ON | documented only |
|  |  | 0x004E | 2 | OFF | Z 30: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
| 44 | Output resolution | 0x004E | 1 | Auto | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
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
| 45 | Output range | 0x004E | 1 | Auto | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | Limited range | documented only |
|  |  | 0x004E | 3 | Full range | Z 6II: 6 |
| 46 | Output data depth | 0x004E | 1 | 8 bit | D6: 8, D780: 4, Z 7II: 6 |
|  |  | 0x004E | 2 | 10 bit | Z 6II: 6 |
|  |  | 0x004E | 5 | no name | D780: 4, Z 50: 2 |
|  |  | 0x004E | other | Each D780 file records the tag twice, 5 and then 1. Code 5 is not documented | — |
| 47 | N-Log/HDR (HLG) output options | 0x004E | 1 | no name | Z 50: 2, Z 6II: 6 |
|  |  | 0x004E | 3 | Off | D6: 8, D780: 4, Z 7II: 6 |
|  |  | 0x004E | other | Code 2, on in the documentation, may be N-Log or HDR (HLG): no name. Code 1 is not documented | — |
| 48 | View assist | 0x004E | 1 | On | documented only |
|  |  | 0x004E | 2 | Off | D6: 8, D780: 4, Z 6II: 6, Z 7II: 6 |
| 49 | Assign remote (WR) Fn button | 0x004E | 10 | by the rule below | Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 11 | no name | D850: 8 |
|  |  | 0x004E | 12 | by the rule below | D6: 8, D780: 4 |
|  |  | 0x004E | 13 | no name | D7500: 4 |
|  |  | 0x004E | other | A role of the remote's Fn button, by the documentation's lists for the D6 and for Z bodies up to November 2021. Names as the Z 9's guide writes roles, such as AF-ON. On the D7500, D780, D850 and Z 30, no name | — |
| 50 | USB power delivery | 0x004E | 1 | ON | Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | documented only |
| 51 | Energy saving (photo mode) | 0x004E | 1 | ON | Z 30: 4, Z 5: 4, Z 6II: 6, Z fc: 6 |
|  |  | 0x004E | 2 | OFF | Z 7II: 6 |


## 5. Documented settings not in the list

The documentation's rows that name a setting, from 0x004E and from the
four menu blocks, and are not in the list. One setting may be a row of
several sources, so the table counts both.

| Why | Rows of the documentation | Names |
|---|---|---|
| The documentation marks the place "?": its author is not sure of it | 262: 0x004E 37, Z 8 01.00 76, Z 9 01.00 41, Z 9 05.30 86, Z6III 01.00 22 | 128 |
| A custom setting: the next two parts of this page | 151: 0x004E 135, Z 9 05.30 16 | 148 |
| A copy of a value raw-files already reads: the AF-area mode (AFInfo2) | 5: 0x004E 1, Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: auto ISO (bit 5 of 0x0089) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the flash's control (0x0009) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the vibration reduction (0x001F) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| No menu item found for it: part of the AF-area mode's value: Dynamic-area AF (S), (M) and (L) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the time zone (0x0024) | 4: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: multiple exposure (0x00B0) | 3: Z 8 01.00 1, Z 9 01.00 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: the image area (0x001B) | 3: Z 8 01.00 1, Z 9 01.00 1, Z 9 05.30 1 | 1 |
| A copy of a value raw-files already reads: HDR (0x0035) | 3: Z 8 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| A copy of a value raw-files already reads: HDR's strength (0x0035) | 3: Z 8 01.00 1, Z 9 05.30 1, Z6III 01.00 1 | 1 |
| Before byte 156 of my Z 9's menu block at 05.30, where no file shows where the firmware added its four bytes | 2: Z 9 05.30 2 | 2 |
| No menu item found for it: high-speed frame capture, a release mode (C15 to C120) | 2: Z 8 01.00 1, Z6III 01.00 1 | 1 |
| No menu item found for it: one value of the video white balance, Same as photo settings; the record holds none of the others | 1: 0x004E 1 | 1 |
| A copy of a value raw-files already reads: silent photography (0x00BF) | 1: 0x004E 1 | 1 |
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
