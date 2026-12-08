# The roles of Nikon's buttons

Many of a Nikon body's buttons can be given a role, such as AF-ON or
Preview. The body records each button's role as a code, in the plain
record 0x004E or in a Z body's menu block. The settings page gives each
button its row ([menu-settings.md](menu-settings.md#3-the-settings)).
This page gives each code of the button's documented lists its role, in
the words of Nikon's own guides
([ADR022](../../architecture-decisions/adr022-names-as-their-makers-write-them.md)).
It also says which codes files hold. The code is written from the two
pages.

Where this page says *I* or *my own* files, it is me, Alvaro Kuolas, who
maintains raw-files. My own cameras and shots stay private, and are
cited by counts.

## Contents

- [1. How the facts were gathered](#1-how-the-facts-were-gathered)
- [2. The roles](#2-the-roles)
- [3. The lists](#3-the-lists)
- [4. How to send a correction](#4-how-to-send-a-correction)

## 1. How the facts were gathered

**The lists.** ExifTool's documentation gives the codes of each button
[S]. Its NikonSettings page gives each button tag of 0x004E its own
lists. Its NikonCustom page gives the menu blocks one list per layout:
ButtonsZ9 for the Z 9 and Z 8, ButtonsZ6III for the Z6III. Its Nikon tag
page prints ButtonsZ9 too. The three pages were read as documentation:
sources [30], [31] and [22] of the NEF notes. In all, they give 1,063
codes in 44 lists, for 28 tags of 0x004E and the two lists of the menu
blocks.

Some tags have a list for each group of bodies:

- the D6's;
- the Z 6 and Z 7's, for the Fn1 and Fn2 buttons only;
- the Z bodies' up to November 2021: the Z 5, Z 50, Z 6II, Z 7II and
  Z fc. The Z 6 and Z 7 take it where they have no list of their own.

A tag with one list is for the bodies that record it. The D7500, D780,
D850 and Z 30 record some tags that have a list per group, and no list
names them. A code is named for them only where every list names it
alike, the settings page's rule ([section
4](menu-settings.md#4-the-values)). Each of their guides must also offer
the role. Their column in a table gives that name.

**Files that contradict a list.** A body's files contradict its list
where they hold a code the list does not give. They do too where they
hold a code whose role the body's own guide does not offer for that kind
of button. The kinds are photo shooting, playback, video and the remote.
A second step counts the same way where the guide prints others of the
role's second steps. It counts too where the guide of another body of
the same list confirms it. A camera that lacks the button offers it
nothing, though its files record the tag. The Z fc has one Fn button,
and the Z fc and Z 30 have no sub-selector. No code of that tag is named
for that body, and the table marks its files "no list". The tag's
paragraph names the body and the code. 19 pairs of a tag and a body are
read so.

**The names.** A role takes the words of the first guide that offers it,
in the settings page's order ([section
2](menu-settings.md#2-the-guides)). That is the Z 9's, the Z 8's and the
Z6III's, then the others newest first. The guides are the editions
online on 4 December 2026 [P]. Of each guide, its custom controls pages
were read, and its pages for the multi selector center or OK button. So
were its pages for a battery pack's buttons and for the remote's Fn
button. Six of the last were fetched on 7 December 2026. The Z 30 and Z
fc guides have no such page, though their files hold the tag. Where
another guide words a role differently, the table gives its words
beside.

Each documented code was matched to a guide's choice by what the role
does. A list names a role where the guide of a body it is for offers it,
for that kind of button. Where some of those guides do not, the cell
says whose do: Exposure delay mode (Z 8 only). The documentation's own
words for the roles are not repeated here. Two names are one role where
the guides describe the same operation under two names. The D6's
Exposure mode, for one, is the Z 9's Shooting mode. One name is two
roles where it is two operations. The Z 9's Focus peaking display turns
peaking on and off. The older Z guides' Focus peaking sets its level and
color. Every guide prints Nikon's flash icon before Disable/enable. As
on the settings page, it is written as the word "flash".

**Two steps.** Some roles take a second choice, such as the AF-area mode
that AF-area mode selects. A code that fixes it is written as a path,
joined by ">" as on the settings page: AF-area mode > Group-area AF
(C1). Of the ratings that Rating gives, the guides print one in words,
None. They show the rest as stars and icons, so those have no name:
Rating > no name. The settings page leaves the flicks' ratings out for
the same reason. Sync. release selection's second step depends on
another setting, so it has no name either. raw-files names such a code
by the role alone: Rating, Sync. release selection.

**No name.** A code has no name where no guide offers its role. It has
none either where the role is not a choice in the guide of any body that
records its list. That is the settings page's rule ([section
4](menu-settings.md#4-the-values)). Section 2 lists each such code and
says why.

**The files.** Each value was read by the walk of the settings page, on
4 December 2026 **[F]** ([section
1](menu-settings.md#1-how-the-facts-were-gathered)). It read the public
NEF and NRW files of raw.pixls.us and, as counts only, my corpus subset.
A table gives the files per body that hold each code; for a menu block,
per row of the settings page. "Documented only" marks a code no file
holds. The tables give 771 codes, each code of a tag once. Files hold
113 of them, and 2 codes that no list documents. No code is confirmed:
no frame was shot in a known setting.

## 2. The roles

118 roles name the codes, in this order. The column Guide links the page
that names the role.

| # | Role | Guide | Other guides' words |
|---|---|---|---|
| 1 | Preset focus point | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 2 | Select center focus point | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 3 | Save focus position | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 4 | Recall focus position | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 5 | Save and load power zoom position | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 6 | Switch eyes | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 7 | Cycle AF-area mode | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 8 | AF-area mode | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 9 | AF-area mode + AF-ON | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 10 | AF-ON | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 11 | Fast AF-ON | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | — |
| 12 | AF lock only | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 13 | AE lock (hold) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 14 | AWB lock (hold) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 15 | AE/AWB lock (hold) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 16 | AE lock (Reset on release) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 17 | AE lock only | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 18 | AE/AF lock | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 19 | FV lock | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 20 | Flash disable/enable | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 21 | Switch FX/DX | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 22 | Photo flicker reduction | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 23 | Preview | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 24 | Matrix metering | [Z6III](https://onlinemanual.nikonimglib.com/z6III/en/csmf_custom_controls_shooting_271.html) | — |
| 25 | Center-weighted metering | [Z6III](https://onlinemanual.nikonimglib.com/z6III/en/csmf_custom_controls_shooting_271.html) | — |
| 26 | Spot metering | [Z6III](https://onlinemanual.nikonimglib.com/z6III/en/csmf_custom_controls_shooting_271.html) | — |
| 27 | Highlight-weighted metering | [Z6III](https://onlinemanual.nikonimglib.com/z6III/en/csmf_custom_controls_shooting_271.html) | — |
| 28 | Recall shooting functions | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 29 | Recall shooting functions (hold) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 30 | High-frequency flicker reduction | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 31 | Bracketing burst | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 32 | Sync. release selection | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 33 | Override other cameras | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 34 | + RAW | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | Z 7II/Z 6II, Z 5, D6, D780, Z 50, Z 7/Z 6, D850, D7500: + NEF (RAW) |
| 35 | Subject tracking | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-05-40.html) | — |
| 36 | Silent mode | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 37 | Silent photography | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-05-40.html) | — |
| 38 | Cycle live view info display | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 39 | Live view info display off | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 40 | Framing grid | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | Z 30, Z fc, Z 7II/Z 6II, Z 5, D6, D780, Z 50, Z 7/Z 6: Framing grid display; D850, D7500: Viewfinder grid display |
| 41 | Zoom on/off | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 42 | Virtual horizon | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | D6, D780, D850, D7500: Viewfinder virtual horizon |
| 43 | Starlight view (photo Lv) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 44 | View mode (photo Lv) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 45 | View assist | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | — |
| 46 | Focus peaking display | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 47 | Focus peaking | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-05-40.html) | Z 5, Z 50, Z 7/Z 6: Peaking highlights |
| 48 | Voice memo | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 49 | Wired LAN/WT | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_f03.html) | — |
| 50 | MY MENU | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 51 | Access top item in MY MENU | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 52 | Playback | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 53 | Filtered playback | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 54 | Filtered playback (select criteria) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 55 | Select to send (wired LAN/WT) | [D6](https://onlinemanual.nikonimglib.com/d6/en/16_menu_guide_05_f03.html) | — |
| 56 | Power aperture (open) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | — |
| 57 | Power aperture (close) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | — |
| 58 | Hi-Res Zoom + | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | — |
| 59 | Hi-Res Zoom − | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | — |
| 60 | Power zoom + | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 61 | Power zoom − | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 62 | Pattern tone range | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | — |
| 63 | Record videos | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | Z 7II/Z 6II, Z 5, D6, D780, Z 50, Z 7/Z 6, D850, D7500: Record movies |
| 64 | Same as AF-ON button | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | Z 7II/Z 6II, D850: Same as camera AF-ON button |
| 65 | Shooting menu bank | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | D6, D850: Photo shooting menu bank |
| 66 | Shooting mode | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | D6, D850: Exposure mode |
| 67 | Choose image area | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 68 | Image quality/size | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 69 | White balance | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 70 | Set Picture Control | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 71 | Set Picture Control (HLG) | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/csmf_custom_controls_shooting_261.html) | — |
| 72 | Active D-Lighting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 73 | Skin softening | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 74 | Portrait impression balance | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 75 | Metering | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 76 | Flash mode/compensation | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 77 | Release mode | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 78 | Focus mode/AF-area mode | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | D6: AF mode/AF-area mode |
| 79 | Auto bracketing | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 80 | Multiple exposure | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 81 | HDR (high dynamic range) | [Z 30](https://onlinemanual.nikonimglib.com/z30/en/09-05-40.html) | — |
| 82 | HDR overlay | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 83 | Exposure delay mode | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/csmf_custom_controls_shooting_261.html) | — |
| 84 | Shutter spd & aperture lock | [Z 7II/Z 6II](https://onlinemanual.nikonimglib.com/z7II_z6II/en/09_menu_guide_05_f02.html) | — |
| 85 | Control lock | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 86 | 1 step spd/aperture | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 87 | Choose non-CPU lens number | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 88 | Focus limiter | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/csmf_custom_controls_shooting_261.html) | — |
| 89 | Exposure compensation | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 90 | ISO sensitivity | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) | — |
| 91 | Microphone sensitivity | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmg_custom_controls_241.html) | Z6III: Audio input sensitivity |
| 92 | Protect | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 93 | Delete | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 94 | Rating | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 95 | Thumbnail on/off | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 96 | View histograms | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 97 | Choose slot and folder | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | Z 30, Z fc, Z 50, Z 7/Z 6: Choose folder |
| 98 | Start series playback | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 99 | Select for upload to computer | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 100 | Select for upload (FTP) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 101 | Cycle info display | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 102 | Resume shooting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 103 | Jump to the source image | [Z 8](https://onlinemanual.nikonimglib.com/z8/en/csmf_custom_controls_playback_262.html) | — |
| 104 | RAW processing (current picture) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 105 | RAW processing (multiple pictures) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 106 | Trim | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 107 | Resize (current picture) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 108 | Resize (multiple pictures) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 109 | D-Lighting | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 110 | Straighten | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 111 | Distortion control | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 112 | Perspective control | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 113 | Monochrome | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 114 | Overlay (add) | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 115 | Lighten | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 116 | Darken | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 117 | Motion blend | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |
| 118 | None | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) | — |

### The second steps

16 choices of a second step are named. Only the D850's and D7500's
guides print the low and high zoom choices, in a sentence. The D6's
guide prints its AF-area modes on its page about focus.

| Role | Second step | Guide |
|---|---|---|
| Preset focus point | Press to recall focus point | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) |
| Preset focus point | Hold to recall focus point | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_shooting_226.html) |
| Zoom on/off | Low magnification (50%) | [D850](https://onlinemanual.nikonimglib.com/d850/en/18_menu_guide_05_f02.html) |
| Zoom on/off | 1:1 (100%) | [D850](https://onlinemanual.nikonimglib.com/d850/en/18_menu_guide_05_f02.html) |
| Zoom on/off | High magnification (200%) | [D850](https://onlinemanual.nikonimglib.com/d850/en/18_menu_guide_05_f02.html) |
| AF-area mode and AF-area mode + AF-ON | Single-point AF | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Dynamic-area AF (9 points) | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Dynamic-area AF (25 points) | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Dynamic-area AF (49 points) | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Dynamic-area AF (105 points) | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | 3D-tracking | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Group-area AF | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Group-area AF (C1) | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Group-area AF (C2) | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| AF-area mode and AF-area mode + AF-ON | Auto-area AF | [D6](https://onlinemanual.nikonimglib.com/d6/en/06_shooting_settings_02.html) |
| Rating | None | [Z 9](https://onlinemanual.nikonimglib.com/z9/en/csmf_custom_controls_playback_227.html) |

**Rating 0.** Code 18 of the Z bodies' lists of 0x00B1 and 0x00B3 is
Rating > None: the documentation labels it Rating (None). Four lists
label the code at that place Rating 0. They are the Z bodies' lists of
0x00A0 and 0x00A2 (code 45) and the lists of 0x0134 (code 24) and 0x0135
(code 7). In all six lists, the ratings 5 down to 1 follow that code.
But no measured file holds any of these codes, and no guide read prints
the choices in an order that ties them to the codes. So the four codes
labeled Rating 0 keep no second step: Rating > no name, which raw-files
names Rating. A public file that holds one of them, on a button whose
rating is known, would settle it.

### Codes with no name

74 codes have no name in their own lists:

- Code 1 of the Z 6 and Z 7's list of [0x00A0](#0x00a0); code 1 of the Z
  6 and Z 7's list of [0x00A2](#0x00a2). The documentation gives the code
  two roles, AF-ON or subject tracking. The Z 7/Z 6 guide offers AF-ON and
  Subject tracking as two choices, and no file tells which.
- Code 134 of [ButtonsZ9](#buttonsz9). The documentation names a role
  that cycles the subject detection options. No guide read offers it.
- Code 119 of [ButtonsZ6III](#buttonsz6iii). The documentation names a
  role that moves the focus point. No guide read offers it.
- Codes 116 and 118 of [ButtonsZ6III](#buttonsz6iii). The documentation
  gives both codes the role Pixel shift shooting. At most one is right,
  and no file tells which.
- The documentation names Exposure compensation. For these buttons the
  guides offer Exposure compensation + on the first video button and
  Exposure compensation − on the second. Exposure compensation is their
  role for the lens control ring. The codes:
  - code 2 of the D6's list of [0x00B1](#0x00b1);
  - code 2 of the Z bodies' list of [0x00B1](#0x00b1);
  - code 2 of the D6's list of [0x00B3](#0x00b3);
  - code 2 of the Z bodies' list of [0x00B3](#0x00b3).
- The documentation names a second step of Zoom on/off that the guides
  of the bodies its list is for do not print. The steps are 1:1 (100%),
  High magnification (200%) and Low magnification (50%). The codes:
  - codes 24, 25 and 26 of the Z bodies' list of [0x00A0](#0x00a0);
  - codes 24, 25 and 26 of the Z bodies' list of [0x00A2](#0x00a2);
  - codes 9, 10 and 11 of the Z bodies' list of [0x00A3](#0x00a3);
  - codes 2, 3 and 4 of the Z bodies' list of [0x0053](#0x0053);
  - codes 7, 8 and 9 of the Z bodies' list of [0x0052](#0x0052);
  - codes 10, 11 and 12 of [0x0161](#0x0161);
  - codes 22, 23 and 24 of the Z bodies' list of [0x00A7](#0x00a7);
  - codes 22, 23 and 24 of [0x0151](#0x0151);
  - codes 3, 4 and 5 of the D6's list of [0x0054](#0x0054);
  - codes 3, 4 and 5 of the Z bodies' list of [0x0054](#0x0054);
  - codes 4, 5 and 6 of the D6's list of [0x00B1](#0x00b1);
  - codes 6, 7 and 8 of the Z bodies' list of [0x00B1](#0x00b1);
  - codes 4, 5 and 6 of the D6's list of [0x00B3](#0x00b3);
  - codes 6, 7 and 8 of the Z bodies' list of [0x00B3](#0x00b3);
  - codes 2, 3 and 4 of [0x00B5](#0x00b5);
  - codes 8, 9 and 10 of [0x00F9](#0x00f9);
  - codes 7, 8 and 9 of the D6's list of [0x00B6](#0x00b6);
  - codes 8, 9 and 10 of the Z bodies' list of [0x00B6](#0x00b6);
  - codes 2, 3 and 4 of [0x00ED](#0x00ed);
  - codes 9, 10 and 11 of [0x0165](#0x0165).
- Code 10 of the D6's list of [0x0080](#0x0080). The documentation names
  Live view info display off, which the D6's guide does not offer for that
  kind of button. The D6's guide offers Live view for the remote's Fn
  button, which starts and ends live view: another role.
- Codes 57, 70 and 72 of [ButtonsZ6III](#buttonsz6iii). The
  documentation names Preset focus point, Shooting menu bank and Shooting
  mode, which the Z6III's guide does not offer for that kind of button.

## 3. The lists

The tags of 0x004E are in the order of the settings page's rows, then
the menu blocks' two lists.

| List | Settings page rows | Lists | Codes |
|---|---|---|---|
| [0x009E](#0x009e) | 111 | 1 | 54 |
| [0x00A0](#0x00a0) | 112 | 3 | 56 |
| [0x00A2](#0x00a2) | 113 | 3 | 56 |
| [0x0135](#0x0135) | 114 | 1 | 14 |
| [0x0134](#0x0134) | 115 | 1 | 32 |
| [0x0160](#0x0160) | 115 | 1 | 18 |
| [0x00A3](#0x00a3) | 118 | 2 | 29 |
| [0x00A5](#0x00a5) | 120 | 2 | 38 |
| [0x0053](#0x0053) | 122 | 2 | 5 |
| [0x0052](#0x0052) | 125 | 2 | 26 |
| [0x0136](#0x0136) | 126 | 1 | 30 |
| [0x0161](#0x0161) | 126 | 1 | 13 |
| [0x0138](#0x0138) | 127 | 1 | 9 |
| [0x00A7](#0x00a7) | 131 | 2 | 30 |
| [0x0051](#0x0051) | 132 | 1 | 4 |
| [0x0151](#0x0151) | 133 | 1 | 26 |
| [0x0056](#0x0056) | 135 | 1 | 5 |
| [0x0054](#0x0054) | 136 | 2 | 6 |
| [0x00B1](#0x00b1) | 162, 163 | 2 | 24 |
| [0x00B3](#0x00b3) | 163, 164 | 2 | 24 |
| [0x00B5](#0x00b5) | 164 | 1 | 7 |
| [0x013D](#0x013d) | 165 | 1 | 4 |
| [0x0164](#0x0164) | 166 | 1 | 5 |
| [0x00F9](#0x00f9) | 167 | 1 | 12 |
| [0x00B6](#0x00b6) | 168 | 2 | 13 |
| [0x00ED](#0x00ed) | 169 | 1 | 6 |
| [0x0165](#0x0165) | 170 | 1 | 13 |
| [0x0080](#0x0080) | 187 | 2 | 12 |
| [ButtonsZ9](#buttonsz9) | 112, 113, 114, 115, 116, 117, 118, 121, 122, 123, 124, 126, 128, 129, 130, 131, 132, 133, 136, 137, 138, 140, 141, 142, 143, 163, 164, 165, 167 | 1 | 108 |
| [ButtonsZ6III](#buttonsz6iii) | 112, 113, 118, 122, 131, 133, 136, 163, 164, 167 | 1 | 92 |

### 0x009E

Row 111 of the settings page: Custom controls > Preview button. Files of
the D6, D780 and D850 hold it. Its list does not fit the D780's code 9
and the D850's code 16 ([section 1](#1-how-the-facts-were-gathered)). No
code is named for those bodies.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Preset focus point > Press to recall focus point (D6 only) | documented only |
| 2 | Preset focus point > Hold to recall focus point (D6 only) | documented only |
| 3 | AF-area mode > Single-point AF (D6 only) | documented only |
| 4 | AF-area mode > Dynamic-area AF (9 points) (D6 only) | documented only |
| 5 | AF-area mode > Dynamic-area AF (25 points) (D6 only) | documented only |
| 6 | AF-area mode > Dynamic-area AF (49 points) (D6 only) | documented only |
| 7 | AF-area mode > Dynamic-area AF (105 points) (D6 only) | documented only |
| 8 | AF-area mode > 3D-tracking (D6 only) | documented only |
| 9 | AF-area mode > Group-area AF (D6 only) | D780: 4 (no list) |
| 10 | AF-area mode > Group-area AF (C1) (D6 only) | documented only |
| 11 | AF-area mode > Group-area AF (C2) (D6 only) | documented only |
| 12 | AF-area mode > Auto-area AF (D6 only) | documented only |
| 13 | AF-area mode + AF-ON > Single-point AF (D6 only) | documented only |
| 14 | AF-area mode + AF-ON > Dynamic-area AF (9 points) (D6 only) | documented only |
| 15 | AF-area mode + AF-ON > Dynamic-area AF (25 points) (D6 only) | documented only |
| 16 | AF-area mode + AF-ON > Dynamic-area AF (49 points) (D6 only) | D850: 8 (no list) |
| 17 | AF-area mode + AF-ON > Dynamic-area AF (105 points) (D6 only) | documented only |
| 18 | AF-area mode + AF-ON > 3D-tracking (D6 only) | documented only |
| 19 | AF-area mode + AF-ON > Group-area AF (D6 only) | documented only |
| 20 | AF-area mode + AF-ON > Group-area AF (C1) (D6 only) | documented only |
| 21 | AF-area mode + AF-ON > Group-area AF (C2) (D6 only) | documented only |
| 22 | AF-area mode + AF-ON > Auto-area AF (D6 only) | documented only |
| 23 | AF-ON | documented only |
| 24 | AF lock only | documented only |
| 25 | AE lock (hold) | documented only |
| 26 | AE/AWB lock (hold) (D6 only) | documented only |
| 27 | AE lock (Reset on release) | documented only |
| 28 | AE lock only | documented only |
| 29 | AE/AF lock | documented only |
| 30 | FV lock | documented only |
| 31 | Flash disable/enable | documented only |
| 32 | Preview | D6: 8 |
| 33 | Recall shooting functions (D6 only) | documented only |
| 34 | Bracketing burst | documented only |
| 35 | Sync. release selection > no name (D6 and D850 only) | documented only |
| 36 | Sync. release selection > no name (D6 and D850 only) | documented only |
| 39 | + RAW | documented only |
| 40 | Framing grid | documented only |
| 41 | Virtual horizon | documented only |
| 42 | Voice memo (D6 only) | documented only |
| 43 | Wired LAN/WT (D6 only) | documented only |
| 44 | MY MENU | documented only |
| 45 | Access top item in MY MENU | documented only |
| 46 | Playback | documented only |
| 47 | Filtered playback (D6 only) | documented only |
| 48 | Shooting menu bank (D6 and D850 only) | documented only |
| 49 | Focus mode/AF-area mode (D6 only) | documented only |
| 50 | Choose image area | documented only |
| 51 | Active D-Lighting | documented only |
| 52 | Exposure delay mode | documented only |
| 53 | Shutter spd & aperture lock (D6 and D850 only) | documented only |
| 54 | 1 step spd/aperture | documented only |
| 55 | Choose non-CPU lens number | documented only |
| 56 | None | documented only |

### 0x00A0

Row 112 of the settings page: Custom controls (shooting) > Fn1 button.
It has three lists, the D6's, the Z 6 and Z 7's and the Z bodies'. Files
of the D850 and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z 7's
code 21, the Z 50's code 21 and the Z fc's code 30 ([section
1](#1-how-the-facts-were-gathered)). No code is named for those bodies.

| Code | The D6's list | The Z 6 and Z 7's list | The Z bodies' list | D850, Z 30 | Files that hold it |
|---|---|---|---|---|---|
| 1 | Preset focus point > Press to recall focus point | no name | AF-ON | no name | documented only |
| 2 | Preset focus point > Hold to recall focus point | AF lock only | AF lock only | no name | documented only |
| 3 | AF-area mode > Single-point AF | AE lock (hold) | AE lock (hold) | no name | documented only |
| 4 | AF-area mode > Dynamic-area AF (9 points) | AE lock (Reset on release) | AE lock (Reset on release) | no name | documented only |
| 5 | AF-area mode > Dynamic-area AF (25 points) | AE lock only | AE lock only | no name | documented only |
| 6 | AF-area mode > Dynamic-area AF (49 points) | AE/AF lock | AE/AF lock | no name | documented only |
| 7 | AF-area mode > Dynamic-area AF (105 points) | FV lock | FV lock | no name | documented only |
| 8 | AF-area mode > 3D-tracking | Flash disable/enable | Flash disable/enable (Z fc, Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 9 | AF-area mode > Group-area AF | Preview | Preview | no name | documented only |
| 10 | AF-area mode > Group-area AF (C1) | Matrix metering | Matrix metering (Z fc, Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 11 | AF-area mode > Group-area AF (C2) | Center-weighted metering | Center-weighted metering (Z fc, Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 12 | AF-area mode > Auto-area AF | Spot metering | Spot metering (Z fc, Z 7II/Z 6II and Z 5 only) | no name | Z 7II: 6 |
| 13 | AF-area mode + AF-ON > Single-point AF | Highlight-weighted metering | Highlight-weighted metering (Z fc, Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 14 | AF-area mode + AF-ON > Dynamic-area AF (9 points) | Bracketing burst | Bracketing burst | no name | documented only |
| 15 | AF-area mode + AF-ON > Dynamic-area AF (25 points) | Sync. release selection > no name | Sync. release selection > no name (Z 7II/Z 6II only) | no name | documented only |
| 16 | AF-area mode + AF-ON > Dynamic-area AF (49 points) | Sync. release selection > no name | Sync. release selection > no name (Z 7II/Z 6II only) | no name | documented only |
| 17 | AF-area mode + AF-ON > Dynamic-area AF (105 points) | — | — | no name | documented only |
| 18 | AF-area mode + AF-ON > 3D-tracking | — | — | no name | documented only |
| 19 | AF-area mode + AF-ON > Group-area AF | + RAW | + RAW | no name | documented only |
| 20 | AF-area mode + AF-ON > Group-area AF (C1) | Framing grid | Subject tracking | no name | documented only |
| 21 | AF-area mode + AF-ON > Group-area AF (C2) | — | Silent photography (Z fc and Z 7II/Z 6II only) | no name | Z 50: 2 (no list), Z 7: 8 (no list) |
| 22 | AF-area mode + AF-ON > Auto-area AF | Zoom on/off | Live view info display off (Z fc and Z 7II/Z 6II only) | no name | documented only |
| 23 | AF-ON | — | Framing grid | no name | documented only |
| 24 | AF lock only | MY MENU | no name | no name | documented only |
| 25 | AE lock (hold) | Access top item in MY MENU | no name | no name | documented only |
| 26 | AE/AWB lock (hold) | Playback | no name | no name | Z 30: 4, Z fc: 1 (no list) |
| 27 | AE lock (Reset on release) | Protect | MY MENU | no name | documented only |
| 28 | AE lock only | Choose image area | Access top item in MY MENU | no name | documented only |
| 29 | AE/AF lock | Image quality/size | Playback | no name | Z fc: 4 (no list) |
| 30 | FV lock | White balance | Protect (Z 7II/Z 6II and Z 5 only) | no name | Z 6: 8, Z fc: 1 (no list) |
| 31 | Flash disable/enable | Set Picture Control | Choose image area | no name | Z 5: 4 |
| 32 | Preview | Active D-Lighting | Image quality/size | no name | D850: 8 |
| 33 | Recall shooting functions | Metering | White balance | no name | documented only |
| 34 | Bracketing burst | Flash mode/compensation | Set Picture Control | no name | documented only |
| 35 | Sync. release selection > no name | Focus mode/AF-area mode | Active D-Lighting | no name | documented only |
| 36 | Sync. release selection > no name | Auto bracketing | Metering | no name | documented only |
| 37 | — | Multiple exposure | Flash mode/compensation | no name | documented only |
| 38 | — | HDR (high dynamic range) | Focus mode/AF-area mode | no name | Z 6II: 6 |
| 39 | + RAW | Exposure delay mode | Auto bracketing | no name | documented only |
| 40 | Framing grid | Shutter spd & aperture lock | Multiple exposure | no name | documented only |
| 41 | Virtual horizon | Focus peaking | HDR (high dynamic range) | no name | documented only |
| 42 | Voice memo | Rating | Exposure delay mode | no name | documented only |
| 43 | Wired LAN/WT | Choose non-CPU lens number | Shutter spd & aperture lock (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 44 | MY MENU | None | Focus peaking | no name | documented only |
| 45 | Access top item in MY MENU | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 46 | Playback | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 47 | Filtered playback | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 48 | Shooting menu bank | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 49 | Focus mode/AF-area mode | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 50 | Choose image area | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | D6: 8 |
| 51 | Active D-Lighting | — | — | no name | documented only |
| 52 | Exposure delay mode | — | None | no name | documented only |
| 53 | Shutter spd & aperture lock | — | — | no name | documented only |
| 54 | 1 step spd/aperture | — | — | no name | documented only |
| 55 | Choose non-CPU lens number | — | — | no name | documented only |
| 56 | None | — | — | no name | documented only |

### 0x00A2

Row 113 of the settings page: Custom controls (shooting) > Fn2 button.
It has three lists, the D6's, the Z 6 and Z 7's and the Z bodies'. Files
of the D850 and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z fc's
code 31 ([section 1](#1-how-the-facts-were-gathered)). No code is named
for that body.

| Code | The D6's list | The Z 6 and Z 7's list | The Z bodies' list | D850, Z 30 | Files that hold it |
|---|---|---|---|---|---|
| 1 | Preset focus point > Press to recall focus point | no name | AF-ON | no name | D850: 8 |
| 2 | Preset focus point > Hold to recall focus point | AF lock only | AF lock only | no name | documented only |
| 3 | AF-area mode > Single-point AF | AE lock (hold) | AE lock (hold) | no name | documented only |
| 4 | AF-area mode > Dynamic-area AF (9 points) | AE lock (Reset on release) | AE lock (Reset on release) | no name | documented only |
| 5 | AF-area mode > Dynamic-area AF (25 points) | AE lock only | AE lock only | no name | documented only |
| 6 | AF-area mode > Dynamic-area AF (49 points) | AE/AF lock | AE/AF lock | no name | documented only |
| 7 | AF-area mode > Dynamic-area AF (105 points) | FV lock | FV lock | no name | documented only |
| 8 | AF-area mode > 3D-tracking | Flash disable/enable | Flash disable/enable (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 9 | AF-area mode > Group-area AF | Preview | Preview | no name | documented only |
| 10 | AF-area mode > Group-area AF (C1) | Matrix metering | Matrix metering (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 11 | AF-area mode > Group-area AF (C2) | Center-weighted metering | Center-weighted metering (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 12 | AF-area mode > Auto-area AF | Spot metering | Spot metering (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 13 | AF-area mode + AF-ON > Single-point AF | Highlight-weighted metering | Highlight-weighted metering (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 14 | AF-area mode + AF-ON > Dynamic-area AF (9 points) | Bracketing burst | Bracketing burst | no name | documented only |
| 15 | AF-area mode + AF-ON > Dynamic-area AF (25 points) | Sync. release selection > no name | Sync. release selection > no name (Z 7II/Z 6II only) | no name | documented only |
| 16 | AF-area mode + AF-ON > Dynamic-area AF (49 points) | Sync. release selection > no name | Sync. release selection > no name (Z 7II/Z 6II only) | no name | documented only |
| 17 | AF-area mode + AF-ON > Dynamic-area AF (105 points) | — | — | no name | documented only |
| 18 | AF-area mode + AF-ON > 3D-tracking | — | — | no name | documented only |
| 19 | AF-area mode + AF-ON > Group-area AF | + RAW | + RAW | no name | documented only |
| 20 | AF-area mode + AF-ON > Group-area AF (C1) | Framing grid | Subject tracking | no name | Z 7: 8 |
| 21 | AF-area mode + AF-ON > Group-area AF (C2) | — | Silent photography (Z 7II/Z 6II only) | no name | documented only |
| 22 | AF-area mode + AF-ON > Auto-area AF | Zoom on/off | Live view info display off (Z 7II/Z 6II only) | no name | documented only |
| 23 | AF-ON | — | Framing grid | no name | documented only |
| 24 | AF lock only | MY MENU | no name | no name | documented only |
| 25 | AE lock (hold) | Access top item in MY MENU | no name | no name | documented only |
| 26 | AE/AWB lock (hold) | Playback | no name | no name | documented only |
| 27 | AE lock (Reset on release) | Protect | MY MENU | no name | Z 50: 2 |
| 28 | AE lock only | Choose image area | Access top item in MY MENU | no name | documented only |
| 29 | AE/AF lock | Image quality/size | Playback | no name | documented only |
| 30 | FV lock | White balance | Protect (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 31 | Flash disable/enable | Set Picture Control | Choose image area | no name | Z 30: 4, Z fc: 6 (no list) |
| 32 | Preview | Active D-Lighting | Image quality/size | no name | D6: 8 |
| 33 | Recall shooting functions | Metering | White balance | no name | Z 6II: 6 |
| 34 | Bracketing burst | Flash mode/compensation | Set Picture Control | no name | documented only |
| 35 | Sync. release selection > no name | Focus mode/AF-area mode | Active D-Lighting | no name | Z 6: 8 |
| 36 | Sync. release selection > no name | Auto bracketing | Metering | no name | documented only |
| 37 | — | Multiple exposure | Flash mode/compensation | no name | Z 5: 4 |
| 38 | — | HDR (high dynamic range) | Focus mode/AF-area mode | no name | documented only |
| 39 | + RAW | Exposure delay mode | Auto bracketing | no name | Z 7II: 6 |
| 40 | Framing grid | Shutter spd & aperture lock | Multiple exposure | no name | documented only |
| 41 | Virtual horizon | Focus peaking | HDR (high dynamic range) | no name | documented only |
| 42 | Voice memo | Rating | Exposure delay mode | no name | documented only |
| 43 | Wired LAN/WT | Choose non-CPU lens number | Shutter spd & aperture lock (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 44 | MY MENU | None | Focus peaking | no name | documented only |
| 45 | Access top item in MY MENU | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 46 | Playback | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 47 | Filtered playback | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 48 | Shooting menu bank | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 49 | Focus mode/AF-area mode | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 50 | Choose image area | — | Rating > no name (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 51 | Active D-Lighting | — | — | no name | documented only |
| 52 | Exposure delay mode | — | None | no name | documented only |
| 53 | Shutter spd & aperture lock | — | — | no name | documented only |
| 54 | 1 step spd/aperture | — | — | no name | documented only |
| 55 | Choose non-CPU lens number | — | — | no name | documented only |
| 56 | None | — | — | no name | documented only |

### 0x0135

Row 114 of the settings page: Custom controls (shooting) > Fn3 button.
Files of the D6 hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Voice memo | D6: 8 |
| 2 | Select to send (wired LAN/WT) | documented only |
| 3 | Wired LAN/WT | documented only |
| 4 | MY MENU | documented only |
| 5 | Access top item in MY MENU | documented only |
| 6 | Filtered playback | documented only |
| 7 | Rating > no name | documented only |
| 8 | Rating > no name | documented only |
| 9 | Rating > no name | documented only |
| 10 | Rating > no name | documented only |
| 11 | Rating > no name | documented only |
| 12 | Rating > no name | documented only |
| 13 | Rating > no name | documented only |
| 14 | None | documented only |

### 0x0134

Row 115 of the settings page: Custom controls (shooting) > Fn button for
vertical shooting. Files of the D6 hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Preset focus point | documented only |
| 2 | AE lock (hold) | documented only |
| 3 | AE/AWB lock (hold) | documented only |
| 4 | AE lock (Reset on release) | D6: 8 |
| 5 | FV lock | documented only |
| 6 | Preview | documented only |
| 7 | + RAW | documented only |
| 8 | Framing grid | documented only |
| 9 | Virtual horizon | documented only |
| 10 | Voice memo | documented only |
| 11 | Playback | documented only |
| 12 | Filtered playback | documented only |
| 13 | Shooting menu bank | documented only |
| 14 | Shooting mode | documented only |
| 15 | Exposure compensation | documented only |
| 16 | Focus mode/AF-area mode | documented only |
| 17 | Choose image area | documented only |
| 18 | ISO sensitivity | documented only |
| 19 | Active D-Lighting | documented only |
| 20 | Metering | documented only |
| 21 | Exposure delay mode | documented only |
| 22 | Shutter spd & aperture lock | documented only |
| 23 | 1 step spd/aperture | documented only |
| 24 | Rating > no name | documented only |
| 25 | Rating > no name | documented only |
| 26 | Rating > no name | documented only |
| 27 | Rating > no name | documented only |
| 28 | Rating > no name | documented only |
| 29 | Rating > no name | documented only |
| 30 | Rating > no name | documented only |
| 31 | Choose non-CPU lens number | documented only |
| 32 | None | documented only |

### 0x0160

Row 115 of the settings page: Custom controls (shooting) > Fn button for
vertical shooting. Files of the Z 6II and Z 7II hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | AE lock (hold) | documented only |
| 2 | AE lock (Reset on release) | Z 6II: 6, Z 7II: 6 |
| 3 | FV lock | documented only |
| 4 | Preview | documented only |
| 5 | + RAW | documented only |
| 6 | Subject tracking | documented only |
| 7 | Silent photography | documented only |
| 8 | Live view info display off | documented only |
| 9 | Playback | documented only |
| 10 | Choose image area | documented only |
| 11 | Metering | documented only |
| 12 | Flash mode/compensation | documented only |
| 13 | Focus mode/AF-area mode | documented only |
| 14 | Exposure delay mode | documented only |
| 15 | Shutter spd & aperture lock | documented only |
| 16 | Exposure compensation | documented only |
| 17 | ISO sensitivity | documented only |
| 18 | None | documented only |

### 0x00A3

Row 118 of the settings page: Custom controls (shooting) > AF-ON button.
It has two lists, the D6's and the Z bodies'. Files of the D780, D850
and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z 5's
code 8 ([section 1](#1-how-the-facts-were-gathered)). No code is named
for that body.

| Code | The D6's list | The Z bodies' list | D780, D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | AF-area mode > Single-point AF | Select center focus point | no name | D780: 4 |
| 2 | AF-area mode > Dynamic-area AF (9 points) | AF-ON | no name | Z 6: 8, Z 7: 8, Z 7II: 6 |
| 3 | AF-area mode > Dynamic-area AF (25 points) | AF lock only | no name | documented only |
| 4 | AF-area mode > Dynamic-area AF (49 points) | AE lock (hold) | no name | documented only |
| 5 | AF-area mode > Dynamic-area AF (105 points) | AE lock (Reset on release) | no name | documented only |
| 6 | AF-area mode > 3D-tracking | AE lock only | no name | documented only |
| 7 | AF-area mode > Group-area AF | AE/AF lock | no name | Z 30: 4, Z 6II: 6, Z fc: 6 |
| 8 | AF-area mode > Group-area AF (C1) | Live view info display off (Z fc and Z 7II/Z 6II only) | no name | Z 5: 4 (no list) |
| 9 | AF-area mode > Group-area AF (C2) | no name | no name | documented only |
| 10 | AF-area mode > Auto-area AF | no name | no name | documented only |
| 11 | AF-area mode + AF-ON > Single-point AF | no name | no name | documented only |
| 12 | AF-area mode + AF-ON > Dynamic-area AF (9 points) | None | no name | documented only |
| 13 | AF-area mode + AF-ON > Dynamic-area AF (25 points) | — | no name | documented only |
| 14 | AF-area mode + AF-ON > Dynamic-area AF (49 points) | — | no name | documented only |
| 15 | AF-area mode + AF-ON > Dynamic-area AF (105 points) | — | no name | documented only |
| 16 | AF-area mode + AF-ON > 3D-tracking | — | no name | documented only |
| 17 | AF-area mode + AF-ON > Group-area AF | — | no name | documented only |
| 18 | AF-area mode + AF-ON > Group-area AF (C1) | — | no name | D850: 8 |
| 19 | AF-area mode + AF-ON > Group-area AF (C2) | — | no name | documented only |
| 20 | AF-area mode + AF-ON > Auto-area AF | — | no name | documented only |
| 21 | AF-ON | — | no name | D6: 8 |
| 22 | AF lock only | — | no name | documented only |
| 23 | AE lock (hold) | — | no name | documented only |
| 24 | AE/AWB lock (hold) | — | no name | documented only |
| 25 | AE lock (Reset on release) | — | no name | documented only |
| 26 | AE lock only | — | no name | documented only |
| 27 | AE/AF lock | — | no name | documented only |
| 28 | Recall shooting functions | — | no name | documented only |
| 29 | None | — | no name | documented only |

### 0x00A5

Row 120 of the settings page: Custom controls (shooting) > Sub-selector
center. It has two lists, the D6's and the Z bodies'. Files of the D850
and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z fc's
code 7 ([section 1](#1-how-the-facts-were-gathered)). No code is named
for that body.

| Code | The D6's list | The Z bodies' list | D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Preset focus point > Press to recall focus point | Select center focus point | no name | Z 7II: 6 |
| 2 | Preset focus point > Hold to recall focus point | AF-ON | no name | documented only |
| 3 | Select center focus point | AF lock only | no name | documented only |
| 4 | AF-area mode > Single-point AF | AE lock (hold) | no name | documented only |
| 5 | AF-area mode > Dynamic-area AF (9 points) | AE lock (Reset on release) | no name | documented only |
| 6 | AF-area mode > Dynamic-area AF (25 points) | AE lock only | no name | documented only |
| 7 | AF-area mode > Dynamic-area AF (49 points) | AE/AF lock | no name | Z 30: 4, Z 5: 4, Z fc: 6 (no list) |
| 8 | AF-area mode > Dynamic-area AF (105 points) | FV lock | no name | Z 6: 8, Z 7: 8 |
| 9 | AF-area mode > 3D-tracking | Flash disable/enable (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 10 | AF-area mode > Group-area AF | Preview | no name | documented only |
| 11 | AF-area mode > Group-area AF (C1) | Matrix metering (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 12 | AF-area mode > Group-area AF (C2) | Center-weighted metering (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 13 | AF-area mode > Auto-area AF | Spot metering (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 14 | AF-area mode + AF-ON > Single-point AF | Highlight-weighted metering (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 15 | AF-area mode + AF-ON > Dynamic-area AF (9 points) | Bracketing burst | no name | documented only |
| 16 | AF-area mode + AF-ON > Dynamic-area AF (25 points) | Sync. release selection > no name (Z 7II/Z 6II and Z 7/Z 6 only) | no name | documented only |
| 17 | AF-area mode + AF-ON > Dynamic-area AF (49 points) | Sync. release selection > no name (Z 7II/Z 6II and Z 7/Z 6 only) | no name | documented only |
| 18 | AF-area mode + AF-ON > Dynamic-area AF (105 points) | — | no name | documented only |
| 19 | AF-area mode + AF-ON > 3D-tracking | — | no name | documented only |
| 20 | AF-area mode + AF-ON > Group-area AF | + RAW | no name | D850: 8 |
| 21 | AF-area mode + AF-ON > Group-area AF (C1) | Live view info display off (Z 7II/Z 6II only) | no name | documented only |
| 22 | AF-area mode + AF-ON > Group-area AF (C2) | Framing grid | no name | Z 6II: 6 |
| 23 | AF-area mode + AF-ON > Auto-area AF | Choose image area | no name | documented only |
| 24 | AF-ON | Choose non-CPU lens number (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 25 | AF lock only | None | no name | documented only |
| 26 | AE lock (hold) | — | no name | documented only |
| 27 | AE/AWB lock (hold) | — | no name | documented only |
| 28 | AE lock (Reset on release) | — | no name | documented only |
| 29 | AE lock only | — | no name | documented only |
| 30 | AE/AF lock | — | no name | D6: 8 |
| 31 | FV lock | — | no name | documented only |
| 32 | Flash disable/enable | — | no name | documented only |
| 33 | Preview | — | no name | documented only |
| 34 | Recall shooting functions | — | no name | documented only |
| 35 | Bracketing burst | — | no name | documented only |
| 36 | Sync. release selection > no name | — | no name | documented only |
| 37 | Sync. release selection > no name | — | no name | documented only |
| 38 | None | — | no name | documented only |

### 0x0053

Row 122 of the settings page: Custom controls (shooting) > OK button. It
has two lists, the D6's and the Z bodies'. Files of the D7500, D780,
D850 and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)).

| Code | The D6's list | The Z bodies' list | D7500, D780, D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Select center focus point | Select center focus point | Select center focus point | D6: 8, D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 6: 8, Z 6II: 6, Z 7: 8, Z fc: 6 |
| 2 | Preset focus point > Press to recall focus point | no name | no name | Z 7II: 6 |
| 3 | Preset focus point > Hold to recall focus point | no name | no name | documented only |
| 4 | None | no name | no name | documented only |
| 5 | — | None | no name | documented only |

### 0x0052

Row 125 of the settings page: Custom controls (shooting) > Video record
button. It has two lists, the D6's and the Z bodies'. Files of the
D7500, D780, D850 and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z 50's
code 24 ([section 1](#1-how-the-facts-were-gathered)). No code is named
for that body.

| Code | The D6's list | The Z bodies' list | D7500, D780, D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Voice memo | AE lock (hold) | no name | documented only |
| 2 | Shooting menu bank | AE lock (Reset on release) | no name | documented only |
| 3 | Shooting mode | Preview | no name | D780: 4 |
| 4 | Focus mode/AF-area mode | + RAW | no name | D7500: 4 |
| 5 | Choose image area | Live view info display off (Z fc and Z 7II/Z 6II only) | no name | Z 6II: 6, Z 7II: 6 |
| 6 | Shutter spd & aperture lock | Framing grid | no name | D850: 8 |
| 7 | None | no name | no name | D6: 8 |
| 8 | — | no name | no name | documented only |
| 9 | — | no name | no name | documented only |
| 10 | — | MY MENU | no name | Z fc: 4 |
| 11 | — | Access top item in MY MENU | no name | documented only |
| 12 | — | Choose image area | no name | documented only |
| 13 | — | Image quality/size | no name | documented only |
| 14 | — | White balance | no name | documented only |
| 15 | — | Set Picture Control | no name | documented only |
| 16 | — | Active D-Lighting | no name | documented only |
| 17 | — | Metering | no name | documented only |
| 18 | — | Flash mode/compensation | no name | documented only |
| 19 | — | Focus mode/AF-area mode | no name | documented only |
| 20 | — | Auto bracketing | no name | documented only |
| 21 | — | Multiple exposure | no name | documented only |
| 22 | — | HDR (high dynamic range) | no name | documented only |
| 23 | — | Exposure delay mode | no name | documented only |
| 24 | — | Shutter spd & aperture lock (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | Z 50: 2 (no list) |
| 25 | — | Choose non-CPU lens number (Z fc, Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | Z 5: 4, Z 6: 8, Z 7: 8 |
| 26 | — | None | no name | Z 30: 4, Z fc: 2 |

### 0x0136

Row 126 of the settings page: Custom controls (shooting) > AF-ON button
for vertical shooting. Files of the D6 hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | AF-area mode > Single-point AF | documented only |
| 2 | AF-area mode > Dynamic-area AF (9 points) | documented only |
| 3 | AF-area mode > Dynamic-area AF (25 points) | documented only |
| 4 | AF-area mode > Dynamic-area AF (49 points) | documented only |
| 5 | AF-area mode > Dynamic-area AF (105 points) | documented only |
| 6 | AF-area mode > 3D-tracking | documented only |
| 7 | AF-area mode > Group-area AF | documented only |
| 8 | AF-area mode > Group-area AF (C1) | documented only |
| 9 | AF-area mode > Group-area AF (C2) | documented only |
| 10 | AF-area mode > Auto-area AF | documented only |
| 11 | AF-area mode + AF-ON > Single-point AF | documented only |
| 12 | AF-area mode + AF-ON > Dynamic-area AF (9 points) | documented only |
| 13 | AF-area mode + AF-ON > Dynamic-area AF (25 points) | documented only |
| 14 | AF-area mode + AF-ON > Dynamic-area AF (49 points) | documented only |
| 15 | AF-area mode + AF-ON > Dynamic-area AF (105 points) | documented only |
| 16 | AF-area mode + AF-ON > 3D-tracking | documented only |
| 17 | AF-area mode + AF-ON > Group-area AF | documented only |
| 18 | AF-area mode + AF-ON > Group-area AF (C1) | documented only |
| 19 | AF-area mode + AF-ON > Group-area AF (C2) | documented only |
| 20 | AF-area mode + AF-ON > Auto-area AF | documented only |
| 21 | Same as AF-ON button | D6: 8 |
| 22 | AF-ON | documented only |
| 23 | AF lock only | documented only |
| 24 | AE lock (hold) | documented only |
| 25 | AE/AWB lock (hold) | documented only |
| 26 | AE lock (Reset on release) | documented only |
| 27 | AE lock only | documented only |
| 28 | AE/AF lock | documented only |
| 29 | Recall shooting functions | documented only |
| 30 | None | documented only |

### 0x0161

Row 126 of the settings page: Custom controls (shooting) > AF-ON button
for vertical shooting. Files of the Z 6II and Z 7II hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Same as AF-ON button | Z 6II: 6, Z 7II: 6 |
| 2 | Select center focus point | documented only |
| 3 | AF-ON | documented only |
| 4 | AF lock only | documented only |
| 5 | AE lock (hold) | documented only |
| 6 | AE lock (Reset on release) | documented only |
| 7 | AE lock only | documented only |
| 8 | AE/AF lock | documented only |
| 9 | Live view info display off | documented only |
| 10 | no name | documented only |
| 11 | no name | documented only |
| 12 | no name | documented only |
| 13 | None | documented only |

### 0x0138

Row 127 of the settings page: Custom controls > Metering button. Files
of the D6 hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Shooting menu bank | documented only |
| 2 | Choose image area | documented only |
| 3 | Active D-Lighting | documented only |
| 4 | Metering | D6: 8 |
| 5 | Exposure delay mode | documented only |
| 6 | Shutter spd & aperture lock | documented only |
| 7 | 1 step spd/aperture | documented only |
| 8 | Choose non-CPU lens number | documented only |
| 9 | None | documented only |

### 0x00A7

Row 131 of the settings page: Custom controls (shooting) > Lens Fn
button. It has two lists, the D6's and the Z bodies'. Files of the D850
and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z 6II's
code 29 ([section 1](#1-how-the-facts-were-gathered)). No code is named
for that body.

| Code | The D6's list | The Z bodies' list | D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Preset focus point > Press to recall focus point | AF-ON | no name | documented only |
| 2 | Preset focus point > Hold to recall focus point | AF lock only | no name | documented only |
| 3 | AF-area mode > Single-point AF | AE lock (hold) | no name | documented only |
| 4 | AF-area mode > Dynamic-area AF (9 points) | AE lock (Reset on release) | no name | documented only |
| 5 | AF-area mode > Dynamic-area AF (25 points) | AE lock only | no name | documented only |
| 6 | AF-area mode > Dynamic-area AF (49 points) | AE/AF lock | no name | Z 30: 4, Z 5: 4, Z 50: 2, Z 6: 8, Z 7: 8, Z 7II: 6, Z fc: 6 |
| 7 | AF-area mode > Dynamic-area AF (105 points) | FV lock | no name | documented only |
| 8 | AF-area mode > 3D-tracking | Flash disable/enable (Z fc, Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 9 | AF-area mode > Group-area AF | Preview | no name | documented only |
| 10 | AF-area mode > Group-area AF (C1) | Matrix metering (Z fc, Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 11 | AF-area mode > Group-area AF (C2) | Center-weighted metering (Z fc, Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 12 | AF-area mode > Auto-area AF | Spot metering (Z fc, Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 13 | AF-area mode + AF-ON > Single-point AF | Highlight-weighted metering (Z fc, Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 14 | AF-area mode + AF-ON > Dynamic-area AF (9 points) | Bracketing burst | no name | documented only |
| 15 | AF-area mode + AF-ON > Dynamic-area AF (25 points) | Sync. release selection > no name (Z 7II/Z 6II and Z 7/Z 6 only) | no name | documented only |
| 16 | AF-area mode + AF-ON > Dynamic-area AF (49 points) | Sync. release selection > no name (Z 7II/Z 6II and Z 7/Z 6 only) | no name | D850: 8 |
| 17 | AF-area mode + AF-ON > Dynamic-area AF (105 points) | — | no name | documented only |
| 18 | AF-area mode + AF-ON > 3D-tracking | — | no name | documented only |
| 19 | AF-area mode + AF-ON > Group-area AF | + RAW | no name | documented only |
| 20 | AF-area mode + AF-ON > Group-area AF (C1) | Subject tracking | no name | documented only |
| 21 | AF-area mode + AF-ON > Group-area AF (C2) | Framing grid | no name | documented only |
| 22 | AF-area mode + AF-ON > Auto-area AF | no name | no name | documented only |
| 23 | AF-ON | no name | no name | documented only |
| 24 | AF lock only | no name | no name | documented only |
| 25 | AE lock only | MY MENU | no name | D6: 8 |
| 26 | AE/AF lock | Access top item in MY MENU | no name | documented only |
| 27 | Flash disable/enable | Playback | no name | documented only |
| 28 | Recall shooting functions | None | no name | documented only |
| 29 | Sync. release selection > no name | — | no name | Z 6II: 6 (no list) |
| 30 | Sync. release selection > no name | — | no name | documented only |

### 0x0051

Row 132 of the settings page: Custom controls (shooting) > BKT button.
Files of the D6, D7500, D780 and D850 hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Auto bracketing | D6: 8, D7500: 4, D780: 4, D850: 8 |
| 2 | Multiple exposure | documented only |
| 3 | HDR (high dynamic range) | documented only |
| 4 | None | documented only |

### 0x0151

Row 133 of the settings page: Custom controls (shooting) > Lens Fn2
button. Files of the Z 30, Z 5, Z 6II, Z 7II and Z fc hold it. Its list
does not fit the Z 6II's code 29 ([section
1](#1-how-the-facts-were-gathered)). No code is named for that body.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | AF-ON | Z 30: 4, Z 5: 4, Z fc: 6 |
| 2 | AF lock only | documented only |
| 3 | AE lock (hold) | documented only |
| 4 | AE lock (Reset on release) | documented only |
| 5 | AE lock only | documented only |
| 6 | AE/AF lock | documented only |
| 7 | FV lock | documented only |
| 8 | Flash disable/enable | documented only |
| 9 | Preview | documented only |
| 10 | Matrix metering | documented only |
| 11 | Center-weighted metering | documented only |
| 12 | Spot metering | documented only |
| 13 | Highlight-weighted metering | documented only |
| 14 | Bracketing burst | documented only |
| 15 | Sync. release selection > no name (Z 7II/Z 6II only) | documented only |
| 16 | Sync. release selection > no name (Z 7II/Z 6II only) | documented only |
| 19 | + RAW | documented only |
| 20 | Subject tracking | Z 7II: 6 |
| 21 | Framing grid | documented only |
| 22 | no name | documented only |
| 23 | no name | documented only |
| 24 | no name | documented only |
| 25 | MY MENU | documented only |
| 26 | Access top item in MY MENU | documented only |
| 27 | Playback | documented only |
| 28 | None | documented only |
| 29 | — | Z 6II: 6 (no list); no list gives the code |

### 0x0056

Row 135 of the settings page: Multi selector center button > Live view.
Files of the D6, D7500, D780 and D850 hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Select center focus point | D6: 8, D7500: 4, D780: 4, D850: 8 |
| 2 | Zoom on/off > Low magnification (50%) (D850 and D7500 only) | documented only |
| 3 | Zoom on/off > 1:1 (100%) (D850 and D7500 only) | documented only |
| 4 | Zoom on/off > High magnification (200%) (D850 and D7500 only) | documented only |
| 5 | None | documented only |

### 0x0054

Row 136 of the settings page: Custom controls (playback) > OK button. It
has two lists, the D6's and the Z bodies'. Files of the D7500, D780,
D850 and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)).

| Code | The D6's list | The Z bodies' list | D7500, D780, D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Filtered playback | Thumbnail on/off | no name | documented only |
| 2 | View histograms | View histograms | View histograms | Z 6II: 6 |
| 3 | no name | no name | no name | D7500: 4, D780: 4, D850: 8, Z 30: 4, Z 5: 4, Z 6: 8, Z 7: 8, Z 7II: 6, Z fc: 6 |
| 4 | no name | no name | no name | D6: 8 |
| 5 | no name | no name | no name | documented only |
| 6 | Choose slot and folder | Choose slot and folder | no name | documented only |

### 0x00B1

Rows 162 and 163 of the settings page, for video. Row 162 is the D6's
Custom controls > Preview button, row 163 the Z bodies' Custom controls
> Fn1 button ([section 2](menu-settings.md#2-the-guides)). It has two
lists, the D6's and the Z bodies', and a name of the tag for each. Files
of the D780, D850 and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z 50's
code 4 and the Z fc's code 9 ([section
1](#1-how-the-facts-were-gathered)). No code is named for those bodies.

| Code | The D6's list | The Z bodies' list | D780, D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Power aperture (open) | Power aperture (open) (Z 7II/Z 6II, Z 5, Z 50 and Z 7/Z 6 only) | Power aperture (open) | documented only |
| 2 | no name | no name | no name | documented only |
| 3 | Framing grid | Subject tracking | no name | D850: 8 |
| 4 | no name | Live view info display off (Z fc and Z 7II/Z 6II only) | no name | Z 50: 2 (no list) |
| 5 | no name | Framing grid | no name | documented only |
| 6 | no name | no name | no name | D780: 4, Z 6: 8, Z 7: 8 |
| 7 | Choose image area | no name | no name | documented only |
| 8 | Microphone sensitivity | no name | no name | documented only |
| 9 | None | Protect (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | D6: 8, Z 30: 4, Z 5: 4, Z fc: 6 (no list) |
| 10 | — | Choose image area (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 11 | — | White balance | no name | Z 6II: 6, Z 7II: 6 |
| 12 | — | Set Picture Control | no name | documented only |
| 13 | — | Active D-Lighting | no name | documented only |
| 14 | — | Metering | no name | documented only |
| 15 | — | Focus mode/AF-area mode | no name | documented only |
| 16 | — | Microphone sensitivity | no name | documented only |
| 17 | — | Focus peaking | no name | documented only |
| 18 | — | Rating > None (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 19 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 20 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 21 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 22 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 23 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 25 | — | None | no name | documented only |

### 0x00B3

Rows 163 and 164 of the settings page, for video. Row 163 is the D6's
Custom controls > Fn1 button, row 164 the Z bodies' Custom controls >
Fn2 button ([section 2](menu-settings.md#2-the-guides)). It has two
lists, the D6's and the Z bodies', and a name of the tag for each. Files
of the D850 and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z 50's
code 9 and the Z fc's code 13 ([section
1](#1-how-the-facts-were-gathered)). No code is named for those bodies.

| Code | The D6's list | The Z bodies' list | D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Power aperture (close) | Power aperture (close) | Power aperture (close) | documented only |
| 2 | no name | no name | no name | documented only |
| 3 | Framing grid | Subject tracking | no name | D850: 8 |
| 4 | no name | Live view info display off (Z 7II/Z 6II only) | no name | documented only |
| 5 | no name | Framing grid | no name | documented only |
| 6 | no name | no name | no name | documented only |
| 7 | Choose image area | no name | no name | documented only |
| 8 | Microphone sensitivity | no name | no name | documented only |
| 9 | None | Protect (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | D6: 8, Z 50: 2 (no list) |
| 10 | — | Choose image area (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | Z 6: 8, Z 7: 8 |
| 11 | — | White balance | no name | documented only |
| 12 | — | Set Picture Control | no name | documented only |
| 13 | — | Active D-Lighting | no name | Z 30: 4, Z 5: 4, Z fc: 6 (no list) |
| 14 | — | Metering | no name | documented only |
| 15 | — | Focus mode/AF-area mode | no name | Z 6II: 6, Z 7II: 6 |
| 16 | — | Microphone sensitivity | no name | documented only |
| 17 | — | Focus peaking | no name | documented only |
| 18 | — | Rating > None (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 19 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 20 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 21 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 22 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 23 | — | Rating > no name (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 25 | — | None | no name | documented only |

### 0x00B5

Row 164 of the settings page: Custom controls > Fn2 button, for video.
Files of the D6 and D850 hold it. Its list does not fit the D850's code
3 ([section 1](#1-how-the-facts-were-gathered)). No code is named for
that body.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Framing grid (D6 only) | documented only |
| 2 | no name | documented only |
| 3 | no name | D850: 8 (no list) |
| 4 | no name | documented only |
| 5 | Choose image area | documented only |
| 6 | Microphone sensitivity (D6 only) | documented only |
| 7 | None | D6: 8 |

### 0x013D

Row 165 of the settings page: Custom controls > Fn3 button, for video.
Files of the D6 hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Record videos | documented only |
| 2 | MY MENU | documented only |
| 3 | Access top item in MY MENU | documented only |
| 4 | None | D6: 8 |

### 0x0164

Row 166 of the settings page: Custom controls > Fn button for vertical
shooting, for video. Files of the Z 6II and Z 7II hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Live view info display off | documented only |
| 2 | Record videos | documented only |
| 3 | Exposure compensation | documented only |
| 4 | ISO sensitivity | documented only |
| 5 | None | Z 6II: 6, Z 7II: 6 |

### 0x00F9

Row 167 of the settings page: Custom controls > AF-ON button, for video.
Files of the D780, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II and Z fc hold it.
Its list does not fit the D780's code 1 ([section
1](#1-how-the-facts-were-gathered)). No code is named for that body.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Select center focus point (Z 30, Z fc, Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | D780: 4 (no list) |
| 2 | AF-ON | Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6 |
| 3 | AF lock only | Z 5: 4 |
| 4 | AE lock (hold) | documented only |
| 5 | AE lock only | documented only |
| 6 | AE/AF lock | Z 30: 4, Z fc: 6 |
| 7 | Live view info display off (Z 30, Z fc and Z 7II/Z 6II only) | documented only |
| 8 | no name | documented only |
| 9 | no name | documented only |
| 10 | no name | documented only |
| 11 | Record videos | documented only |
| 12 | None | documented only |

### 0x00B6

Row 168 of the settings page: Custom controls > Sub-selector center, for
video. It has two lists, the D6's and the Z bodies'. Files of the D850
and Z 30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z fc's
code 5 ([section 1](#1-how-the-facts-were-gathered)). No code is named
for that body.

| Code | The D6's list | The Z bodies' list | D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | Select center focus point | Select center focus point | no name | documented only |
| 2 | AF lock only | AF lock only | no name | documented only |
| 3 | AE lock (hold) | AE lock (hold) | no name | D850: 8 |
| 4 | AE/AWB lock (hold) | AE lock only | no name | documented only |
| 5 | AE lock only | AE/AF lock | no name | Z 30: 4, Z 5: 4, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 (no list) |
| 6 | AE/AF lock | Live view info display off (Z 7II/Z 6II only) | no name | D6: 8 |
| 7 | no name | Framing grid | no name | documented only |
| 8 | no name | no name | no name | documented only |
| 9 | no name | no name | no name | documented only |
| 10 | Record videos | no name | no name | documented only |
| 11 | None | Record videos | no name | documented only |
| 12 | — | Choose image area (Z 7II/Z 6II, Z 5 and Z 7/Z 6 only) | no name | documented only |
| 13 | — | None | no name | documented only |

### 0x00ED

Row 169 of the settings page: Custom controls > OK button, for video.
Files of the D6, Z 30, Z 5, Z 6, Z 6II, Z 7, Z 7II and Z fc hold it. The
documentation prints its list for the D6, then the same list again with
no header; the table gives it once.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Select center focus point | D6: 8, Z 30: 4, Z 5: 4, Z 6: 8, Z 6II: 6, Z 7: 8, Z 7II: 6, Z fc: 6 |
| 2 | no name | documented only |
| 3 | no name | documented only |
| 4 | no name | documented only |
| 5 | Record videos | documented only |
| 6 | None | documented only |

### 0x0165

Row 170 of the settings page: Custom controls > AF-ON button for
vertical shooting, for video. Files of the Z 6II and Z 7II hold it.

| Code | Role | Files that hold it |
|---|---|---|
| 1 | Same as AF-ON button | Z 6II: 6, Z 7II: 6 |
| 2 | Select center focus point | documented only |
| 3 | AF-ON | documented only |
| 4 | AF lock only | documented only |
| 5 | AE lock (hold) | documented only |
| 6 | AE lock only | documented only |
| 7 | AE/AF lock | documented only |
| 8 | Live view info display off | documented only |
| 9 | no name | documented only |
| 10 | no name | documented only |
| 11 | no name | documented only |
| 12 | Record videos | documented only |
| 13 | None | documented only |

### 0x0080

Row 187 of the settings page: Assign remote (WR) Fn button. It has two
lists, the D6's and the Z bodies'. Files of the D7500, D780, D850 and Z
30 hold it too, which no list names ([section
1](#1-how-the-facts-were-gathered)). Its list does not fit the Z fc's
code 10 ([section 1](#1-how-the-facts-were-gathered)). No code is named
for that body.

| Code | The D6's list | The Z bodies' list | D7500, D780, D850, Z 30 | Files that hold it |
|---|---|---|---|---|
| 1 | AF-ON | AF-ON (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 2 | AF lock only | AF lock only (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 3 | AE lock (Reset on release) | AE lock (Reset on release) (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 4 | AE lock only | AE lock only (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 5 | AE/AF lock | AE/AF lock (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 6 | FV lock | FV lock (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 7 | Flash disable/enable | Flash disable/enable (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 8 | Preview | Preview (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 9 | + RAW | + RAW (Z 7II/Z 6II and Z 5 only) | no name | documented only |
| 10 | no name | None (Z 7II/Z 6II and Z 5 only) | no name | Z 30: 4, Z 5: 4, Z 6II: 6, Z 7II: 6, Z fc: 6 (no list) |
| 11 | Recall shooting functions | Live view info display off (Z 7II/Z 6II only) | no name | D850: 8 |
| 12 | None | — | no name | D6: 8, D780: 4 |
| 13 | — | — | no name | D7500: 4; no list gives the code |

### ButtonsZ9

The list of the Z 9's and the Z 8's menu blocks, which the documentation
names ButtonsZ9. Every role setting of those blocks takes it: section
3's index gives their rows on the settings page. ExifTool's NikonCustom
and Nikon tag pages print the same list. The fields that only the Z 9 at
05.30 adds take it from the Nikon page. Code 78 is Live view info
display off by its words. The Z 9 guide gives the Fn3 button that
default, and all Z 9 files hold it. A role only one of the two guides
offers says so.

| Code | Role | Files that hold it |
|---|---|---|
| 0 | None | row 140: Z 9 at 05.30: 19 of mine; row 141: Z 9 at 05.30: 19 of mine; row 142: Z 9 at 05.30: 19 of mine; row 143: Z 9 at 05.30: 19 of mine |
| 1 | Preview | documented only |
| 3 | FV lock | documented only |
| 4 | AE/AF lock | row 131: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 5 | AE lock only | documented only |
| 6 | AE lock (Reset on release) | documented only |
| 7 | AE lock (hold) | documented only |
| 8 | AF lock only | documented only |
| 9 | AF-ON | row 118: Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine; row 133: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine; row 167: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 10 | Flash disable/enable | documented only |
| 11 | Bracketing burst | documented only |
| 12 | + RAW | documented only |
| 18 | Virtual horizon | row 113: Z 8 at 01.00: 3 |
| 19 | Sync. release selection | documented only |
| 20 | MY MENU | documented only |
| 21 | Access top item in MY MENU | row 117: Z 8 at 01.00: 3 |
| 22 | Playback | row 124: Z 9 at 05.30: 19 of mine |
| 23 | Rating | documented only |
| 24 | Protect | documented only |
| 25 | Zoom on/off | row 118: Z 8 at 01.00: 3; row 136: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 26 | Focus peaking display | documented only |
| 27 | Flash mode/compensation | row 130: Z 9 at 05.30: 19 of mine |
| 28 | Choose image area | row 113: Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine; row 164: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 30 | Choose non-CPU lens number | documented only |
| 31 | Active D-Lighting | documented only |
| 32 | Exposure delay mode (Z 8 only) | documented only |
| 33 | 1 step spd/aperture | documented only |
| 34 | White balance | row 123: Z 9 at 05.30: 19 of mine |
| 35 | Metering | documented only |
| 36 | Auto bracketing | row 132: Z 9 at 05.30: 19 of mine |
| 37 | Multiple exposure | documented only |
| 38 | HDR overlay | documented only |
| 39 | Set Picture Control | documented only |
| 40 | Image quality/size | documented only |
| 41 | Focus mode/AF-area mode | documented only |
| 42 | Select center focus point | row 122: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 44 | Record videos | documented only |
| 45 | Thumbnail on/off | documented only |
| 46 | View histograms | documented only |
| 47 | Choose slot and folder | documented only |
| 48 | Power aperture (open) | documented only |
| 49 | Power aperture (close) | documented only |
| 52 | Microphone sensitivity | documented only |
| 53 | Release mode | documented only |
| 57 | Preset focus point | documented only |
| 58 | AE/AWB lock (hold) | documented only |
| 59 | AF-area mode | documented only |
| 60 | AF-area mode + AF-ON | documented only |
| 61 | Recall shooting functions | documented only |
| 64 | Filtered playback | documented only |
| 65 | Same as AF-ON button | row 126: Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 66 | Voice memo | documented only |
| 70 | Shooting menu bank | row 112: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine; row 163: Z 8 at 01.00: 3, Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 71 | ISO sensitivity | row 116: Z 9 at 05.30: 19 of mine; row 128: Z 9 at 05.30: 19 of mine |
| 72 | Shooting mode | documented only |
| 73 | Exposure compensation | row 115: Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine; row 129: Z 9 at 05.30: 19 of mine |
| 76 | Silent mode | documented only |
| 78 | Live view info display off | row 114: Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine; row 165: Z 9 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 79 | AWB lock (hold) | documented only |
| 80 | Framing grid | documented only |
| 81 | Starlight view (photo Lv) | documented only |
| 82 | Select for upload to computer | row 137: Z 8 at 01.00: 3 |
| 83 | Select for upload (FTP) | documented only |
| 84 | Pattern tone range | documented only |
| 85 | Control lock | documented only |
| 86 | Save focus position | documented only |
| 87 | Recall focus position | documented only |
| 88 | Recall shooting functions (hold) | documented only |
| 89 | Set Picture Control (HLG) (Z 8 only) | documented only |
| 90 | Skin softening | documented only |
| 91 | Portrait impression balance | documented only |
| 92 | Fast AF-ON | documented only |
| 97 | High-frequency flicker reduction | documented only |
| 98 | Switch FX/DX | documented only |
| 99 | View mode (photo Lv) | documented only |
| 100 | Photo flicker reduction | documented only |
| 101 | Filtered playback (select criteria) | documented only |
| 103 | Start series playback | documented only |
| 104 | View assist | documented only |
| 105 | Hi-Res Zoom + | documented only |
| 106 | Hi-Res Zoom − | documented only |
| 108 | Override other cameras | documented only |
| 109 | Cycle live view info display | row 121: Z 8 at 01.00: 3, Z 9 at 05.30: 19 of mine |
| 110 | Cycle info display | documented only |
| 111 | Resume shooting | row 138: Z 9 at 05.30: 19 of mine |
| 112 | Switch eyes | documented only |
| 113 | Power zoom + | documented only |
| 114 | Power zoom − | documented only |
| 115 | Delete | documented only |
| 116 | Save and load power zoom position | documented only |
| 117 | Cycle AF-area mode | documented only |
| 118 | RAW processing (current picture) | documented only |
| 119 | RAW processing (multiple pictures) | documented only |
| 120 | Trim | documented only |
| 121 | Resize (current picture) | documented only |
| 122 | Resize (multiple pictures) | documented only |
| 123 | D-Lighting | documented only |
| 124 | Straighten | documented only |
| 125 | Distortion control | documented only |
| 126 | Perspective control | documented only |
| 127 | Monochrome | documented only |
| 128 | Overlay (add) | documented only |
| 129 | Lighten | documented only |
| 130 | Darken | documented only |
| 131 | Motion blend | documented only |
| 133 | Focus limiter (Z 8 only) | documented only |
| 134 | no name | documented only |
| 135 | Jump to the source image (Z 8 only) | documented only |

### ButtonsZ6III

The list of the Z6III's menu blocks, which the documentation names
ButtonsZ6III. Every role setting of those blocks takes it: section 3's
index gives their rows on the settings page.

| Code | Role | Files that hold it |
|---|---|---|
| 0 | None | documented only |
| 1 | Preview | documented only |
| 3 | FV lock | documented only |
| 4 | AE/AF lock | row 131: Z6III at 01.00: 12 |
| 5 | AE lock only | documented only |
| 6 | AE lock (Reset on release) | documented only |
| 7 | AE lock (hold) | documented only |
| 8 | AF lock only | documented only |
| 9 | AF-ON | row 118: Z6III at 01.00: 12; row 133: Z6III at 01.00: 12; row 167: Z6III at 01.00: 12 |
| 10 | Flash disable/enable | documented only |
| 11 | Bracketing burst | documented only |
| 12 | + RAW | documented only |
| 18 | Virtual horizon | documented only |
| 19 | Sync. release selection | documented only |
| 20 | MY MENU | documented only |
| 21 | Access top item in MY MENU | documented only |
| 22 | Playback | documented only |
| 23 | Rating | documented only |
| 24 | Protect | documented only |
| 25 | Zoom on/off | row 136: Z6III at 01.00: 12 |
| 26 | Focus peaking display | documented only |
| 27 | Flash mode/compensation | documented only |
| 28 | Choose image area | documented only |
| 30 | Choose non-CPU lens number | documented only |
| 31 | Active D-Lighting | documented only |
| 32 | Exposure delay mode | documented only |
| 33 | 1 step spd/aperture | documented only |
| 34 | White balance | row 112: Z6III at 01.00: 12; row 163: Z6III at 01.00: 12 |
| 35 | Metering | documented only |
| 36 | Auto bracketing | documented only |
| 37 | Multiple exposure | documented only |
| 38 | HDR overlay | documented only |
| 39 | Set Picture Control | documented only |
| 40 | Image quality/size | documented only |
| 41 | Focus mode/AF-area mode | row 113: Z6III at 01.00: 12; row 164: Z6III at 01.00: 12 |
| 42 | Select center focus point | row 122: Z6III at 01.00: 12 |
| 44 | Record videos | documented only |
| 45 | Thumbnail on/off | documented only |
| 46 | View histograms | documented only |
| 47 | Choose slot and folder | documented only |
| 48 | Power aperture (open) | documented only |
| 49 | Power aperture (close) | documented only |
| 52 | Microphone sensitivity | documented only |
| 53 | Release mode | documented only |
| 57 | no name | documented only |
| 58 | AE/AWB lock (hold) | documented only |
| 59 | AF-area mode | documented only |
| 60 | AF-area mode + AF-ON | documented only |
| 61 | Recall shooting functions | documented only |
| 64 | Filtered playback | documented only |
| 65 | Same as AF-ON button | documented only |
| 66 | Voice memo | documented only |
| 70 | no name | documented only |
| 71 | ISO sensitivity | documented only |
| 72 | no name | documented only |
| 73 | Exposure compensation | documented only |
| 76 | Silent mode | documented only |
| 78 | Live view info display off | documented only |
| 79 | AWB lock (hold) | documented only |
| 80 | Framing grid | documented only |
| 81 | Starlight view (photo Lv) | documented only |
| 82 | Select for upload to computer | documented only |
| 83 | Select for upload (FTP) | documented only |
| 84 | Pattern tone range | documented only |
| 85 | Control lock | documented only |
| 86 | Save focus position | documented only |
| 87 | Recall focus position | documented only |
| 88 | Recall shooting functions (hold) | documented only |
| 89 | Set Picture Control (HLG) | documented only |
| 90 | Skin softening | documented only |
| 91 | Portrait impression balance | documented only |
| 97 | High-frequency flicker reduction | documented only |
| 98 | Switch FX/DX | documented only |
| 99 | View mode (photo Lv) | documented only |
| 100 | Photo flicker reduction | documented only |
| 101 | Filtered playback (select criteria) | documented only |
| 103 | Start series playback | documented only |
| 104 | View assist | documented only |
| 105 | Hi-Res Zoom + | documented only |
| 106 | Hi-Res Zoom − | documented only |
| 108 | Override other cameras | documented only |
| 109 | Cycle live view info display | documented only |
| 110 | Cycle info display | documented only |
| 111 | Resume shooting | documented only |
| 112 | Switch eyes | documented only |
| 113 | Power zoom + | documented only |
| 114 | Power zoom − | documented only |
| 115 | Delete | documented only |
| 116 | no name | documented only |
| 117 | Cycle AF-area mode | documented only |
| 118 | no name | documented only |
| 119 | no name | documented only |

## 4. How to send a correction

Anyone can, with no code, by an
[issue](https://github.com/kuolas/raw-files/issues/new/choose) that
says:

- which list and code, and what is wrong with its role;
- the Nikon guide's page that shows it right, or a published file that
  holds the code at a role the sender knows;
- for a file, where it is published, under a license that lets it enter
  as a sample file
  ([sample-files.md](../sample-files.md#2-how-a-sample-comes-in)).

I check the page or read the file with raw-files, correct the row and
credit the sender.