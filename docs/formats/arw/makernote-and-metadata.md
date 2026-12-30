# Sony MakerNote and viewer metadata

This page describes the Sony MakerNote found in ARW files (and in the older
SR2 and SRF files and the DSLR-A100's ARW 1.0): where it is and how its
variants are told apart, the tags that matter, the two unrelated ciphers Sony
uses, the SR2Private block that carries the decoding parameters, and where a
viewer finds orientation, capture date, make, model, image size, lens,
the point the camera focused on, how the camera was set, and who made the
picture and where it was taken. It serves three of the
[roadmap](../../ROADMAP.md)'s capabilities: metadata, both what
raw-files reads from the plain tags and full metadata; focus points;
and, for the decoding-related tags, raw sensor data.

See [the ARW overview](README.md). The TIFF container and the preview JPEGs
are in [container-and-previews.md](container-and-previews.md);
decoding of the sensor data is in [raw-data.md](raw-data.md); parser
hardening is in [security.md](security.md).

Sony publishes no specification for any of this. Everything below comes from
the Exif and TIFF standards, the tag documentation of ExifTool and exiv2, and
the source of existing decoders, read as references only (their licenses do
not allow copying code; see [Licenses](#licenses)), plus structural checks
on 36 CC0 sample files from raw.pixls.us made in October 2026. The two
ciphers and the SRF key chain described below were checked on those samples
with throwaway scripts written from the prose on this page; they are not
implemented in raw-files, and the scripts are not in the repository. No
pixel output was compared with a reference decoder. The camera settings
(section 9.7) were also compared with ExifTool's output, ExifTool being
run on the files as an independent reader; none of its code is in
raw-files.

Claims carry the confidence tags of the ARW notes
([README](README.md#confidence-tags)). Samples are cited as "file 2346",
the raw.pixls.us file id. The files cited here are listed under
[Sources](#sources) with URL and SHA-256, and all checked files are in
[test-data.md](test-data.md#files-checked).

Sony's camera JPEGs carry the same MakerNote, behind a header. What five of
them show, the ILCE-7M3, ILCE-7RM2, DSC-RX100M4, ILCE-6000 and DSLR-A100
JPEGs from Wikimedia Commons listed in the
[JPEG test data](../jpeg/test-data.md#2-the-sample-files) and cited as "the
ILCE-7M3 JPEG", is in [section 1](#in-a-jpeg-file) and
[section 9.6](#96-focus-point); how raw-files reads a JPEG is decided in
[ADR014](../../architecture-decisions/adr014-picture-files-as-formats-of-their-own.md)
and described in the [JPEG notes](../jpeg/README.md).

Versions are named as ExifTool names them ("ARW 2.3.3"), with the four bytes
of MakerNote tag 0xB000 where it matters ("3 3 3 0").

## Contents

- [1. Finding the MakerNote](#1-finding-the-makernote)
- [2. Key tags](#2-key-tags)
- [3. Two ciphers](#3-two-ciphers)
- [4. The MakerNote substitution cipher](#4-the-makernote-substitution-cipher)
- [5. SR2Private and the SR2SubIFD](#5-sr2private-and-the-sr2subifd)
- [6. The SR2 keystream](#6-the-sr2-keystream)
- [7. Raw-relevant tags](#7-raw-relevant-tags)
- [8. White balance](#8-white-balance)
- [9. Viewer metadata](#9-viewer-metadata)
- [10. A100, SR2 and SRF](#10-a100-sr2-and-srf)
- [11. Robustness pitfalls](#11-robustness-pitfalls)
- [12. Recommendation for raw-files](#12-recommendation-for-raw-files)
- [13. Open questions](#13-open-questions)
- [14. The directories a file holds](#14-the-directories-a-file-holds)
- [Sources](#sources)

## Licenses

Every mature Sony implementation is GPL, LGPL, CDDL or Artistic licensed
(ExifTool, exiv2, LibRaw, rawspeed, rawler, libopenraw), or is dcraw, whose
position is informal (see
[licenses-and-references.md](licenses-and-references.md)). raw-files, under
GPL-3.0-or-later, takes no code or table from any of them, whatever their
license allows
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).
This page therefore restates algorithms in prose; do not paste code or
tables from those projects into raw-files. [P]

Neither cipher needs a copied table. The substitution cipher's inverse is
computed from its formula ([section 4](#4-the-makernote-substitution-cipher)),
and the SR2 keystream is a short generator described in full in
[section 6](#6-the-sr2-keystream). The per-body ModelID list and similar
tables are not reproduced here; cite them by location. [S][I]

## 1. Finding the MakerNote

The MakerNote is Exif tag 0x927C (type UNDEFINED) in the Exif IFD. [S][4]
A DNG that Adobe's software made from an ARW keeps the MakerNote in a block of its
own, and not under Exif's tag
([DNG notes](../dng/container-and-metadata.md#what-adobes-converters-keep)).
There, its offsets still count from the start of the ARW.

Sony has used many shapes, mostly in JPEGs from compacts. Projects name them
differently (ExifTool: MakerNoteSony to MakerNoteSony5 plus
MakerNoteSonySRF; exiv2: Sony1 and Sony2), so this page names them by shape
and raw-files should detect them by bytes. [S][2][3][6][7]

| Layout | Header | IFD starts at | Offsets relative to | Byte order | Seen in |
|---|---|---|---|---|---|
| Headerless | none | MakerNote + 0 | the outer TIFF header | the outer file's | every ARW, SR2 and ARQ sample except the A100, including the DSC-R1's SR2 (file 3221) and the Hasselblad Lunar (file 4051) [F] |
| `SONY DSC` header | `SONY DSC ` then three NUL bytes (12 bytes) | MakerNote + 12 | the outer TIFF header | the file's (LibRaw and dcraw read it as little-endian whatever the file) | the DSLR-A100's ARW 1.0 (file 2346) [F]; every Sony camera JPEG checked, from the DSLR-A100's to the ILCE-7M3's ([in a JPEG file](#in-a-jpeg-file)) [F]; JPEGs from DSC compacts [S] |
| Other 12-byte headers | `SONY CAM `, `SONY MOBILE`, `\0\0SONY PIC\0`, `VHAB` + five spaces + NUL | MakerNote + 12 | the outer TIFF header | as above | listed in ExifTool's MakerNote types page [27]; seen in no raw sample [S][F] |
| Olympus-format | `SONY PI\0` (IFD at + 12) or `PREMI\0` (+ 8), with Olympus tag tables | as stated | the outer TIFF header | detected | JPEGs of early compacts (DSC-S650 and others) [S][27] |
| Text block | `SONY PIC\0` | not an IFD | n/a | n/a | JPEGs of some compacts [S][27] |
| SRF chain | none | MakerNote + 0, seven chained IFDs SRF0 to SRF6 | the outer file | the file's | DSC-F828 (file 1351) and DSC-V3 SRF files [S][F] |

Sources: [2][3][6][7][9][11]; the header bytes are also on ExifTool's
MakerNote types page [27], documentation, which is what raw-files codes the
headers seen in no sample from. ExifTool also knows a `SEMC MS\0` header from
Sony Ericsson phones; Sony phones write DNG, not ARW, so it does not concern
raw-files. [S][3]

Two claims found in the sources did not survive the samples:

- One reading of ExifTool's comments is that every ARW MakerNote is
  headerless. The A100 is the exception: file 2346 starts `SONY DSC ` and
  three NUL bytes, with a 28-entry IFD at + 12. [F]
- The Hasselblad rebadges were said to use the `VHAB` header. The Lunar
  (file 4051, a NEX-7 underneath) is headerless; its MakerNote starts
  `4C 00`, a little-endian count of 76 entries. [F] Whether the Stellar, HV
  and Lusso use `VHAB` is not known; raw.pixls.us has none of them.

### Detection by bytes

1. If the MakerNote starts with `SONY DSC \0\0\0`, `SONY CAM \0\0\0`,
   `SONY MOBILE`, `\0\0SONY PIC\0` or `VHAB     \0`, the IFD is at + 12.
2. If it starts with `SONY PI\0`, `PREMI\0` or `SONY PIC\0`, it is an
   Olympus-format or text MakerNote from a compact's JPEG; ignore it.
3. Otherwise, if Make (trimmed, compared without regard to case) is `SONY`,
   or is `HASSELBLAD` with a Sony-built Model (Lunar, Stellar, HV, Lusso),
   the IFD is at + 0.
4. In every case, check that the first u16 is a plausible entry count (1 to
   about 1000) and that the entries parse inside the file; otherwise treat
   the MakerNote as absent.
5. An IFD at + 0 with a single entry (tag 0x0003) followed by a next pointer
   is SRF0, the start of an SRF chain ([section 10](#10-a100-sr2-and-srf)).
   [I]

Test the signatures before Make. The projects disagree here. ExifTool reads
every layout above. exiv2 reads only `SONY DSC \0\0\0`, and reads any other
MakerNote in a file with a `SONY` Make as headerless. LibRaw and dcraw read
any MakerNote that starts `SONY` as a 12-byte header and a little-endian
IFD. So they misread a `SONY PI\0` or `SONY PIC\0` MakerNote, and LibRaw
reads no IFD from a `VHAB` one. [S][3][7][11][14][I] On the samples only
the headerless, `SONY DSC` and SRF layouts occur, and the projects agree
on them. [F]

The Make test must accept `HASSELBLAD`: the Lunar contains no `SONY` string
anywhere, so a Sony check keyed on Make alone rejects a Sony-built file.
[F] (file 4051)

### Layout details

- **Offsets are absolute.** In both the headerless and the `SONY DSC`
  layouts, value offsets count from the outer TIFF header, which is at file
  offset 0 in every sample. In file 2346 the A100's MinoltaMakerNote offset
  (0xB028) is 1612, and a Minolta IFD parses at file offset 1612. [S][3][F]
  Anything that moves the MakerNote without fixing its offsets breaks them.
- **Byte order.** All 39 samples are little-endian (`II`), and the MakerNote
  uses the file's order. [F] The DSLR-A100 JPEG is big-endian, and its
  MakerNote follows the file's order too: its 28 entries read only in
  big-endian order. [F] Inner blocks with a fixed order are noted where
  they occur.
- **No next-IFD pointer.** The four bytes after the IFD entries are a zero
  pointer on older bodies and the start of the value data on newer ones.
  Measured: four zero bytes on the A100, A200, A700, A900, NEX-5, SLT-A55V
  and the R1's SR2; value data immediately on the RX100, SLT-A99V, Lunar and
  every ILCE and RX body from 2012 on. [F] ExifTool expects a 4-byte gap
  on DSLR-, SLT-A33/A35/A55V and NEX-3/5/C3/VG10E bodies and none on the
  rest, so the R1's SR2 is an exception to it. [S][3][F] Never
  require or follow a next pointer in a Sony MakerNote.
- **Where it sits.** The MakerNote starts at byte 870 to 1234 in files with
  FileFormat up to `3 3 1 0` (files 3221, 2346) and at byte 5144 to 5294
  from `3 3 3 0` on (files 3012, 4466), because IFD0 grew by an XMP
  packet. [F] No `3 3 2 0` file was checked, so where the move happened
  between the two is open. Follow the offsets; never assume a position.
- **Tag order.** Sony's raw SubIFD has tags out of ascending order (on the
  ILCE-9: 0x011A, 0x7000, 0x0111, 0x7316 and 0x74C7; files 1541, 1542), and
  ExifTool allows out-of-order tags in Sony IFDs. Do not require sorted
  tags in any Sony IFD. [F][S][2]

### In a JPEG file

In a camera JPEG the MakerNote is an entry of the Exif IFD inside the Exif
segment, an APP1 segment that holds a TIFF structure of its own; that
structure's header, 12 bytes into the file when the segment comes first,
is the base of its offsets
([JPEG notes](../jpeg/container-and-metadata.md#4-exif-the-app1-segment)).
[P] In a JPEG, what this page calls the outer TIFF header is that header.

- **Every Sony camera JPEG checked has the `SONY DSC` header**: `SONY DSC `
  and three zero bytes, then the IFD at + 12, on the ILCE-7M3 (102
  entries), ILCE-7RM2 (97), DSC-RX100M4 (93), ILCE-6000 (94) and DSLR-A100
  (28) JPEGs, while every ARW sample but the A100's is headerless. [F]
- **Its offsets count from the Exif segment's TIFF header**, as an ARW's
  count from the start of the file: read so, FocusLocation parses on the
  ILCE-7M3, ILCE-7RM2 and DSC-RX100M4 JPEGs, and every focus tag's value
  lies inside the length the MakerNote declares. [F]
- **Its byte order is the file's**: little-endian on four files,
  big-endian on the DSLR-A100's. LibRaw and dcraw read this MakerNote as
  little-endian (table above), so they would misread the A100 JPEG's.
  [F][I]
- **One entry points outside the Exif segment.** The ILCE-6000 JPEG's tag
  0x2001, PreviewImage, which ExifTool's tables describe as an HD-size
  preview in JPEG images [S][1], declares 549,518 bytes at an offset that
  lies inside the 1616 × 1080 MPF image after the main image. raw-files
  drops such an entry when it reads the MakerNote, as it drops any entry
  whose value lies outside the MakerNote, and no reader in raw-files reads
  that tag. [F]

## 2. Key tags

IDs are MakerNote tags unless stated. Types are as documented by ExifTool;
read integers from the bytes at the declared count rather than trusting the
declared type (see [section 11](#11-robustness-pitfalls)). "Enc." says
whether the block is enciphered with the substitution cipher of
[section 4](#4-the-makernote-substitution-cipher). "Used for" names the
capabilities of the [roadmap](../../ROADMAP.md) that use the tag:
"metadata" is what a viewer or a file renamer needs next to the
preview, read from the plain tags
([section 12](#12-recommendation-for-raw-files) says which of them
raw-files reads), and "full metadata" the rest of what the file
records; "raw data" is raw sensor data;
"none" marks a tag that holds nothing for a caller of an ARW file, an
offset to data nothing reads or a tag no ARW holds. [S][1][2]

| ID | Name | Enc. | Meaning | Used for |
|---|---|---|---|---|
| 0x0010 | CameraInfo | no | A-mount and NEX AF and lens data, the AF point among them by number; layout chosen by byte count | focus points (point numbers) |
| 0x0102 | Quality | no | u32; in a raw file 0 RAW, 6 RAW + JPEG, 7 compressed RAW; in a JPEG the JPEG's quality step; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0x0104 | FlashExposureComp | no | SRATIONAL; the flash compensation in EV, in tenths on all but one file; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0x0112 | WhiteBalanceFineTune | no | u32; despite the name, the kind of fluorescent lamp under a fluorescent white balance (-1 to 2), 0 otherwise; not the fine-tuning, which is 0x2014; [section 9.7](#97-camera-settings) [F] | full metadata |
| 0x0114 | CameraSettings | no | layout by count; aspect ratio, drive mode, a Sony-coded orientation | full metadata |
| 0x0115 | WhiteBalance | no | u32; the white balance setting: 0 auto, 16 daylight, 48 shade, 112 custom and others; not on the F828, R1 and A100 [F] | metadata |
| 0x2001 | PreviewImage | no | a JPEG-file feature; absent from every ARW, SR2 and ARQ sample [F] | none |
| 0x2004 to 0x2006 | Contrast, Saturation, Sharpness | no | i32 each; the three values of the Creative Style or the Creative Look, in the camera's steps; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0x2008 | LongExposureNoiseReduction | no | u32, or i32 on eleven older bodies; the low half is the setting, 0 off and 1 on, and the high half whether the dark frame was taken; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0x2009 | HighISONoiseReduction | no | u16; 0 off, 1 low, 2 normal, 3 high, 256 auto; 0 in every raw file of my ILCE-7M2, whose JPEGs say 2; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0x200A | HDR | no | u32, read as two 16-bit numbers: the Auto HDR setting, then whether the HDR image was made; 0 on every file measured; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0x200B | MultiFrameNoiseReduction | no | u32; 0 off, 1 on; 0 on every file measured; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0x2010 | Tag2010 | yes | settings, a date string, aspect ratio; not written from the ILCE-7SM3 on [F] | full metadata |
| 0x2011 to 0x2013 | VignettingCorrection, LateralChromaticAberration, DistortionCorrectionSetting | no | u32 each; the menu's three lens compensations: 0 off, 2 auto, 4294967295 "n/a" on fixed-lens bodies; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0x2014 | WBShiftAB_GM | no | i32[2]; the white balance fine-tuning, amber to blue then green to magenta, positive towards amber and towards magenta; [section 9.7](#97-camera-settings) [F] | metadata |
| 0x201A | ElectronicFrontCurtainShutter | no | u32; the electronic front curtain setting, 0 off, 1 on; not the shutter used [F] | metadata |
| 0x201B | FocusMode | no | 0 manual, 2 AF-S, 3 AF-C, 4 AF-A, 6 DMF, 7 AF-D; sections [9.6](#96-focus-point) and [9.10](#910-more-capture-settings) | focus points, metadata |
| 0x201C | AFAreaModeSetting | no | u8; the AF-area mode, codes by body family; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0x201D | FlexibleSpotPosition | no | the spot chosen in Flexible Spot mode, on a 640 × 480 grid | full metadata |
| 0x201E | AFPointSelected | no | the selected point or zone, by number | focus points (point numbers) |
| 0x2020 | AFPointsUsed | no | a mask of the points used | focus points (point numbers) |
| 0x2022 | FocalPlaneAFPointsUsed | no | a mask of the on-sensor focus points used | focus points (point numbers) |
| 0x2027 | FocusLocation | no | u16[4]: frame width and height, center x and y of the focus area | focus points |
| 0x2029 | RAWFileType | no | 0 compressed, 1 uncompressed, 2 lossless, 3 Compressed RAW 2; repeats the raw IFD's Compression on every file with both [F] | full metadata, raw data (hint) |
| 0x202D | ExposureStandardAdjustment | no | SRATIONAL; the exposure fine-tuning in EV, in sixths; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0x202E | Quality | no | u16[2]; first value 1 RAW, 2 S-size, 3 M-size, 4 compressed, 5 compressed HQ; APS-C files say 3 too, and the ILCE-7M5 gives the compression whatever the size; second value the JPEG's quality step, 0 without a JPEG [F] | metadata, raw data (hint) |
| 0x202F | PixelShiftInfo | no | group ID and shot number; marks ARQ composites | full metadata |
| 0x2032 to 0x2036 | Shadows, Highlights, Fade, SharpnessRange, Clarity | no | i32 each; the further values of a Creative Look, on the bodies from the ILCE-7SM3 on; where a file records them, its style is a Creative Look; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0x2037 | FocusFrameSize | no | 6 bytes: the focus area's width and height and a third value | focus points |
| 0x2044 | HiddenInfo | no | offset and size of an unknown block | none |
| 0x204A | FocusLocation2 | no | u16[4], as FocusLocation | focus points |
| 0x3000 | ShotInfo | no | includes a plain date string at byte 6 | full metadata |
| 0x900B | Tag900b | yes | face detection | full metadata |
| 0x9050 | Tag9050 | yes | shutter count, LensType2, internal serial, the shutter used and the APS-C mode flag; [section 9.7](#97-camera-settings) | full metadata |
| 0x9400 | Tag9400 | yes | sequence numbers, CameraOrientation, the shutter type on the RX100 bodies | full metadata |
| 0x9401 to 0x9406, 0x940C, 0x940E, 0x9416 | Tag94xx | yes | ISO, lens, focus and AF data, and in 0x9416 the APS-C mode flag; 0x9416 replaces 0x9405 from the ILCE-7SM3 on [F] | full metadata |
| 0xB000 | FileFormat | no | u8[4] format version | metadata, full metadata, raw data |
| 0xB001 | SonyModelID | no | u16 body identifier | metadata, full metadata, raw data |
| 0xB020 | CreativeStyle | no | text; the name of the Creative Style or the Creative Look, such as `Standard` or `Vivid`; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0xB021 | ColorTemperature | no | u32; kelvin: the chosen temperature under the color-temperature setting (0x0115 code 1) and the custom white balance's own under custom (code 112); 0 under every other setting on every file checked [F] | metadata |
| 0xB023 | SceneMode | no | u32; the scene or the auto mode: 0 under the program, priority and manual modes, 16 auto, and a code for each scene; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0xB025 | DynamicRangeOptimizer | no | u32; the D-Range Optimizer: 0 off, 3 auto, and codes for its levels; [section 9.11](#911-picture-style-and-processing) [F] | full metadata |
| 0xB026 | ImageStabilization | no | u32; 0 off, 1 on; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0xB027 | LensType | no | A-mount lens ID; 65535 for E-mount lenses | metadata (lens) |
| 0xB028 | MinoltaMakerNote | no | A100 only: offset of a Minolta-format IFD; 0 means absent | full metadata |
| 0xB02A | LensSpec | no | 8 bytes: flags, BCD focal and aperture range, flags | metadata (lens) |
| 0xB02B | FullImageSize | no | u32[2], **height first**; the camera's output size | metadata (cross-check) |
| 0xB02C | PreviewImageSize | no | u32[2], height first; the IFD0 preview's size | previews (cross-check) |
| 0xB047 | JPEGQuality | no | u16; 0 standard, 1 fine, 2 extra fine, 65535 not given; 65535 on every interchangeable-lens body that records it; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0xB048 | FlashLevel | no | i16; the flash compensation in thirds of a stop, a repeat of 0x0104 [F] | none: 0x0104 gives it |
| 0xB049 | ReleaseMode | no | u16; 0 normal, 2 continuous, 5 exposure, 6 white balance and 8 DRO bracketing; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0xB04A | SequenceNumber | no | u16; the frame's place in its burst or bracket, 1 for the first, 0 for a picture alone, 65535 not given; [section 9.10](#910-more-capture-settings) [F] | metadata |
| 0xB054 | WhiteBalance | no | u16; a second white balance code, "auto" on two samples set to shade; not the setting [F] | full metadata |

Notes:

- **Essential for metadata, as the research saw it:** 0xB000 and
  0xB001, plus 0xB027 and 0xB02A if the API reports a lens. raw-files
  reads none of them, since the standard tags give the camera and the
  lens ([section 12](#12-recommendation-for-raw-files)). Everything else
  is optional for metadata, and no tag the table marks for it needs
  deciphering. [S][F]
- **0x2029 and 0x202E** agree with their ExifTool meanings on the samples:
  0x2029 is 0 on a compressed ILCE-7RM2 file (1310), 1 on uncompressed
  files (1311, 1542), 2 on lossless files (4466, 6929, 8848) and 3 on both
  ARW 6.0 compressed modes (8846, 8847); it is absent before the ILCE-7RM2.
  0x202E reads [1, 2] on a lossless large file (6929), [3, 2] medium (6930),
  [2, 2] small (6931), [4, 0] compressed and [5, 0] compressed HQ (8847,
  8846). But APS-C Bayer files also say 3 (6933, 6936, 7835), so 3 does
  not mean a YCbCr medium raw. Neither tag is enough to choose a decoder.
  [S][1][F]
- **0x2044** appears from ARW 4.0.1 on; its block (53,248 bytes, at an
  absolute offset) begins `55 26 11 05 00`. Its content is unknown. [S][F]
- **0x202F** reads `… 0 4` in the ARQ composite (file 3255) and `… 1 4` in
  the source frame (file 3251). [F]
- **Serial numbers.** Exif BodySerialNumber (0xA431) is present in the
  ILCE-1 and ILCE-7M5 samples only (files 4466, 8846 to 8850); MakerNote
  0x2031 exists only on ILCE-9 firmware 2.00. [S][1][F] raw-files reports
  the Exif one and reads no MakerNote serial, so the other bodies have none
  ([ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)).
- **Tag order trap.** 0xB001 comes after 0x2010, 0x9050 and the 0x94xx tags
  in IFD order, so anything that chooses a block layout by ModelID must parse
  the whole IFD first. [S][9]

### FileFormat (0xB000)

Four bytes. ExifTool's names, and the versions seen in the samples: [S][1][F]

| Bytes | Name | Seen in |
|---|---|---|
| 0 0 0 2 | JPEG | (JPEG files) |
| 1 0 0 0 | SR2 | DSC-R1 (file 3221) |
| 2 0 0 0 | ARW 1.0 | DSLR-A100 (2346) |
| 3 0 0 0 | ARW 2.0 | DSLR-A200 (2271), DSLR-A700 (2521) |
| 3 1 0 0 | ARW 2.1 | DSLR-A900 (5858), DSLR-A390 (2497) |
| 3 2 0 0 | ARW 2.2 | NEX-5 (1457), SLT-A55V (964) |
| 3 3 0 0 | ARW 2.3 | DSC-RX100 (5811), Hasselblad Lunar (4051) |
| 3 3 1 0 | ARW 2.3.1 | SLT-A99V firmware 1.02 (3751), ILCE-7S (1582), ILCE-7RM2 (1310, 1311) |
| 3 3 2 0 | ARW 2.3.2 | no sample checked |
| 3 3 3 0 | ARW 2.3.3 | ILCE-9 (1541, 1542), DSC-RX100M6 (3012, 3015) |
| 3 3 5 0 | ARW 2.3.5 | ILCE-7RM3 firmware 3.00 (3251, ARQ 3255) |
| 4 0 0 0 | ARW 4.0 | ILCE-7SM3 (5418), ILCE-1 (4466) |
| 4 0 1 0 | ARW 4.0.1 | ILCE-7M4 firmware 2.00 (6929 to 6936), ILCE-6700 (6736) |
| 5 0 0 0 | ARW 5.0 | ILCE-9M3 (7361, 7364) |
| 5 0 1 0 | ARW 5.0.1 | ILCE-1M2 (7835) |
| 6 0 0 0 | ARW 6.0 | ILCE-7M5 (8846 to 8850), ILCE-7RM6 firmware 1.01 ([RawDB](test-data.md#the-ilce-7rm6-files-of-rawdb)) |

- There is no ARW 3.x. exiv2 labels a few values differently ("SR2 1.0",
  "ARW 5.0.0"); this is cosmetic. [S][1][8]
- The version follows the firmware, not only the body: the SLT-A99V with
  firmware 1.02 writes 2.3.1 where Clévy's body table says 2.3, the
  ILCE-7RM3 with firmware 3.00 writes 2.3.5 where Clévy says 2.3.3 and
  ExifTool names only the HX99, and the ILCE-7M4 with firmware 2.00 writes
  4.0.1 where ExifTool names only the ZV-E1. [S][1] [S][25] [F] Use the version
  for gross structure (for example, ARW 4.0 and later carry a full-size JPEG
  in IFD2), never to identify a body.
- An exiv2 dump sweep over raw.pixls.us reported no FileFormat or ModelID
  for the Lunar; the bytes of file 4051 have both (3 3 0 0 and 289). [S][24]
  [F]
- The SRF sample (file 1351) has no FileFormat tag. ExifTool gives the file
  type SR2 when FileFormat is 1 0 0 0, and ARW otherwise. [S][1][F]

### SonyModelID (0xB001)

A u16 that identifies the body more reliably than the Model string. IDs run
from 2 (DSC-R1) and 256 (DSLR-A100) upwards; ExifTool's table [1] (search
for `SonyModelID`) and exiv2's go up to 410 (ILCE-7RM6). Do not copy those
tables. [S][1][8]

Values read from the samples: [F]

- DSC-R1 2, DSLR-A100 256, DSLR-A900 257, DSLR-A700 258, DSLR-A200 259,
  NEX-5 278, SLT-A55V 281, Hasselblad Lunar 289 (the NEX-7's ID), SLT-A99V
  294, DSC-RX100 297, ILCE-7S 318, ILCE-7RM2 347, ILCE-9 358, ILCE-7RM3 362,
  DSC-RX100M6 366, ILCE-7SM3 383, ILCE-1 384, ILCE-7M4 388, ILCE-9M3 392,
  ILCE-6700 394, ILCE-1M2 400, ILCE-7M5 407, ILCE-7RM6 410.

Notes:

- On the DSLR-A900 and A850, APS-C mode changes the ModelID (262 and 270,
  "APS-C mode" in ExifTool). [S][1] On newer bodies it does not: the
  ILCE-7M4 APS-C files (6933, 6936) say 388 like the full-frame ones, and
  the ILCE-7S APS-C file (1582) says 318. [F]
- Some IDs cover two Models (263 is "DSLR-A380/A390"). [S][1]
- Hasselblad rebadges share Sony's IDs (Lunar = NEX-7 289, HV = A99 294,
  Stellar = RX100 297). [S][1][13][F]

## 3. Two ciphers

Sony obscures some data with two unrelated schemes. Neither has a secret:
the first has no key, and the second uses a key stored next to the data.
This page calls the first "enciphered" (ExifTool's word) and the second
"encrypted". [S][2][14]

| Scheme | Applies to | Key | Needed for |
|---|---|---|---|
| Byte substitution, b³ mod 249 | MakerNote 0x2010, 0x900B, 0x9050 and the 0x94xx tags | none | full metadata, value by value where the files check it ([section 4](#4-the-makernote-substitution-cipher), [ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)): the shutter count and the shutter used, the APS-C setting, auto ISO, the shots since power-up, temperatures and the battery level, the lens's firmware |
| XOR keystream | the SR2SubIFD (every ARW 2.x to 6.0 and SR2), SRF's MakerNote IFDs and SRF pixel data | 32 bits from the file | raw data: what SRF's MakerNote IFDs and the SR2SubIFD hold are raw-development values, the white balance, black and white level on files before ARW 2.3.3 and the SR2SubIFD's own white level on every file ([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)) |

Both were checked on files, on 2026-11-29: [F]

- The substitution cipher deciphers every enciphered block of the
  public samples and of my files. Fields of the deciphered blocks equal
  plain tags of the same file
  ([section 4](#what-the-deciphered-blocks-hold)).
- The keystream decrypts the SR2SubIFD of all 207 public files that
  have one. Each gives a sound IFD of 101 to 232 entries, every entry
  type valid. Its documented entries are all raw-development values, so
  it is read with the raw data ([section 14.5](#145-what-the-view-leaves-out)).

## 4. The MakerNote substitution cipher

**The rule.** Each byte is enciphered on its own, independently of its
position. A byte b from 0 to 248 becomes b³ mod 249; a byte from 249 to 255
is left unchanged. There is no key and no state. [S][2][8][9][16]

**Why it is invertible.** 249 = 3 × 83. Cubing permutes the residues modulo
3 (by Fermat, x³ ≡ x mod 3) and modulo 83 (since 3 does not divide 82), so
by the Chinese remainder theorem it permutes 0 to 248. With 249 to 255
passed through, the map is a bijection on all 256 byte values. [S][I]

**Fixed points.** b³ ≡ b mod 249 holds when b is 0, 1 or 82 modulo 83,
which gives 0, 1, 82, 83, 84, 165, 166, 167 and 248, plus the seven
pass-through values 249 to 255: sixteen in all. This matches ExifTool's
comment. [S][2][I] Fixed points mean that a deciphered block can still show
recognizable bytes; do not take that as a sign that it is plain.

**Inverting it by computation.** Either way below needs no copied table:

- Build a 256-entry table once: for every b from 0 to 248 set
  `inverse[b³ mod 249] = b`, and set `inverse[b] = b` for b from 249 to 255.
  A `const fn` can do this at compile time.
- Or raise to the inverse exponent: for c from 0 to 248, the plain byte is
  c^55 mod 249. 3 × 55 = 165 = 2 × 82 + 1, and 249 is square-free, so
  (b³)^55 ≡ b for every b. [I] (checked by computation for all 256 values)

Spot values for tests: plain 2 and 3 encipher to 8 and 27; enciphered 231,
234, 205, 138 and 112 decipher to 9, 12, 13, 15 and 16, the values exiv2's
0x9404 comment lists. [S][8][I]

**Applying it.** Decipher the whole block, then read fields from the
plaintext. Multi-byte fields in 0x9050 and the 0x94xx blocks are
little-endian in ExifTool, exiv2 and LibRaw. [S][2][8][9]

**Which blocks.** ExifTool deciphers 0x2010, 0x900B, 0x9050 and every 0x94xx
tag. Of these, 0x2010, 0x9050, 0x9400, 0x9402 and 0x9403 are known to be
enciphered, and the rest are assumed to be. exiv2 deciphers 0x2010, 0x9400,
0x9402, 0x9403 and 0x9404 (not 0x9050). LibRaw deciphers fields from
0x2010, 0x9050, 0x9400 to 0x9406, 0x940C, 0x940E and 0x9416. [S][2][8][9]

### Version detection and project disagreements

Each enciphered block has several layouts (ExifTool's Tag2010a to Tag2010i,
Tag9050a to Tag9050d, Tag9400a to Tag9400c, and so on). The projects pick
the layout differently, and a wrong pick yields silently wrong values,
never an error. [S][1][2][9]

The layout of 0x2010 and 0x9050 goes with the body. The layout of 0x9400
goes with its **enciphered** first byte:

- 0x07, 0x09 and 0x0A mark 9400a, and 0x0C marks 9400b;
- 0x23, 0x24, 0x26, 0x28, 0x31, 0x32, 0x33, 0x41 and 0x43 mark 9400c, and
  so does 0x34 (DSC-RX10M5) in exiv2 only.

The layouts of 0x9404, 0x9405 and 0x9406 go with the enciphered first byte
and the third or fourth byte. The projects decode different parts:

- exiv2 decodes 0x2010 in one layout, on a list of Models, and does not
  decode 0x9050.
- exiv2 decodes 0x9400 only as 9400c, and decodes 0x9404 but not 0x9405 or
  0x9406.
- LibRaw decodes no 0x9400 block that starts 0x07, 0x09, 0x41 or 0x43. It
  agrees with ExifTool on the layouts of 0x9404 and 0x9405.
- LibRaw decodes the 0x9050 of a pre-production Model as 9050a.

Sources: [2][7][8][9]. The 0x9400 "version" is an enciphered value: deciphered,
its bytes do not increase. For example, enciphered 0xD0 deciphers to 88
(88³ mod 249 is 208, which is 0xD0). [S][2][I]

Measured enciphered first bytes of 0x9400: [F]

| First byte | Bodies (files) |
|---|---|
| 0x0A | DSC-RX100 (5811), SLT-A99V (3751), Lunar (4051) |
| 0x24 | ILCE-7S (1582), ILCE-7RM2 (1310) |
| 0x26 | ILCE-9 (1541), ILCE-7RM3 (3251), DSC-RX100M6 (3012) |
| 0x31 | ILCE-7SM3 (5418), ILCE-1 (4466), ILCE-7M4 (6929) |
| 0x33 | ILCE-6700 (6736), ILCE-9M3 (7361), ILCE-1M2 (7835) |
| 0x41 | ILCE-7M5 (8846) |

0x41 occurs on a real body, so LibRaw leaves the ILCE-7M5's 0x9400 block
undecoded. [F] For the newest bodies the projects also disagree on the
0x9050 layout: [S][2][9]

- ExifTool has none for the ILCE-9M3, while LibRaw uses 9050d.
- The ILX-LR1 is 9050a in ExifTool but 9050c in LibRaw.
- ExifTool decodes the ILCE-1M2's, 7M5's and 7RM6's block as 9050d only
  when the enciphered block starts with five zero bytes. It decodes the
  ILCE-6700's, 7CM2's, 7CR's, ILME-FX2's, ZV-E1's and ZV-E10M2's as 9050d
  always.
- LibRaw decodes the ILCE-1M2's and 7M5's block as 9050d always, and the
  ILCE-7RM6's as 9050a.

### Shutter count (full metadata)

0x9050 holds the shutter count in the low 24 bits of a little-endian
integer. It is at byte 0x32 in 9050a, 0x3A in 9050b and 9050c, and 0x0A in
9050d, where it counts mechanical actuations only. The documentation
adds that the count runs modulo 65536 on some models. [S][2] LibRaw
reports a different counter, from per-body offsets between 0x19F and
0x1CD. [S][9]

Checked on 2026-11-29, at the layout each body passes
([below](#what-the-deciphered-blocks-hold)), in capture order. My
ILCE-7M2's files were checked again on 2026-11-30, with the file
number breaking ties between files taken in the same second. On every
public camera with two or more files, the count never falls. On the
ILCE-1, 7SM3 and 9M2 it stays the same across their files. On my
ILCE-7M2 it falls 2 times in 5,135 files:

- once by 7, between two consecutive file numbers 18 days apart. The
  count then rises by one a picture again;
- once by 2, where two runs of files 159 seconds apart repeat the same
  file numbers and the same counts.

The first check counted three more falls. Each was a picture's ARW and
JPEG files, which hold one count, taken in the same second and sorted
in the wrong order. At the wrong place (0x3A) the count falls 834
times, some of them by millions. [F]

The count counts exposures, as the documentation says, not pictures.
On my ILCE-7M2, 563 of the 3,160 steps from one picture to the next
keep the same count. They are 281 runs of three pictures under a
second apart and one run of two. Each run is a DRO bracket (238 runs
and the run of two) or a white balance bracket (43 runs). Such a
bracket makes three pictures from one exposure. Each picture of a
continuous burst counts one. [F]

raw-files reads the count on the bodies the
[table below](#what-the-deciphered-blocks-hold) gives a layout, and
checks each file's record too: its exposure time, at the layout's
place, must agree with Exif's within a third of a stop, one of the two
fields the bodies' files were checked by. Every measured file of those
bodies agrees. A record that does not gives no count. So does one
enciphered twice ([below](#other-traps)), deciphered once and still
enciphered. The check stands in for the firmware: a firmware no
measured file holds is read, file by file. One that moved the count
but not the exposure time would still give a wrong count.

The ILCE-1M2 file 7835 has a 0x9050 block that is mostly `FF`: 219 of
256 bytes, `FF` at the count offsets among them. It was probably shot
with the electronic shutter, so it holds no count. [F]

### Other traps

- **Double encipherment.** ExifTool 9.04 to 9.10 enciphered these blocks
  twice when writing. In such a file the 0x9400 block starts 0x5E, 0xE7 or
  0x04: 0x07, 0x09 and 0x0A enciphered again. Deciphering it twice gives
  the plain block. Files edited by those versions exist. [S][2]
- **Firmware-dependent offsets.** On the ILCE-7, 7R, 6000, 7S and 7M2, an
  offset inside 0x9050 depends on the firmware version in the Software
  tag. [S][9] In 0x9401 the ISO offsets depend on the block's version byte
  and, on the ILCE-7M4 and ILCE-1, on the firmware. [S][2] Treat every
  offset inside these blocks as fragile.
- **0x2010 is gone** from the ILCE-7SM3 on (file 5418 and every later
  sample), and 0x9416 replaces 0x9405 from the same body. [S][2][F]

### What the deciphered blocks hold

raw-files reads a value of these blocks only where the files check it
([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
It reads:

- the shutter count and the shutter used;
- the APS-C capture setting, and whether auto ISO was on;
- the ambient and the camera's temperature, and the battery level;
- the shots since power-up;
- the lens's number and firmware.

A layout of many fields is accepted on a body when its checkable fields
agree on every file of the body. A check counts only where a wrong
place fails it. Measured on 2026-11-29 over the public samples and my
ILCE-7M2's files, public / mine: 5,135 of its files hold 0x9050 and
0x9400. A gap's count of files below is of 2026-12-02. It is over those
5,135 and 214 public files: the 209 of raw.pixls.us and five Sony
JPEGs. [F]

**0x9050, by body.** Its exposure time and f-number are checked against
Exif's, within a third of a stop. Exif gives the nominal value, "1/30"
for an exposure of 1/36 s, and the block the exact one. The
documentation names the two fields but not their scale. The scales are
raw-files' own, measured on the public files, for a stored 16-bit value
v:

- the exposure time is 2^(16 − v/256) seconds;
- the f-number is 2^((v/256 − 16)/2). A value of 4,096, f/1, stands for
  a lens that gives none.

| Layout passed | Bodies |
|---|---|
| a | ILCA-68, ILCA-77M2, ILCE-3000, 3500, 5000, 5100, 6000, 6001, 7, 7M2, 7R, 7S, QX1, Lunar, NEX-3N, 5N, 5R, 5T, 6, 7, F3, SLT-A37, A57, A58, A65V, A77V, A99V, UMC-R10C |
| b or c, documented as b | ILCA-99M2, ILCE-6100, 6300, 6400, 6500, 6600, 7C, 7M3, 7RM2, 7RM3, 7RM4, 7SM2, 9, 9M2 |
| b or c, documented as c | ILCE-1, 7SM3, ILME-FX3 |
| b or c, documented as a | ILCE-6400A, 7M4, 7RM3A, 7RM4A, 7RM5, ILME-FX30, ZV-E10: every file fails a and passes b and c |
| d | ILCE-6700, 7CM2, 7CR, ZV-E1 |
| none | the DSC compacts, ZV-1, ZV-1M2, ILCE-9M3 and ILCE-1M2; the ILCE-7M5, ILME-FX2 and ZV-E10M2 agree at d on the exposure time and differ on the f-number on every file (the ILCE-7M5 holds 8 for f/2.8). Together 58 / 0 files, of 27 bodies |

b and c have the same exposure, f-number and count places, so no file
tells them apart. A body documented as a or c but passing b or c reads
only the fields b and c share, which hold no lens: the documentation
alone gives b to the bodies whose 0x9050 lens bytes are read. On a body
that passes, these fields are read:

- **The shutter count**, as [above](#shutter-count-full-metadata).
- **The shutter used**, three 16-bit words at byte 32 (a) or 38 (b, c):
  all zero is the electronic shutter. No file of a body without one
  holds zeros, my ILCE-7M2's 5,135 among them. The zeros occur on bodies
  with silent shooting. The 9050d bodies, 17 / 0 files, record no such
  words. On the bodies documented as a that pass b or c, the words were
  measured
  again at 38 on 2026-11-30, the first count having read them at 32:
  they are zero only on the ILME-FX30's one file. On those bodies
  0x9400c's byte (below) checks them on the ILCE-6400A, 7RM3A and 7RM4A and the
  ZV-E10, whose set words come with 54 or 55; the ILCE-7M4, 7RM5 and
  ILME-FX30 hold none of the values below, and their words are read by
  the layout rule alone, as fields b and c share.

  0x9400c's shutter type checks the words where it holds a value the
  documentation lists, 7 for electronic and 23 for mechanical, at
  byte 307, 313 or 319 by body; the documentation names no body for
  each place, so the byte itself is not read. Zero words go with 7 on
  3 public files, and set words with 23 on 5. The words do not tell the
  mechanical shutter from the electronic front curtain; 0x201A, the
  front curtain setting, does. Wherever that byte holds a value with
  set words, it is 23 with the setting off, and 54 or 55, values the
  documentation does not list, with the setting on, never 23: on 40
  public files and all 5,135 of mine. Zero words also go with a 6, not
  listed either, on 7 public files.

  So raw-files reads zero words as the electronic shutter, and set
  words as the electronic front curtain where 0x201A is on, the
  mechanical shutter where it is off, and none where the file records
  no setting: 8 / 0 files, one each of the NEX-5N, 7 and F3, the Lunar
  and the SLT-A37, A57, A65V and A77V.
- **The APS-C setting**, byte 276 of a and b: 1 is on. It is the menu
  setting, not the area captured. An ILCE-7S file cropped to the APS-C
  width, 2,768 pixels, has it at 0. The APS-C ILCE-6400A's two files
  have it at 0 and 1. Read as a setting of its own; Sony's image area
  stays none. On the bodies documented as a that pass b or c, 28 / 0
  files of 7 bodies, it is not read: c has no such byte.

  Measured again on 2026-11-30 by body, raw-files reads it on the five
  full-frame bodies of layout a alone: the ILCE-7, 7M2, 7R and 7S and
  the SLT-A99V. Their raws all hold 0, 5,135 of mine among them, the
  cropped ILCE-7S file too; no raw holds 1. The ILCE-7M2 manual offers
  On, Auto and Off, and the documentation lists 0 and 1 alone, so what
  Auto writes is open. It is not read:
  - on the APS-C bodies of layout a, which have no such setting: 1 on
    most bodies from the NEX-5R and the SLT-A58 on, and 0 on the
    NEX-5N, 7 and F3, the Lunar, the SLT-A37, A57, A65V and A77V and
    the ILCE-3500;
  - on layout b, 42 / 0 files of 14 bodies, where the documentation
    gives it at 276, 491, 494, 538 and 540 and names no body for each.
    The one file holding a 1, the
    ILCE-7M3 JPEG, holds it at 494 too, which is 0 on the body's raws,
    so no file singles out a place. 0x9416 lists five places the same
    way.
- **The lens's mount and E-mount number**, bytes 261 to 266. Where two
  blocks hold the E-mount number, they agree on 98 of 135 public files.
  0x9050 and 0x9405 agree with 0x940C on 55, and 0x9416 on 43. An
  A-mount number equals the plain 0xB027 on all 10 files. They differ
  on the ILCE-7RM2, 7RM3, 6400A, 1M2, 7RM5, ZV-E1 and ILME-FX2, where
  the lens number waits for a check of its own.

  `Lens::identifier` gives the E-mount number as recorded, and raw-files
  names a lens from it ([lens names](../lens-names.md)). It is read
  file by file, where 0x940C's number, not 0, equals a second record's
  for an E-mount lens. That record is 0x9050, on the bodies of layouts a
  and b as documented: byte 261 holds 2 and the number is at 263. Else
  it is 0x9416: byte 74 holds 2 and the number is at 75. Measured on
  2026-11-30, where both records name a lens, 0x9050 agrees with
  0x940C on all 45 public files and all 1,881 of mine, and 0x9416 on 43
  of 48 public files, all but the ILME-FX2's five. So 88 of the 144
  public files with an E-mount lens give its number, on 38 bodies. The
  others give none:
  - the ILCE-7RM2's 0x940C holds 0 on 7 of its 8 files, and the NEX-3N's
    and NEX-6's on theirs;
  - the ILCE-7RM3's five pixel-shift files, one of them the ARQ, hold 0
    in 0x9050;
  - 0x9416 holds 0, or another mount, on the ILCE-1M2, 7M5, 7RM5 and
    ZV-E1, and differs on the ILME-FX2. The documentation gives the
    ILCE-7M5's 0x9416 other places;
  - the ILCE-6400A, 7RM3A and 7RM4A and the ZV-E10 are read as b or c,
    whose shared fields hold no lens, and write no 0x9416. Layout c holds
    no lens, so the bodies documented as c are read through 0x9416
    alone;
  - the NEX-3, NEX-5 and NEX-C3 write no 0x940C.

  A lens of another mount is given as the plain 0xB027's number, unless
  it is 65535, which E-mount bodies record for every E-mount lens: an
  A-mount lens's, or an adapter's, such as one public file's Canon EF
  number.
- **Not read: the internal serial number** (byte 124 or 240 in a, 136 in
  b and c, 56 in d). It is not Exif's BodySerialNumber: equal on 0 of
  the 20 files holding both; its hex digits lie inside Exif's text on
  15.

**0x9400.** Its orientation equals IFD0's on every file, 188 public
and 5,137 of mine (two of them from a DSC-HX20V), in each of its three
layouts: at byte 40 in 9400a, 36 in 9400b and 41 in 9400c, as the
documentation gives them. [S][1] The ILCE-7M5's places after byte 30
lie one byte earlier, as the documentation says. On my ILCE-7M2
(layout c):

- **The shots since power-up**, byte 10. It rises by one from shot to
  shot and starts again at 1 at power-on: over my 3,161 ARW files in
  capture order, the JPEGs left out, it steps by one 2,900 times, 712
  of them within 1.5 s, each frame of a DRO or white balance bracket
  counted, and starts again at 1 the 260 other times, never anything
  else; it reaches 123. Read on the ILCE-7M2 alone. The documentation
  says it is valid "only for some models", and the ILCE-7M3, 7RM3,
  7SM3 and 9M2 hold 18,197 to 106,457. The other 83 public bodies that
  write 0x9400 give none, 185 / 0 files. The record's first byte, as
  stored, is 0x24 on every ILCE-7M2 file, the 5,135 of mine, of
  firmware 4.01, and the 3 public ones, of 1.21 and 2.00. raw-files
  reads the number where the record starts with that byte, on any
  firmware (ADR025), as a 32-bit number in the MakerNote's byte order. A 0 gives none: a count that includes
  the picture cannot be 0, and no file holds it.
- **Not read**:
  - the frame number at byte 18, which repeats the plain 0xB04A
    SequenceNumber, less one, on all 5,135 files and on every public
    file of layout c that holds both
    ([section 9.10](#910-more-capture-settings));
  - the file number at byte 26, which repeats the frame number on every
    file;
  - the sequence length at byte 22, which changes 3 times in 5,135 files
    while the frame number steps 566 times;
  - layouts a and b, which hold only zeros on their single public files.

**0x9401, auto ISO.** The documentation lists 19 places for its ISO
record and names no body. The record's version, its first byte as
enciphered, selects the place. A setting byte v other than 0 is ISO
100 · 2^((v − 11)/3), a scale measured on the files. A 0 is auto ISO,
with its bounds two and four bytes later. The set value repeats Exif's
ISO, so only whether ISO is automatic is read. A version passes where
exactly one place agrees with Exif's ISO on every file with a set byte,
across at least two ISO values:

| Version | Place | Bodies |
|---|---|---|
| 0x37 | 994 | ILCE-6700, 7CM2, 7CR, ZV-E1 |
| 0x4a | 1767 | ILCE-7M3, 7RM3, 7RM3A |
| 0x65 | 1590 | DSC-RX100M3, ILCE-5100, 7S, QX1, UMC-R10C |
| 0x86 | 1437 | ILCE-6100, 6400, 6400A, 6600 |
| 0xcf | 1612 | ILCE-7M2 |

The other versions are gaps, 141 / 0 files of 67 bodies, for one of
these reasons:

- one ISO value or one file only;
- two places tying;
- a place that differs: 0x50 (the ILCE-7C, ZV-1, ZV-1M2 and ZV-E10),
  0xa7 (the ILCE-7M4) and 0xc6 (the ILCE-1M2);
- zeros only.

raw-files reads auto ISO at the five versions that pass, on the bodies
the table gives each. Another body gives none, even at one of these
versions: one version may sit at different places on different bodies.
Under 0x50, the ZV-1's file agrees at place 1758, and the files of the
ILCE-7C, ZV-1M2 and ZV-E10 at no documented place. Each body writes one
version on every measured file, and a 0x4a record enciphered twice shows
0x65, a version of other bodies. Each file's record checks itself as it
is read:

- a set byte reads as off where its ISO agrees with Exif's within a
  sixth of a stop;
- a 0 reads as on where both bounds are set and Exif's ISO lies between
  them, a sixth of a stop either way;
- a 0 whose bounds are both 0 reads as on where Sony's plain 0xB041,
  ExposureMode, names a mode in which the camera chooses the ISO, by
  the table below.

Measured on 2026-11-30 at those versions, public / mine, every set byte
agrees, 35 / 347 files, and every 0 with bounds holds Exif's ISO
between them, 10 / 4,412.

**A 0 with no bounds, read by the exposure mode.** The camera's auto
and scene modes record a 0 whose bounds are both 0. Sony's Help Guide
says the camera sets the ISO there [P][35]:

- the ISO pages of the ILCE-7M2, the ILCE-5100, the DSC-RX100M3 and
  the ILCE-6400 say "[ISO AUTO] is selected when using the following
  functions: [Intelligent Auto] [Superior Auto] [Scene Selection]
  [Sweep Panorama]". The DSC-RX100M3's Scene Selection has four scenes
  more than the others', Pet, Gourmet, Fireworks and High Sensitivity;
- those of the ILCE-7M3 and the ILCE-6700 name Intelligent Auto and
  Scene Selection, the modes those bodies have;
- the ILCE-QX1's says the ISO cannot be set in Intelligent Auto or
  Superior Auto.

One guide was read for each version, and it stands for the other
bodies of its version. Under 0x65 two more were read: the
DSC-RX100M3's, the one compact body, and the ILCE-QX1's, whose file is
the one public file in an auto mode there. The table joins what the
guides name; a body never writes a mode it does not have.

Measured on 2026-12-08 at the five versions, on the bodies the table
above gives each, 47 / 5,135 files, public / mine **[F]**:

- a 0 with no bounds comes only in the modes the guides name: Auto,
  1 / 374, Landscape, 1 / 0, and Twilight Portrait, 0 / 2. They are the
  ILCE-QX1's file and an ILCE-6400A's, and my ILCE-7M2's;
- every set byte and every 0 with bounds comes in P, A, S or M,
  45 / 4,759;
- no file can show the place in an auto mode. There some other
  documented place holds 0, 0, 0 too, on every file, 2 / 376. Files in
  P, A, S or M hold it at wrong places too: on the ILCE-7M2, 8 of the
  18 other places hold it on every file;
- across the files the place shows. On the ILCE-7M2, place 1612 alone
  holds 0, 0, 0 on every file in an auto mode and on none of the
  3 / 4,759 in P, A, S or M. Each other place that holds it on every
  file in an auto mode holds it on all of those too. Under 0x86, place
  1437 alone splits the same way, on one file in an auto mode; under
  0x65, places 1588 and 1590 both do, on one. Under 0x37 and 0x4a no
  measured file is in an auto mode.

raw-files reads such a 0 as on in the modes the table marks "yes".
There the value rests on the mode and the guide, and the record has
only to agree. A wrong place that holds 0, 0, 0 gives on, which the
mode says anyway. The place itself still rests on each version's and
body's set files, as above, under 0x37 and 0x4a too. The rest gives
none:

- a 0 with no bounds in P, A, S or M, and so a wrong place that holds
  0, 0, 0 there;
- a 0 with no bounds in a mode marked "not named": no guide read names
  it, though a compact body may have it;
- a 0 with no bounds in a file with no 0xB041, or one that is not one
  SHORT. It is one SHORT on all 5,325 Sony files that hold it, public
  and mine.

A set byte, or a 0 with bounds, is read by its own check whatever the
mode: its agreement with Exif's ISO outweighs a guide's sentence. No
measured file in an auto mode holds one.

| Code | ExposureMode | Camera chooses the ISO | Sony's word | Files, public / mine | Mark |
|---|---|---|---|---|---|
| 6 | Auto | yes | Intelligent Auto | 10 / 374 | observed |
| 5 | Landscape | yes | Landscape | 1 / 0 | observed |
| 11 | Twilight Portrait | yes | Night Portrait | 0 / 2 | observed, in my files only |
| 1, 3, 9, 13, 18, 19, 33, 35, 36, 37 | Portrait, Sports, Night Scene / Twilight, Fireworks, High Sensitivity, Macro, Food, Handheld Night Shot, Anti Motion Blur, Pet | yes | Portrait, Sports Action, Night Scene, Fireworks, High Sensitivity, Macro, Gourmet, Hand-held Twilight, Anti Motion Blur, Pet | 0 / 0 | documented only |
| 34, 39 | Sweep Panorama, Superior Auto | yes | the same words | 0 / 0 | documented only |
| 0 | Program AE | no | Program Auto | 23 / 3 | observed |
| 7 | Aperture-priority AE | no | Aperture Priority | 72 / 3,515 | observed |
| 8 | Shutter speed priority AE | no | Shutter Priority | 6 / 1,183 | observed |
| 15 | Manual | no | Manual Exposure | 76 / 58 | observed |
| 2, 4, 10, 12, 14, 20, 29, 38, 40, 41, 42 | Beach, Snow, Hi-Speed Shutter, Soft Snap/Portrait, Smile Shutter, Advanced Sports Shooting, Underwater, Backlight Correction HDR, Background Defocus, Soft Skin, 3D Image | not named | none | 0 / 0 | documented only |
| 65535 | n/a | not named | none | 2 / 0 | observed |

**[S][1]** for the codes and names; **[P][35]** for Sony's words, from
the ILCE-7M2's guide, and the DSC-RX100M3's for its four scenes more.
"Files" counts every Sony file that holds the code, 190 / 5,135
**[F]**. That code 6 is the guides' Intelligent Auto, 3 their Sports
Action, 11 their Night Portrait, 33 their Gourmet and 35 their
Hand-held Twilight is my reading of the names [I]. The files with 6
hold 0xB052, IntelligentAuto, on; those with 5 and 11 hold it off. The
guides name a Sunset scene too, which has no code in the list.

**Temperatures and the battery.** The documentation names no unit; the
values' range says degrees Celsius.

- **The ambient temperature**, 0x9402 byte 4, signed. The record also
  holds the focus mode, at byte 22 under a high bit that is not part
  of it, and the plain tag 0x201B repeats it. The two agree on 163 /
  5,135 files. They differ on 16 public files, of the DSC compacts and
  the SLT-A58, A99V, ILCA-68 and 77M2. A 0 is no value: on my ILCE-7M2
  it falls from 25 to 0 between neighboring files.

  Measured again on 2026-11-30 by body, raw-files reads it on 54
  bodies. On each, the two focus modes agree on every measured file,
  on one at least at a mode other than 0: a zero equal to a zero
  singles out no place. The record's second byte is 1 on every such
  file. Each body writes one first byte, as stored, on every file that
  holds a record:

  | First byte | Bodies |
  |---|---|
  | 0x20 | ILCE-6000, 6001 |
  | 0x24 | ILCE-7M5 |
  | 0x28 | ILCE-9 |
  | 0x30 | ILCE-7, 7R |
  | 0x39 | ILCE-6700, 7CM2, ZV-E1 |
  | 0x4c | ILME-FX2 |
  | 0x51 | ILCE-7C, ZV-1, ZV-1M2, ZV-E10 |
  | 0x5c | ILCE-7RM5, ILME-FX30 |
  | 0x5d | ILCE-1 |
  | 0x6a | ILCE-7M4 |
  | 0x6c | DSC-RX100M5A, RX100M6, ILCE-7M3, 7RM3, 7RM3A |
  | 0x70 | ILCE-3000, NEX-3N, 5R, 5T, 6 |
  | 0x87 | DSC-RX1RM3 |
  | 0x88 | ILCE-5000 |
  | 0x92 | ILCE-6500 |
  | 0x95 | DSC-RX0M2, RX100M7, RX100M7A, ILCE-6100, 6400, 6400A, 6600, 7RM4, 7RM4A, 9M2 |
  | 0xa0 | DSC-HX95, HX99 |
  | 0xbb | ILCE-6300, 7RM2 |
  | 0xc5 | ILCE-1M2, ZV-E10M2 |
  | 0xd3 | ILCE-7SM3, ILME-FX3 |
  | 0xd7 | ILCE-5100, 7M2, QX1, UMC-R10C |
  | 0xec | DSC-RX10M4 |

  A file gives its temperature where its record starts with its body's
  byte, holds 1 as its second byte, and holds the file's own focus
  mode. No firmware is named: the first byte stands in for it
  ([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
  A record enciphered twice shows another first byte, and gives none.
  In manual focus both modes are 0, which the cipher leaves as it is,
  so the first byte alone tells such a record.

  On those bodies, public / mine:
  - 128 / 1,881 files give a temperature, from 10 to 40 degrees, on 52
    of the bodies;
  - 4 / 3,254 hold 0: two ILCE-7M2 files, the ILME-FX3's and the
    ILME-FX30's, and mine. Each of mine is in manual focus, in a record
    whose third byte is 0 where the others hold 0xFF;
  - 7 / 0 hold a record of zeros, all of the ILCE-7RM2.

  The other bodies give none:
  - the 14 whose focus modes differ: the DSC-RX0, RX1, RX10, RX10M2,
    RX10M3, RX100M2, RX100M3, RX100M4, RX100M5 and RX1RM2, the ILCA-68
    and 77M2, and the SLT-A58 and A99V;
  - the 9 that record no 0x201B: the DSC-RX100, the NEX-5N, 7 and F3,
    the Lunar, and the SLT-A37, A57, A65V and A77V;
  - the 6 whose 23 files are all in manual focus: the DSC-RX1R, the
    ILCE-3500, 7CR, 7S, 7SM2 and 9M3. Of them, the ILCE-7CR's 9 files
    hold 25 and the ILCE-9M3's 9 hold 27 to 29;
  - the ILCA-99M2, whose one file agrees on the focus mode. Its second
    byte is 0x42, and its byte 4 holds −116, no temperature.
- **The camera's temperature**, 0x9403 byte 5, signed. Read on the
  ILCE-7M2, whose files run from 14 to 42 and never move by more than 2
  within a minute. A single field gives no layout to check, and no
  plain tag repeats it. The record's first byte, as stored, is 0x1B on
  every ILCE-7M2 file: the 5,135 of mine, of firmware 4.01, and the 3
  public ones, of 1.21 and 2.00, which hold 13 to 26. raw-files reads
  the temperature where the record starts with that byte, on any
  firmware (ADR025). The other 83 public bodies that write 0x9403 give
  none, 185 / 0 files: on the ILCE-7C and 9M2 the byte holds -125 and
  -121.
- **The battery level**, 0x9406 byte 7. Read on the ILCE-7M2, as
  recorded. It falls 608 times and rises 39 times, at battery changes.
  It never moves by more than 1 within a minute. It reaches 108, so it
  behaves as a percentage but is not bounded by 100. It is 0 on 16 of
  my files, the 8 pictures of one session, each an ARW and its JPEG.
  The picture before them, three weeks earlier, holds 19, so the 0
  reads as a battery run down, and raw-files gives it.
  The record's first byte, as stored, is 0x08 on every ILCE-7M2 file:
  the 5,135 of mine, of firmware 4.01, and the 3 public ones, of 1.21
  and 2.00, which hold 46 to 94. raw-files reads the level where the
  record starts with that byte, on any firmware (ADR025).
- **Not read**:
  - the battery temperature, byte 5: 69 to 114 on my files, in no unit
    the camera's temperature fits;
  - the grip's two levels, bytes 6 and 8: 0 on every file;
  - every other body's battery level, 153 / 0 files of 60 bodies. Byte
    7 is 0 on all nine bodies whose block starts with 4. The
    documentation does not say which bodies take its second layout.

**0x940C, the lens's firmware.** 0x940C's layout is checked by its lens
number, byte 9, against 0x9050's and 0x9405's. It agrees on every file
with an E-mount lens on 30 public bodies, and on my ILCE-7M2's 1,881.
My other 3,254 files hold no lens number, behind a manual lens.
On those bodies bytes 20 and 21 are read as two numbers, from the
little-endian value, the high byte first: 3.00 on my lens. Which byte
is the major number is not documented. [I] raw-files reads the firmware
file by file, where it reads the lens's number (above); a value of 0
gives none.

**0x940E, the AF micro adjustment.** It is documented at byte 80 on the
SLT bodies and 381 on the ILCA bodies. No plain tag of theirs holds it,
so no file can check it, and it is not read. Counted on 2026-11-30, 9
public files of those bodies hold the record, one each of the SLT-A37,
A57, A58, A65V, A77V and A99V and the ILCA-68, 77M2 and 99M2, and none of
mine.

## 5. SR2Private and the SR2SubIFD

The decoding parameters of most Sony raws (white balance, black and white
level, a color matrix) live in an encrypted IFD reached from IFD0.
[S][2][10][15][16]

**Path.**

1. IFD0 tag 0xC634 (DNGPrivateData, which Sony reuses) holds a 4-byte
   absolute file offset. Every ARW, SR2 and ARQ sample writes it as type
   BYTE, count 4. [F] Read the four bytes as a u32 in the file's order.
   Adobe Camera Raw 5.3 and Apple Preview 10.5.8 were reported to
   misbehave when it has another type. [S][4] A parser that insists on
   type LONG loses SR2Private.
2. At that offset is the **SR2Private** IFD, an ordinary TIFF IFD with
   absolute offsets. On the A100 there is no SR2Private IFD: 0xC634 points
   straight at a Minolta MRW block ([section 10](#10-a100-sr2-and-srf)).
   [S][2][F]
3. SR2Private tags: [S][2]
   - 0x7200 SR2SubIFDOffset: absolute offset of the encrypted block.
     Every sample has one value. [F]
   - 0x7201 SR2SubIFDLength: its length in bytes;
   - 0x7202: not named by ExifTool; one SHORT, 0 in every ARW sample, absent
     from the R1 [F];
   - 0x7220: not named by ExifTool; one SHORT, 1 in every sample, the R1
     included [F];
   - 0x7221 SR2SubIFDKey: 4 bytes, read as a u32;
   - 0x7240 IDC_IFD and 0x7241 IDC2_IFD: Sony Image Data Converter edits;
     0x7241 is zero in every sample (one LONG, or ten LONGs on the NEX-5,
     SLT-A55 and A900, files 1457, 964, 5858) [F];
   - 0x7242: not named by ExifTool; ten SHORTs of 0, only on those three
     files [F];
   - 0x7250 MRWInfo in ExifTool, which decodes it as a Minolta MRW block when
     its first four bytes are not all zero [S]. It is in the SR2Private IFD of
     every ARW sample from the A200 to the ILCE-7M5. On the A200, A390,
     A700 and A900 (2271, 2497, 2521, 5858) it is 5120 SHORTs holding an MRW block
     that starts `00 4D 52 49` (`\0MRI`); on the NEX-5 and SLT-A55 (1457, 964)
     the same 5120 SHORTs are all zero; from the RX100 and A99 (5811, 3751) on
     it is 18,432 SHORTs of data of unknown meaning (in file 1542, at 110,984,
     starting `5C C6 B4 C1`). [F] The A100 has no SR2Private IFD at all
     ([section 10](#10-a100-sr2-and-srf));
   - 0x7251: not named by ExifTool; one SHORT, 0 in every sample except the
     Lunar (file 4051), where it is 65535 [F].
4. Read SR2SubIFDLength bytes at SR2SubIFDOffset, decrypt them with the key
   ([section 6](#6-the-sr2-keystream)), and parse the result as a TIFF IFD
   whose first entry count is at the start of the buffer and **whose value
   offsets are still absolute file offsets**. Rebase each by a checked
   subtraction of SR2SubIFDOffset, and skip entries that point outside the
   block. [S][2][14][15]

**Measured facts.** [F]

- The key 0x7221 is type UNDEFINED, count 4. Its bytes are `11 22 33 44`
  (0x44332211 read little-endian) on **every ARW** sampled, from the A200
  (2008) to the ILCE-7M5 (2025). Only the R1's SR2 uses another key, bytes
  `63 BE 01 3E` (file 3221).
- SR2SubIFD lengths are 11,932 to 62,112 bytes.
- The SR2SubIFD has no next-IFD pointer on ARW 2.3.x and later: the four
  bytes after the entries are value data (they read as 33,554,944 or
  52,429,600). On older files they are 0.
- The SR2SubIFD is still written by the newest bodies (ILCE-7SM3, ILCE-1,
  ILCE-7M4, ILCE-6700, ILCE-9M3, ILCE-1M2, ILCE-7M5).
- 0x7240 + 6 is a second route to an IFD: on ARW 4.0 and later, six zero
  bytes at the 0x7240 offset are followed by the IFD2 that holds the
  full-size JPEG; on ARW 2.3.x files 0x7240 + 6 is the raw SubIFD; on older
  bodies the offset points at zeros or `FF` bytes. A forum report of the
  same 6-byte gap called it an ExifTool bug. [F][S][21] Do not rely on it.

**Disagreement: the key's byte order.** rawspeed and rawler read 0x7221 as
little-endian whatever the file; ExifTool and dcraw use the file's order.
They differ only for a big-endian file, and every Sony sample is
little-endian. [S][2][14][15][16][F]

**What the decrypted SR2SubIFD contains.** Names from ExifTool [2]; uses
from [9][10][14][15][16]:

| Tag | Name | Count | Notes |
|---|---|---|---|
| 0x7300 | BlackLevel | 4 | R1 only; 514 511 512 513 in file 3221 [F] |
| 0x7302 | WB_GRBGLevelsAuto | 4 | R1; G, R, B, G |
| 0x7303 | WB_GRBGLevels | 4 | R1 as-shot; G, R, B, G; 256 500 385 256 in file 3221 [F] |
| 0x7310 | BlackLevel | 4 | R, G, G, B, at 14-bit scale |
| 0x7312 | WB_RGGBLevelsAuto | 4 | |
| 0x7313 | WB_RGGBLevels | 4 | as shot; R, G, G, B |
| 0x7480 to 0x7486 | WB presets | 4 | R1 (0x7480 is 519 256 371 in file 3221 [F]) |
| 0x74A0 to 0x74A3 | lens apertures and focal lengths | | R1 |
| 0x74C0 | SR2DataIFD | | sub-IFDs, each repeating 0x7313 |
| 0x7800 | ColorMatrix | 9 | "divide by 1024"; rows sum to about 1024 (file 1542) [F] |
| 0x7820 to 0x782D | WB presets | 3 | daylight, cloudy, tungsten and others |
| 0x787F | WhiteLevel | 3 or 1 | 15360 in every sample that has it; count 1 on the A200, A700 and A900, 3 from the NEX-5 on; absent on the R1 [F] |
| 0x797D, 0x7980, 0x7982 | lens correction parameters | | used by no surveyed decoder |

### Plain copies from ARW 2.3.3 on

From ARW 2.3.3 (the ILCE-9, 2017) on, the raw SubIFD also carries 0x7310
BlackLevel and 0x7313 WB_RGGBLevels **in the clear**, with exactly the same
values as the decrypted SR2SubIFD. Seen in the ILCE-9 (1541, 1542), the
DSC-RX100M6 (3012, 3015), the ILCE-7RM3 (3251) and every later sample;
absent on the ILCE-7RM2 (1310, 1311, ARW 2.3.1) and everything older. [F]
The first public report placed the start at ARW 4.0 with an ILCE-7M4 file
(ExifTool issue #195, 2023) [S][18]; the samples move it back to 2.3.3.
Whether 2.3.2 bodies (ILCE-6500, ILCE-7SM2, ILCA-99M2, DSC-RX100M5) write
them is open.

The plain copies do not include 0x787F WhiteLevel; newer raw SubIFDs carry
the DNG WhiteLevel 0xC61D instead, with a different value
([section 7](#7-raw-relevant-tags)). [F]

Decoders differ here: LibRaw handles 0x7310 and 0x7313 in any IFD, and
libopenraw reads them only from the raw SubIFD; rawspeed and rawler read
only the SR2SubIFD, and rawler fails to decode when SR2Private or its white
balance tags are missing. [S][10][15][16][17]

exiv2 does not decode SR2Private or the SR2SubIFD. [S][7][8] A DNG converted
from an ARW can carry the original SR2Private inside Adobe's
DNGPrivateData; that is out of scope for raw-files. [S][10]

## 6. The SR2 keystream

The same generator encrypts the SR2SubIFD, SRF's MakerNote IFDs and SRF
pixel data. ExifTool, LibRaw, dcraw, rawspeed and rawler describe the
same algorithm. [S][2][9][14][15][16]

Inputs: a 32-bit key K and a buffer. Only whole 4-byte words are
encrypted; trailing bytes are left unchanged. [S][2][15]

All arithmetic is on unsigned 32-bit values, wrapping on overflow.

1. **Seed** with a linear congruential step, four times:
   K = K × 48828125 + 1 (mod 2³²), recording the results as w0, w1, w2, w3.
   48828125 is 5¹¹ (0x02E90EDD). [S][2]
2. **Adjust w3:** w3 = (w3 shifted left by 1) OR (the top bit of
   (w0 XOR w2)).
3. **Fill** w4 to w126: w_i = ((w_(i−4) XOR w_(i−2)) shifted left by 1) OR
   ((w_(i−3) XOR w_(i−1)) shifted right by 31).
4. **Run** the lagged XOR recurrence for n = 127, 128, …:
   w_n = w_(n−127) XOR w_(n−63). The k-th keystream word (k = 0, 1, …) is
   w_(127+k).
5. **Apply:** read the k-th data word as a **big-endian** u32, XOR it with
   the k-th keystream word, and write it back big-endian.
6. The cipher is its own inverse.

Each new word depends on words 63 and 127 places back, so a ring of 128
words gives the same keystream as the growing sequence of step 4 (checked
by computation over random keys). [I] SRF pixel data are one continuous
keystream from their first byte. [S][9][14]

**Checked on samples.** With key 0x44332211 the SR2SubIFD of every ARW
from the A200 (2271) to the ILCE-7M5 (8846 to 8850) decrypts to a valid
IFD; with the R1's own key, file 3221 does too. The decrypted values are
plausible: black 512 on most bodies, 800 on the 1-inch RX100 and RX100M6,
4 on the A200; white balance normalized to a green of 1024; 0x787F 15360.
[F]

**Arithmetic hazard.** The seed step overflows 32 bits for almost every
key, so it must wrap. [I] In Rust, use `u32::wrapping_mul` and
`wrapping_add`. [security.md](security.md) has the history.

## 7. Raw-relevant tags

These live in the raw SubIFD (IFD0 tag 0x014A) unless noted. Most are
decoder input for raw sensor data and are documented further in
[raw-data.md](raw-data.md); the crop tags also serve metadata. The last
column is as in [section 2](#2-key-tags).

| Tag | Name | Type | Meaning and measured values | Used for |
|---|---|---|---|---|
| 0x7000 | SonyRawFileType | u16 | ExifTool: 0 uncompressed 14-bit, 1 uncompressed 12-bit, 2 compressed, 3 lossless, 4 lossless 2, 6 compressed 2. **The samples do not match** (below) | metadata, raw data |
| 0x7010 | SonyToneCurve | u16[4] | four knots of the cRAW decompression curve | raw data |
| 0x7031 to 0x7037 | lens corrections | i16; the parameters i16[17], i16[33] and i16[17] | three codes, each followed by its parameters: 0x7031 vignetting (256 off, 257 auto, 272 auto on the later bodies, 511 no parameters), 0x7034 chromatic aberration (0 off, 1 auto, 255 no parameters), 0x7036 distortion (0 off, 1 auto, 17 auto fixed by the lens, 255 no parameters) [S][28]; on 171 public raw files of 71 bodies [F]; they say what a raw developer may apply, not the menu's settings, and wait with raw sensor data ([section 9.11](#911-picture-style-and-processing)) | raw data |
| 0x7038 | SonyRawImageSize | u32[2] | width, height of the usable area of a tile-padded raw | metadata, raw data |
| 0x7310 | BlackLevel | u16[4] | plain copy, ARW 2.3.3 and later | raw data |
| 0x7313 | WB_RGGBLevels | i16[4] | plain copy, ARW 2.3.3 and later | full metadata, raw data |
| 0x74C7 | SonyCropTopLeft | u32[2] | **(left, top)** | metadata, raw data |
| 0x74C8 | SonyCropSize | u32[2] | width, height | metadata, raw data |
| 0xC61D | WhiteLevel (DNG tag) | | ARW 2.3.3 and later | raw data |
| 0xC61F, 0xC620 | DefaultCropOrigin, DefaultCropSize (DNG tags) | | ARW 2.3.3 and later | metadata, raw data |

Sources: the DNG tags' numbers and names [P][31] (Chapter 4, pp. 29 and
31); the rest [2][4][10][15][16][17][18]; measurements [F] as cited
below. The DNG BlackLevel tag (0xC61A) appears in no Sony file of the
raw.pixls.us sweep. [S][24]

**0x7000 does not mean what ExifTool says.** The ILCE-7RM2 12-bit
uncompressed file (1311) says 0 ("uncompressed 14-bit"); every lossless
file (4466, 6929, 6930, 6931, 6736, 7364, 8848; large, medium and small)
says 4, never 3; the A200 file (2271), whose data is an ARW1-coded stream,
says 3; the ILCE-7M5 compressed files (8846 to 8850 except the lossless
8848) say 6. [F] ExifTool's own note limits the tag to ARW 2.0 and later.
[S][4] It follows the layout, not the bit depth. raw-files asks it for one layout
alone, ARW1, which can have any size; [raw-data.md](raw-data.md) gives the
rules.

**0x7010 SonyToneCurve.** It defines the curve from cRAW codes to output
values, which can exceed 16383; see [raw-data.md](raw-data.md). Measured:
8000, 10400, 12900, 14100 in every cRAW file but two, and in every other ARW
before 4.0, uncompressed ones included. The two are the NEX-3's and the
NEX-5's (0, 9824, 11512, 16362; files 348 and 1457). The R1's SR2 has no
0x7010 (file 3221); 0, 0, 0, 0 on ARW 4.0 and later uncompressed (6933),
lossless and ARW 6.0 files. [F] The curve is used only for cRAW; the values
in other files are not decoder input.

**0x7038 SonyRawImageSize** appears from ARW 4.0 (absent in the ILCE-9
files). Lossless raws are padded to whole 512-pixel tiles, and 0x7038 gives
the usable size, which is still larger than the default crop: [F]

| File | Stored size | 0x7038 | DefaultCrop origin, size |
|---|---|---|---|
| 6929 (ILCE-7M4, lossless) | 7168 × 5120 | 7032 × 4688 | (12, 8), 7008 × 4672 |
| 4466 (ILCE-1, lossless) | 8704 × 6144 | 8664 × 5784 | (12, 12), 8640 × 5760 |

LibRaw gives widths of 7028 and 8660 for those two bodies. rawspeed
crops lossless images to 0x7038, while rawler takes it as the active area and
the crop from DefaultCrop. [S][12][15][16][F]

**0x74C7 is (left, top), not (top, left).** LibRaw reads (left, top);
libopenraw reads (top, left), following ExifTool's name. The samples settle
it: in the 1:1 RX100M6 file (3012) SonyCropTopLeft is [924, 12] with a
3648 × 3648 crop of a 5504-wide raw, and 924 = 12 + (5472 − 3648) / 2 is the
centered horizontal offset; the 16:9 file (3015) gives [12, 296], and
296 = 12 + (3648 − 3080) / 2 is the centered vertical offset. [S][10][17][F]

**SonyCrop and DefaultCrop usually agree, but not always.** They are equal on
the ILCE-9, 7SM3, 1, 7M4, 6700, 9M3, 1M2 and 7M5 samples. On the ILCE-7RM3
(3251, and the ARQ 3255) 0x74C7 is (0, 8) while DefaultCropOrigin is (8, 8).
The ILCE-7RM3A, 7RM4 and 7RM4A have a left edge of 0 there too
([raw-data.md](raw-data.md#crop)).
On the RX100M6, SonyCrop holds the aspect-ratio crop and DefaultCrop the
3:2 sensor area. [F] Prefer DefaultCrop for the visible area
([section 9.4](#94-image-dimensions)).

**White level.** Two values coexist: [F]

- 0x787F in the encrypted SR2SubIFD is 15360 in every sample that has it;
- the plain DNG WhiteLevel 0xC61D, present from ARW 2.3.3, is 16383, or
  16380 where BitsPerSample says 12
  ([raw-data.md](raw-data.md#bitspersample-is-not-reliable)). The four ARW
  6.0 compressed files say 16383. It is absent in the YCbCr medium and small raw IFDs
  (6930, 6931, 7364).

Uncompressed samples clip at 0xC61D's value. Where a file has none, they
clip at 16383 or up to 15 below it. None clip at 15360
([raw-data.md](raw-data.md#white-level)). [F]

A forum post calls 16384 a theoretical maximum, with practical white points
of about 15360 to 16300. [S][22]

rawspeed and rawler give 0x787F as the white level; LibRaw gives its own
per-body maximum; libopenraw gives 0xC61D. [S][10][15][16][17]

**Black level.** 0x7310 is 512 on most bodies, 800 on the 1-inch DSC-RX100
and RX100M6 (5811, 3012), and 4 on the A200 (2271). The R1 uses 0x7300
instead (514, 511, 512, 513). [F]

**14-bit scale, and the 12-bit exception.** Black and white levels are
written at 14-bit scale. ExifTool notes "divide by 4" for 0x7310 and
0x787F, and rawspeed and rawler divide them by 4 for 12-bit data.
[S][2][15][16] The samples show that this holds only for some 12-bit
storage: [F]

- 12-bit **packed** data (DSLR-A900, file 5858): 0x7310 says 512 and the
  data minimum is 123, about 512 / 4, so divide by 4. rawspeed does the
  same for ARW1 (the A100 and A200). [S][15]
- 12-bit **uncompressed** data (ILCE-7RM2, file 1311, Compression 1) is
  stored at 14-bit scale: the low two bits are always 0, the maximum is
  16376, and the minimum is about 540. Use 0x7310 unscaled there.

So the bit depth of the stored values, not BitsPerSample alone, decides the
scaling; [raw-data.md](raw-data.md) has the full rule.

**Channel orders.** [S][9][10][14][15][F]

- 0x7310, 0x7313 and 0x7312 are R, G, G, B; 0x7302 and 0x7303 are G, R, B,
  G. Every ARW sample has 0x7313 = [R, 1024, 1024, B] (for example 2516,
  1024, 1024, 1600 in file 1542).
- The CFA pattern is RGGB (CFAPattern 0 1 1 2) on every CFA sample except
  the R1, which is GRBG (1 0 2 1). The ARQ has no CFAPattern.
- For 0x7300, LibRaw gives the black levels in tag order, and rawspeed and
  rawler in CFA order. The two orders agree on RGGB and differ only on the
  R1. [S][I]

## 8. White balance

As-shot multipliers by generation: [S][F]

| Generation | Source | Encrypted | Measured |
|---|---|---|---|
| SRF (DSC-F828, DSC-V3) | SRF2 IFD, tags 0x00D0 to 0x00D2 (R, G, B as u32) | yes | not located (section 10) |
| SR2 (DSC-R1) | SR2SubIFD 0x7303, G R B G | yes | 256 500 385 256 (file 3221) |
| ARW 1.0 (DSLR-A100) | the `WBG` record of the MRW block reached through 0xC634: skip 4 bytes, then four u16 | no | 401, 256, 256, 574 (file 2346) |
| ARW 2.0 to 2.3.1 | SR2SubIFD 0x7313, R G G B | yes | greens 1024 in every sample |
| ARW 2.3.3 and later | plain 0x7313 in the raw SubIFD, identical to the SR2SubIFD copy | no | 2516 1024 1024 1600 (file 1542) |

Sources: [2][9][10][14][15][16][17] and the files cited.

What the decoders do, and where they disagree: [S][9][10][14][15][16][17]

- rawspeed and rawler give 0x7303's white balance on a file that has it,
  and 0x7313's on the others.
- rawler's multipliers are normalized to the first green, with the greens
  averaged.
- libopenraw: the plain 0x7313 only, so it has no white balance before ARW
  2.3.3.
- LibRaw gives 0x7303 or 0x7313 from any IFD; on a file with both, which
  one depends on the order of the IFDs. Every copy of 0x7313 in an ARW
  sample is equal, so the IFD matters only on a file that has both tags.
  [I]
- dcraw reads 0x7313 as G R B G unless both middle values are 1024, and
  then as R G G B. LibRaw reads it as R G G B always. Every ARW sample
  has middle values of 1024, so the projects agree on all of them.
- For the A100, rawspeed's white balance is the `WBG` record's values 0, 1
  and 3, as R, G and B. rawler's is the four u16 at + 12 into the record.

The MakerNote also has 0xB021 ColorTemperature and a white balance mode and
fine-tune; these are settings, not multipliers. [S][2] They are described
in [section 9.7](#97-camera-settings); full metadata reads the
multipliers, and raw decoding uses them.

## 9. Viewer metadata

Everything a viewer needs next to the preview comes from IFD0, the Exif IFD,
the raw SubIFD and, for the location, the GPS IFD
([section 9.9](#99-location)), and from the MakerNote for the focus point
and the camera settings (sections [9.6](#96-focus-point),
[9.7](#97-camera-settings) and [9.10](#910-more-capture-settings)). **No decryption or deciphering is needed** on any sample: Make, Model,
Orientation, dates, 0xB000, 0xB001 and the crop tags are plain in every
file. [F] The focus point is a plain MakerNote tag too
([section 9.6](#96-focus-point)), and so are most of the camera
settings; the shutter used and APS-C mode are only in enciphered blocks
([section 9.7](#97-camera-settings)). IFD0 has no ImageWidth or ImageLength except on the A100 (where
they do not describe IFD0's JPEG) and in SRF files (where IFD0 describes the
raw). [S][24][F] On every Sony sample, the Exif values raw-files reads
lie in the first 44 KB of the file. [F]

### 9.1 Orientation

IFD0 tag 0x0112, Orientation, a u16 with the Exif values 1 to 8.
[P][30] (4.6.5.1.6, p. 33) Treat 0 and values above 8 as 1. [S][4]
IFD1 repeats it, and the R1's raw SubIFD has its own
copy; IFD0 wins. [F] The embedded JPEGs have no APP segments at all, so
they carry no orientation of their own (see
[container-and-previews.md](container-and-previews.md)). [F]

The one rotated sample, an SLT-A99V (file 3751), has 8 in IFD0 and IFD1.
[F] The raw.pixls.us sweep shows rotated files from the DSLR-A450,
SLT-A58, DSC-HX95 and ILCE-6400A too. [S][24]

The MakerNote has its own orientation fields. Ignore all of them: [S][1][2]

- CameraOrientation in the deciphered 0x9400 (values 1, 3, 6 and 8, which
  happen to match Exif), at byte 0x28 in the 9400a layout, 0x24 in 9400b
  and 0x29 in 9400c. [S][2] The rotated A99V sample is 9400a (enciphered
  first byte 0x0A) and reads 8 at 0x28, agreeing with IFD0; the other
  9400a files (5811, 4051) read 1 there, as their IFD0 does. [F]
- Orientation2 in MoreSettings, at byte 0x28 on the A450, A500 and A550
  and 0x2E on the other bodies with that block, in **Sony's codes, where 2
  means rotate 180°**, not Exif's horizontal mirror. ExifTool notes A55
  images where it disagrees with the other orientation tags. [S][2]
- Rotation in older CameraSettings (0, 1, 2, with 1 and 2 swapped in
  ExifTool's notes), and a CameraOrientation bit field in ExtraInfo3 (the
  A450 to A580, SLT-A33, A35 and A55, and NEX-3 and NEX-5 class). The
  A230 to A390 have ExtraInfo2, which has no orientation field. [S][2]

No Sony tag overrides IFD0. [S][I]

### 9.2 Capture date and time zone

| Item | Source | Notes |
|---|---|---|
| Local capture time | Exif 0x9003 DateTimeOriginal | `YYYY:MM:DD HH:MM:SS`, present in every Sony file of the sweep [S][24] |
| Sub-seconds | Exif 0x9291 SubSecTimeOriginal | from some ARW 2.3.5 bodies on; every ARW 4.0 and later sample |
| Offset from UTC | Exif 0x9011 OffsetTimeOriginal, form `+HH:MM` | from ARW 2.3.3 on in the samples |
| Digitized time | Exif 0x9004 DateTimeDigitized, with 0x9292 SubSecTimeDigitized and 0x9012 OffsetTimeDigitized | read as the digitized time, by the capture time's rules; equal to the capture time on every public file that records both [F] |
| Last modification | IFD0 0x0132 DateTime | repeated in IFD1 |

Sources: the seven tags and their forms [P][30] (4.6.5.4.5, p. 43;
4.6.6.6.1 and 4.6.6.6.2, pp. 52 to 53; 4.6.6.6.4 and 4.6.6.6.5, pp. 53
to 54; 4.6.6.6.7 and 4.6.6.6.8, p. 54); the rest [4][F] and as cited.

**OffsetTime\*.** OffsetTime, OffsetTimeOriginal and OffsetTimeDigitized are
present, all three together, in the ILCE-9 (1541, 1542; firmware 1.00,
June 2017; +02:00), the RX100M6 (3012, 3015; +01:00), the ILCE-7RM3 (3251;
−04:00), the ILCE-7SM3 (5418; +08:00), the ILCE-1 (4466; +00:00) and every
later sample. They are absent from the ILCE-7RM2 (firmware 3.30, a file
dated April 2017) and the ILCE-7S (firmware 3.20, July 2017) and every older
sample. [F] So the tags arrive with the ARW 2.3.3 generation, not at a
date: an older body updated later in 2017 still lacks them. An exiv2-dump
sweep of raw.pixls.us reported them as absent on ARW 2.3.3, most ARW 2.3.5
files, the ILCE-1 and the ILCE-7SM3; the bytes of the files show that the
dumps omit them, so that sweep cannot be used for this question.
[S][24][F] Earlier public reports showed them on an ILCE-7RM3 and an
RX10 IV in 2017. [S][20][21] Treat 0x9011 as optional.

**SubSecTime\*.** Absent on the ILCE-9, RX100M6 and ILCE-7RM3 samples and
present from the ILCE-7SM3 (5418) on. [F] The sweep shows all three
SubSecTime tags on some ARW 2.3.5 bodies (ILCE-9M2, ZV-1, ILCE-7C, ZV-E10)
and on every ARW 4.0 and later file. [S][24]

**No MakerNote time zone.** ExifTool decodes no Sony time-zone or daylight
saving field; there is no equivalent of Nikon's WorldTime
(see [the NEF page](../nef/makernote-and-metadata.md)). [S][2] The MakerNote
has copies of the local time (a plain string in 0x3000 ShotInfo, enciphered
ones in 0x2010 and 0x9050); they add nothing. [S][2] An ILCE-7M3 owner
reports DateTimeOriginal one hour off for half the year with in-camera
daylight saving on; the cause is not established. [S][21]

Read DateTime from IFD0 only: editors that change it can leave the IFD1
copy behind. [S][21][F] An unset camera clock yields a blank or
space-filled string; return "none" for the date rather than an error. [I]

### 9.3 Make, model and ModelID

IFD0 tags 0x010F Make and 0x0110 Model. [P][30] (4.6.5.4.2 and
4.6.5.4.3, p. 42) Make bytes as measured [F]; Model padding as
listed in the raw.pixls.us sweep [S][24]:

| Body | Make bytes | Model |
|---|---|---|
| DSLR-A100 (2346) | `SONY` + 11 spaces + NUL (16 bytes) | unpadded |
| DSLR-A200, A700, A900 (2271, 2521, 5858) | `SONY ` + NUL (one trailing space) | unpadded |
| every later Sony sample | `SONY` + NUL | unpadded |
| Hasselblad Lunar (4051) | `HASSELBLAD` + NUL (11 bytes, upper case) | `Lunar` + NUL |

The sweep lists the same single trailing space for the A230, A290, A300,
A330, A350, A380, A390 and A850 [S][24]. The A100 also has an
ImageDescription of `SONY DSC` padded with spaces. [S][24]

So: cut at the first NUL, trim trailing ASCII whitespace, and compare Make
without regard to case. ExifTool reports Make and Model the same way: cut
at the first NUL, with trailing whitespace trimmed. It reads a headerless
Sony MakerNote when Make is an upper-case `HASSELBLAD`, as on the Lunar,
and Model is HV, Stellar, Lusso or Lunar. LibRaw reports Make and Model
with trailing spaces removed. [S][3][4][12][F]

**Model strings.** Product codes such as `DSLR-A700`, `SLT-A99V`, `NEX-5`,
`ILCE-7M4`, `DSC-RX100M6`, `ILME-FX3`, `ZV-E10`, not marketing names. The
prefix gives the class: DSLR-, SLT- and ILCA- are A-mount; NEX-, ILCE- and
ILME- are E-mount; DSC- and ZV-1 have fixed lenses. [S][2][9]
Pre-production firmware writes placeholder Models (`MODEL-NAME`,
`DSLR-A000…`, `SLT-A00…`, `NEX-00…`). [S][9]

**Hasselblad rebadges.** The Lunar (NEX-7), Stellar and Stellar II (RX100,
RX100 II), HV (A99) and Lusso (A7R) keep Make Hasselblad and their own Model.
LibRaw reports the Sony Make and Model that go with the ModelID; ExifTool
and exiv2 report the file's strings. [S][2][13] raw-files should report the
strings as stored and expose ModelID separately, so that callers can
recognize a rebadge or an A850/A900 APS-C file. [I]

### 9.4 Image dimensions

The raw SubIFD's ImageWidth and ImageLength give the stored array, which
includes masked or unused columns and, on lossless files, padding to whole
512-pixel tiles. IFD0's own size, where present, is not the sensor's.
[S][F] Sources for the visible size, in order of preference:

1. **DefaultCropOrigin and DefaultCropSize** (0xC61F, 0xC620, DNG tags
   [P][31] (Chapter 4, p. 31)) in the raw SubIFD, written from ARW 2.3.3
   on (for example (12, 12) and 6000 × 4000 on the ILCE-9, file 1542;
   (32, 20) and 9504 × 6336 in a 9728 × 6656 lossless ILCE-7CR file).
   [F][S][19][24] On medium and small raws they are smaller than the
   stored image (6930: 5120 × 3584 stored, 4608 × 3072 crop; 6931: 3584
   × 2560 stored, 3504 × 2336 crop; the ILCE-9M3's small raw, 7364: 3072
   × 2048 stored, 3008 × 2000 crop). [F] APS-C files have the same 4608
   × 3072 crop inside differently sized stored images: 4736 × 3132 on
   the ILCE-7M4 (6933, 6936), 4640 × 3088 on the ILCE-7M5 (8849, 8850)
   and 5120 × 3584 on its lossless APS-C file (8848). [F]
2. **SonyCropTopLeft and SonyCropSize** (0x74C7, 0x74C8), as (left, top) and
   (width, height). They hold the aspect-ratio crop where one is set, and
   can disagree with DefaultCrop by a few pixels (ILCE-7RM3). [F]
3. **SonyRawImageSize** (0x7038), from ARW 4.0: the usable area of a
   tile-padded raw, still larger than the default crop. [F]
4. **A per-body trim.** dcraw and LibRaw give a visible width set by the
   raw width (for example 24 columns fewer on 6048-wide bodies). Do not
   carry such a table for metadata.
   [S][12][14]

Other size tags, useful as cross-checks: [F]

- **MakerNote 0xB02B FullImageSize**, height first, is present on every ARW
  from the A200 to the ILCE-7M5 (not the A100 or R1); file 1542 gives
  [4000, 6000]. It includes the aspect-ratio crop. 0xB02C PreviewImageSize,
  also height first, equals the IFD0 JPEG's size (3012: [1080, 1088]; 3015:
  [1080, 1920]).
- **Exif PixelXDimension and PixelYDimension** give the raw IFD size on the
  A100 (where they repeat IFD0's claim), A200, A700, A900 and A55; the
  visible size including the aspect crop (equal to FullImageSize) on the
  NEX-5, RX100, A99 and every ILCE; and the preview's 640 × 424 on the R1.
  They are not reliable across generations.

**Aspect-ratio settings** do not change the raw. The 1:1 and 16:9 RX100M6
files (3012, 3015) both store 5504 × 3672 with DefaultCrop 5472 × 3648, the
same as 3:2. The aspect shows only in SonyCrop (3648 × 3648 and
5472 × 3080), FullImageSize, Exif PixelX/YDimension and the IFD0 preview
(1088 × 1080 and 1920 × 1080). [F] The sweep finds the same on the HX99,
HX95, RX0M2, ILCE-7C, ILCE-7RM3A and ZV-E10. [S][24] So a viewer that
wants the image as framed in the camera should apply SonyCrop inside
DefaultCrop when the two differ by more than a border. [I] The focus
point's frame, FocusLocation's, has that framing on these files, and is
the full-size output on the ILCE-7M4's medium and small raws
([section 9.6](#96-focus-point)). [F]

**APS-C (Super 35) mode** on full-frame bodies writes a smaller raw with the
ModelID unchanged: ILCE-7M4 4736 × 3132 (6933, 6936), ILCE-7S 2816 × 1872
(1582), ILCE-1M2 5664 × 3768 (7835). [F] The A850 and A900 instead change
the ModelID ([section 2](#sonymodelid-0xb001)). [S][1] 0x202E Quality is 3
on these APS-C Bayer files, the same value as a medium-size raw. [F] Nothing
in the samples marks APS-C mode except the smaller size. [F]

### 9.5 Lens

- **Exif LensModel (0xA434)** [P][30] (4.6.6.9.6, p. 80) is present from
  the NEX-5 and SLT-A55 (2010) on for interchangeable-lens bodies, and
  reads `----` for a manual lens (file 1582). It is absent on the A100
  to A900, the R1, and the fixed-lens RX100 and RX100M6. [F]
- **MakerNote 0xB027 LensType** is the A-mount lens ID; it is 65535 for
  E-mount lenses. 0xEFxx values mark a Canon EF lens on an adapter, and
  0x49xx to 0x59xx the Sigma MC-11. [S][1][9]
- **MakerNote 0xB02A LensSpec** holds a flags byte, the focal and aperture
  range in BCD, and a second flags byte. [S][1][9]
- E-mount lens IDs (LensType2) live only in enciphered blocks: 0x9050,
  0x940C and 0x9416. [S][16] `Lens::identifier` gives the number where
  the records agree, and else the A-mount number of 0xB027
  ([section 4](#what-the-deciphered-blocks-hold)). raw-files names a
  lens from an E-mount number, and none from an A-mount number
  ([lens names](../lens-names.md)).
- ExifTool's composite LensID combines LensType, LensType2 and LensSpec. Its
  lens table is not something to copy. [S][4]

**The samples overturn LensSpec as a fallback.** [F] On the files of the
set, wherever 0xB02A is not all zeros, Exif LensSpecification (0xA432
[P][30] (4.6.6.9.4, p. 79)) describes the same lens;
every body from the NEX-5 and SLT-A55 on writes it, the fixed-lens RX100
and RX100M6 included, except with the ILCE-7S's manual lens (1582).
LensSpec is all zeros on the A200, A700 and A900 (files 2271, 2521, 5858),
which write no Exif range, on the A-mount lenses of the A55 and A99 (964,
3751), whose Exif range is there, and with that manual lens. And on the
RX100 family LensSpec holds the **35 mm-equivalent** focal
lengths, 28 to 100 mm on the RX100 (5811) and 24 to 200 mm on the RX100M6
(3012, 3015), where Exif gives the real ones (10.4 to 37.1 mm and 9 to
72 mm). The A100 (2346) has no 0xB02A. So for metadata, report the
lens from the Exif tags only: LensModel when present and not `----`, and
the LensSpecification range. FNumber and FocalLength are `0/10` with the
manual lens (1582), which means unknown. [F] ([ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md))

Outside the set, two public files hold a range in LensSpec and none in
Exif: the DSLR-A500's and the A550's, measured on 2 December 2026. [F]
raw-files does not read it.

### 9.6 Focus point

Where the camera focused, which raw-files reports as its focus points so
that a viewer can judge sharpness at that point. raw-files decided what
it reports in
[ADR012](../../architecture-decisions/adr012-focus-points-as-the-camera-records-them.md);
this section is the record behind it. Tag meanings are ExifTool's [S][1];
every value was read on the 36 files of
[test-data.md](test-data.md#files-checked) on 2026-10-19 **[F]**, and the
expected focus point of each file is in
[test-data.md](test-data.md#22-the-focus-point-of-each-file).

**Where a Sony file records focus data.** Every source found, whether
raw-files reads it or not; all are tags of the MakerNote IFD:

| Source | What it holds | Checked files | raw-files |
|---|---|---|---|
| 0x2027 FocusLocation | four SHORTs: the frame's width and height, the center's x and y | every sample from the ILCE-7RM2 (2015) on: ILCE-7RM2, ILCE-9, ILCE-7RM3 (ARW and ARQ), DSC-RX100M6, ILCE-1, ILCE-7SM3, ILCE-6700, ILCE-7M4, ILCE-9M3, ILCE-1M2, ILCE-7M5 **[F]** | read |
| 0x204A FocusLocation2 | the same four values | the ILCE-9M3, ILCE-1M2 and ILCE-7M5, equal to FocusLocation on every one **[F]** | read when FocusLocation gives nothing, absent or of another shape, which no sample is |
| 0x2037 FocusFrameSize | six bytes: the focus area's width and height as two u16, and a third u16 of 257 or 0 **[F]**; "width and height of FocusFrame, centered on FocusLocation" [S][1] | from the ILCE-7SM3 (2020) on: ILCE-7SM3, ILCE-1, ILCE-6700, ILCE-7M4, ILCE-9M3, ILCE-1M2, ILCE-7M5 **[F]** | read |
| 0x201B FocusMode | 0 manual, 2 AF-S, 3 AF-C, 4 AF-A, 6 DMF, 7 AF-D [S][1] | the SLT-A99V, the ILCE-7S and every body with FocusLocation **[F]** | read as the focus mode ([section 9.10](#910-more-capture-settings)); 0 gives no focus point |
| 0x201C AFAreaModeSetting | the AF-area mode the photographer chose, by codes that depend on the body family [S][1] | the same bodies as FocusMode **[F]** | read as a camera setting, given whether or not a point is ([section 9.10](#910-more-capture-settings)) |
| 0x201D FlexibleSpotPosition | the spot chosen in Flexible Spot mode, on a 640 × 480 grid; valid in that mode only [S][1] | the same bodies as FocusMode **[F]** | not read: the spot chosen, not where focus landed, which FocusLocation records on every body that has both |
| 0x201E AFPointSelected, 0x2020 AFPointsUsed | the selected point or zone by number, a mask of the points used [S][1] | the same bodies; the SLT-A99V's mask has one bit set, every other is zero **[F]** | not read: a number needs a table of the body's points |
| 0x2022 FocalPlaneAFPointsUsed | a mask of the on-sensor focus points used [S][1] | the SLT-A99V, ILCE-7S and ILCE-7RM2, all zero **[F]** | not read: a mask, needs the same table |
| 0x0010 CameraInfo | on the A-mount DSLRs and the SLT and NEX bodies, the AF point by number and a status per point, among lens data [S][1] | the SLT-A55V, NEX-5, DSLR-A200, A700 and A900 **[F]**; its values were not decoded | not read: a number only |
| 0x940E AFInfo, enciphered | the AF type, the point in focus and the AF status; ExifTool decodes it for the SLT bodies only [S][1] | the ILCE-7S, SLT-A99V, Hasselblad Lunar and every ILCE sample from the ILCE-7RM2 on; not the RX100M6 **[F]** | not read: enciphered ([section 4](#4-the-makernote-substitution-cipher)) |
| The A100's Minolta block (0xB028) | not looked at | the DSLR-A100 | not read |

What the fields hold:

- **FocusLocation is plain**, a tag of the MakerNote IFD outside every
  enciphered block, read in the file's byte order; every sample is
  little-endian. **[F]**
- **The position is the center of the area.** ExifTool's note on
  FocusFrameSize says the area is centered on FocusLocation. [S][1] Several
  autofocus shots with a recorded area sit at exactly half the frame,
  among them the ILCE-1's `[8640, 5760, 4320, 2880]` with a 1026 × 912
  area in AF-S (file 4466), and the ILCE-6700's `[6192, 4128, 3096, 2064]`
  with 135 × 138 (file 6736). On the ILCE-7RM3 the location agrees with
  FlexibleSpotPosition (320, 173) on its 640 × 480 grid: 320 / 640 = 0.500
  = 3976 / 7952 and 173 / 480 = 0.360 = 1911 / 5304 (file 3251). **[F]**
  The ILCE-7RM2's exact half (file 1310) proves nothing here, since it is
  a manual-focus shot, which always records the center.
- **The frame is the picture as the camera framed it**, in stored
  orientation and at the scale the file records. It is the DefaultCrop's
  6000 × 4000 on the ILCE-9 (files 1541, 1542) and 4608 × 3072 in APS-C
  mode on the ILCE-7M4 (6933, 6936). On the RX100M6's 1:1 file it is
  SonyCrop's 3648 × 3648, not the 5472 × 3648 DefaultCrop that raw-files
  reports as the image size, and the IFD0 preview is 1088 × 1080 (file
  3012); on its 16:9 file SonyCrop's 5472 × 3080 (3015). On the ILCE-7M4's
  medium and small raws it is the full-size 7008 × 4672, while their
  default crops are 4608 × 3072 and 3504 × 2336 (6930, 6931); on the
  ILCE-9M3's small raw it is 3008 × 2000, its default crop (7364).
  **[F]** So the frame is not always the output size, but it always has
  the framing of the previews ([section 9.4](#94-image-dimensions)).
- **A manual-focus shot still records a location**: the frame's exact
  center, with FocusMode 0, on the ILCE-7RM2 (files 1310, 1311, with
  FlexibleSpotPosition (0, 0)) and the ILCE-9M3 (7361, 7364, with
  FocusFrameSize `0, 0, 0`). The ILCE-7S file is a manual-focus shot
  without FocusLocation (1582). **[F]** Nothing else in the plain tags
  says that no autofocus took place.
- **FocusFrameSize's third value** is 257 on the ILCE-7SM3, ILCE-6700,
  ILCE-7M4 and ILCE-7M5, and 0 on the ILCE-1 and ILCE-1M2 (files 4466,
  7835) and on the manual-focus ILCE-9M3 files. **[F]** Its meaning is
  unknown. Area sizes follow the body and mode: 92 × 94 on the
  ILCE-7SM3, 350 × 351 on the ILCE-7M4, 1026 × 912 on the ILCE-1,
  1386 × 998 on the ILCE-1M2. **[F]**
- **No plain tag says whether focus was confirmed.** ExifTool finds an
  AF status only in the enciphered 0x940E block, and only on SLT bodies.
  [S][1]
- **Every focus tag's value lies inside the length the MakerNote
  declares**, on every sample. Only the DSLR-A200, A700 and A900 store
  anything past it: five entries each, 0x2003, whose 256 bytes straddle
  the end, 0xB020, LensSpec (0xB02A), FullImageSize (0xB02B) and
  PreviewImageSize (0xB02C), read on the bytes of files 2271, 2521 and
  5858 on 2026-10-21. None is a focus tag, and raw-files drops them
  unread. **[F]**
- **In a camera JPEG** the frame is the JPEG's own picture. The ILCE-7M3
  JPEG, at the camera's M size, records `[3936, 2624, 1783, 1804]` in
  AF-C (FocusMode 3): an off-center point in a frame of the JPEG's
  3936 × 2624. The ILCE-7RM2 JPEG records `[7952, 5304, 3976, 2652]` in
  AF-S, the exact center; the DSC-RX100M4 JPEG the exact center,
  `[5472, 3648, 2736, 1824]`, with FocusMode 0, manual focus, which gives
  no point; the ILCE-6000 JPEG has FocusMode 4 and no FocusLocation, like
  the bodies before the ILCE-7RM2; the DSLR-A100 JPEG has neither.
  **[F]** The RX100M4 adds a body to those known to write FocusLocation.
  Unlike the ILCE-7M4's medium raw, whose frame stays full size, the
  ILCE-7M3's medium JPEG records the frame at its own size; whether the
  ILCE-7M4 does the same in a JPEG is unchecked. **[F]** A JPEG keeps a
  point only when its frame has the JPEG's aspect ratio
  ([ADR014](../../architecture-decisions/adr014-picture-files-as-formats-of-their-own.md)).

**What the samples cover.** Each kind of shot, the files that show it,
and what raw-files gives; a row without a file is an open question
([section 13](#13-open-questions)):

| Shot | What the file records | CC0 files | raw-files gives |
|---|---|---|---|
| E-mount or RX body from the ILCE-7RM2 on, autofocus | FocusLocation; the area's size from the ILCE-7SM3 on | 1541, 1542, 3251, 4466, 5418, 6736, 6929, 8846, 8847 | the point |
| Aspect ratio 1:1 or 16:9 | FocusLocation in SonyCrop's framing | RX100M6 3012, 3015 | the point; the frame differs from the image size |
| APS-C (Super 35) mode | FocusLocation in the APS-C framing | ILCE-7M4 6933, 6936, ILCE-7M5 8848 to 8850, ILCE-1M2 7835 | the point |
| Medium or small raw | FocusLocation in a full-size frame | ILCE-7M4 6930, 6931 | the point; the frame is larger than the image size |
| Pixel-shift composite (ARQ) | the FocusLocation of its source frame | ILCE-7RM3 3255 | the point |
| Manual focus | FocusMode 0, with the frame's center where FocusLocation exists | ILCE-7RM2 1310, 1311, ILCE-9M3 7361, 7364, ILCE-7S 1582 (no FocusLocation) | none |
| SLT body | a mask of A-mount points, CameraInfo | SLT-A99V 3751, SLT-A55V 964 | none: needs a table of points |
| A-mount DSLR | CameraInfo, or the Minolta block on the A100 | DSLR-A100 2346, A200 2271, A700 2521, A900 5858 | none: needs a table of points |
| NEX or ILCE body before the ILCE-7RM2 | a point number: CameraInfo on the NEX bodies, AFPointSelected on the ILCE-7S | NEX-5 1457; ILCE-7S 1582, a manual-focus shot, which gets none in any case | none: needs a table of points |
| Hasselblad Lunar | only the enciphered block | 4051 | none |
| The RX100 (2012) | no focus tag | DSC-RX100 5811 | none |
| SR2 and SRF files | no focus tag | DSC-R1 3221, DSC-F828 1351 | none |
| An ILCA body (A-mount, from 2014) | unknown | none | unknown |
| FocusLocation2 without FocusLocation | FocusLocation2 | none | the point; unchecked |
| A rotated shot with a focus point | expected: the frame in stored orientation | none (the rotated SLT-A99V file records no FocusLocation) | the point; unchecked |
| A big-endian file | unknown: FocusFrameSize's byte order | none | read in the file's order; unchecked |
| Camera JPEG, autofocus | FocusLocation in the JPEG's framing, at its own size | the ILCE-7M3 (CC0) and ILCE-7RM2 (CC BY) JPEGs from Wikimedia Commons | the point, when its frame has the JPEG's aspect ratio |
| Camera JPEG, manual focus | the frame's center, FocusMode 0 | the DSC-RX100M4 JPEG (CC BY) | none |
| Camera JPEG of a body without FocusLocation | no focus tag raw-files reads | the ILCE-6000 and DSLR-A100 JPEGs (CC BY) | none |

### 9.7 Camera settings

How the photographer set the camera for the shot, which a viewer shows
in its information panel beside the exposure: the white balance, the
exposure program, the metering mode, the flash, the shutter, the image
area, the raw image size and the color space, and with them the focal
length in 35 mm terms and the software that wrote the file. The Exif
tags record most of these on every Sony body. The MakerNote adds the
white balance setting itself, its color temperature and fine-tuning,
and the electronic front curtain setting in plain tags; the shutter the
camera used and whether it shot in APS-C mode are only in enciphered
blocks ([section 4](#4-the-makernote-substitution-cipher)). The focus
mode, the AF-area mode and the other settings of
[section 9.10](#910-more-capture-settings) are there.

Every value below was read on the 36 files of
[test-data.md](test-data.md#files-checked) and on the five Sony JPEGs of
the [JPEG test data](../jpeg/test-data.md#2-the-sample-files) on
2026-10-23, with a bounds-checked script written from these pages
**[F]**; [test-data.md](test-data.md#23-the-camera-settings-of-each-file)
lists which file records which value. The meaning of each MakerNote
code is ExifTool's, read in its published tag documentation [S][1][29];
the meaning of each Exif code is the standard's [P][30].
ExifTool was also run on the same files as an independent reader to
compare with. It reads the same value as the script for every tag both
read, with three exceptions: it prints FullImageSize (0xB02B) width
first, where the file stores the height first
([section 2](#2-key-tags)); it prints nothing for an ExposureMode
(0xB041) of 65535 (the A100's); and on the A100 it finds 0x0115 and
0x0112 in another IFD (below).
Where this section reports a value that ExifTool decodes from a block
the script does not read, enciphered or not, it is tagged **[S]**; none
of ExifTool's code is in raw-files.

**Where a Sony file records each setting.**

| Setting | Standard tag | MakerNote tag | Checked files |
|---|---|---|---|
| Exposure program | Exif 0x8822 ExposureProgram | 0xB041 ExposureMode, not needed for the setting; read as auto ISO's check ([section 4](#what-the-deciphered-blocks-hold)) | Exif on every file |
| Metering mode | Exif 0x9207 MeteringMode | 0x202C MeteringMode2, not needed for the setting | Exif on every file |
| Flash | Exif 0x9209 Flash | 0x2017 FlashAction | Exif on every file; 0x2017 on 26 files, of the SLT-A99V, the ILCE-7S and every later body |
| White balance | Exif 0xA403 WhiteBalance, auto or manual, and 0x9208 LightSource | 0x0115 WhiteBalance | Exif on every file; 0x0115 on every file but the F828's, the R1's and the A100's |
| Color temperature | none | 0xB021 ColorTemperature | every file but the F828's and the R1's; 0 unless the white balance is custom or a chosen color temperature |
| White balance fine-tuning | none | 0x2014 WBShiftAB_GM | 28 files and four JPEGs, every body but the A100, A200, A700, A900, SLT-A55V, NEX-5, F828 and R1; `0, 0` on all |
| Shutter used | none | enciphered only: 0x9050 and 0x9400 | none in plain form |
| Electronic front curtain setting | none | 0x201A ElectronicFrontCurtainShutter | 26 files, of the SLT-A99V, the ILCE-7S and every later body |
| Image area (APS-C mode) | none | enciphered only: 0x9050 and 0x9416 | none in plain form |
| Raw image size | none | 0x202E Quality, its first value | 20 files, of the ILCE-7RM3, the RX100M6 and every later body; APS-C and medium cannot be told apart |
| Color space | Exif 0xA001 ColorSpace and the Interoperability IFD's InteropIndex | none plain on the ARW bodies | Exif on every file |
| Focal length in 35 mm terms | Exif 0xA405 FocalLengthIn35mmFilm | none | every file but the F828's and the R1's |
| Subject distance | Exif 0x9206 SubjectDistance | none read | on no file |
| Software | IFD0 0x0131 Software | none | every file but the F828's and the R1's |

The standard tags: [P][30] (4.6.5.4.4, p. 42; 4.6.6.2.1, p. 47;
4.6.6.7.3, p. 55; 4.6.6.7.19 to 4.6.6.7.21, pp. 60 to 61; 4.6.6.7.37,
p. 69; 4.6.6.7.39, p. 70; 4.6.8.1.1, p. 92)

**Exposure program and metering mode.** Both are Exif tags on every
checked file **[F]**, with Exif's codes. [P][30] (4.6.6.7.3, p. 55;
4.6.6.7.19, p. 60) ExposureProgram is 1 (manual) on ten files, 2
(normal program) on five, 3 (aperture priority) on 20, 6 (action) on
the A200 (file 2271), and 4 (shutter priority) on the A100 JPEG; it is
never 0. MeteringMode is 5 ("Pattern", raw-files'
`MeteringMode::MultiSegment`) on 29 files and the five JPEGs, 2
(center-weighted average) on the NEX-5,
A100 and A700 (files 1457, 2346, 2521) and 3 (spot) on the RX100M6,
A99V and A900 (files 3012, 3015, 3751, 5858) **[F]**. The MakerNote's
ExposureMode (0xB041) and MeteringMode2 (0x202C) agree with them on
every file that has them: ExposureMode 15 "manual" with Exif 1, 7
"aperture-priority AE" with 3, 0 "program AE" or 6 "auto" with 2, and
65535 on the A100; MeteringMode2 256 "multi-segment" with Exif 5, 770
"spot (large)" with 3 [S][1] **[F]**. They add nothing Exif lacks.

**Flash.** Exif's Flash (its bits are described in the
[NEF notes](../nef/makernote-and-metadata.md#87-camera-settings)) is 16
on every checked Sony file: the flash did not fire, and was set not to
**[F]**. The MakerNote's FlashAction (0x2017, 0 "did not fire" [S][1])
is 0 on all 26 files and four JPEGs that have it **[F]**. No sample
shows a fired flash.

**White balance.** The photographer chooses auto white balance, a kind
of light, a color temperature, or a custom value measured from a gray
card, and may shift the result (the fine-tuning below). Exif records
only whether it was auto (0xA403) and, in a tag of its own, the kind of
light (0x9208 LightSource). [P][30] (4.6.6.7.37, p. 69; 4.6.6.7.20, p.
60) The MakerNote's 0x0115 WhiteBalance, one LONG **[F]**, records the
setting, with ExifTool's codes [S][1]: 0 auto, 1 color temperature or
color filter, 16 daylight, 32 cloudy, 48 shade, 64 tungsten, 80 flash,
96 fluorescent, 112 custom, 128 underwater. The checked files hold 0 on
30 files and the ILCE-6000, ILCE-7M3 and ILCE-7RM2 JPEGs, 48 on the
ILCE-7S (file 1582) and the RX100M4 JPEG, and 112 on the ILCE-9M3 (files
7361, 7364) **[F]**. Exif agrees on every file: 0xA403 is 0 with 0x0115
0, and 1 with 48 (LightSource 11, "Shade") and with 112 (LightSource
255, "other light source"), the names Exif gives. [P][30] (4.6.6.7.20,
pp. 60 to 61) Frames shot for these values on my ILCE-7M2 show every
other code under its setting (below).

0xB054, also called WhiteBalance by ExifTool, one SHORT with codes for
auto, custom, daylight, cloudy, the kinds of fluorescent and
incandescent light, flash and underwater, and none for shade [S][1],
is on 28 files and four JPEGs: every body but the A-mount DSLRs, the
NEX-5, the SLT-A55V, the R1 and the F828.
It is 4 ("custom") on the ILCE-9M3 files, and 0 ("auto") on every other
one, the ILCE-7S's and the RX100M4 JPEG's included, whose setting
0x0115 and Exif both give as shade **[F]**. So 0xB054 does not record
the setting on those two files. The A100 writes 0x0115 and 0x0112 not
in its Sony MakerNote but in the Minolta-format IFD that 0xB028 points
to ([section 10](#dslr-a100-arw-10)), where ExifTool reads them as 0
[S]. The F828 and the R1 have no white balance tag in their MakerNote;
Exif gives auto on both **[F]**.

**Color temperature.** 0xB021 ColorTemperature, one LONG, in kelvin
[S][1], is on every file but the F828's and the R1's. It is 5500 on the
ILCE-9M3's two files, whose setting is custom, and 0 on all the others,
under auto and under shade **[F]**: 0 means it was not recorded. On
frames shot for these values (below) it holds the chosen temperature
under a color-temperature setting and the custom white balance's own
under custom, and 0 under every other setting.

**White balance fine-tuning.** 0x2014, which ExifTool calls
WBShiftAB_GM [S][1], is two SLONGs: the shift from amber to blue, then
from green to magenta **[F]**. It is on 28 files and four JPEGs, every
body but the A100, A200, A700, A900, SLT-A55V, NEX-5, F828 and R1, and
`0, 0` on all of them **[F]**. Frames shot with a known shift show that a
positive value is a shift towards amber and towards magenta (below), as
Sony's own Imaging Edge Desktop names it on them, the opposite of
Nikon's signs
([NEF notes](../nef/makernote-and-metadata.md#87-camera-settings)).
0xB022, which ExifTool calls ColorCompensationFilter, repeats the
second value on those frames. 0x0112, which ExifTool calls
WhiteBalanceFineTune and documents as unsigned [S][1], is one LONG on
every file but the F828's, the R1's and the A100's, and 0 on all of
them **[F]**; despite its name it is not the fine-tuning, but the kind
of fluorescent lamp (below).

**Shutter.** Which shutter took the picture: the mechanical one, the
electronic front curtain (an electronic start of the exposure and a
mechanical end), or a fully electronic, silent one. No plain tag
records it. 0x201A ElectronicFrontCurtainShutter, one LONG, 0 "off" and
1 "on" [S][1], is on 26 files, of the SLT-A99V, the ILCE-7S and every
later body, and on four JPEGs
**[F]**:

| 0x201A | Files |
|---|---|
| 1 | the ILCE-7RM2, ILCE-9, ILCE-7RM3 (ARW and ARQ), SLT-A99V, ILCE-6700, ILCE-7M4 and ILCE-7M5 (files 1310, 1311, 1541, 1542, 3251, 3255, 3751, 6736, 6929 to 6931, 6933, 6936, 8846 to 8850) and the ILCE-6000, ILCE-7M3 and ILCE-7RM2 JPEGs |
| 0 | the ILCE-7S, RX100M6, ILCE-1, ILCE-7SM3, ILCE-9M3 and ILCE-1M2 (files 1582, 3012, 3015, 4466, 5418, 7361, 7364, 7835) and the RX100M4 JPEG |

It is the menu setting, not the shutter used. ExifTool decodes from the
enciphered 0x9050 block (its Tag9050a, b and c tables, "Shutter": three
numbers, `0 0 0` for a silent, electronic release) whether the release
was electronic, on 18 files **[S]**. On four of them 0x201A contradicts
it: the ILCE-1 and ILCE-7SM3 (files 4466, 5418) have the setting off and
released electronically, and the ILCE-7RM3's pixel-shift ARW and its ARQ
(files 3251, 3255) have it on and released electronically. The other 14
have non-zero numbers, a release with the mechanical shutter or the
front curtain, which the numbers do not tell apart [I]. raw-files tells
the two apart by the setting, as the enciphered 0x9400's shutter type
does on every file measured
([section 4](#what-the-deciphered-blocks-hold)). On the RX100M6 and the
RX100M4 JPEG ExifTool decodes a ShutterType of 23, "mechanical", from the
enciphered 0x9400 block (its Tag9400c table) **[S]**. On the A-mount
DSLRs, the NEX-5, the SLT-A55V, the RX100, the Lunar, the R1 and the
F828, nothing records the shutter or its setting in plain form.

**Image area (APS-C mode).** A full-frame body can record only the
center of its sensor, the APS-C or Super 35 mm area. Nothing plain marks
it except the smaller raw size ([section 9.4](#94-image-dimensions)).
ExifTool decodes an APS-CSizeCapture flag from the enciphered 0x9050
block (Tag9050a and b) and the enciphered 0x9416 block **[S]**: "on" on
the ILCE-7M4's, ILCE-1M2's and ILCE-7M5's APS-C files (6933, 6936, 7835,
8848 to 8850) and the ILCE-7M3 JPEG, whose 3936 × 2624 picture is that
body's APS-C size and its M size alike; "off" on the other files it
decodes, but also on the ILCE-7S's APS-C file (1582), whose 2816 × 1872
raw is its APS-C crop. So the enciphered flag, as ExifTool reads it,
fails on one of the seven APS-C files. raw-files reads it as the menu
setting, never as the image area, and only on the bodies of
[section 4](#what-the-deciphered-blocks-hold).

**Raw image size.** 0x202E Quality, two SHORTs, gives the kind of raw
in its first value (1 RAW, 2 S-size RAW, 3 M-size RAW, 4 compressed RAW,
5 compressed HQ RAW) and the JPEG quality written beside it in its
second [S][1]. It is on 20 files, of the ILCE-7RM3, the RX100M6 and
every later body, and on the
ILCE-7M3 JPEG **[F]**:

| 0x202E | Files |
|---|---|
| 1, 0 | the ILCE-7RM3 (ARW and ARQ), ILCE-1, ILCE-6700, ILCE-9M3 and the ILCE-7M5's lossless APS-C file (3251, 3255, 4466, 6736, 7361, 8848) |
| 1, 2 or 1, 3 | the RX100M6, the ILCE-7M4's large raw and the ILCE-7SM3 (3012, 3015, 6929, 5418) |
| 2, 0 or 2, 2 | the small raws of the ILCE-9M3 and ILCE-7M4 (7364, 6931) |
| 3, 2 | the ILCE-7M4's medium raw (6930), and the APS-C files of the ILCE-7M4 and ILCE-1M2 (6933, 6936, 7835) |
| 4, 0 and 5, 0 | the ILCE-7M5's compressed and compressed HQ files, full frame and APS-C alike (8847, 8850 and 8846, 8849) |
| 0, 3 | the ILCE-7M3 JPEG, written without a raw |

So 3 means a medium raw on one body and an APS-C raw on two, and on the
ILCE-7M5 the first value gives the compression whatever the size: the
tag does not tell large, medium and small apart in general **[F]**. The
older 0x0102 Quality (0 RAW, 6 RAW + JPEG, 7 compressed RAW [S][1])
gives no size at all.

**Color space.** The color space the camera was set to for its JPEG
output. Exif ColorSpace (0xA001) is 1 (sRGB) on 33 files and the five
JPEGs, and 65535 ("Uncalibrated") on the A100, R1 and A900 (files 2346,
3221, 5858) **[F]**; Exif defines 1 as sRGB and 0xFFFF as uncalibrated.
[P][30] (4.6.6.2.1, p. 47) The Interoperability IFD's InteropIndex
(0x0001) then names the DCF rule the file follows: `R98` marks a DCF
basic file and `R03` a DCF option file [P][30] (4.6.8.1.1, p. 92). A
basic file is in sRGB [P][32] (2.1, p. 6); an option file is in Adobe
RGB in ExifTool's documentation [S][28]. It is `R98` on every file with
ColorSpace 1 but the F828's, which has none, `R03` on the R1 and the
A900, and empty on the A100 **[F]**. So the A100's color space is not
named in the standard tags, although its Minolta block, as ExifTool
reads it, says Adobe RGB **[S]**; on the A900 the plain CameraSettings
block (0x0114) says Adobe RGB too, agreeing with `R03` **[S]**.

**Focal length in 35 mm terms.** Exif 0xA405 FocalLengthIn35mmFilm is
in millimeters, and 0 means unknown. [P][30] (4.6.6.7.39, p. 70) It is
on every file but the F828's and the R1's, and is 0 on the ILCE-7S
with its manual lens (file 1582) **[F]**.

**Subject distance.** Exif 0x9206 SubjectDistance is one RATIONAL in
meters: a numerator of 0xFFFFFFFF means infinity, and one of 0 a
distance not known. [P][30] (4.6.6.7.18, p. 60) raw-files reads it by
that text, checked on files built in its tests: no Sony file measured
records it **[F]**.

**Software and firmware.** IFD0's Software is on every file but the
F828's and the R1's, and holds the body's own name and its firmware
version **[F]**: `ILCE-7M4 v2.00`, `SLT-A55V v1.10`, `DSLR-A700 v04`,
`NEX-5 Ver.05`, and `Lunar v1.02` on the Hasselblad Lunar. No checked
file carries an editor's name. The MakerNote holds no firmware version
in a plain tag.

**MakerNote values past the declared length.** On the A200, A390, A700 and
A900 (files 2271, 2497, 2521, 5858) the values of five MakerNote tags run past
the MakerNote's declared length: 0x2003 straddles its end, and 0xB020,
0xB02A, 0xB02B and 0xB02C lie wholly past it, ending 18 to 62 bytes
after it **[F]**. A reader that reads only values inside the MakerNote
drops them. None of them is a setting: every settings tag of those
files lies inside **[F]**.

**On my own files.** 3,161 ARW files and 1,972 camera JPEGs of my own
ILCE-7M2, read the same way on 2026-10-24 and given as counts only
([test-data.md](test-data.md#23-the-camera-settings-of-each-file)),
agree with the samples **[F]**: auto white balance on every one, with
0x0115, 0xB054, 0xB021 and 0x0112 all 0; 0x201A 1 on every one; no
0x202C and no 0x202E; Software `ILCE-7M2 v4.01`; on every ARW file
ColorSpace 1 with `R98`. The focal length in 35 mm terms is 0 on 1,627 of the ARW files
and 1,625 of the JPEGs, presumably shots with manual lenses, as on the
ILCE-7S sample [I]. Every MakerNote value lies inside the MakerNote.

**Shots made for these values.** To see what each tag holds under each
setting, I shot 32 frames of one scene with the ILCE-7M2 on
2026-10-25, one or more per setting, 30 of them as an ARW file and a
JPEG, and six more later that day for the custom white balance's
color temperature, all as an ARW file and a JPEG, and read them the
same way
([test-data.md](test-data.md#23-the-camera-settings-of-each-file))
**[F]**:

- **White balance:** 0x0115 is 0 under auto, 16 under daylight, 32
  under cloudy, 48 under shade, 64 under tungsten, 96 under each of the
  four fluorescent lamps, 80 under flash, 128 under underwater, 1 under
  a chosen color temperature and 112 under custom. Exif agrees, with
  WhiteBalance 1 and LightSource 1, 10, 11, 3, 15 to 12, 4, 0 and 255,
  except under underwater, where its WhiteBalance is 0, auto. 0xB054 is
  5, 6, 14, 7 to 11, 15, 19 and 4 under daylight, cloudy, tungsten, the
  fluorescent lamps, flash, underwater and custom, and 0 under auto,
  shade and a color temperature.
- **0x0112 is the fluorescent lamp:** -1 (stored as the LONG
  4294967295), 0, 1 and 2 under the four lamps whose Exif LightSource
  is 15 (white), 14 (cool white), 13 (day white) and 12 (daylight
  fluorescent), and 0 under every other setting and on the frames with
  a fine-tuning. Sony's Imaging Edge Desktop, run on the frames as a
  reader to compare with, shows it in brackets after the setting:
  "Fluorescent (+1)" where 0x0112 is 1, "(0)" on every other frame
  read with it.
- **Color temperature:** 0xB021 is 5500 on the first frame shot under
  a chosen color temperature and 3200 on the later ones. Under custom
  it is the custom white balance's own temperature: 5500 under the
  custom white balance stored in the camera, on the five frames shot
  with it and on one shot hours later, and 6300, the value the camera
  showed, once a new custom white balance was measured. One of the
  frames with the stored custom white balance was shot while the
  color-temperature setting stood at 3200, and holds 5500: the value is
  the custom white balance's own, not that setting's. It is 0 under
  every other setting. The two public custom files hold 5500 too.
- **Fine-tuning:** under custom, 0x2014 is `3, 0` on the frame Imaging
  Edge Desktop shows as "A-B: A3", `0, -3` on the one it shows as "G-M:
  G3" and `0, 3` on the one it shows as "G-M: M3"; `-3, 0` is on the
  fourth. So a positive first value is a shift towards amber, and a
  positive second value one towards magenta. The JPEGs agree: the one
  at `3, 0` is warmer than the frame shot without a shift, at `-3, 0`
  cooler, at `0, -3` greener and at `0, 3` more magenta, the colors
  compared as for the
  [NEF frames](../nef/test-data.md#24-files-checked-for-the-camera-settings).
- **Electronic front curtain setting:** 0x201A is 0 on the two frames
  shot with it off and 1 on all the others.
- **Color space:** set to Adobe RGB, the three frames have Exif
  ColorSpace 65535 with InteropIndex `R03`.

0x0115, 0x0112, 0xB021 and 0x201A are one LONG and 0x2014 two SLONGs on
every frame, as on the public files, and every value lies inside the
MakerNote **[F]**.

### 9.8 Authorship

Who made the picture and what was written about it. Exif records the
artist in IFD0's 0x013B Artist, the copyright notice in 0x8298
Copyright and a description in 0x010E ImageDescription; a comment in
the Exif IFD's 0x9286 UserComment; and, since Exif 3.0, the
photographer, the editor and the title in 0xA437 Photographer, 0xA438
ImageEditor and 0xA436 ImageTitle, beside the camera's owner in 0xA430
CameraOwnerName. Each is of type ASCII or UTF-8, except UserComment,
which is UNDEFINED and starts with 8 bytes naming its characters:
`ASCII` and three NULs, `JIS`, `UNICODE` (UTF-8), or eight NULs for
undefined text, which Exif leaves to the reader's locale. [P][30]
(4.6.4 and Tables 4 and 5, pp. 29 to 30; 4.6.5.4.1, 4.6.5.4.6 and
4.6.5.4.7, pp. 41 to 43; 4.6.6.4.2, p. 49; 4.6.6.9.2 and 4.6.6.9.8 to
4.6.6.9.10, pp. 79 to 81) The
[NEF notes](../nef/makernote-and-metadata.md#88-authorship) give the
same tags as Nikon writes them.

The numbers below and in [section 9.9](#99-location) were taken on 9
November 2026 with a counting program of my own over raw-files' own
view of every entry ([section 14](#14-the-directories-a-file-holds)),
written from Exif 3.1; no other reader was run. They cover the 209 ARW
files of raw.pixls.us (208 Sony, 1 Hasselblad) and, as counts only,
3,217 ARW files of my own, 3,161 of them from my ILCE-7M2. **[F]** In
sections 9.8 and 9.9, **[F]** marks a count over these files rather
than a fact of one named file.

- **Every text is plain ASCII**: of type ASCII, NUL-terminated, with
  no byte above 0x7F and nothing after the NUL. No ARW uses the UTF-8
  type. **[F]**
- **Every file has an ImageDescription in IFD0, nearly always 32
  spaces**, with copies of 32 spaces in IFD1 (on 184 public files and
  every one of mine) and in IFD2 (on 78 public files). Older
  bodies write `SONY DSC` in IFD0 instead, on 23 public files: in 9
  bytes on the DSLR-A200, A230, A290, A300, A330, A350, A380, A390,
  A700, A850 and A900, padded with spaces to 32 on the DSLR-A100,
  A450, A500, A550, A560 and A580, the NEX-3, NEX-5 and NEX-C3, and
  the SLT-A33, A35 and A55V. **[F]**
- **Artist and Copyright are there only when the artist is set**, on
  43 public files and none of mine, each in IFD0 with a copy in IFD1,
  and each exactly as long as its text and NUL: Artist text on all 43
  (9 to 31 bytes), Copyright text on 25 and a lone NUL on 18. **[F]**
- **UserComment is 64 bytes, the undefined code and NULs**, on 207 of
  the public files and every one of mine. No ARW has text in it, or
  another code. **[F]**
- **No ARW has CameraOwnerName, Photographer, ImageEditor or
  ImageTitle.** **[F]**

raw-files reads these texts into a value of their own,
`Metadata::authorship`, and the owner with the camera,
`Camera::owner_name`, as
[ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)
decides: IFD0's texts from IFD0 alone, not from the copies in IFD1 and
IFD2; each text cleaned as every text is, from either type where Exif
allows both; the description and the comment without the 255-byte
limit; the comment only under the `ASCII` code. `SONY DSC` is a text
the camera writes by itself, so it gives no description, as the tests
check on the six public samples of those bodies. The photographer, the
editor, the title and the owner are checked on built files only, since
no file here records one; the tests of the public samples check which
texts each file gives, never what they say.

### 9.9 Location

Exif records where the picture was taken in the GPS IFD, which IFD0's
0x8825 points to; the
[NEF notes](../nef/makernote-and-metadata.md#89-location) describe its
tags, with Exif 3.1's sections. Beside the position, Sony writes
GPSStatus (0x0009, `A` when the receiver is measuring and `V` when the
measurement is interrupted), GPSMeasureMode (0x000A, `2` or `3` for a
two- or three-dimensional measurement) and GPSDifferential (0x001E, 0
without differential correction). [P][30] (Table 14, pp. 82 to 83;
4.6.7.1.10 and 4.6.7.1.11, p. 86; 4.6.7.1.31, p. 91)

- **A GPS IFD is on 30 public files and none of mine**; my ILCE-7M2
  writes no GPS pointer. Each GPS IFD is of version 2.3.0.0. **[F]**
- **A body without a fix writes four entries**: the version, the status
  `V`, the datum `WGS-84` and the differential correction 0, on 13
  public files (ILCE-7RM3, ILCE-7RM4A, ILCE-1, ILCE-7C, SLT-A99V). They
  record no position. **[F]**
- **A position is on 17 public files** (ILCE-1M2, ILCE-7CM2, ILCA-99M2,
  SLT-A55V, SLT-A77V). Each writes the latitude and longitude as
  degrees, minutes and seconds with three decimals (`d/1, m/1,
  s/1000`), the GPS time with seconds over 1000, the date, the status
  `A`, the measure mode (`2` on 15, `3` on 2), the datum `WGS-84` and
  the differential correction 0. Two add the altitude, with the
  reference 0, the precision, the speed and the track. None writes the
  image direction or the satellites. **[F]**
- **Every GPS entry is of the type and count Exif gives**, every GPS
  IFD sorted by tag with no tag twice, and no entry left out. **[F]**

raw-files gives a location, `Metadata::location`, only where both
references and both coordinates are sound, as
[ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)
decides, with the altitude, the time and the datum beside it; a body
without a fix gives none, though it records a datum. The status, the
measure mode, the differential correction, the precision, the speed
and the track stay in the view of every entry. The tests of the public
samples check which parts of a location each file gives, never where
it lies: the ILCE-1M2 sample gives one with a time and the datum, the
SLT-A55V sample one with an altitude too, and no other sample gives
one.

Every text and GPS value counted lies inside the blocks raw-files'
`open` already reads. **[F]**

### 9.10 More capture settings

More of how the photographer set the camera:

- the focus mode and the AF-area mode;
- stabilization and the exposure fine-tuning;
- the release mode and bracketing, and beside them a picture's place
  in its burst or bracket, which is no setting but the camera's state;
- the flash's source and compensation;
- the raw compression and bit depth, and the JPEG quality;
- the kind of fluorescent lamp.

raw-files reads each from a plain MakerNote tag or a standard tag, as
[ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)
decides. Nothing needs deciphering.

**How it was measured.** On 2026-11-20 a counting program written from
these pages read each tag through raw-files' own raw view
(`CameraFile::entries` and `CameraFile::read_value`) **[F]**. It read:

- the 209 ARW-family files of raw.pixls.us, one of them a Hasselblad
  Lunar; counts of public files are exact;
- the five Sony JPEGs of the
  [JPEG test data](../jpeg/test-data.md#2-the-sample-files);
- my own ILCE-7M2 files. Which values occur comes from every file of
  that body I keep. Counts come from a sample of 16 of them: 6 ARW
  files and 10 JPEGs, one JPEG without a MakerNote.

The meaning of each MakerNote code is ExifTool's, read in its published
tag documentation, retrieved again on 20 November 2026 [S][1]; for
one code, Sony's own manual [P][33]. Its lists of a setting's kinds are
read whole, as the rule below says, and no other table is taken from
it. No reader's
source code was read for this section, and ExifTool and exiv2 were not
run for it. Every value counted lies inside what `open` already reads.
**[F]**

**Three marks.** Each code's meaning carries one of three marks, by the
rule of
[ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md):

- **confirmed**: a frame I shot in a known setting shows the code;
- **observed**: the documentation gives the code, and measured files
  hold it, counted on the public files first; "in my files only" where
  no public file does;
- **documented only**: the documentation gives the code, and no
  measured file holds it.

The documentation gives its codes in lists, each the codes of one tag
at one place: here a tag and a body family. Once a measured file holds
a code of a list where the documentation places it, and no other value
of that file contradicts it, every code of the list is named, those no
file holds among them. A code a file contradicts stays unnamed, and
the rest of its list stands. A code the documentation does not name
stays unnamed, and raw-files gives `None`. A code that is
documented only is checked on files built in the tests alone. Of the
codes below, only the kinds of fluorescent lamp are confirmed by
frames: my ILCE-7M2's white balance frames of 2026-10-25
([test-data.md](test-data.md#23-the-camera-settings-of-each-file)).

**Focus mode.** 0x201B FocusMode, one BYTE, is on 175 public files of
75 bodies [S][1] **[F]**. raw-files gives it as a `FocusMode`:

| 0x201B | ExifTool's word | `FocusMode` | Public files | Mark |
|---|---|---|---|---|
| 0 | Manual | `Manual` | 46 | observed |
| 2 | AF-S | `Single` | 46 | observed |
| 3 | AF-C | `Continuous` | 49 | observed |
| 4 | AF-A | `Automatic` | 31 | observed |
| 6 | DMF | `DirectManual` | 3 (1816, 359, 6813) | observed |
| 7 | AF-D | `Continuous` | 0 | documented only |

- **AF-D is continuous AF.** ExifTool gives only the letters. Sony's
  manual of the SLT-A99 and SLT-A99V lists "AF-D" in its index at the
  page of "Depth Map Assist Continuous AF": "In addition to the
  Continuous AF function, assist areas are displayed to help you to
  continue to focus on subjects." [P][33] (p. 70 and the index) So it
  folds into `Continuous`. No measured file holds it.

- The manual-focus files that record a focus location record the
  frame's exact center ([section 9.6](#96-focus-point)), as manual
  focus would.
- My ILCE-7M2 files hold 0, 2 and 3, never 4 or 6. Of the 15 in the
  sample with a MakerNote, 11 hold 2, two hold 0 and two hold 3.
- Seven older files record a focus mode in 0xB042 and 0xB04E, which
  raw-files will not read. They are the DSC-R1's, the DSLR-A100's and
  five RX files (3221, 2346, 2647, 4050, 2188, 5811, 4731).
- 34 public files have no 0x201B, and their focus mode is `None`:
  - the SRF, the SR2, the DSLR-A100 and the RX100 (5811);
  - the 16 other A-mount DSLRs and the Lunar;
  - six early NEX bodies and seven SLT bodies up to the SLT-A77V.

**AF-area mode.** 0x201C AFAreaModeSetting, one BYTE, is on the same
175 files [S][1] **[F]**. raw-files gives it as a `FocusAreaMode`,
whatever the focus mode, as ADR011 decides. Its codes depend on the
body family, which the Model text gives:

- `SLT-` bodies and `ILCA-` bodies each have a list of their own;
- every other body (NEX, ILCE, ILME, ZV and DSC) takes ExifTool's list
  for "NEX, ILCE and some DSC models".

The ILME and ZV bodies are E-mount bodies under other names, and their
codes all fall in that list [I]. The same code can mean two things
across families. 9 is Spot on an SLT body, and Center with an A-mount
adapter on an E-mount body. So the family is chosen before the code is
named.

| Family | 0x201C | ExifTool's word | `FocusAreaMode` | Public files | Mark |
|---|---|---|---|---|---|
| any | 0 | Wide | `Auto` | 89: 86 E-mount and compact, 2 ILCA, 1 SLT | observed |
| E-mount and compact | 1 | Center | `Single` | 26 | observed |
| E-mount and compact | 3 | Flexible Spot | `Single` | 31 | observed |
| E-mount and compact | 4 | Flexible Spot (LA-EA4) | `Single` | 0 | documented only |
| E-mount and compact | 9 | Center (LA-EA4) | `Single` | 0 | documented only |
| E-mount and compact | 11 | Zone | `Zone` | 8 | observed |
| E-mount and compact | 12 | Expanded Flexible Spot | `Dynamic` | 19 | observed |
| E-mount and compact | 13 | Custom AF Area | `Zone` | 0 | documented only |
| ILCA | 4 | Flexible Spot | `Single` | 1 (1068) | observed |
| ILCA | 8 | Zone | `Zone` | 0 | documented only |
| ILCA | 9 | Center | `Single` | 0 | documented only |
| ILCA | 12 | Expanded Flexible Spot | `Dynamic` | 0 | documented only |
| SLT | 4 | Local | `Single` | 0 | documented only |
| SLT | 8 | Zone | `Zone` | 0 | documented only |
| SLT | 9 | Spot | `Single` | 1 (3751) | observed |

- **Flexible Spot agrees with the file.** On the ILCE-7RM3 (file 3251,
  code 3), FlexibleSpotPosition, which the documentation calls valid
  only in Flexible Spot mode, matches the focus location
  ([section 9.6](#96-focus-point)).
- **Every list is read whole**, since files hold part of each. The
  LA-EA4 codes are the same areas through Sony's A-mount adapter.
- **Spot and Local on the SLT bodies are one point.** The
  documentation's own ILCA list gives Flexible Spot at 4 and Center at
  9, where the SLT list gives Local and Spot; Sony's SLT-A99 manual
  names the four areas Wide, Zone, Spot and Local without saying more
  [P][33] (p. 35). So both fold into `Single` [I].
- **Custom AF Area** folds into `Zone`: an area the photographer sets,
  inside which the camera chooses [I]. The name does not say more, and
  no file holds it.
- **My ILCE-7M2 files** hold 0, 1, 3 and 11. Of the 15 in the sample,
  eight hold 3, three hold 1, two hold 0 and two hold 11.
- 0xB043 AFAreaMode, on the same seven older files as 0xB042, will
  not be read.

**Stabilization.** 0xB026 ImageStabilization is one LONG, 0 off and 1
on [S][1]. It is on 207 public files of 107 bodies, all but the SRF
and the SR2 (files 1351, 3221) **[F]**. It is 1 on 148 and 0 on 59;
the documentation's 4294967295, "n/a", is on none.

- The fixed-lens RX1 bodies, which have no stabilization, record 0 on
  all their files (2647, 4050, 2466, 2467, 8544 to 8548) **[F]**.
- raw-files gives it as a `Stabilization`, on or off, with no mode:
  no plain Sony tag records one. Mark: observed for 0 and 1; the
  documentation's 4294967295, "n/a", gives none.
- It is 1 on every one of my ILCE-7M2 files, and 0 on none.

**Exposure fine-tuning.** 0x202D ExposureStandardAdjustment, one
SRATIONAL [S][1], is on 132 public files of 43 bodies, and is `0/6` on
every one **[F]**. raw-files gives it in EV as recorded, so `0/6`
is zero; a zero denominator gives none.

- The documentation gives only the name and the type. The sixths of a
  stop are the file's own denominator, and no file shows a value other
  than zero, or its sign.
- Mark: observed, for zero alone.
- **The ILCE-7M2 records no 0x202D**: none of my files of that body
  holds it, so its exposure fine-tuning is `None`.

**Release mode and bracketing.** 0xB049 ReleaseMode, one SHORT [S][1],
is on 186 public files of 86 bodies **[F]**. Exif's ExposureMode
(0xA402) gives bracketing too: 2 is "auto bracket". [P][30]
(4.6.6.7.36, p. 69)

| 0xB049 | ExifTool's word | `ReleaseMode` | `Bracketing` | Files | Mark |
|---|---|---|---|---|---|
| 0 | Normal | `Single` | `Off` | 152 public | observed |
| 2 | Continuous | `Continuous` | `Off` | 22 public | observed |
| 5 | Exposure Bracketing | none | none (below) | 10 public | contradicted on 5 of them |
| 6 | White Balance Bracketing | none | `WhiteBalance` | the ILCE-6000 JPEG; my ILCE-7M2 | observed |
| 8 | DRO Bracketing | none | `DynamicRange` | 1 public (1080) | observed |
| 65535 | n/a | none | none | 1 public (2346) | observed |

- **A bracket gives no release mode.** The code does not say whether
  the frames were shot one by one or as a burst.
- **`Single` reads Normal as a single release.** The documentation
  names no self-timer or remote code for 0xB049. Whether a self-timer
  release writes 0 is not known.
- **Self-timer and remote releases do not come from Sony.** ExifTool
  decodes them only from blocks raw-files does not read: the plain
  CameraSettings (0x0114) and the enciphered 0x2010, 0x9050 and 0x9400
  [S][1].
- **5 is not always a bracket.** On the RX100M3 and RX100M6 (files
  2156, 3012 to 3015) Exif's ExposureMode is 2 beside it, and the two
  agree. The ILCE-7RM3's five pixel-shift files (3251 to 3255) hold 5
  too. There 0x202F marks a pixel-shift group and Exif's ExposureMode
  is 1, manual, so 5 is no exposure bracket.
- So 5 stays unnamed until a decision says how to tell the two: a
  code a file contradicts stays unnamed, and the rest of the list
  stands. Where the code gives no bracketing, Exif's ExposureMode 2
  gives `Exposure`, as on the RX100 files. Every code of the list is on
  a file.
- Exif's ExposureMode 2 is on 9 public files: the five above and four
  with no 0xB049. These are the DSLR-A330, A350, SLT-A33 and SLT-A35
  (355, 2053, 2050, 2052).
- My ILCE-7M2 files hold 0, 2, 5, 6 and 8, and Exif's ExposureMode 2
  occurs on them. Of the 15 in the sample, 14 hold 0 and one holds 2.

**The place in a burst or bracket.** 0xB04A SequenceNumber, one SHORT,
is "shot number in continuous burst", with 0 for a single picture and
65535 for n/a [S][1]. It holds a number on 184 public files of 84
bodies. Of the other 24 bodies, one file each, the DSLR-A100 writes
65535, and the other DSLR bodies, the NEX-3, NEX-5 and NEX-C3, the
SLT-A33, A35 and A55V and the DSC-F828 record no 0xB04A. These counts
leave out the Hasselblad Lunar, which holds 0. **[F]** raw-files reads
it as `CameraState::sequence_number`, 0 and 65535 giving none:

- **0 is a picture taken alone.** It comes with 0xB049's 0 on all 151
  public files that hold it and on 4,283 of my ILCE-7M2 files. A
  number above 0 comes with continuous release (2) or a bracket (5,
  6 or 8) on every file **[F]**.
- **It numbers a bracket's frames too.** On my ILCE-7M2 the three
  frames of a DRO bracket (239 brackets) and of a white balance bracket
  (43) hold 1, 2 and 3, though Sony makes them from one exposure.
  Under 0xB049's 5, the ILCE-7RM3's pixel-shift frames hold 1 to 4,
  and the RX100M3's and RX100M6's files 5 and 4 **[F]**.
- **It rises by one along a run.** Over my 3,161 ILCE-7M2 ARW files in
  capture order, it steps from 1 to 2 and from 2 to 3 under 1.5 s
  apart (566 times), and starts again at 1 with the next run (286
  times), never anything else **[F]**.
- **0x9400's byte 18 repeats it.** That byte is SequenceNumber less
  one, 0 for 0, on all 5,135 of my ILCE-7M2 files and every public
  file of the 9400c layout that holds both, and cannot tell a picture
  alone from a burst's first frame, so it is not read
  ([section 4](#what-the-deciphered-blocks-hold)) **[F]**.

**The flash's source.** 0x2017 FlashAction, one LONG, repeats whether
the flash fired, and for two of its codes says which flash it was
[S][1]. Exif's Flash stays the flash's first source
([section 9.7](#97-camera-settings)), and a file without it gives no
flash. The documentation gives one list, read whole, since files hold
part of it:

| 0x2017 | The documentation's name [S][1] | `FlashSource` | Mark | Public files |
|---|---|---|---|---|
| 0 | Did not fire | none | observed | 174 |
| 1 | Flash Fired | none | observed: the ILCE-3500 (2047) | 1 |
| 2 | External Flash Fired | `External` | documented only | 0 |
| 3 | Wireless Controlled Flash Fired | `External` | documented only | 0 |

**[F]** It is on 175 public files. The 33 without it are of older
bodies: the DSLRs, the NEX bodies, the SLT bodies up to the SLT-A77V,
the first RX100, the DSC-R1 and the DSC-F828. It
agrees with Exif wherever both are: 1 where Exif's Flash is 15, on the
one file whose flash fired, and 0 where it is 16, 24 or 32. Code 1
names no source: the documentation does not say which flash fired.
My files hold 0 on every one that has the tag (149).

**Flash compensation.** 0x0104 FlashExposureComp, one SRATIONAL
[S][1], is on 206 public files of 106 bodies, every one but the SRF,
the SR2 and the DSLR-A100's **[F]**. raw-files gives it in EV as
recorded, beside Exif's Flash bits ([section 9.7](#97-camera-settings)):

| 0x0104 | EV | Files |
|---|---|---|
| `0/10` | 0 | 194 |
| `0/1` | 0 | the ILME-FX30 (6499) |
| `-10/10` | -1 | the DSC-RX1RM3 (8544 to 8548) |
| `-20/10` | -2 | the ILCE-3500, ILCE-9 and SLT-A57 (2047, 1541, 1542, 858) |
| `-7/10` | -0.7 | the NEX-7 and SLT-A99V (360, 3751) |

- The flash fired on the ILCE-3500's file, whose Exif Flash is 15.
- 0xB048 FlashLevel, one SSHORT, gives the same in thirds of a stop
  [S][1]. It is on 186 files, and is -3, -6 and -2 where 0x0104 is -1,
  -2 and -0.7, and 0 where it is 0 **[F]**.
- So 0x0104 rounds two thirds of a stop to -0.7. FlashLevel is not
  read, since it repeats 0x0104.
- Mark: observed; the two tags agree on every file that has both.
- The DSLR-A100 and the DSC-R1 record FlashLevel (-1 and 0) but no
  0x0104, so their compensation is `None`, as it is for a zero
  denominator, which no file holds.
- It is `0/10` on every one of my ILCE-7M2 files.

**Raw compression and bit depth.** raw-files reads both from the raw
IFD ([section 7](#7-raw-relevant-tags)): Compression and
BitsPerSample. 0x2029 RAWFileType repeats Compression on all 143 files
that have both, and is not read **[F]**:

| Compression | 0x2029 | `RawCompression` | Public files | Mark |
|---|---|---|---|---|
| 1 | 1 | `Uncompressed` | 41: 38 ARW files, the ARQ, the SR2 and the SRF | TIFF 6.0 [P] |
| 7 | 2 | `Lossless` | 38 | observed; lossless JPEG in the data ([raw-data.md](raw-data.md#tiff-compression-values)) |
| 32767 | 0 on the files that have it, all cRAW | one of three, by the layout (below) | 125 | observed |
| 32766 | 3 | `Lossy` | 4 (8846, 8847, 8849, 8850) | observed |

- **32767 holds three layouts**, which the strip's size and SonyRawFileType
  tell apart
  ([raw-data.md](raw-data.md#telling-the-layouts-apart)). raw-files asks in
  the order in which it decodes them **[F]**:

  | Asked | Layout | `RawCompression` | Public files |
  |---|---|---|---|
  | first: SonyRawFileType is 3 | ARW1, any size | `Lossless` | 8, of the DSLR-A200 to A390 |
  | then: one strip, one byte a pixel | cRAW | `Lossy` | 115 |
  | then: one strip, 1.5 bytes a pixel | 12-bit packed | `Uncompressed` | 2, the DSLR-A850 and A900 (356, 5858) |

  Data of any other size gives `None`. No public file has such data.
- **SonyRawFileType comes first** because an ARW1 stream can have any length,
  cRAW's too. ExifTool documents its 3 as lossless [S][4], and the coding of
  the eight files loses nothing
  ([raw-data.md](raw-data.md#arw1-dslr-a100-and-dslr-a200-to-a390)). Its 1 and 2
  repeat what the size says, and are not read here.
- **The DSLR-A100** (2346) records no Compression for its raw data. raw-files
  gives `Lossless` where it finds the data, since the layout is that of the
  DSLR-A200 and has one coding. **[I]**
- 32766 is the ILCE-7M5's "compressed" and "compressed HQ", which
  0x202E tells apart (4 and 5). The body writes lossless data under 7,
  so these two are lossy [I].
- A camera JPEG of a RAW + JPEG pair also carries 0x2029; it holds no
  raw, so it gives no raw compression.
- **Bit depth.** BitsPerSample is 14 on 100 files, 12 on 87 and 8 on
  the DSLR-A700 (2521). The DSLR-A100 (2346) has none for its raw data, and
  its Minolta block says 12
  ([raw-data.md](raw-data.md#the-dslr-a100)). The other 20 files give `None`:
  - the 19 YCbCr medium and small raws hold `15 15 15`, three values;
  - the DSC-F828's SRF (1351) holds `14 14 14`, three values too, in
    IFD0.
- The bit depth is what the file records. It is not always the depth
  of the stored samples ([raw-data.md](raw-data.md#bitspersample-is-not-reliable)).
- My ILCE-7M2 raws are all Compression 1, and hold BitsPerSample 14
  and 12. Of the 6 ARW files in the sample, four hold 14 and two 12.

**JPEG quality.** Three tags give it [S][1] **[F]**:

| Tag | Values the files hold | Documented, on no file | Public files |
|---|---|---|---|
| 0x202E Quality, second value | 0 without a JPEG (76), 2 fine (35), 3 extra fine (13) | 1 standard, 4 light | 124, and the ILCE-7M3 JPEG (3) |
| 0x0102 Quality | in a raw file 0 RAW (116), 6 RAW + JPEG (89), 7 compressed RAW (1); in a JPEG 2 fine, 5 extra fine | 1 super fine, 3 standard, 4 economy, 8 compressed RAW + JPEG, 9 light | 206, and four JPEGs |
| 0xB047 JPEGQuality | 1 fine (7), 65535 "n/a" (32) | 0 standard, 2 extra fine | 39 |

- **0x202E and 0x0102 agree** on every file with both: 0x0102's 0 with
  a second value of 0, and its 6 with 2 or 3. The ILCE-7M3 JPEG has 5,
  extra fine, beside a second value of 3, extra fine.
- **0x0102 gives no step in a raw file.** Nor does it in the JPEG of a
  RAW + JPEG pair, which also says 6, as the RX100M4 and ILCE-6000
  JPEGs do.
  The ILCE-7RM2 JPEG has 2, fine.
- **0xB047 is 65535 on every interchangeable-lens body** that records
  it. It is 1 on the DSC-R1 and six RX files (3221, 2647, 4050, 2188,
  5811, 4731, 2156).
- On the RX1's file (2647) 0x0102 says RAW alone, yet 0xB047 says fine:
  there it is the menu's step, not a JPEG written.

raw-files gives a `JpegQuality` from the first of these that names a
step. Each list is read whole, since files hold part of each:

1. 0x202E's second value: 1 `Standard`, 2 `Fine`, 3 `ExtraFine`,
   4 `Light`; 0, no JPEG written, gives none, and in a raw file the two
   tags below are not read after it.
2. 0x0102 in a JPEG: 1 `SuperFine`, 2 `Fine`, 3 `Standard`, 4 `Economy`,
   5 `ExtraFine`, 9 `Light`.
3. 0xB047, where 0x0102 is absent or does not say RAW alone:
   0 `Standard`, 1 `Fine`, 2 `ExtraFine`.

A raw file of a RAW + JPEG pair so gives the step of the JPEG written
beside it. Mark: observed for 0x202E's 2 and 3, 0x0102's 2 and 5 and
0xB047's 1; documented only for the rest. 0x0102's 1, super fine, and
4, economy, are older compacts' steps, which keep their own names, as
every maker's steps do.

**My ILCE-7M2 records no JPEG quality in a plain tag that the
documentation names.** It writes no 0x202E, 0x0102 is 0 or 6, and
0xB047 is 65535 on every file. Which plain tag, if any, gives it is
not settled, so its JPEG quality is `None`.

**The fluorescent lamp.** raw-files gives the kind of fluorescent
lamp from Exif's LightSource 12 to 16 [P][30] (4.6.6.7.20, pp. 60 to
61) under a manual white balance, WhiteBalance 1, as a part of the
white balance ([section 9.7](#97-camera-settings)). A 0x0115 that names
another mode drops it.

- Sony's 0x0112 gives the same lamp as -1 to 2. It repeats Exif on
  every frame measured, so it is not read.
- My ILCE-7M2's frames under the four lamps (LGS03156 to 03159) hold
  LightSource 15, 14, 13 and 12, with 0x0112 -1, 0, 1 and 2.
- These codes are confirmed by a frame. The lamp the body writes as
  15 is `White`, Exif's word.
- LightSource 16, warm white, is on no Sony file. Exif names it.

### 9.11 Picture style and processing

How the camera made its JPEG from the shot. raw-files reads, as camera
settings
([ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)):

- the picture style, Sony's Creative Style or Creative Look, with its
  contrast, saturation and sharpness;
- Exif's six processing values;
- the D-Range Optimizer and Auto HDR;
- the high ISO, long exposure and multi-frame noise reductions;
- the three lens compensations;
- the scene.

Each setting keeps Sony's own name and kinds. Where Nikon has a setting
for the same thing, one value of the camera settings holds either
maker's
([NEF notes](../nef/makernote-and-metadata.md#811-picture-style-and-processing)).
Nothing needs deciphering.

**How it was measured.** On 2026-11-24 a counting program written from
these pages read each tag through raw-files' own raw view
(`CameraFile::entries` and `CameraFile::read_value`) **[F]**. It read:

- the 209 ARW-family files of raw.pixls.us, one of them a Hasselblad
  Lunar;
- as counts only, every file of my ILCE-7M2 that holds a MakerNote:
  3,217 ARW files and 2,024 camera JPEGs.

Counts read "public / mine". The three marks are those of
[section 9.10](#910-more-capture-settings). So is the rule that names
every code of a documented list once files hold part of it. The
tag numbers and the meaning of each code come from ExifTool's published
tag documentation [S][1][28], read as documentation. No reader's
source was read, and ExifTool and exiv2 were not run. Each setting's
name is Sony's own, from its manual and its Help Guide [P][33][34].
No frame was shot in a known setting for this section, so no code is
confirmed. Every value read lies inside what `open` already reads.
**[F]**

**The Creative Style.** Sony's picture style is a preset of image
processing, whose contrast, saturation and sharpness the photographer
may adjust [P][33] (p. 74). Four MakerNote tags record it [S][1]:

| Tag | Type | Records | Public files |
|---|---|---|---|
| 0xB020 CreativeStyle | ASCII, 16 bytes with the NUL on all but two files | the style's name | 197 |
| 0x2004 Contrast | one SLONG | the contrast | 202 |
| 0x2005 Saturation | one SLONG | the saturation | 202 |
| 0x2006 Sharpness | one SLONG | the sharpness | 202 |

**[F]** All four are on every one of my files. raw-files gives a style
when any of the four gives a value, each part from its own tag. Of the public files, 195 hold all four, seven DSLRs hold the three
numbers alone, and the DSC-R1 and the DSLR-A100 the name alone. Five
hold none: the DSC-F828 and the DSLR-A200, A300, A350 and A700.

**The Creative Look is another setting.** Sony's later bodies have a
Creative Look in the Creative Style's place. It has eight values:
contrast, highlights, shadows, fade, saturation, sharpness, sharpness
range and clarity [P][34]. They write it in the same four tags, and
the five further values in 0x2032 to 0x2036 [S][1]. **[F]**

- **79 public files of 17 bodies hold 0x2032 to 0x2036**, every one
  with all five and with all four of the style's tags. None of mine
  does. The oldest of the 17 is the ILCE-7SM3.
- **The sharpness has another scale.** It is 4 on 78 of the 79 files,
  where Exif's Sharpness says normal. It is 3 on the ZV-1M2's file,
  where Exif says soft. On the public files without the five tags it
  is 0 wherever Exif says normal.
- raw-files reads a file that records any of 0x2032 to 0x2036 as a
  `CreativeLook`, and any other as a `CreativeStyle`. Each gives its
  name, contrast, saturation and sharpness as recorded.
- The five further tags are read for their presence alone. Their
  values are not given
  ([section 14.5](#145-what-the-view-leaves-out)).

| Name in 0xB020 | Creative Style files, public / mine | Creative Look files, public |
|---|---|---|
| `Standard` | 97 / 1,664 | 56 |
| `Vivid` | 4 / 3,573 | 11 |
| `Neutral` | 12 / 0 | 9 |
| `Portrait` | 2 / 0 | 1 |
| `Clear` | 0 / 4 | 0 |
| `BW` | 1 / 0 | 0 |
| `Real`, on the DSC-R1 | 1 / 0 | 0 |
| `None`, on the DSLR-A100 | 1 / 0 | 0 |
| `Off`, on the ILME-FX3 and ILME-FX30 | 0 / 0 | 2 |

**[F]** raw-files gives the name as recorded, cleaned as every text,
`Off` and `None` included, and keeps no list of names. A
Creative Look's name is written out: the bodies whose menu says VV
write `Vivid`.

| Value | Creative Style files, public | Mine | Creative Look files, public |
|---|---|---|---|
| Contrast | -3 to 1; 0 on 113 of 123 | 0 on 5,237, 2 on 4 | 0 on all 79 |
| Saturation | -2 to 2; 0 on 117 of 123 | 0 on 5,217, 1 on 24 | 0 on 70, -3 on 9 |
| Sharpness | -3 to 3; 0 on 107 of 123 | 0 on 5,237, 2 on 4 | 4 on 78, 3 on 1 |

**[F]**

- **Exif agrees on the direction.** 123 public Creative Style files
  hold both. On every one, Exif's Contrast, Saturation and Sharpness
  say normal at 0, soft or low below it, and hard or high above it. On
  my files they agree too.
- **The numbers are the camera's steps**, as recorded. The
  documentation gives the three tags' names and types alone [S][1].
  Sony's manual says the three can be adjusted, without a range
  [P][33] (p. 74).
- 0x2007 Brightness is 0 on all 189 public files that hold it and on
  all of mine. It is not read.
- 0xB029 ColorMode repeats the name as a code on every file with both.
  It is not read.

**The D-Range Optimizer.** The camera analyzes the picture's contrast
area by area, and sets its brightness and gradation from it [P][33]
(p. 75). 0xB025 DynamicRangeOptimizer is one LONG
[S][1], on 207 public files of 107 bodies and on all of mine. Only the
DSC-F828 and the DSC-R1 lack it. raw-files reads it as the
`DRangeOptimizer` of a `DynamicRangeOptimization`:

| Code | The documentation's name [S][1] | Mark | Files, public / mine |
|---|---|---|---|
| 0 | Off | observed | 50 / 499 |
| 1 | Standard | observed | 5 / 0 |
| 2 | Advanced Auto | observed | 1 / 0 |
| 3 | Auto | observed | 149 / 4,742 |
| 8 to 12 | Advanced Lv1 to Advanced Lv5 | documented only | 0 / 0 |
| 16 | Lv1 | observed | 1 / 0 |
| 17 to 19 | Lv2 to Lv4 | documented only | 0 / 0 |
| 20 | Lv5 | observed | 1 / 0 |
| 21 to 23 | Lv6 to Lv8 | documented only | 0 / 0 |

**[F]** The standard and advanced codes are on A-mount DSLRs alone:
the DSLR-A200, A300, A350, A700 and A900 hold 1, and the DSLR-A390
holds 2. 0xB04F repeats the setting as off, standard or plus on 184
public files, and is not read. Sony's manual at hand names the
setting and gives no list of levels [P][33] (p. 75).

**Auto HDR.** The camera shoots three exposures and overlays them into
one image [P][33] (p. 75). 0x200A HDR is one LONG, which the
documentation reads as two 16-bit numbers [S][1]. It is on 184 public
files of 84 bodies and on all of mine, and is 0 on every one. **[F]**
raw-files reads the first number as the `AutoHdr` of a
`HighDynamicRange`:

| First number | The documentation's name [S][1] | Read as | Mark |
|---|---|---|---|
| 0 | Off | off | observed |
| 1 | Auto | on, with no exposure difference: the camera chooses it | documented only |
| 0x10 to 0x1A | 1.0 EV to 6.0 EV, in steps of half an EV | on, with that exposure difference | documented only |

- The second number says whether the camera made the HDR image. It is
  0 for "uncorrected image", 1 for "HDR image (good)", and 2 or 3 for
  two kinds of failure [S][1]. It is not read.
- The first number is the value's first two bytes. Every measured file
  that holds the tag is little-endian, so it is the LONG's low half
  there. **[F]**
- No file shows a value other than 0. Which half holds the setting
  rests on the documentation alone.

**High ISO noise reduction.** 0x2009 HighISONoiseReduction is one SHORT
[S][1], on 203 public files of 103 bodies and on all of mine. raw-files
reads it as a `HighIsoNoiseReduction`, the list of steps that Nikon's
code shares:

| Code | The documentation's name [S][1] | Mark | Raw files, public / mine | My JPEGs |
|---|---|---|---|---|
| 0 | Off | none in a raw file (below); documented only in a JPEG | 154 / 3,217 | 0 |
| 1 | Low | documented only | 0 / 0 | 0 |
| 2 | Normal | observed | 48 / 0 | 2,024 |
| 3 | High | observed | 1 / 0 | 0 |
| 256 | Auto | documented only | 0 / 0 | 0 |
| 65535 | n/a | gives none | 0 / 0 | 0 |

**[F]** Sony's menu offers normal, low and off [P][33] (p. 38).

- **A raw file's 0 does not say the setting.** 2,024 shots of my
  ILCE-7M2 have one ARW file and one JPEG. On every one the ARW file
  holds 0 and the JPEG holds 2. A shot is a file name and a capture
  time that both files share. **[F]**
- **So a raw file's 0 gives `None`**, by the rule on a code that a
  file contradicts. The rest of the list stands, in a raw file as in a
  JPEG.
- **Other raw files hold a step.** The 2 is on eight bodies from 2023
  on and on the DSLR-A230 and A380. The 3 is on the DSLR-A900. Those
  files are RAW alone and RAW with a JPEG alike. **[F]** No shot of
  those bodies with both files was measured, so a raw file's 2 or 3
  rests on the documentation alone.
- **A setting of off reads as none in a raw file.** No measured file
  shows a JPEG with 0.
- 0xB050, a second high ISO tag of the compact bodies, is not
  read ([section 14.5](#145-what-the-view-leaves-out)).

**Long exposure noise reduction.** With the setting on, the camera
subtracts a dark frame on exposures of 1 second or longer [P][33]
(p. 37). 0x2008 LongExposureNoiseReduction is one LONG on 192 public
files and one SLONG on 11 [S][1] **[F]**. The 11 are one file each of
eleven bodies, from the DSLR-A450 to the NEX-C3. It is on all of mine. The documentation names
whole values. Their low half is the setting, and their high half
whether the dark frame was taken:

| Value | The documentation's name [S][1] | Setting | Mark | Files, public / mine |
|---|---|---|---|---|
| 0 | Off | off | observed | 83 / 6 |
| 1 | On (unused) | on | observed | 106 / 5,192 |
| 0x00010001 | On (dark subtracted) | on | observed | 6 / 43 |
| 0xFFFF0000 | Off (65535) | off | observed | 5 / 0 |
| 0xFFFF0001 | On (65535) | on | observed | 3 / 0 |
| 0xFFFFFFFF | n/a | gives none | documented only | 0 / 0 |

**[F]**

- **The files agree with the two halves.** All 49 files with the dark
  frame taken are exposures of 1 s or longer. No file of 1 s or longer
  holds 1, and three public exposures of 1.3 s hold 0. The exposure
  time is Exif's ExposureTime.
- **raw-files reads the low half**, 0 off and 1 on, from a LONG or a
  SLONG. The high half, whether the dark frame was taken, is not read
  ([section 14.5](#145-what-the-view-leaves-out)).
- The 0xFFFF in the high half is on eight A-mount DSLRs, the DSLR-A700
  and A900 among them.

**Multi-frame noise reduction.** The camera combines a burst into one
picture with less noise [P][33] (p. 73). 0x200B
MultiFrameNoiseReduction is one LONG: 0 off, 1 on, 255 "n/a" [S][1].
It is on 184 public files and on all of mine, and is 0 on every one.
**[F]** raw-files reads 0 as off and 1 as on. Off is observed, and on
is documented only. 0x2023, the effect's level, is not read.

**The lens compensations.** Three menu settings, each auto or off:
shading, chromatic aberration and distortion [P][33] (p. 43). Three
MakerNote tags record them, one LONG each [S][1]:

| Code | The documentation's name [S][1] | Mark | 0x2011 shading, public / mine | 0x2012 chromatic aberration | 0x2013 distortion |
|---|---|---|---|---|---|
| 0 | Off | observed | 9 / 0 | 9 / 0 | 71 / 4,459 |
| 2 | Auto | observed | 153 / 5,241 | 153 / 5,241 | 91 / 782 |
| 4294967295 | n/a | gives none | 22 / 0 | 22 / 0 | 22 / 0 |

**[F]** They are on 184 public files of 84 bodies. The 22 files that
say "n/a" are of fixed-lens bodies. raw-files reads:

- 0x2011 as the shading compensation of a `VignettingCorrection`;
- 0x2013 as the distortion compensation of a `DistortionCorrection`;
- 0x2012 as the chromatic aberration compensation of a
  `ChromaticAberrationCorrection`.

The raw SubIFD holds three more codes, with parameters
([section 7](#7-raw-relevant-tags)). They are not the menu settings: on
seven public files the shading setting is auto where the SubIFD says
that it has no parameters. And a JPEG has none of them. So raw-files
reads the MakerNote's three, in a raw file and a JPEG alike.

**The scene.** 0xB023, which the documentation calls SceneMode, is one
LONG [S][1], on 207 public files of 107 bodies and on all of mine.
Sony's mode dial has an Auto Mode and a Scene Selection among its
positions [P][33] (p. 35). raw-files reads the code as the
`SceneSelection` of a `Scene`:

| Code | The documentation's name [S][1] | Sony's word [P][33] (p. 35) | Mark | Files, public / mine |
|---|---|---|---|---|
| 0 | Standard | none | gives none (below) | 194 / 4,865 |
| 1 | Portrait | Portrait | observed | 1 / 0 |
| 5 | Sports | Sports Action | observed | 1 / 0 |
| 6 | Landscape | Landscape | observed | 1 / 0 |
| 8 | Macro | Macro | observed | 1 / 0 |
| 16 | Auto | Intelligent Auto | observed | 5 / 374 |
| 17 | Night View/Portrait | none | observed, in my files only | 0 / 2 |
| 22 | Auto+ | none | observed | 4 / 0 |
| 3, 4, 7 | Night Scene, Sunset, Night Portrait | the same words | documented only | 0 / 0 |
| 19 | Handheld Night Shot | Hand-held Twilight | documented only | 0 / 0 |
| 24 | Superior Auto | Superior Auto | documented only | 0 / 0 |
| 2, 9, 18, 20, 21, 23, 25 to 28, 33 | Text, Super Macro, Sweep Panorama, Anti Motion Blur, Cont. Priority AE, 3D Sweep Panorama, High Sensitivity, Fireworks, Food, Pet, HDR | none | documented only | 0 / 0 |
| 65535 | n/a | none | gives none | 0 / 0 |

**[F]** "Sony's word" is the SLT-A99's menu, for the codes whose
documented name matches it. That code 19 is its Hand-held Twilight,
and code 5 its Sports Action, is my reading of the names [I].

- **0 gives `None`.** On every file that holds 0, Exif's
  ExposureProgram is 1 to 4: manual, program, aperture priority or
  shutter priority. The photographer chose no scene.
- **The auto modes are kinds of the scene.** 16 and 22 come with
  Sony's exposure mode 6, "Auto", in 0xB041, and with IntelligentAuto,
  0xB052, on. Nikon's scene text holds its auto modes the same way.
- **The scenes agree with Exif.** The files with 1, 5 and 6 hold the
  ExposureProgram codes for portrait, action and landscape. Exif's
  SceneCaptureType says portrait beside 1, landscape beside 6 and
  night scene beside 17.
- The list is read whole, since files hold part of it. 0xB041 and
  0xB052 add no mode that 0xB023 lacks on the measured files, so
  neither gives a value of its own. raw-files reads 0xB041 only to
  check auto ISO where 0x9401 records no bounds
  ([section 4](#what-the-deciphered-blocks-hold)).

**Exif's six values.** Each is one SHORT in the Exif IFD, with the
standard's codes [P][30] (4.6.6.7.35, p. 69; 4.6.6.7.40 to 4.6.6.7.44,
pp. 70 to 71). The
[JPEG notes](../jpeg/container-and-metadata.md#4-exif-the-app1-segment)
give the codes. raw-files reads them from Exif alone.

| Tag | Values, public | Values, mine |
|---|---|---|
| 0xA408 Contrast | 0 on 198, 1 on 5, 2 on 5 | 0 on 5,448, 2 on 4 |
| 0xA409 Saturation | 0 on 193, 1 on 10, 2 on 5 | 0 on 5,428, 2 on 24 |
| 0xA40A Sharpness | 0 on 191, 1 on 11, 2 on 6 | 0 on 5,448, 2 on 4 |
| 0xA406 SceneCaptureType | 0 on 207, 1 and 2 on one each | 0 on 5,450, 3 on 2 |
| 0xA401 CustomRendered | 0 on all 209 | 0 on all 5,452 |
| 0xA407 GainControl | on one file, 0 | on none |

**[F]** Mine are the 5,452 files of my ILCE-7M2 that record the tags,
211 JPEGs without a MakerNote among them. The three directions are on
208 public files: the DSC-F828's SRF has none.

**A raw file and its JPEG agree.** 2,024 shots of mine have both
files. Every MakerNote value of this section is the same in the two,
but the high ISO noise reduction. **[F]** The raw SubIFD's codes
are in the raw file alone.

## 10. A100, SR2 and SRF

### DSLR-A100 (ARW 1.0)

- The MakerNote has the `SONY DSC` header, 28 entries at + 12, and a 4-byte
  gap after them (file 2346). It includes 0xB023 SceneMode, 0xB024
  ZoneMatching, 0xB025 DynamicRangeOptimizer and 0xB026
  ImageStabilization, which ExifTool first documented from the A100 but
  does not restrict to it [S][1]; they are present in every later sample
  checked, from the A200 to the ILCE-7M5 [F].
- MakerNote 0xB028 points at a Minolta-format IFD (absolute offset 1612 in
  file 2346; 0 means absent). Its tags 0x0088 and 0x0089 point at the same
  JPEG as IFD0's 0x0201 and 0x0202 (25683 and 42850 in file 2346). The
  Minolta CameraSettingsA100 (0x0114) block is big-endian whatever the file.
  [S][5][F]
- IFD0 0xC634 does not lead to a TIFF IFD: in file 2346 it points at offset
  72606, where a Minolta MRW block starts `00 4D 52 49` (`\0MRI`). The block
  is 8 bytes and 144 of records, and **little-endian**, unlike Minolta's own MRW files
  (the block's fourth byte gives its byte order: `I` here, `M` in MRW
  files); its PRD record gives a sensor of 3880 × 2608 and
  an image of 3872 × 2592, and its `WBG` record (after 4 bytes) 401, 256,
  256, 574. [S][2][26][F] dcraw and
  LibRaw read that block as a Minolta MRW block. [S][10][14]
- IFD0 0x014A is the raw data offset, not a SubIFD (98304 in file 2346),
  except after editing with Sony's Image Data Converter. A valid IFD at
  that offset marks an edited file. [S][2][F] See
  [container-and-previews.md](container-and-previews.md).
- Known bad offsets: some firmware 1.00 thumbnails are 0x10000 too low (file
  2346 is firmware 1.04 and is correct); the IFD0 preview length "may be
  wrong" in ExifTool's words. [S][2][F]

### DSC-R1 (SR2)

- FileFormat 1 0 0 0, SonyModelID 2, a headerless MakerNote with a 4-byte
  gap; no Software tag. [F][S][24]
- The SR2SubIFD uses R1-only tags (0x7300, 0x7302, 0x7303, 0x7480 to 0x7486,
  0x74A0 to 0x74A3), its own key, and has no 0x787F WhiteLevel. [S][2][F]
- The raw strip itself is not encrypted; it is stored as big-endian 16-bit
  words in a little-endian file (see [raw-data.md](raw-data.md)). [S][F]

### DSC-F828 and DSC-V3 (SRF)

SRF needs no decryption for metadata: IFD0 has Make, Model and an Exif
IFD with the dates, and IFD1 holds the preview JPEG. [S][24] The key
chain matters for what the encrypted MakerNote IFDs hold (full
metadata), and for white balance and the raw data (raw sensor data, low
priority). At the level metadata needs:

- The MakerNote is a chain of seven IFDs, SRF0 to SRF6. SRF0 is plain, with
  one entry (tag 0x0003) and a next pointer to SRF1. [S][2][F]
- **Master key.** Read the byte b at MakerNote start + 0x8DDC; the master
  key is the big-endian u32 at MakerNote start + 0x8DDC + 4b. dcraw, LibRaw
  and rawspeed read that byte at file offset 200896. That is MakerNote +
  0x8DDC only when the MakerNote is at 164580, as on the F828. So they
  would misread a file whose MakerNote has moved. [S][2][9][14][15][I]
  In file 1351 the MakerNote is at 164580, b is 109 and the key at 201332
  is 0xABEF9C88. [F]
- **SRF1** decrypts with that key (only up to the key's position is needed)
  to a two-entry IFD: tag 0 SRF2Key and tag 1 DataKey (0x52D6BDBC and
  0x6ACE748A in file 1351), with a next pointer to SRF2. [S][2][F]
- **DataKey** is the u32 at byte 22 of the decrypted SRF1, read
  little-endian: the value field of its second entry. In file 1351, SRF1
  is at 164600. The DataKey decrypts the raw data at 862144
  (F828) or 787392 (V3). [S][9][14][15][F]
- **SRF2 to SRF6** hold the raw data offset and length, lens data and
  white balance (SRF2 to SRF5) and standard Exif (SRF6). ExifTool says SRF2
  to SRF5 are encrypted with SRF2Key from SRF2 to the end of the MakerNote;
  the write-ups read here disagree on whether SRF3 to SRF5 are plain. In
  file 1351 the bytes at SRF1's next pointer (164640) did not parse as an
  IFD, plain or decrypted with any of the three keys, fresh or continued;
  this is open. [S][2][14][I][F]
- LibRaw's SRF parser had an out-of-bounds read (CVE-2020-35535). [S][23]
  See [security.md](security.md).

## 11. Robustness pitfalls

The raw-files rule is that a malformed file gets a result, never a
panic (see
[ADR008](../../architecture-decisions/adr008-lints-and-panics.md)). The
points specific to Sony metadata:

1. **Offsets are absolute and unchecked by the camera's own tools.**
   Bounds-check every offset and length in the MakerNote, SR2Private, the
   SR2SubIFD and the SRF chain against the file; skip bad entries rather
   than abort the IFD. ExifTool reads MakerNotes that have moved
   ([section 1](#1-finding-the-makernote)) [S][3]; do not repair them in a
   first version.
2. **Rebasing the SR2SubIFD.** Its value offsets are absolute; rebase by a
   checked subtraction of SR2SubIFDOffset and skip any entry that points
   before or past the block. Reject a length below 4 after rounding down,
   and cap it (LibRaw: 10,240,000 bytes; the samples use at most 62,112).
   Decrypt only bytes actually present. [S][10][F]
3. **Declared types lie.** 0xC634 is BYTE[4] holding a u32; 0x7221 is
   UNDEFINED[4] holding a u32. Decode by count and bytes. [S][4][10][F]
4. **No next pointers.** The MakerNote and the SR2SubIFD have none on newer
   bodies; the four bytes there are value data. [F]
5. **Unsorted tags.** Do not require ascending order in any Sony IFD. [F]
6. **Zero means absent.** 0xB028 = 0, 0x7240 or 0x7241 = 0, and a 0x2001
   with offset and size 0 (ILCE-5100, 7M2, 7RM2, 7SM2 JPEGs) are "not
   present". [S][2]
7. **Version-dependent layouts.** For enciphered blocks, pick the layout only
   from data that can be checked, require every fixed offset to be inside the
   block, and treat a short or mostly-`FF` block (file 7835: 219 of 256 bytes
   `FF`, including the count offsets) as absent. A wrong layout gives silently
   wrong values. Assemble multi-byte values without shifting by the full bit
   width. [S][9][F]
8. **Garbage from a wrong key.** Decryption never fails; it produces noise.
   Check plausibility (white balance greens near 1024 on ARW, black below
   white, an entry count and types that make sense) and treat failure as
   "value absent". [I][F]
9. **Edited files.** Sony's Image Data Converter adds IDC IFDs and, on the
   A100, turns 0x014A into a SubIFD; ExifTool 9.04 to 9.10 double-enciphered
   blocks; and Sony's IDC utility is reported to corrupt MRWInfo when it
   writes an ARW file. [S][2][26]
10. **Caps.** LibRaw's limits are 256,000 bytes for a MakerNote block,
    1000 entries for an IFD and 0xFFFFF for an SRF length. Apply similar
    caps and a visited-offset set for chained IFDs (the SRF chain, the IFD0
    chain).
    [S][9][10]
11. **Pre-production and rebadged bodies.** Placeholder Models and Hasselblad
    Makes must not break detection ([section 9.3](#93-make-model-and-modelid)).
    [S][9][F]

[security.md](security.md) has the full checklist and the history behind it.

## 12. Recommendation for raw-files

**The metadata raw-files reads needs no decryption, and deciphering
only for the values that
[section 4](#what-the-deciphered-blocks-hold) lists.**

raw-files decided this in
[ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md),
which differs from the list below in three points. It reads Sony's
MakerNote only for the focus point, the camera settings, and the lens's
number and firmware, never for the lens's recorded model or range, so
those come from the Exif tags alone (items 2 and 5): LensSpec adds a
range the Exif tags lack on two public files only, and is the 35 mm
equivalent on the RX100 family ([section 9.5](#95-lens)), and ModelID
waits for a caller who needs it. And the
image size is the DefaultCrop when it lies inside the raw size, else the raw
size, without SonyCrop (item 3). The raw size is the stored one, but for
lossless tiles, where it is 0x7038's
([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
Text is also
trimmed of spaces at both ends, not only trailing ones as in
[section 9.3](#93-make-model-and-modelid), and a value over 255 bytes is taken
for damage.

The focus point is decided in
[ADR012](../../architecture-decisions/adr012-focus-points-as-the-camera-records-them.md),
under which the MakerNote is read after all, for the focus point; the
camera settings below are read from it too. Its IFD is found by bytes
as in
[section 1](#1-finding-the-makernote), only the values inside its
declared length are read, and the tags read are FocusLocation,
FocusLocation2 when FocusLocation gives nothing (absent, or not four
SHORTs), FocusFrameSize and
FocusMode ([section 9.6](#96-focus-point)). Nothing is deciphered for
them, and 0xB000 and 0xB001 stay unread, as does 0xB02A; 0xB027 is
read only for the lens's number. The capture settings of
[section 9.10](#910-more-capture-settings) add 0x0102, 0x0104, 0x2017,
0x202D, 0x202E, 0xB026, 0xB047, 0xB049 and 0xB04A. FocusMode also gives the
focus mode, and 0x201C gives the AF-area mode.

1. **Standard tags:** IFD0 Make, Model and Orientation; Exif
   DateTimeOriginal, SubSecTimeOriginal and OffsetTimeOriginal (the last two
   optional); the raw SubIFD's stored size and its DefaultCrop, SonyCrop and
   0x7038 tags. Every one is plain in every sample. [F]
2. **MakerNote:** detect the layout by bytes
   ([section 1](#1-finding-the-makernote)), then read only 0xB000
   FileFormat, 0xB001 SonyModelID and, for the lens, 0xB027 and 0xB02A.
   Return "absent" rather than an error for a MakerNote that does not parse.
   Expose ModelID alongside Make and Model. [I]
3. **Size policy:** report the stored size, and the visible size from
   DefaultCrop when present and inside the stored size; offer the SonyCrop
   rectangle as the in-camera framing when it lies inside DefaultCrop and
   differs from it; fall back to 0x7038, then to the stored size, saying so.
   Do not use Exif PixelX/YDimension. Do not ship a per-body trim table. [I]
4. **Time policy:** prefer OffsetTimeOriginal when it parses; otherwise
   report local time with no zone. There is no MakerNote fallback. [I]
5. **Lens:** Exif LensModel when present; LensSpec otherwise. [I]
6. **Tests:** cover the headerless and `SONY DSC` layouts (file 2346), a
   Hasselblad Make (4051), a padded Make (2346, 2271), a rotated file (3751),
   a file with and without OffsetTime (1542, 1311), aspect crops (3012,
   3015), APS-C (6933), a lossless tile-padded raw (6929) and the SRF (1351).
   [I]

For the camera settings of [section 9.7](#97-camera-settings),
[ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)
decides what this list recommends: read the Exif tags first and the
plain MakerNote tags where Exif has no value, and decipher only for
the shutter used, the APS-C capture setting and auto ISO [I]:

- the exposure program, the metering mode and the focal length in
  35 mm terms from Exif alone. The MakerNote only repeats the first
  two. It has no 35 mm focal length for the F828 and R1 either, which
  lack it in Exif;
- the flash from Exif's Flash bits: whether it fired, its mode,
  red-eye reduction and the return light. 0x2017 repeats whether it
  fired, and its codes 2 and 3 give the source, an external flash
  ([section 9.10](#910-more-capture-settings));
- the flash compensation from 0x0104, in EV as recorded, never from
  0xB048, which repeats it in thirds of a stop;
- the white balance from 0x0115, which is finer than Exif's auto or
  manual, else from Exif's WhiteBalance and LightSource; never from
  0xB054, which says auto on two files set to shade;
- the kind of fluorescent lamp from Exif's LightSource 12 to 16, never
  from 0x0112, which repeats it;
- the color temperature from 0xB021 when it is above zero, which the
  files checked record only under a chosen color temperature and a
  custom white balance, and no more than 99,999 K, the bound Nikon's
  five-digit white balance text sets, since a larger number is no
  temperature a camera is set to;
- the fine-tuning from 0x2014, each value signed as its axis is named,
  positive towards blue and towards magenta, so the amber-blue value is
  turned around;
- the electronic front curtain setting from 0x201A, as a setting.
  Alone it is not the shutter used, which it contradicts on four of the
  18 files where an enciphered block shows whether the release was
  electronic;
- the shutter used from 0x9050's shutter words, at the place of the
  body's layout: zero words are the electronic shutter, and other words
  the electronic front curtain or the mechanical shutter as 0x201A says
  ([section 4](#what-the-deciphered-blocks-hold));
- the APS-C capture setting from 0x9050's byte 276, on the full-frame
  bodies of layout a alone, as a setting and never as the image area
  ([section 4](#what-the-deciphered-blocks-hold));
- auto ISO from 0x9401's setting byte, at the place its version gives,
  where the byte agrees with Exif's ISO, or its bounds hold Exif's ISO,
  or, with no bounds, 0xB041 names a mode in which the camera chooses
  the ISO ([section 4](#what-the-deciphered-blocks-hold));
- the color space from Exif's ColorSpace, with an InteropIndex of
  `R03` naming Adobe RGB when ColorSpace is 65535;
- the software from IFD0;
- the focus mode from 0x201B, and the AF-area mode from 0x201C by the
  body family's list, whether or not the file gives a focus point;
- stabilization, on or off, from 0xB026, with no mode;
- the exposure fine-tuning from 0x202D, in EV as recorded;
- the release mode and bracketing from 0xB049, and bracketing from
  Exif's ExposureMode 2 where 0xB049 names none;
- a picture's place in its burst or bracket from 0xB04A, a picture
  taken alone giving none;
- the raw compression from the raw IFD's Compression, 32767 by the layout
  of its data; never from 0x2029, which repeats it. The DSLR-A100's comes
  from its layout alone;
- the raw bit depth from the raw IFD's BitsPerSample when it holds one
  value, and from the DSLR-A100's Minolta block;
- the JPEG quality from 0x202E's second value, else 0x0102 in a JPEG,
  else 0xB047 where 0x0102 does not say RAW alone.

[Section 9.10](#910-more-capture-settings) gives each list of codes
and what stays unnamed.

For the picture style and the processing settings of
[section 9.11](#911-picture-style-and-processing), raw-files reads
[I]:

- the Creative Style from 0xB020 and 0x2004 to 0x2006. Where the file
  records any of 0x2032 to 0x2036, the same four tags are a Creative
  Look;
- the D-Range Optimizer from 0xB025, never from 0xB04F, which repeats
  it in three steps;
- Auto HDR from the first half of 0x200A;
- the high ISO noise reduction from 0x2009, where a raw file's 0 gives
  none;
- the long exposure noise reduction from the low half of 0x2008;
- the multi-frame noise reduction from 0x200B;
- the shading, chromatic aberration and distortion compensations from
  0x2011 to 0x2013, never from the raw SubIFD's codes;
- the scene from 0xB023, where 0 gives none.

It reads contrast, saturation, sharpness, the scene capture type,
custom rendering and gain control from Exif alone.

The raw image size stays unread, because 0x202E cannot tell an APS-C
raw from a medium one; and the image area, because Sony records only
the APS-C capture setting. The A100's Minolta-format IFD stays unread
too, so its white balance comes from Exif alone. The AF micro
adjustment stays unread, so a Sony file's AF fine-tune is `None`
([section 14.5](#145-what-the-view-leaves-out)). Auto ISO comes from the
enciphered 0x9401, where the record checks
([section 4](#what-the-deciphered-blocks-hold)).

**Raw sensor data needs the SR2 keystream for older files.**

1. Implement the keystream of [section 6](#6-the-sr2-keystream); it is about
   twenty lines and needs no table. Read white balance and black level from
   the decrypted SR2SubIFD, which every ARW from the DSLR-A200 on has. The
   plain copies of ARW 2.3.3 and later equal it. [F] The white level is the
   plain 0xC61D
   ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
2. Read 0x7010 SonyToneCurve (plain) for cRAW. [S]
3. Raw sensor data needs no substitution cipher. Full metadata reads
   what the enciphered tags hold, where the files check it
   ([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
   [I]
4. Treat the SRF key chain as optional, behind a typed "unsupported" error
   until there is demand. [I] The A100's MRW block is read, for its raw data
   ([raw-data.md](raw-data.md#the-dslr-a100)).

## 13. Open questions

1. **Which white level is right.** Answered: uncompressed samples clip at
   0xC61D's value, and those of cRAW at the curve's step under it, 16372.
   None clips at 0x787F's 15360
   ([raw-data.md](raw-data.md#white-level)). [F]
2. **First body with OffsetTime\* and plain 0x7310/0x7313.** Both appear
   between ARW 2.3.1 (ILCE-7RM2) and 2.3.3 (ILCE-9). Answered for the plain
   levels: none of the 11 public files of ARW 2.3.2 has them, and every one
   of 2.3.3 does. [F] OffsetTime\* on the ARW 2.3.2 bodies is open:
   ILCE-6500, ILCE-7SM2, ILCA-99M2, DSC-RX100M5.
3. **0x74C7 on older bodies, and the ILCE-7RM3 offset.** Answered: no public
   file before ARW 2.3.3 has SonyCropTopLeft/Size. The ILCE-7RM3 writes
   (0, 8) against (8, 8) under ARW 2.3.3 and 2.3.5 alike. The ILCE-7RM3A
   has the same left edges, 0 against 8. The ILCE-7RM4 and ILCE-7RM4A
   write (0, 20) against (32, 20). The ILCE-9M2 has equal pairs. [F]
4. **SRF2 to SRF6.** Where SRF2 starts in file 1351 and with which key
   (byte order of SRF2Key; whether the keystream continues from SRF1);
   whether SRF3 to SRF5 are plain. This decides where SRF white balance
   lives.
5. **Hasselblad Stellar, HV and Lusso.** Whether their MakerNotes are
   headerless like the Lunar's or use `VHAB`. raw.pixls.us has none; another
   source of CC0 files is needed.
6. **0x9050 layouts of the ILCE-9M3 and ILCE-1M2.** No layout's
   exposure time and f-number agree with Exif's in files 7361, 7364 and
   7835, so their count is not read. The ILCE-6700's files pass layout d
   ([section 4](#what-the-deciphered-blocks-hold)).
7. **The 0x7240 + 6 link.** What Sony's software writes at 0x7240 in edited
   files, and whether a writer must keep the link to IFD2 or the raw
   SubIFD. No IDC-edited sample was available.
8. **APS-C mode marker.** Whether any tag other than the smaller raw size
   (and 0x202E = 3) marks Super 35 capture on ILCE bodies, for example in
   the enciphered blocks.
9. **SubSecTime\* writers.** Which ARW 2.3.5 bodies write it (the sweep
    shows some, the ILCE-7RM3 sample does not), and whether it depends on
    firmware.
10. **Big-endian Sony files.** No `MM` Sony raw is known; if one exists, it
    would decide the SR2SubIFDKey byte-order disagreement
    ([section 5](#5-sr2private-and-the-sr2subifd)), and the byte order of
    FocusFrameSize's values, which raw-files reads in the file's order
    ([section 9.6](#96-focus-point)).
11. **FocusFrameSize's third value.** It is 257 on most bodies and 0 on
    the ILCE-1 and ILCE-1M2; its meaning is unknown.
12. **The point numbers of the A-mount, NEX and early ILCE bodies.**
    CameraInfo (0x0010) holds them by ExifTool's tables on the A-mount
    and NEX bodies, and AFPointSelected (0x201E) on the ILCE-7S; the
    values in the SLT-A55V, NEX-5, A200, A700 and A900 files were not
    decoded, the ILCE-7S file's 0 is a manual-focus shot's, whose meaning
    (perhaps "auto") was not checked, and the A100's Minolta block was
    not looked at. Turning them into positions needs a
    table of each body's points
    ([ADR012](../../architecture-decisions/adr012-focus-points-as-the-camera-records-them.md)).
13. **ILCA bodies.** Whether the ILCA A-mount bodies (the ILCA-77M2,
    ILCA-68 and ILCA-99M2, from 2014 on) write FocusLocation;
    raw.pixls.us's metadata listings name no 0x20xx tag at all.
14. **Whether focus was confirmed.** No plain tag records it; ExifTool
    decodes an AF status from the enciphered 0x940E block on SLT bodies
    only. Whether ILCE bodies record it there, and whether raw-files
    should decipher the block for it, is open.
15. **A rotated shot with a focus point**, which would show that
    FocusLocation stays in stored orientation; the one rotated sample,
    the SLT-A99V's, records none.
16. **FocusLocation2 alone.** Every sample with FocusLocation2 also has
    FocusLocation, with equal values, so the fallback is unchecked.
17. **A zero FocusFrameSize on an autofocus shot.** raw-files keeps the
    point without a size; the only samples with `0, 0, 0` are
    manual-focus shots (files 7361, 7364), which give no point anyway.
18. **The fine-tuning's axis and sign.** Answered: the fine-tuning is
    0x2014, two SLONGs, amber to blue then green to magenta, a positive
    value towards amber and towards magenta; 0x0112 records the kind of
    fluorescent lamp, as frames shot on my ILCE-7M2 with a known shift
    each way show ([section 9.7](#97-camera-settings)). **[F]**
19. **The color temperature under a set temperature.** Answered: on
    my ILCE-7M2, 0xB021 holds the chosen value under a
    color-temperature setting, and the custom white balance's own
    temperature under custom ([section 9.7](#97-camera-settings)).
    **[F]**
20. **What 0xB054 records.** It gives auto where 0x0115 and Exif give
    shade (files 1582 and the RX100M4 JPEG), and ExifTool's list for it
    has no shade; whether it is a second setting, a fallback or
    something else is open.
21. **A plain record of the shutter used or of APS-C mode.** Both are
    only in enciphered blocks on the samples ([section 9.7](#97-camera-settings)),
    and ExifTool's reading of the APS-C flag is wrong on the ILCE-7S
    (file 1582). Whether a newer body records either in plain form is
    open.
22. **The raw size on the ILCE-7M5.** Its 0x202E gives the compression,
    not the size, on every sample, all of them large or APS-C;
    whether a medium or small raw of that body says so anywhere plain
    is open.

## 14. The directories a file holds

raw-files gives every entry of every TIFF directory it walks, as the
file records it
([ADR023](../../architecture-decisions/adr023-every-entry-a-file-records.md)):
IFD0 and the directories chained after it, the SubIFD and the Exif, GPS
and Interoperability IFDs, then the MakerNote IFD and SR2Private, which
the view calls `MakerNote` and `Private`. This section lists what
ARW-family files hold: the directories, how many entries each has and
of which types, the largest values, the entries a reader has to leave
out, and the enciphered records. The tag names the view gives are in
[the tag names](../tag-names.md).

The numbers were taken on 3 November 2026 with a walker of my own,
written from the TIFF 6.0 and Exif standards and these notes, and with
a counting program over raw-files' own `open`; no other reader was run.
They cover 745 files: the 36 ARW-family files of the test fixtures and
`raw-samples/`, every one of the 209 ARW, SR2, SRF and ARQ files of
raw.pixls.us, and, as counts only, 500 ARW files of my own ILCE-7M2.
**[F]** In this
section, **[F]** marks a count over these files rather than a fact
of one named file.

### 14.1 The directories

| Directory | Files | Entries, min / median / max | Types seen |
|---|---|---|---|
| IFD0 | 745 | 16 / 18 / 24 | BYTE, ASCII, SHORT, LONG, RATIONAL, UNDEFINED |
| IFD1 | 745 | 6 / 14 / 16 | ASCII, SHORT, LONG, RATIONAL |
| IFD2 | 94 | 16 / 16 / 16 | ASCII, SHORT, LONG, RATIONAL |
| SubIFD | 741, one each | 19 / 27 / 48 | BYTE, SHORT, LONG, RATIONAL, UNDEFINED, SSHORT |
| Exif | 745 | 20 / 38 / 46 | ASCII, SHORT, LONG, RATIONAL, UNDEFINED, SRATIONAL |
| Interoperability | 743 | 2 / 2 / 2 | ASCII, UNDEFINED |
| MakerNote | 745 | 1 / 94 / 116 | BYTE, ASCII, SHORT, LONG, RATIONAL, UNDEFINED, SSHORT, SLONG, SRATIONAL |
| SR2Private | 741 | 6 / 9 / 10 | SHORT, LONG, UNDEFINED |
| GPS | 34 | 4 / 11 / 18 | BYTE, ASCII, SHORT, RATIONAL |

- **IFD2 is on 94 public files** and none of my ILCE-7M2's; **the GPS IFD on 34 public files** and none of
  mine. No SubIFD holds another, and no directory lies more than two
  links from IFD0. **[F]**
- **The MakerNote** is headerless on 741 files, behind the `SONY DSC`
  header on the 2 DSLR-A100 files, and the head of an SRF chain, with
  one entry, on the 2 DSC-F828 SRF files ([section 1](#1-finding-the-makernote)).
  Its next-IFD slot holds the first value on 712 files, and nothing
  that parses as an IFD on 2; it is not followed. raw-files lists the
  MakerNote IFD in each layout, the SRF chain's head alone. **[F]**
- **SR2Private**, which IFD0's DNGPrivateData (0xC634) points to
  ([section 5](#5-sr2private-and-the-sr2subifd)), is on 741 files.
  raw-files reads its table, only when 0xC634 has Sony's shape, four
  bytes of type BYTE, and lists it. On the 2 DSLR-A100 files 0xC634
  points at a Minolta MRW block, which no TIFF reader can parse (more
  than 1,000 entries), and the view lists no SR2Private. **[F]**
- **No entry has the types SBYTE, FLOAT, DOUBLE, IFD (13) or Exif's
  UTF-8 (129).** **[F]**
- **A file holds 202 entries** (the median; at most 281) **and about
  74 KB of values** (74,067 bytes, the median; at most 81,263), not
  counting the MakerNote entry itself. **[F]**

### 14.2 The largest values

| Directory | Tag | Type | Largest | Median | Files with 256 bytes or more, public / mine |
|---|---|---|---|---|---|
| Exif | 0x927C MakerNote | UNDEFINED | 697,564 | 37,288 | 245 / 500 |
| SR2Private | 0x7250 | SHORT (18,432 values) | 36,864 | 36,864 | 239 / 500 |
| MakerNote | 0x0020 | UNDEFINED | 20,480 | 19,154 | 27 / 0 |
| MakerNote | 0x0010 CameraInfo | UNDEFINED | 15,360 | 6,118 | 27 / 0 |
| MakerNote | 0x940E | UNDEFINED | 12,288 | 12,288 | 183 / 500 |
| MakerNote | 0x9401 | UNDEFINED | 7,840 | 4,096 | 212 / 500 |
| MakerNote | 0x2010 | UNDEFINED | 6,855 | 6,556 | 118 / 500 |
| MakerNote | 0x9411 | UNDEFINED | 6,656 | 6,656 | 29 / 0 |
| MakerNote | 0x940F | UNDEFINED | 4,464 | 2,048 | 183 / 500 |
| MakerNote | 0x9416 | UNDEFINED | 4,416 | 4,416 | 94 / 0 |

The ten largest values, sizes in bytes. Next come IFD0's XMP packet
(0x02BC, 4,096 bytes on 152 public files) and the MakerNote's 0x0018
(4,096). **[F]**

- **Apart from the MakerNote entry** (up to 697,564 bytes), **no value
  passes 64 KiB**, and none passes the 1 MiB cap on one value
  ([ADR023](../../architecture-decisions/adr023-every-entry-a-file-records.md)).
  The largest is SR2Private's tag 0x7250, 18,432 SHORTs from the RX100
  and A99 on (5,120 on the A200 to the SLT-A55,
  [section 5](#5-sr2private-and-the-sr2subifd)). Opening a file reads
  only SR2Private's table; reading every value when the file is
  opened, which ADR023 rejects, would add 26 to 31 KB on my files,
  most of it this tag.
- **The longest ASCII value** is the MakerNote's 0x2003, 256 bytes; no
  RATIONAL entry has more than 6 values.

### 14.3 Entries a reader leaves out

The view leaves out a damaged entry and counts it in its directory
(ADR023), and gives a directory it cannot read as left out, with the
link that leads to it and the cause (`Entries::skipped_directories`).
On the ARW-family files: **[F]**

| Directory | What | Tags | Files, public / mine |
|---|---|---|---|
| MakerNote | a value past the MakerNote's declared length | 0x2003, 0xB020, 0xB02A, 0xB02B, 0xB02C | 14 / 0 (DSLR-A200 to A900) |
| SR2Private, SubIFD | a pointer at bytes that are no IFD (more than 1,000 entries): both given as left out, held by IFD0's 0xC634 and 0x014A, limit exceeded | whole directory | 2 / 0 (DSLR-A100) |

- **None of my 500 files has a damaged entry or directory.** Measured
  again on 2026-11-16, none of my 3,217 ARWs gives a directory left out.
  **[F]**
- **Irregular but readable, and kept:** tags out of ascending order,
  in the MakerNote and the raw SubIFD of nearly every file, mine
  included, and in the Exif IFD of 2 public files; a value at an odd
  offset in the MakerNote of 27 public files. Since Sony writes its
  tags out of order, only 2 of the 745 files have no irregularity of
  any kind. **[F]**
- **No file has** a count or an offset that overflows, a value past the
  end of the file, a type TIFF does not define, or a loop. **[F]**

### 14.4 The enciphered records

The MakerNote records that the substitution cipher of
[section 4](#4-the-makernote-substitution-cipher) enciphers are plain
UNDEFINED entries to a TIFF reader. `CameraFile::read_value` gives
their bytes as recorded, and no entry is marked
([ADR023](../../architecture-decisions/adr023-every-entry-a-file-records.md)).
A second read, `CameraFile::read_deciphered_value`, gives a record
deciphered
([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
Sony enciphers them by tag, on every body that writes them, so no
version needs reading; by the tags of sections 2 and 4, on these files:
**[F]**

| Tag | Files (of 745) | Bytes, min / median / max |
|---|---|---|
| 0x9400 | 712 | 153 / 556 / 562 |
| 0x9401 | 712 | 4,096 / 4,096 / 7,840 |
| 0x9402 | 712 | 400 / 400 / 400 |
| 0x9404 | 712 | 100 / 556 / 1,500 |
| 0x940C | 712 | 64 / 64 / 64 |
| 0x9050 | 707 | 256 / 944 / 3,072 |
| 0x940E | 683 | 10,752 / 12,288 / 12,288 |
| 0x9406 | 678 | 64 / 64 / 64 |
| 0x2010 | 618 | 6,352 / 6,556 / 6,855 |
| 0x9403 | 618 | 400 / 1,000 / 1,000 |
| 0x9405 | 618 | 1,770 / 2,048 / 2,300 |
| 0x9416 | 94 | 4,416 / 4,416 / 4,416 |
| 0x900B | 13 | 400 / 400 / 400 |

Every one of my 500 files has each of them but 0x9416 and 0x900B.
**[F]**

What the library gives, read on 2026-12-02 from the 209 ARW-family
files of raw.pixls.us by
[the local corpus test](../../TESTING.md#the-local-corpus-test), the
lens's firmware by a program of its own: **[F]**

| Value | Files |
|---|---|
| Records deciphered | every one the files hold: 0x9400 to 0x9404, 0x940A and 0x940C on 184, 0x9050 on 179, 0x940E on 158, 0x9406 on 153, 0x2010 and 0x9405 on 106, 0x9416 on 78, 0x900B on 11 |
| The shutter count | 105 |
| The mechanical shutter's count | 17 |
| The shutter used | 97: electronic 17, electronic front curtain 66, mechanical 14 |
| The APS-C capture setting | 8, off on each |
| Auto ISO | 44, on on 10 |
| The ambient temperature | 125, from 10 to 37 |
| The camera's temperature | 3, from 13 to 26 |
| The battery level | 3, from 46 to 94 |
| The place in a burst or bracket, from the plain 0xB04A | 33 |
| The shots since power-up | 3 |
| The lens's firmware | 85 |

Read again on 2026-12-08, with a 0 with no bounds read by the exposure
mode ([section 4](#what-the-deciphered-blocks-hold)), auto ISO is given
on 46 files, on on 12. The two more are the ILCE-QX1's and the
ILCE-6400A's files in an auto or scene mode, both on. No other value
changed. **[F]**

### 14.5 What the view leaves out

- **The SR2SubIFD**, behind SR2Private's 0x7200 and 0x7201, is
  encrypted as a whole, so no entry of it can be listed: 741 files,
  11,932 to 62,112 bytes (56,958 the median), none past the end of the
  file. The view gives SR2Private's entries that locate it. The
  keystream decrypts it on all 207 public files that hold one. Its
  documented entries are all raw-development values, so raw-files reads
  it with the raw data alone. Listing it would read 12 to 62 KB more
  whenever an ARW is opened
  ([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
  **[F]**
- **The SRF chain** of the DSC-F828's SRF files: its IFDs after the
  first, SRF1 to SRF6, are encrypted with a chain of keys. The chain
  starts at a fixed place in the MakerNote
  ([section 10](#10-a100-sr2-and-srf)). They wait for the raw data of
  SRF files.
- **The DSLR-A100's Minolta blocks**: the MRW block 0xC634 points to and
  the Minolta-format IFD of MakerNote tag 0xB028 are not TIFF
  directories the view walks: the 0xB028 entry's bytes only, and of the
  MRW block, which no entry holds, nothing. Its size, its gains and the
  length of the data are read with the raw data
  ([raw-data.md](raw-data.md#the-dslr-a100)).
- **The XMP packet** (IFD0 0x02BC, on 152 public files, the clone's 130
  and 22 fixtures, and none of mine) and **an IPTC entry** (0x83BB, one public file): their bytes
  only. raw-files reads the packet apart from the view, into
  `Metadata::xmp`, and the IPTC entry, into `Metadata::iim`, as the
  [XMP and IPTC notes](../xmp-and-iptc.md) describe them. **[F]**
- **What the enciphered records hold and the typed values will not
  read**, each a named gap
  ([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)),
  with the reasons and counts of
  [section 4](#what-the-deciphered-blocks-hold):
  - 0x9050 on the bodies that pass no layout: the DSC compacts, ZV-1,
    ZV-1M2, ILCE-9M3, ILCE-1M2, ILCE-7M5, ILME-FX2 and ZV-E10M2;
  - the shutter used on the ILCE-6700, 7CM2, 7CR and ZV-E1, whose
    0x9050 records no shutter words, and on the bodies that record no
    0x201A, where the release was not electronic;
  - the internal serial number, which is not Exif's;
  - the lens number, and with it the lens's firmware, where no second
    record confirms 0x940C's number, or it holds 0, or the body writes
    none: 56 of the 144 public files with an E-mount lens;
  - a lens's name, from an E-mount number the table of lenses has no row
    for (24 numbers on 86 public files), and from every A-mount number
    ([lens names](../lens-names.md));
  - auto ISO on the 0x9401 versions that do not pass, on bodies no
    measured file shows, and where a 0 has no bounds in a mode no guide
    read names, or with no 0xB041 (no measured file);
  - the shots since power-up, the camera's temperature and the battery
    level on every body but the ILCE-7M2;
  - the ambient temperature on the 30 bodies whose 0x9402 does not
    check: 49 public files;
  - the APS-C setting on layout b, and on the bodies documented as a
    that pass b or c;
  - the sequence length and the file number of 0x9400, and its frame
    number, which repeats the plain 0xB04A;
  - the battery temperature and the grip's levels of 0x9406;
  - the AF micro adjustment of 0x940E;
  - Sony's correction parameters and the levels of the raw-development
    records, which wait with raw sensor data.

The capture settings of
[section 9.10](#910-more-capture-settings) leave out these plain values,
each a named gap that waits
([ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)).
Counted on 2026-11-20 over the 209 public files, with ExifTool's
documentation for the meanings [S][1] **[F]**:

| Value | Where | Public files | Why it waits |
|---|---|---|---|
| AF tracking | 0x2021 AFTracking, one BYTE: 0 off (159), 2 Lock-on AF (15), 1 face tracking (1) | 175 | left for later, with the other plain settings ADR011 names; 0 and 1 occur on my ILCE-7M2 |
| AF illuminator | 0xB044 AFIlluminator, one SHORT: 0 off (5), 1 auto (1), 65535 (1) | 7: the DSC-R1, the DSLR-A100 and five RX bodies | left for later; on no later body |
| White balance priority | 0x202B PrioritySetInAWB, one BYTE: 0 standard on every file | 132 | left for later; no file shows another value |
| The fluorescent lamp in Sony's code | 0x0112, one LONG | 206 | repeats Exif's LightSource on every frame measured ([section 9.7](#97-camera-settings)); 3 on the DSLR-A290 (2730), set to daylight, where it may be the fine-tuning its name says |

The picture style and the processing settings of
[section 9.11](#911-picture-style-and-processing) leave out these plain
values too. Counted on 2026-11-24, public files / my ILCE-7M2's
**[F]**, with ExifTool's documentation for the meanings [S][1]:

| Value | Where | Files, public / mine | Why it waits |
|---|---|---|---|
| Zone matching | 0xB024 ZoneMatching, one LONG: 0, "ISO setting used", on every file | 207 / 5,241 | it says the same on every measured file |
| A Creative Look's five further values | 0x2032 to 0x2036, one SLONG each: shadows 0, highlights 0, fade 0, sharpness range 3, and clarity 1 on all but one file | 79 / 0 | each holds one value on nearly every measured file; their presence marks a Creative Look, and their values will not be given |
| Picture effect | 0x200E, one SHORT: 0, off, on every file | 188 / 5,241 | reading every plain value found would add about ten values, most of them off on every measured file |
| Soft skin effect | 0x200F, one LONG: 0, off, on all but one file, which says "n/a" | 186 / 5,241 | the same |
| Auto portrait framing | 0x2016, one SHORT: 0 on every file | 179 / 5,241 | the same |
| The low-pass filter setting | 0x2028 VariableLowPassFilter, two SHORTs: "n/a" on 145 files, off on the DSC-RX1RM2's two | 147 / 0 | one measured body offers the setting |
| Brightness | 0x2007, one SLONG: 0 on every file | 189 / 5,241 | it says the same on every measured file |
| The level of multi-frame noise reduction | 0x2023 MultiFrameNREffect, one LONG: 0 on every file | 169 / 5,241 | the same |
| Whether the dark frame was taken | the high half of 0x2008 | 203 / 5,241 | a fact about the shot, not a setting; it waits for a caller who needs it |
| Whether the HDR image was made | the second half of 0x200A | 184 / 5,241 | the same; 0 on every measured file |
| The compact bodies' second high ISO tag | 0xB050 HighISONoiseReduction2, one SHORT: 65535, "n/a", on 153 public files and on all of mine; a step on 31 | 184 / 5,241 | the documentation gives it for the DSC bodies alone, with another list of steps |
| The style and the D-Range Optimizer once more | 0xB029 ColorMode, the style's name as a code; 0xB04F, the D-Range Optimizer in three steps | 207 and 184 / 5,241 | each repeats a value read from another tag |
| The exposure mode and the auto flag | 0xB041 ExposureMode, 0xB052 IntelligentAuto | 186 and 184 / 5,241 | on the measured files they add no mode that the scene code lacks; 0xB041 is read only as auto ISO's check ([section 4](#what-the-deciphered-blocks-hold)) |
| The raw SubIFD's lens correction codes and parameters | 0x7031 to 0x7037 ([section 7](#7-raw-relevant-tags)) | 171 / 3,217 | a raw developer needs them; they wait with raw sensor data |

- **The plain CameraInfo (0x0010) and CameraSettings (0x0114) blocks.**
  The same 22 public files have both: the DSLR-A200 to A900, the
  SLT-A33, A35 and A55 and the NEX-3, NEX-5 and NEX-C3. **[F]**
  - Their layout is chosen by byte count: 0x0114 holds 280, 332, 364,
    1,536 or 2,048 bytes, and 0x0010 368 to 15,360 bytes. **[F]**
  - ExifTool documents three layouts of each [S][1]. They hold an ISO
    setting, the drive mode, the AF-area mode and, in the A700's, A850's
    and A900's CameraInfo, the AF micro adjustment.
  - Each layout needs a reading of its own, and no later body writes
    either block. None of my ILCE-7M2 files has them.
- **What only enciphered blocks hold.** The documentation places the
  ISO setting and auto ISO's bounds in the enciphered 0x9401, its
  ISOInfo table [S][1]. It places the AF micro adjustment in the
  enciphered 0x940E, for the SLT and ILCA bodies. It documents neither in
  a plain tag of the later SLT, ILCA and E-mount bodies.
  - Auto ISO is read from 0x9401 on the versions that pass their check,
    where the file's record checks too, or, for a 0 with no bounds,
    where 0xB041 names an auto or scene mode
    ([section 4](#what-the-deciphered-blocks-hold)); elsewhere it is
    `None`.
  - The AF fine-tune is `None`: no file can check 0x940E's place.

## Sources

Retrieved October 2026.

- [1] ExifTool, Sony tags — https://exiftool.org/TagNames/Sony.html
- [2] ExifTool, `Sony.pm` (read as a reference only; GPL/Artistic) —
  https://github.com/exiftool/exiftool/blob/master/lib/Image/ExifTool/Sony.pm
- [3] ExifTool, `MakerNotes.pm` (read only) —
  https://github.com/exiftool/exiftool/blob/master/lib/Image/ExifTool/MakerNotes.pm
- [4] ExifTool, `Exif.pm` (read only) —
  https://github.com/exiftool/exiftool/blob/master/lib/Image/ExifTool/Exif.pm
- [5] ExifTool, `Minolta.pm` (read only) —
  https://github.com/exiftool/exiftool/blob/master/lib/Image/ExifTool/Minolta.pm
- [6] exiv2, MakerNote formats — https://exiv2.org/makernote.html
- [7] exiv2, `makernote_int.cpp` and `tiffimage_int.cpp` (read only) —
  https://github.com/Exiv2/exiv2/blob/main/src/makernote_int.cpp
- [8] exiv2, `sonymn_int.cpp` (read only) —
  https://github.com/Exiv2/exiv2/blob/main/src/sonymn_int.cpp
- [9] LibRaw, Sony metadata parser `sony.cpp` (read only) —
  https://github.com/LibRaw/LibRaw/blob/master/src/metadata/sony.cpp
- [10] LibRaw, `tiff.cpp` (read only) —
  https://github.com/LibRaw/LibRaw/blob/master/src/metadata/tiff.cpp
- [11] LibRaw, `makernotes.cpp` (read only) —
  https://github.com/LibRaw/LibRaw/blob/master/src/metadata/makernotes.cpp
- [12] LibRaw, `identify.cpp` (read only) —
  https://github.com/LibRaw/LibRaw/blob/master/src/metadata/identify.cpp
- [13] LibRaw, `normalize_model.cpp` (read only) —
  https://github.com/LibRaw/LibRaw/blob/master/src/metadata/normalize_model.cpp
- [14] dcraw (read only) — https://www.dechifro.org/dcraw/dcraw.c ; the
  text was read from a mirror, https://raw.githubusercontent.com/ncruces/dcraw/master/dcraw.c,
  not verified against the original
- [15] rawspeed, `ArwDecoder.cpp` (read only) —
  https://github.com/darktable-org/rawspeed/blob/develop/src/librawspeed/decoders/ArwDecoder.cpp
- [16] rawler (dnglab), ARW decoder (read only) —
  https://github.com/dnglab/dnglab/blob/main/rawler/src/decoders/arw.rs
- [17] libopenraw, `sony.rs` (read only; LGPL-3.0-or-later) —
  https://gitlab.freedesktop.org/libopenraw/libopenraw/-/blob/master/src/sony.rs
- [18] ExifTool issue #195, "Sony ARW 4.0 tags" (2023) —
  https://github.com/exiftool/exiftool/issues/195
- [19] pixls.us forum, "Default crop size" —
  https://discuss.pixls.us/t/default-crop-size/43488
- [20] zenn.dev, ILCE-7RM3 Exif listing with OffsetTime —
  https://zenn.dev/lovegraph/articles/559985737db6ea
- [21] ExifTool forum threads, read through search extracts only (the forum
  was unavailable): ILCE-7M3 daylight saving
  (https://exiftool.org/forum/index.php?msg=81508); ModifyDate in IFD1 and
  RX10 IV OffsetTimeOriginal (https://exiftool.org/forum/index.php?msg=48119,
  https://exiftool.org/forum/index.php?msg=81168); Sony software and edited
  ARWs, and the 0x7240 offset report
  (https://exiftool.org/forum/index.php?msg=51532,
  https://exiftool.org/forum/index.php?msg=60493)
- [22] pixls.us forum, "raw black/white point" —
  https://discuss.pixls.us/t/raw-black-white-point/39426
- [23] Debian security tracker, CVE-2020-35535 —
  https://security-tracker.debian.org/tracker/CVE-2020-35535
- [24] raw.pixls.us, per-file exiv2 metadata dumps of the 209 Sony-family
  files (233 dumps, counting 24 non-ARW Hasselblad files in the catalog's
  Sony listing; a sample listing that omits OffsetTime\* in older dumps
  and prints no undecoded tags) — https://raw.pixls.us/ (each file's
  `getfile.php/<id>/exif/…` link)
- [25] Laurent Clévy, `sony_raw` notes (read only; GPL-3.0) —
  https://github.com/lclevy/sony_raw
- [26] ExifTool, `MinoltaRaw.pm` (read only) —
  https://github.com/exiftool/exiftool/blob/master/lib/Image/ExifTool/MinoltaRaw.pm

- [27] ExifTool, MakerNote types — https://exiftool.org/makernote_types.html
- [28] ExifTool, EXIF tags — https://exiftool.org/TagNames/EXIF.html
- [29] ExifTool, Minolta tags — https://exiftool.org/TagNames/Minolta.html
- [30] CIPA DC-008-Translation-2026, "Exchangeable image file format for
  digital still cameras: Exif Version 3.1" (January 2026), read
  November 2026 —
  https://www.cipa.jp/std/documents/download_e.html?CIPA_DC-008-2026-E
- [31] Adobe, "Digital Negative (DNG) Specification", version 1.7.1.0,
  September 2023, read November 2026 —
  https://helpx.adobe.com/content/dam/help/en/photoshop/pdf/DNG_Spec_1_7_1_0.pdf
- [32] CIPA DC-009-Translation-2010, "Design rule for Camera File
  system: DCF Version 2.0 (Edition 2010)", read November 2026 —
  https://www.cipa.jp/std/documents/download_e.html?DC-009-2010_E
- [33] Sony, "SLT-A99/SLT-A99V Instruction Manual" (English), read
  November 2026 — https://sony.jp/ichigan/manual_english/A99_manual.pdf
- [34] Sony, Help Guide of the ILCE-7M4, "Creative Look (still
  image/movie)", read November 2026 —
  https://helpguide.sony.net/ilc/2110/v1/en/contents/TP1000640837.html
- [35] Sony, Help Guides, the note of each ISO page that names the
  modes in which ISO AUTO is selected, and the ILCE-7M2's and the
  DSC-RX100M3's pages on their shooting modes, read December 2026: the
  ILCE-7M2, https://helpguide.sony.net/ilc/1450/v1/en/print.html; the
  ILCE-5100, https://helpguide.sony.net/ilc/1430/v1/en/print.html; the
  DSC-RX100M3, https://helpguide.sony.net/dsc/1410/v1/en/print.html;
  the ILCE-6400,
  https://helpguide.sony.net/ilc/1810/v1/en/contents/TP0002264686.html;
  the ILCE-7M3,
  https://helpguide.sony.net/ilc/1720/v1/en/contents/TP0001653145.html;
  the ILCE-6700,
  https://helpguide.sony.net/ilc/2320/v1/en/contents/0408C_iso.html;
  the ILCE-QX1, https://helpguide.sony.net/ilc/1440/v1/en/print.html

### Sample files

All CC0, from raw.pixls.us; SHA-256 checked before use. The full list of
checked files is in [test-data.md](test-data.md#files-checked).

- file 964: Sony SLT-A55, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/964/nice/Sony%20-%20SLT-A55%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `f861454a49abe0345ff69887874d00617cdf0b96af96d605051e68deda424a08`
- file 968: Sony ILCE-7M2, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/968/nice/Sony%20-%20ILCE-7M2%20-%2012bit%2012bit%20compressed%20(3:2).arw
  SHA-256 `c9a827adf0cd6fd14e47b1d6400c87ecc3e558642831e1ba34e310426ce01fd8`
- file 1310: Sony ILCE-7RM2, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/1310/nice/Sony%20-%20ILCE-7RM2%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `a606ebf1dcc6704f03f2966326c60a87dd6bdb3704464b3897c10349a10d3a19`
- file 1311: Sony ILCE-7RM2, 12bit 12bit uncompressed (3:2) —
  https://raw.pixls.us/getfile.php/1311/nice/Sony%20-%20ILCE-7RM2%20-%2012bit%2012bit%20uncompressed%20(3:2).ARW
  SHA-256 `71e0888396ef52c7e6a990b4e72ebb4d8413a1fc1c35bada449870539cef6e39`
- file 1351: Sony DSC-F828, 4:3 —
  https://raw.pixls.us/getfile.php/1351/nice/Sony%20-%20DSC-F828%20-%204:3.SRF
  SHA-256 `07739f94bcab0c7e198d418ac65172d0dce04bb84a7683ecffd0bfe4b32f6d79`
- file 1457: Sony NEX-5, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/1457/nice/Sony%20-%20NEX-5%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `3b085569ac1fec37a1289ed5ea517497692a3ea14cea41953dd6e878abf230a3`
- file 1541: Sony ILCE-9, 14bit 14bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/1541/nice/Sony%20-%20ILCE-9%20-%2014bit%2014bit%20compressed%20(3:2).ARW
  SHA-256 `598bbc828c279528f504c51a10418521b17a90a25b198368f65e19cfda9e3711`
- file 1542: Sony ILCE-9, 14bit 14bit uncompressed (3:2) —
  https://raw.pixls.us/getfile.php/1542/nice/Sony%20-%20ILCE-9%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW
  SHA-256 `22c2158c9796386dba28d7cf040a1ca70f4ec2c927ec50771b78bfb523e21c29`
- file 1582: Sony ILCE-7S, 14bit 14bit compressed (3:2), APS-C crop —
  https://raw.pixls.us/getfile.php/1582/nice/Sony%20-%20ILCE-7S%20-%2014bit%2014bit%20compressed%20(3:2).ARW
  SHA-256 `a35ebb2fbec929daa5beb20d1ce5c15a8aac7b1a7a231455387f3df8a7442e07`
- file 2271: Sony DSLR-A200, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/2271/nice/Sony%20-%20DSLR-A200%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `04eacd403d92e0c90da9d91b87615af8eda1afc963350d3ab774557c36763eef`
- file 2346: Sony DSLR-A100, compressed (3:2) —
  https://raw.pixls.us/getfile.php/2346/nice/Sony%20-%20DSLR-A100%20-%20compressed%20(3:2).ARW
  SHA-256 `4df7981ac4baec9648b4f106751ea4b09a6e27bc70a15f8ef09bec051fec362d`
- file 2497: Sony DSLR-A390, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/2497/nice/Sony%20-%20DSLR-A390%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `6a4b2d1eea77993d3a37d8aeb4b6a14523f372354b1aaa00e3d0bd4e2da695a6`
- file 2521: Sony DSLR-A700, 8bit 8bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/2521/nice/Sony%20-%20DSLR-A700%20-%208bit%208bit%20compressed%20(3:2).ARW
  SHA-256 `3159e28892bf0771d01525cd4b6190f9c15bbb19fa2fab6d2515ced0594e8f40`
- file 3012: Sony DSC-RX100M6, 12bit 12bit compressed (1:1) —
  https://raw.pixls.us/getfile.php/3012/nice/Sony%20-%20DSC-RX100M6%20-%2012bit%2012bit%20compressed%20(1:1).arw
  SHA-256 `53c5abad853f17d2c46d9f96f8ff4e0af0ea095193fecf61222a8bf9d8beb00b`
- file 3015: Sony DSC-RX100M6, 12bit 12bit compressed (16:9) —
  https://raw.pixls.us/getfile.php/3015/nice/Sony%20-%20DSC-RX100M6%20-%2012bit%2012bit%20compressed%20(16:9).arw
  SHA-256 `fe9e4df604fefbcc0ed78fb4a1d9a58dbaa1f4011e3d119b3ee32fc583d43907`
- file 3221: Sony DSC-R1, 14bit 14bit uncompressed (3:2) —
  https://raw.pixls.us/getfile.php/3221/nice/Sony%20-%20DSC-R1%20-%2014bit%2014bit%20uncompressed%20(3:2).SR2
  SHA-256 `921c5f2513dd1671a9089e73fc778fc3573bc4cb70a3a555d0414661d0e62274`
- file 3251: Sony ILCE-7RM3, 14bit 14bit uncompressed (3:2), pixel-shift
  frame —
  https://raw.pixls.us/getfile.php/3251/nice/Sony%20-%20ILCE-7RM3%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW
  SHA-256 `eaedff10f11b7bdd7908db40d8e1f541bd29a89369b897f181b87c29d549f0a4`
- file 3255: Sony ILCE-7RM3, 14bit 14bit uncompressed (3:2), ARQ —
  https://raw.pixls.us/getfile.php/3255/nice/Sony%20-%20ILCE-7RM3%20-%2014bit%2014bit%20uncompressed%20(3:2).ARQ
  SHA-256 `67af1f9f4cff82bd182f3fc48e95d39ae7d8352595e3c72f3386c9dee114f27d`
- file 3751: Sony SLT-A99, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/3751/nice/Sony%20-%20SLT-A99%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `bc033b8b0df5b1ef603ead4b57f979b8a0a46e7a52d8b46ac6dfa22f86c243f8`
- file 4051: HASSELBLAD Lunar, 12bit (3:2) —
  https://raw.pixls.us/getfile.php/4051/nice/HASSELBLAD%20-%20Lunar%20-%2012bit%20(3:2).ARW
  SHA-256 `029b1283a3d1226e08fc1eb3b81874347f5c128e437f78f853436fd6ba15873b`
- file 4466: Sony ILCE-1, 14bit (4:3), lossless —
  https://raw.pixls.us/getfile.php/4466/nice/Sony%20-%20ILCE-1%20-%2014bit%20(4:3).ARW
  SHA-256 `4012536ee0f938d8c5c5e932bb7953a03134abbd9f3f4c664cb2526c1903d492`
- file 5418: Sony ILCE-7SM3, 14bit 14bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/5418/nice/Sony%20-%20ILCE-7SM3%20-%2014bit%2014bit%20compressed%20(3:2).ARW
  SHA-256 `17e35d98d448b44164ecf414f980e9248b5829233e83a1adbee396b6c1a1a0c6`
- file 5811: Sony DSC-RX100, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/5811/nice/Sony%20-%20DSC-RX100%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `579a485b5126a25cbd55cbd5dadfa7d09cf021c99cc7d4869f9e56e3f759390b`
- file 5858: Sony DSLR-A900, 12bit 12bit compressed (3:2) —
  https://raw.pixls.us/getfile.php/5858/nice/Sony%20-%20DSLR-A900%20-%2012bit%2012bit%20compressed%20(3:2).ARW
  SHA-256 `ac7c1532df77c321e8010aa1be60c1b9f245b1ac0db6f38fe617a73aae81af50`
- file 6736: Sony ILCE-6700, 14bit (4:3), lossless —
  https://raw.pixls.us/getfile.php/6736/nice/Sony%20-%20ILCE-6700%20-%2014bit%20(4:3).ARW
  SHA-256 `dc3e2ed22f46fcef778553767e0703bc37cfb043f107afe2d7e6e4dbca34200a`
- file 6929: Sony ILCE-7M4, 14bit (4:3), lossless L —
  https://raw.pixls.us/getfile.php/6929/nice/Sony%20-%20ILCE-7M4%20-%2014bit%20(4:3).ARW
  SHA-256 `851b43c2116c4139104a5036f83ac3b6a148789b2142214dd7192c13972b25b6`
- file 6930: Sony ILCE-7M4, 4:3, lossless M —
  https://raw.pixls.us/getfile.php/6930/nice/Sony%20-%20ILCE-7M4%20-%204:3.ARW
  SHA-256 `d453005714327addd75bcb99c1c6223173dc92f2a59542d82e6761ef0e0e7571`
- file 6931: Sony ILCE-7M4, 4:3, lossless S —
  https://raw.pixls.us/getfile.php/6931/nice/Sony%20-%20ILCE-7M4%20-%204:3.ARW
  SHA-256 `cbbd0930c7d8706dff84c68a2004454266e6fd0d8354f5f76a106b5d776e0223`
- file 6933: Sony ILCE-7M4, 14bit 14bit uncompressed (3:2), APS-C —
  https://raw.pixls.us/getfile.php/6933/nice/Sony%20-%20ILCE-7M4%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW
  SHA-256 `bc0089c821a3711ebbeec3844cde5e5c247ac7cf9ca8ad9ae03a977b232216b2`
- file 6936: Sony ILCE-7M4, 14bit (3:2), APS-C compressed —
  https://raw.pixls.us/getfile.php/6936/nice/Sony%20-%20ILCE-7M4%20-%2014bit%20(3:2).ARW
  SHA-256 `639a6d4db881f1359e3ea7e1137b314e59417d24e6d4d862b7202111a2c823b2`
- file 7361: Sony ILCE-9M3, 14bit (3:2), compressed —
  https://raw.pixls.us/getfile.php/7361/nice/Sony%20-%20ILCE-9M3%20-%2014bit%20(3:2).ARW
  SHA-256 `81b0b140f34356964fdb4adf5e202eb01d5e5e5a1b61b861954a183fc30d4bf0`
- file 7364: Sony ILCE-9M3, 3:2, lossless S —
  https://raw.pixls.us/getfile.php/7364/nice/Sony%20-%20ILCE-9M3%20-%203:2.ARW
  SHA-256 `3d9da593a027bdbf31589eb950b04be7ce3f3dc6105ca339c5b7702ffa7fefdd`
- file 7835: Sony ILCE-1M2, 14bit Lossy (3:2), APS-C —
  https://raw.pixls.us/getfile.php/7835/nice/Sony%20-%20ILCE-1M2%20-%2014bit%20Lossy%20(3:2).ARW
  SHA-256 `050c924e5f78afd8479aa442f17b8650e0a5ebfa5757e57368cb0dc865ca2417`
- file 8021: Sony ZV-E10M2, 12bit (4:3), lossless —
  https://raw.pixls.us/getfile.php/8021/nice/Sony%20-%20ZV-E10M2%20-%2012bit%20(4:3).ARW
  SHA-256 `49db06da969cf3894cf070d9171fe0ed4d0f125e16a87b5eba7eaec27cd75595`
- file 8846: Sony ILCE-7M5, 14bit (3:2), FF compressed HQ —
  https://raw.pixls.us/getfile.php/8846/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW
  SHA-256 `4e3a99cbcf2a348decaf3ca68c5de22b7a05eaa590f4e9184735c1f9c45213a7`
- file 8847: Sony ILCE-7M5, 14bit (3:2), FF compressed —
  https://raw.pixls.us/getfile.php/8847/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW
  SHA-256 `46d73475dfd8f96fd7e2f4d4a721a36cbbaba3d6ea95a4851809cd9d252b2a80`
- file 8848: Sony ILCE-7M5, 14bit (4:3), APS-C lossless —
  https://raw.pixls.us/getfile.php/8848/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(4:3).ARW
  SHA-256 `51ad709cba01a5f05e3c723b779f6b5fda8fa7b378494dbb40b4d3d3aa5494a4`
- file 8849: Sony ILCE-7M5, 14bit (3:2), APS-C compressed HQ —
  https://raw.pixls.us/getfile.php/8849/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW
  SHA-256 `c16cae99d26a2f8ad183d31a23823310a994aa058d55cfe56e4f82ba56865f57`
- file 8850: Sony ILCE-7M5, 14bit (3:2), APS-C compressed —
  https://raw.pixls.us/getfile.php/8850/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW
  SHA-256 `8315af2a9889709f4c836dbaadc23d226847e5a0630fda212a9f896d5fe0569f`
