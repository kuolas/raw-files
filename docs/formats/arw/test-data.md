# ARW: test data

Real ARW files are large and their licenses vary, so the raw-files tests
combine small committed fixtures that we build ourselves with larger public
samples that CI downloads and checks against a hash. This page lists the
sources, the rules for what may be committed, what the public archive holds
for Sony, a minimal set of files, how to build fixtures, and the files the
research was checked against. Back to [the ARW overview](README.md).

Claims carry the confidence tags of the ARW notes
([README](README.md#confidence-tags)). A sample is cited as "raw.pixls.us file" plus its id;
[Files checked](#files-checked) gives the URL and SHA-256 of each.
Numbers in brackets point to the [Sources](#sources) at the end, retrieved
in October 2026.

Status: desk research plus structural checks on 36 CC0 sample files
(October 2026), listed in [Files checked](#files-checked). The checks were
made with throwaway scripts that are not in the repository, and no pixel
output was compared with a reference decoder.

## 1. Sources and their license status

| Source | License status | Commit to the repository? |
|---|---|---|
| raw.pixls.us | The upload form asks contributors to release files under CC0. Unlike the directory listing, the site's JSON catalog gives a license for each file: 200 of the 209 Sony-family files are CC0, and nine are CC BY-NC-SA imports from rawsamples.ch (section 3.2). [1] **[P]** | Only a file the catalog lists as CC0, and only if small. Normally download in CI instead (section 2). |
| rawsamples.ch (the earlier archive) | Mostly CC BY-NC-SA 2.5 CH; replaced by raw.pixls.us in 2017. [4][5] **[S]** | No. The non-commercial and share-alike terms do not fit `GPL-3.0-or-later`. |
| dnglab RawDB (rawdb.dnglab.org) | Uploads must be CC0. The site's public catalog gives a license and a SHA-256 for each file. On 30 December 2026, 222 of its 231 `.arw` entries were CC0 and nine CC BY-NC-SA 4.0, the license the site gives for its imports from rawsamples.ch. The mark is the word of the uploader or the operator. RawDB has bodies that the copy of raw.pixls.us lacks: ILCE-7RM6 (twelve files), ILX-LR1 (five) and DSC-RX10M5 (two), all CC0. [6] **[P]** | No. Download only, and only a file the catalog marks CC0. |
| ExifTool sample images | The Sony archive (761 models, 8.5 MB, 2025-12-03) holds JPEG files only, with the main image replaced and previews removed. No license is stated. [7] **[P]** | No. Treat as unlicensed. |
| Test files of other projects: exiv2's `.exv` metadata extracts, exif-py's A7 III ARW, metadata-extractor's Sony APP1 segments, the three files rawkit's tests fetch from Graphite's server | The projects are GPL-2.0-or-later, BSD-3-Clause, Apache-2.0 and MIT OR Apache-2.0; the license of each file is not stated. [8] **[P]** | No. |
| Fuzzing corpora | OSS-Fuzz's LibRaw seeds cover CR2, NEF and RAF, **not ARW**; exiv2's corpus is built from exiv2's own test data. [9] **[S]** | No. Generate our own corpus from our own fixtures. |
| Review galleries (Imaging Resource, DPReview, PetaPixel, photographyblog), vendor samples (DxO), files linked from issue threads | Proprietary or unknown. Imaging Resource allows local, private, non-commercial use only. [10] **[S]** | No, and do not redistribute. Manual experiments only. |
| Files you made yourself | Yours to license. | Yes, with provenance recorded (section 5). |

## 2. What is committed and what is downloaded

The rules are those of the [NEF test-data page](../nef/test-data.md); this
section only adds what is specific to Sony.

**Committed** (small, a few KB each, license clear):

- hand-built fixtures (section 5.1);
- fixtures stripped from a CC0 sample, with the pixel data removed and the
  structure kept;
- corrupted variants of those (section 5.2);
- minimal reproducers for bugs, each added with its fix.

**Downloaded, in CI or on request** (large: 5.9 MiB to about 129 MiB per
ARW, and 325 MiB for the one ARQ [1]):

- real samples from raw.pixls.us, fetched by URL and **pinned by SHA-256**.
  The site publishes `filelist.sha256` and repeats each file's hash in the
  catalog; the repository records the hash of each file it uses, and CI
  fails if a download differs. [1][3] **[P]**
- Before adding a file to the list, check its license in the catalog
  (the `set=noncc0` view lists the exceptions) and note it in the list
  entry. [1] **[P]**
- Tests that need these files are skipped, not failed, when they are
  absent, so contributors can run the suite offline.
- The ARQ is in an opt-in "large" tier, fetched only with
  `RAW_FILES_LARGE=1`.

Practical points for the download step, as observed in October 2026
**[P]**:

- The server ignores HTTP range requests, so even a preview-only test
  fetches the whole file.
- File URLs contain spaces, parentheses and colons; percent-encode them.
- The folders `data/Sony/` and `data/SONY/` coincide on a case-insensitive
  file system. Key a local cache on the file id or the hash, not on the
  path.

The repository never holds a file whose license is unclear, however small.

### 2.1 The CI set

The files CI downloads are listed in
[`tests/samples.tsv`](../../../tests/samples.tsv), the source of truth for
their names, hashes, licenses and URLs; `scripts/fetch-samples.sh`
downloads them and checks each hash, and the tests in `tests/arw/` read
them. The set is every file of [Files checked](#files-checked): 38 in the
normal tier, and the ARQ (file 3255) in the large tier, which the script
fetches only with `RAW_FILES_LARGE=1`.

For each file, `tests/arw/` checks the previews against
[section 7.2](container-and-previews.md#72-expected-results-on-the-checked-files)
and [section 4](container-and-previews.md#4-preview-sizes-by-body-and-generation)
of the container page: their sizes, offsets and lengths, the padding after
each end-of-image marker, and IFD0's orientation. Those expected results
are now checked by the test suite as well as by the throwaway scripts.

The tests also check every metadata value the reader gives for each file
against a table generated from a walk of the file's IFDs and Exif IFD, by
the reader's rules, with serial numbers recorded by their shape alone; that
table is the record of the values, so this page does not repeat it. How
a sample comes in, how its rows are made and how to check one is on the
[sample files page](../sample-files.md).

### 2.2 The focus point of each file

The focus-point facts tagged [F] in
[makernote-and-metadata.md](makernote-and-metadata.md#96-focus-point)
were measured on 2026-10-19 on all 36 files, with a script of my own,
kept outside the repository, reading the MakerNote's
FocusLocation (0x2027), FocusLocation2 (0x204A), FocusFrameSize (0x2037)
and FocusMode (0x201B). What each file records, and the focus point that
the rules of
[ADR012](../../architecture-decisions/adr012-focus-points-as-the-camera-records-them.md)
give from it (FocusLocation2 equals FocusLocation wherever it is
present, so it is not repeated). Since 2026-10-21 the reader gives these
points, and `tests/arw/` checks the last column on every file, its
table giving the reason for each file that gives none; on that day
ExifTool 13.55, run as a reader to compare with, reported the same
FocusLocation, FocusFrameSize and FocusLocation2 on every file (on
the bodies without 0x201B its FocusMode comes from other tags, so it was
compared only where that tag exists):

| Id | Body | What the file records | Focus point by ADR012's rules |
|---|---|---|---|
| 964 | SLT-A55V | no focus tag read | none: no FocusLocation; a point number in CameraInfo only |
| 968 | ILCE-7M2 | FocusMode 0 | none: manual focus, and no FocusLocation either |
| 1310 | ILCE-7RM2 | FocusLocation `[7952, 5304, 3976, 2652]`; FocusMode 0 | none: manual focus |
| 1311 | ILCE-7RM2 | FocusLocation `[7952, 5304, 3976, 2652]`; FocusMode 0 | none: manual focus |
| 1351 | DSC-F828 | no focus tag read | none: no focus tag at all |
| 1457 | NEX-5 | no focus tag read | none: no FocusLocation; a point number in CameraInfo only |
| 1541 | ILCE-9 | FocusLocation `[6000, 4000, 2662, 2000]`; FocusMode 3 | frame 6000 × 4000, center (2662, 2000), area none |
| 1542 | ILCE-9 | FocusLocation `[6000, 4000, 2493, 1808]`; FocusMode 3 | frame 6000 × 4000, center (2493, 1808), area none |
| 1582 | ILCE-7S | FocusMode 0 | none: manual focus, and no FocusLocation either |
| 2271 | DSLR-A200 | no focus tag read | none: no FocusLocation; a point number in CameraInfo only |
| 2346 | DSLR-A100 | no focus tag read | none: no FocusLocation; only the Minolta block, which is not read |
| 2497 | DSLR-A390 | no focus tag read | none: no FocusLocation; a point number in CameraInfo only |
| 2521 | DSLR-A700 | no focus tag read | none: no FocusLocation; a point number in CameraInfo only |
| 3012 | DSC-RX100M6 | FocusLocation `[3648, 3648, 1824, 1824]`; FocusMode 4 | frame 3648 × 3648, center (1824, 1824), area none |
| 3015 | DSC-RX100M6 | FocusLocation `[5472, 3080, 2736, 936]`; FocusMode 4 | frame 5472 × 3080, center (2736, 936), area none |
| 3221 | DSC-R1 | no focus tag read | none: no focus tag at all |
| 3251 | ILCE-7RM3 | FocusLocation `[7952, 5304, 3976, 1911]`; FocusMode 2 | frame 7952 × 5304, center (3976, 1911), area none |
| 3255 | ILCE-7RM3 | FocusLocation `[7952, 5304, 3976, 1911]`; FocusMode 2 | frame 7952 × 5304, center (3976, 1911), area none |
| 3751 | SLT-A99V | FocusMode 3 | none: no FocusLocation; a mask of A-mount points, no position |
| 4051 | Hasselblad Lunar | no focus tag read | none: no FocusLocation; focus data only in an enciphered block |
| 4466 | ILCE-1 | FocusLocation `[8640, 5760, 4320, 2880]`; FocusFrameSize `[1026, 912, 0]`; FocusMode 2 | frame 8640 × 5760, center (4320, 2880), area 1026 × 912 |
| 5418 | ILCE-7SM3 | FocusLocation `[4240, 2832, 2120, 1180]`; FocusFrameSize `[92, 94, 257]`; FocusMode 3 | frame 4240 × 2832, center (2120, 1180), area 92 × 94 |
| 5811 | DSC-RX100 | no focus tag read | none: no focus tag at all |
| 5858 | DSLR-A900 | no focus tag read | none: no FocusLocation; a point number in CameraInfo only |
| 6736 | ILCE-6700 | FocusLocation `[6192, 4128, 3096, 2064]`; FocusFrameSize `[135, 138, 257]`; FocusMode 2 | frame 6192 × 4128, center (3096, 2064), area 135 × 138 |
| 6929 | ILCE-7M4 | FocusLocation `[7008, 4672, 3832, 2102]`; FocusFrameSize `[350, 351, 257]`; FocusMode 3 | frame 7008 × 4672, center (3832, 2102), area 350 × 351 |
| 6930 | ILCE-7M4 | FocusLocation `[7008, 4672, 3482, 2306]`; FocusFrameSize `[350, 351, 257]`; FocusMode 3 | frame 7008 × 4672, center (3482, 2306), area 350 × 351 |
| 6931 | ILCE-7M4 | FocusLocation `[7008, 4672, 3591, 2306]`; FocusFrameSize `[350, 351, 257]`; FocusMode 3 | frame 7008 × 4672, center (3591, 2306), area 350 × 351 |
| 6933 | ILCE-7M4 | FocusLocation `[4608, 3072, 2304, 1529]`; FocusFrameSize `[230, 231, 257]`; FocusMode 3 | frame 4608 × 3072, center (2304, 1529), area 230 × 231 |
| 6936 | ILCE-7M4 | FocusLocation `[4608, 3072, 2275, 1516]`; FocusFrameSize `[230, 231, 257]`; FocusMode 3 | frame 4608 × 3072, center (2275, 1516), area 230 × 231 |
| 7361 | ILCE-9M3 | FocusLocation `[6000, 4000, 3000, 2000]`; FocusFrameSize `[0, 0, 0]`; FocusMode 0 | none: manual focus |
| 7364 | ILCE-9M3 | FocusLocation `[3008, 2000, 1504, 1000]`; FocusFrameSize `[0, 0, 0]`; FocusMode 0 | none: manual focus |
| 7835 | ILCE-1M2 | FocusLocation `[5616, 3744, 2808, 1872]`; FocusFrameSize `[1386, 998, 0]`; FocusMode 3 | frame 5616 × 3744, center (2808, 1872), area 1386 × 998 |
| 8021 | ZV-E10M2 | FocusLocation `[6192, 4128, 3096, 2064]`; FocusFrameSize `[135, 138, 257]`; FocusMode 2 | frame 6192 × 4128, center (3096, 2064), area 135 × 138 |
| 8846 | ILCE-7M5 | FocusLocation `[7008, 4672, 3504, 2336]`; FocusFrameSize `[745, 594, 257]`; FocusMode 2 | frame 7008 × 4672, center (3504, 2336), area 745 × 594 |
| 8847 | ILCE-7M5 | FocusLocation `[7008, 4672, 3504, 2336]`; FocusFrameSize `[745, 594, 257]`; FocusMode 2 | frame 7008 × 4672, center (3504, 2336), area 745 × 594 |
| 8848 | ILCE-7M5 | FocusLocation `[4608, 3072, 2304, 1536]`; FocusFrameSize `[490, 390, 257]`; FocusMode 2 | frame 4608 × 3072, center (2304, 1536), area 490 × 390 |
| 8849 | ILCE-7M5 | FocusLocation `[4608, 3072, 2304, 1536]`; FocusFrameSize `[490, 390, 257]`; FocusMode 2 | frame 4608 × 3072, center (2304, 1536), area 490 × 390 |
| 8850 | ILCE-7M5 | FocusLocation `[4608, 3072, 2304, 1536]`; FocusFrameSize `[490, 390, 257]`; FocusMode 2 | frame 4608 × 3072, center (2304, 1536), area 490 × 390 |

"No focus tag read" means that the file has none of these four tags; the
last column says what such a file records instead, as
[makernote-and-metadata.md](makernote-and-metadata.md#96-focus-point)
lists it: a point number or a mask in a plain tag, which needs a table of
the body's points, the A100's Minolta block, focus data in an enciphered
block only, or nothing.

File 968 joined the set on 8 December 2026. The same script read it
that day, and exiv2 0.28.9, run as a reader to compare with, also
reported manual focus. File 8021 joined it on 23 December 2026. ExifTool
13.55, run as a reader, gives it the values of file 6736, with FocusMode 2.
File 2497 joined it on the same day. It records none of these tags.

### 2.3 The camera settings of each file

The camera-settings facts tagged [F] in
[makernote-and-metadata.md](makernote-and-metadata.md#97-camera-settings)
were measured on 2026-10-23 on all 36 files and on the five Sony JPEGs of
the [JPEG test data](../jpeg/test-data.md#2-the-sample-files), with a
bounds-checked script written from these pages that read each tag's
type, count and value, and whether the value lies inside the
MakerNote's declared length. ExifTool 13.55 was run on the same files
as an independent reader to compare with, and read the same values,
with the exceptions that page names; nothing of it is in the
repository, the tests or CI.

Which files record each setting; the values are in
[makernote-and-metadata.md](makernote-and-metadata.md#97-camera-settings):

| Setting | Tag | Files that record it | Files without it |
|---|---|---|---|
| Exposure program | Exif 0x8822 | all 36 and the five JPEGs | none |
| Metering mode | Exif 0x9207 | all 36 and the five JPEGs | none |
| Flash | Exif 0x9209 | all 36 and the five JPEGs; 16 (not fired) on every one | none |
| White balance | Exif 0xA403 and 0x9208 | all 36 and the five JPEGs | none |
| White balance | MakerNote 0x0115 | 33 and four JPEGs | 1351, 2346, 3221 and the A100 JPEG |
| Color temperature | MakerNote 0xB021 | 34 and the five JPEGs; 5500 on 7361 and 7364, 0 on the others | 1351, 3221 |
| Fine-tuning | MakerNote 0x2014 | 28 and four JPEGs; `0, 0` on every one | 964, 1351, 1457, 2271, 2346, 2521, 3221, 5858 and the A100 JPEG |
| Fluorescent lamp | MakerNote 0x0112 | 33 and four JPEGs; 0 on every one | 1351, 2346, 3221 and the A100 JPEG |
| Electronic front curtain setting | MakerNote 0x201A | 1310, 1311, 1541, 1542, 1582, 3012, 3015, 3251, 3255, 3751, 4466, 5418, 6736, 6929 to 6931, 6933, 6936, 7361, 7364, 7835, 8846 to 8850 and four JPEGs | 964, 1351, 1457, 2271, 2346, 2521, 3221, 4051, 5811, 5858 and the A100 JPEG |
| Shutter used | none plain | none | all |
| APS-C mode | none plain | none | all; the APS-C files are 1582, 6933, 6936, 7835 and 8848 to 8850 |
| Raw image size | MakerNote 0x202E | 3012, 3015, 3251, 3255, 4466, 5418, 6736, 6929 to 6931, 6933, 6936, 7361, 7364, 7835, 8846 to 8850 and the ILCE-7M3 JPEG | the 16 others and four JPEGs |
| Color space | Exif 0xA001 | all 36 and the five JPEGs; 65535 on 2346, 3221, 5858 | none |
| Color space | InteropIndex | 35 and the five JPEGs; `R03` on 3221 and 5858, empty on 2346 | 1351 |
| Focal length in 35 mm terms | Exif 0xA405 | 34 and the five JPEGs; 0 on 1582 | 1351, 3221 |
| Software | IFD0 0x0131 | 34 and the five JPEGs | 1351, 3221 |

File 968 joined the set on 8 December 2026, and a script of the same
kind read it that day. It records the same tags as file 1582, with the
same values where the table gives them, but one: its color temperature
is 2700. Its white balance, 0x0115, is 112, custom, where file 1582
holds 48, shade. exiv2 0.28.9, run as a reader to compare with, read the
same values.

My own ILCE-7M2 files, which stay private, were read on 2026-10-24 with
the same script, and only counts and the distributions of values were
kept: 3,161 ARW files and 1,972 camera JPEGs, none of them rewritten by a
program; two more could not be read over the network. What they show is in
[makernote-and-metadata.md](makernote-and-metadata.md#97-camera-settings).

On 2026-10-25 I shot 32 frames of one scene with the same ILCE-7M2 for
these values, one or more per white balance setting, fine-tuning,
electronic front curtain setting and color space, 30 of them as an
ARW file and a JPEG, and six more later that day, each an ARW file and
a JPEG, under auto and two custom white balances, one of them measured
anew. They stay private; what the notes give of them is each setting
and the values it was stored as. The same script read them, with
0x2014 added to the tags it reads; the table's fine-tuning row is from
the files above, read again with it on the same day. As for the
[NEF frames](../nef/test-data.md#24-files-checked-for-the-camera-settings),
no note of the setting was kept while shooting, so each frame was
matched to its setting by the order of the shots and by its tags, and
the direction of each fine-tuning value was read from the average
color of the frame's JPEG against the frame shot without a shift.
Sony's Imaging Edge Desktop, run afterwards on the fine-tuning frames
as a reader to compare with, names the setting each holds, and agrees.
ExifTool 13.55, run on these frames as a reader to compare with,
showed which tag changed with the fine-tuning: 0x2014, which it calls
WBShiftAB_GM.

Eleven of these frames, LGS03150 to LGS03160, confirm codes of the
white balance and of the kind of fluorescent lamp
([makernote-and-metadata.md](makernote-and-metadata.md#910-more-capture-settings)).
Read again on 2026-11-20, each holds:

| Frames | Setting | Exif LightSource | 0x0115 | 0x0112 |
|---|---|---|---|---|
| LGS03151 | auto | 0 | 0 | 0 |
| LGS03150, LGS03152 | daylight | 1 | 16 | 0 |
| LGS03153 | shade | 11 | 48 | 0 |
| LGS03154 | cloudy | 10 | 32 | 0 |
| LGS03155 | tungsten | 3 | 64 | 0 |
| LGS03156 to LGS03159 | the four fluorescent lamps | 15, 14, 13, 12 | 96 | -1, 0, 1, 2 |
| LGS03160 | flash | 4 | 80 | 0 |

Each frame's ARW file and JPEG hold the same values; LGS03150's JPEG
was not among the files read.

The picture style and the processing settings of
[makernote-and-metadata.md](makernote-and-metadata.md#911-picture-style-and-processing)
were counted on 2026-11-24, by a counting program over
`CameraFile::entries`. It read the 209 ARW-family files of
raw.pixls.us.
As counts only, it read the files of my ILCE-7M2 that hold a
MakerNote, 3,217 ARW files and 2,024 camera JPEGs. ExifTool and exiv2
were not run, and no frame was shot in a known setting.

2,024 shots of mine have one ARW file and one camera JPEG. The two
files of a shot hold the same values but one. The high ISO noise
reduction is 0 in every ARW file and 2 in every JPEG.

## 3. What raw.pixls.us holds for Sony

### 3.1 Access

- Files live under `https://raw.pixls.us/data/<Make>/<Model>/`; each also
  has a download URL by id, `https://raw.pixls.us/getfile.php/<id>/nice/`
  followed by a readable name ([Files checked](#files-checked) gives full
  examples). [1][2]
  **[P]**
- `https://raw.pixls.us/data/filelist.sha256` lists `<sha256> *<path>` for
  every file on the site (2016 lines). [3] **[P]**
- The JSON catalog, `https://raw.pixls.us/json/getrepository.php?set=all`,
  gives per file the make, model, mode label, remark, license, date, the
  download link with its SHA-256 and size, and a link to a metadata dump;
  `set=noncc0` lists the non-CC0 files, and
  `https://raw.pixls.us/json/getrepository-missing.php?set=missing` the
  bodies without samples. [1] **[P]**
- The whole archive can be cloned with Git LFS
  (`https://raw.pixls.us/data.lfs.git`). [1] **[P]**

Three traps in the catalog:

- **The column that looks like a size in MB is megapixels.** It equals the
  raw IFD's width times height (42.56 for the 8000×5320 of file 1310). The
  file size is the MiB figure in the link text, which matched every one of
  the 36 downloads to the byte. Every strip and tile lies inside its file;
  apparent "strips larger than the file" come from comparing with the
  megapixel column. **[F]**
- **Mode labels are not a statement of the codec.** They follow fields
  such as BitsPerSample: "8bit" is the A700's BitsPerSample (file 2521),
  and "(4:3)" marks lossless files whose tile-padded raw IFD is close to
  4:3 although the image is 3:2 (files 4466, 6929, 6736, 8848). **[F]**
  Some aspect-ratio labels are wrong, and the ILCE-7 file is labeled
  "14bit compressed" under a file name that says "uncompressed". [1]
  **[P]** The label is right: file 1536 is cRAW with BitsPerSample 14.
  **[F]**
- **The per-file metadata dumps are exiv2 output, not ExifTool's**, at
  `getfile.php/<id>/exif/<original name>.exif.txt`, and no hash is
  published for them. They omit what exiv2 does not decode (the raw IFD's
  Sony tags such as 0x7000, 0x7010, 0x7310 and 0x7313, the SR2Private
  contents, the MakerNote header bytes), they give no pixel size for the
  IFD0 and IFD1 JPEGs, and they under-report OffsetTime\*: files 1541,
  1542, 3012, 3015, 3251, 4466 and 5418 carry all three OffsetTime tags
  that their dumps do not show. **[F]** Use the dumps to choose files, not
  as evidence.

### 3.2 Contents

From the catalog and directory listings in October 2026 [1][2] **[P]**:

- **209 Sony-family files from 109 bodies**, about 7.8 GiB, of which
  7.6 GiB is CC0: 100 body folders under `data/Sony/`, 8 under
  `data/SONY/` (DSC-RX1RM3, DSC-RX100M7A, ILCE-1M2, ILCE-7M5, ILCE-6400A,
  ILME-FX2, ZV-1M2, ZV-E10M2) and `data/HASSELBLAD/Lunar/`.
- **Formats:** 1 SRF (DSC-F828), 1 SR2 (DSC-R1), 1 ARQ (ILCE-7RM3) and
  206 ARW, the Hasselblad Lunar included. The extension is `.ARW` on most
  files and `.arw` on nine.
- The catalog's Sony listing also carries 24 Hasselblad 3FR, FFF and DNG
  files. They are not Sony formats, but their metadata dumps were read to
  check the reader's rule for a Hasselblad Make: none of the 11 3FR and 11
  FFF files carries DNGVersion or DNGPrivateData, and the two DNG files,
  from the L1D-20c and L2D-20c drone camera modules, carry both. The
  Lunar's dump shows its DNGPrivateData, so the dumps show the tag when a
  file has it. **[S]**
- **The nine non-CC0 Sony files**, all CC BY-NC-SA imports from
  rawsamples.ch, with their ids: DSLR-A300 (339), DSC-RX10M2 (340), NEX-3
  (348), DSLR-A580 (350), DSLR-A330 (355), DSLR-A850 (356), NEX-5R (359),
  NEX-7 (360) and DSLR-A550 (362). Never commit them and never use them in
  CI.
- **Bodies under `data/Sony/`:** DSC-F828, DSC-HX95, DSC-HX99, DSC-R1,
  DSC-RX0, DSC-RX0M2, DSC-RX1, DSC-RX1R, DSC-RX1RM2, DSC-RX10 to RX10M4,
  DSC-RX100 to RX100M7 (with M5A); DSLR-A100, A200, A230, A290, A300, A330,
  A350, A380, A390, A450, A500, A550, A560, A580, A700, A850, A900;
  ILCA-68, ILCA-77M2, ILCA-99M2; ILCE-1, ILCE-7, 7C, 7CM2, 7CR, 7M2, 7M3,
  7M4, 7R, 7RM2, 7RM3, 7RM3A, 7RM4, 7RM4A, 7RM5, 7S, 7SM2, 7SM3; ILCE-9,
  9M2, 9M3; ILCE-3000, 3500, 5000, 5100, 6000, 6001, 6100, 6300, 6400,
  6500, 6600, 6700; ILCE-QX1; ILME-FX3, ILME-FX30; NEX-3, 3N, 5, 5N, 5R,
  5T, 6, 7, C3, F3; SLT-A33, A35, A37, A55, A57, A58, A65, A77, A99;
  UMC-R10C; ZV-1, ZV-E1, ZV-E10.
- **Bodies with several modes:**
  - nine files each, covering uncompressed, compressed and lossless L, M
    and S in full frame and APS-C: ILCE-1M2, ILCE-7M4, ILCE-7RM5,
    ILCE-7CR, ILCE-9M3;
  - ILCE-7M5 (A7 V): six files, ids 8845 to 8850, Compressed, Compressed
    (HQ) and Lossless in full frame and APS-C, all ARW 6.0;
  - ILCE-7RM3: nine files, 12- and 14-bit compressed and uncompressed,
    four pixel-shift frames and the only ARQ;
  - ILCE-7RM2: seven files, 12- and 14-bit compressed and uncompressed;
  - DSC-RX1RM3 and ILME-FX2: five files each, with lossless L, M and S;
  - DSC-RX100M6: four aspect ratios (1:1, 3:2, 4:3, 16:9);
  - ILCE-1: compressed, lossless and uncompressed.
- **Missing** (the site's own list): **ILCE-7RM6** (A7R VI, the second ARW
  6.0 body), **DSC-V3** (the second SRF body), DSC-RX10M5, NEX-VG20,
  NEX-VG30, NEX-VG900, ILCE-6100A, ILX-LR1, ZV-1A and ILME-FX3A. The
  Sony-based Hasselblad **Stellar** and **HV** have no sample either.
- The missing list also names SLT-A55V and SLT-A99V, but the files
  cataloged as SLT-A55 and SLT-A99 carry the Model strings `SLT-A55V` and
  `SLT-A99V` (files 964 and 3751), so those two are naming artifacts.
  **[F]**

## 4. Recommended minimal body set

Every file below is CC0 in the catalog and was checked (see
[Files checked](#files-checked)).
"FileFormat" is the MakerNote tag 0xB000 as read from the file; ExifTool
names `3 3 1 0` ARW 2.3.1, and so on. "Why" says what the file exercises.

| FileFormat (ARW) | Body | Files | Why |
|---|---|---|---|
| none (SRF) | DSC-F828 | 1351 | IFD0 is the raw; the only JPEG is in IFD1; the SRF key chain; 14-bit data |
| `1 0 0 0` (SR2) | DSC-R1 | 3221 | SR2 keystream with a key other than the usual one; big-endian 14-bit raw in a little-endian file; GRBG pattern |
| `2 0 0 0` (1.0) | DSLR-A100 | 2346 | `SONY DSC` MakerNote header; 0x014A as a data pointer; Minolta block; ARW1 stream; 640×480 preview |
| `3 0 0 0` (2.0) | DSLR-A200, DSLR-A700 | 2271, 2521 | ARW1 coding under Compression 32767; 8-bit cRAW; thumbnail length that runs past EOI |
| `3 1 0 0` (2.1) | DSLR-A900, DSLR-A390 | 5858, 2497 | Packed 12-bit (1.5 bytes per pixel); ARW1 coding under Compression 32767 |
| `3 2 0 0` (2.2) | NEX-5 | 1457 | MakerNote values four bytes after the IFD; tone-curve knots that only the NEX-3 shares; 51 bytes of padding after the preview's EOI |
| `3 3 0 0` (2.3) | DSC-RX100, Hasselblad Lunar | 5811, 4051 | Black level 800 (1-inch sensor); non-Sony Make with a headerless MakerNote |
| `3 3 1 0` (2.3.1) | SLT-A99, ILCE-7S, ILCE-7RM2 | 3751, 1582, 1311 | The only rotated sample (Orientation 8); the smallest file (APS-C crop, 14-bit cRAW); 12-bit uncompressed stored at 14-bit scale |
| `3 3 3 0` (2.3.3) | ILCE-9, DSC-RX100M6 | 1542, 3015 | 14-bit uncompressed; first plain 0x7310 and 0x7313; a 16:9 crop with a 1920×1080 preview |
| `3 3 5 0` (2.3.5) | ILCE-7RM3 | 3251 (and ARQ 3255, large tier) | Pixel-shift frame; 0x74C7 and DefaultCropOrigin disagree; the ARQ layout |
| `4 0 0 0` (4.0) | ILCE-7SM3, ILCE-1 | 5418, 4466 | The smallest FileFormat 4.0 file with an IFD2 full-size JPEG (the smallest checked file with an IFD2 is 8849, 11.5 MB); lossless L tiles |
| `4 0 1 0` (4.0.1) | ILCE-7M4 | 6930, 6931, 6936 | Lossless M (YCbCr 4:2:0) and S (4:2:2); 14-bit cRAW in APS-C |
| `5 0 0 0` (5.0) | ILCE-9M3 | 7361 | ARW 5.0 cRAW |
| `5 0 1 0` (5.0.1) | ILCE-1M2 | 7835 | ARW 5.0.1; an enciphered 0x9050 block that is mostly `FF` (219 of 256 bytes, `FF` at the count offsets) |
| `6 0 0 0` (6.0) | ILCE-7M5 | 8847, 8849, 8848 | Compression 32766 in Compressed and Compressed (HQ), to detect and refuse; lossless tiles in an ARW 6.0 file |

These 26 files total about 706 MiB; the ARQ adds 325 MiB. **[F]**

For **preview-only tests**, eleven files are enough, about
220 MiB: 1351, 3221, 2346, 2521, 1457, 3015, 1582, 5418, 4466, 7364 and
8850. They cover the SRF and SR2 layouts, the A100, padding after EOI, a
non-standard preview size, IFD2 on ARW 4.0, raw tiles that begin like a
JPEG (4466), a YCbCr raw IFD that a preview finder must skip (7364) and an
ARW 6.0 file. **[F]**

Not on raw.pixls.us: an ILCE-7RM6 file for the tiled ARW 6.0 layout, and a
DSC-V3 SRF. dnglab's RawDB has [twelve files of the
ILCE-7RM6](#the-ilce-7rm6-files-of-rawdb), all CC0 [6] **[P]**. It has none of the DSC-V3.

## 5. Building fixtures

### 5.1 Tiny valid fixtures

Write the fixture generator as a test helper or small script in the
repository, not a binary blob nobody can regenerate. Where a binary fixture
is committed, a text file next to it records how it was made, the source
sample's id, URL, SHA-256 and license as checked (for a derived fixture),
the date, and what it exercises, as on the
[NEF page](../nef/test-data.md). The ARW-specific pieces:

1. **The IFD chain, per generation.** Every checked file is little-endian
   with IFD0 at offset 8. **[F]**
   - Before ARW 4.0: IFD0 with NewSubfileType 1, Compression 6, the
     preview in 0x0201 and 0x0202, one SubIFD offset, the Exif IFD and
     0xC634 (BYTE, count 4); IFD1 with a thumbnail in 0x0201 and 0x0202;
     IFD1's next pointer 0.
   - From ARW 4.0: the same, plus an IFD2 reached from IFD1's next pointer,
     with NewSubfileType 1, Compression 7, Photometric 6, BitsPerSample
     8,8,8, SamplesPerPixel 3, YCbCrSubSampling 2,1 and a baseline JPEG in
     0x0201 and 0x0202; its next pointer 0.
   - The raw SubIFD: NewSubfileType 0, Photometric 32803, a CFAPattern,
     and a strip of a few dummy bytes. Keep the Sony tags out of ascending
     order as real files do (0x011A, 0x7000, 0x0111 …) so a reader that
     requires sorted entries fails. **[F]**
   - An SRF shape (IFD0 is the raw and has no StripOffsets; the only JPEG
     is in IFD1) and an A100 shape (MakerNote with the `SONY DSC \0\0\0`
     header, 0x014A holding a data offset rather than an IFD, MakerNote
     tag 0xB028 pointing at a Minolta block that references the IFD0
     preview a second time). **[F]**
2. **Preview JPEGs.** Small baseline JPEGs that start `FF D8 FF DB`, with
   no APP segment, as every embedded Sony JPEG checked does. **[F]** Put
   the largest in a different IFD in different fixtures, so tests prove
   the choice is by measured size. Give one a declared length that runs a
   few bytes past EOI, as the A-mount thumbnails and the NEX-5 and A55
   previews do. **[F]**
3. **Lossless tiles.** A tiled raw IFD (Compression 7, 512×512 tiles,
   TileOffsets and TileByteCounts, plus StripOffsets and StripByteCounts
   that cover the same bytes as real files have) whose tiles begin
   `FF D8 FF C3`. A preview finder must not take them. Each tile is a SOF3
   lossless JPEG; real L tiles are 256×256 with four components, precision
   14 and predictor 1, and real M and S tiles are 512×512 YCbCr with
   precision 16 while BitsPerSample says 15. **[F]** Store the tiles column
   by column while TileOffsets lists them row by row, as file 4466 does, so
   a decoder cannot assume ascending offsets. **[F]** A lossless JPEG
   encoder with predictor 1 is short enough to write in the test helper
   from ITU-T T.81.
4. **SR2Private with the keystream.** IFD0's 0xC634 points at the
   SR2Private IFD (0x7200 offset, 0x7201 length, 0x7221 key), which locates
   the encrypted SR2SubIFD holding 0x7310, 0x7313 and 0x787F. Build the
   SR2SubIFD in plain form, then encrypt it with the keystream described in
   [makernote-and-metadata.md](makernote-and-metadata.md). Offsets inside
   it are file offsets, and it has no next-IFD pointer. **[F]**
   - Use the key bytes `11 22 33 44`, which every ARW checked carries, in
     one fixture and a different key in another (the DSC-R1 file 3221 uses
     one), so the code cannot hard-code the key. **[F]**
   - The cipher is its own inverse, so a generator and a reader that share
     one routine would agree even if both were wrong. Add a known-answer
     test: a short run of encrypted bytes, the key and the plain bytes
     taken from a CC0 sample, with its id and hash in the provenance note.
5. **MakerNote variants.** Headerless, with the value data starting right
   after the entries (most bodies) and four bytes after them (A-mount
   DSLRs, early NEX and SLT, the DSC-R1); FileFormat values for each
   generation; Make `HASSELBLAD` with SonyModelID 289 (the Lunar). **[F]**
   An enciphered 0x9050 block with a known shutter count can be made with
   the forward map, b³ mod 249, so the generator needs no table.
6. **cRAW blocks.** A strip of a few 32-pixel groups, each two 128-bit
   blocks, built by an encoder in the test helper (11-bit maximum and
   minimum, 4-bit positions, fourteen 7-bit differences; see
   [raw-data.md](raw-data.md)), plus the four 0x7010 knots. Cover the
   maximum and minimum at the first and last positions, every shift from 0
   to 4, and values near 2047, with expected outputs worked out by hand.
   The width is a multiple of 32, as in every cRAW file checked. **[F]**
7. **ARW 6.0 detection.** A raw IFD with Compression 32766 and a short
   strip that starts like a real one (a tile count of 1, a tile record
   pointing at offset 512, a stream beginning `A000`), plus an IFD2
   preview. The test expects the preview and a typed unsupported error for
   the raw data, never a decode. **[F]** (layout)
8. **ARQ.** A raw IFD with SamplesPerPixel 4 and Photometric 32892, which
   the preview finder must skip by role, and MakerNote 0x202F PixelShiftInfo.
   **[F]**
9. **Stripped real files.** Offsets are absolute everywhere in an ARW,
   inside the MakerNote and the SR2SubIFD too, so stripping pixel data
   means rewriting offsets: the stripping helper is in effect a small TIFF
   rewriter. Getting those offsets right is what such a fixture tests.
   **[F]** (absolute offsets)

### 5.2 Corrupted variants

Everything in section 5.2 of the [NEF page](../nef/test-data.md) applies.
ARW adds the cases below; [security.md](security.md) gives the history
behind each. Derive them from valid fixtures so each breaks one rule, and,
as CONTRIBUTING.md asks of regression tests, see each test fail before
relying on it. Every one must get a result, never a panic
([ADR008](../../architecture-decisions/adr008-lints-and-panics.md)).

- An IFD0 chain that loops (IFD2 back to IFD0), or that is longer than any
  real file's (real chains end after IFD1 or IFD2). **[F]**
- 0x0201 and 0x0202 pointing at a raw tile that starts `FF D8 FF C3`; an
  IFD that claims Compression 7, Photometric 6 and 8 bits but holds SOF3
  data.
- 0xC634 with a type other than BYTE or a count other than 4; SR2Private
  offset plus length past the end of the file; a length of 0, not a
  multiple of 4, or huge; a decrypted IFD whose offsets point before the
  block or past its end; an entry count of 0 or above 1000; a wrong key,
  which yields garbage that must be ignored.
- A truncated enciphered 0x9050 or 0x94xx block, shorter than the fixed
  offsets read from it; a `SONY DSC` header with nothing after it.
- The A100's 0x014A data pointer past the end of the file; Minolta block
  lengths that run past the MakerNote.
- An SRF whose key position (MakerNote start plus 0x8DDC) is past the end
  of the file, or whose chain of SRF IFDs points backwards or to itself.
- cRAW with a width under 32 or not a multiple of 32, a strip shorter than
  width times height, a block whose maximum and minimum share a position,
  or whose maximum is below its minimum.
- Lossless tiles: a tile count that does not match the image size divided
  by the tile size, a tile size of 0, overlapping tile ranges, a tile
  shorter than its JPEG header, a malformed DHT segment.
- An ARQ strip shorter than 8 × width × height bytes; SamplesPerPixel 4
  without Photometric 32892.
- An ARW 6.0 strip with a huge tile count or a tile record outside the
  strip (the error must be the same typed refusal or a parse error, never a
  read out of bounds).

## 6. How samples answer the open questions

The list of unresolved facts is in [open-questions.md](open-questions.md).
The first rows were settled by the files checked; the rest name the files
that would settle them, mostly with a dump of the tags and a read of a few
bytes. **[I]** unless marked.

| Question | Sample files | State |
|---|---|---|
| Where the largest preview lives, per generation | All 36 | Settled: IFD0 (about 1616×1080) before ARW 4.0, a full-size JPEG in IFD2 from ARW 4.0 on (16 files) **[F]** |
| Whether the A7 V's Compressed and Compressed (HQ) differ in codec, and whether the catalog swapped their labels | 8846 to 8850 | Settled: both Compression 32766; Quality 4 or 5 tells them apart; RAWFileType is 3 on both; labels not swapped, HQ files are smaller **[F]** |
| Whether ARW 1.0 is compressed, and the A100's byte order | 2346 | Settled: an ARW1 stream in a little-endian file **[F]** |
| How 12-bit uncompressed data is scaled | 1311 | Settled: stored at 14-bit scale **[F]** |
| The ARQ layout | 3255 | Settled: four samples per pixel, Photometric 32892, R-G-G2-B **[F]** |
| Whether any ARW declares TIFF/EP or DNG conformance | All 36 | Settled: none does **[F]** |
| Where the SRF2 to SRF6 IFDs are and which key decrypts them | 1351 | Open: the IFD at SRF1's next pointer did not decrypt with any key tried |
| The DSC-F828's color filter (RGBE) | 1351 | Open: decode the decrypted image and compare the four channel means |
| The ARW 6.0 header fields beyond width and half-height; the four-tile layout | 8846 to 8850; [the ILCE-7RM6 files of RawDB](#the-ilce-7rm6-files-of-rawdb) | Settled for the layout: the A7R VI's full-frame files have four tiles, 2×2, column by column, and every other file one **[F]**. The header also gives the sizes of five sections **[F]**. Open: bytes 4 to 7 and 12 to 15 ([raw-data.md](raw-data.md#arw-60-compression-32766)) |
| CameraOrientation in deciphered 0x9400 | 3751 | Settled for the 9400a layout: byte 0x28 says 8, as IFD0 does **[F]**; the 9400b and 9400c offsets are unchecked on a rotated file |
| The 0x9050 layout on ILCE-9M3 and ILCE-1M2 | 7361, 7364, 7835 and the other files of those bodies | Open: no layout's exposure time and f-number agree with Exif's; the ILCE-6700's files pass layout d ([makernote-and-metadata.md](makernote-and-metadata.md#what-the-deciphered-blocks-hold)) |
| Which other A-mount DSLRs write ARW1 streams under Compression 32767 | DSLR-A230, A290, A350, A380, A390 (CC0); A300 and A330 are not CC0 | Settled: all seven do, as the A200 (2271) does **[F]** |
| 12-bit fallback in silent or continuous shooting | ILCE-6500 12-bit and 14-bit files (1990, 1989); the ILCE-6300 pair (783, 979) | Partly answered: only BitsPerSample differs between the two of a pair **[F]**; the scale of the samples is open |
| The ILCE-7's bit depth and codec | The ILCE-7 file (1536) | Settled: cRAW, BitsPerSample 14, as its label says **[F]** |
| Lossless M and S on other bodies | M and S files of ILCE-1M2, ILCE-7RM5, ILCE-7CR, DSC-RX1RM3, ILME-FX2 | Settled: M is 4:2:0 and S is 4:2:2 on all seven bodies **[F]** ([raw-data.md](raw-data.md#m-and-s-sizes-ycbcr-tiles)); the levels of the luma are open |
| The A7 V full-frame lossless file | 8845 | Settled: lossless Bayer tiles, as in the APS-C file 8848 **[F]** |
| Which bodies and firmware write OffsetTime\* | One file per body at FileFormat `3 3 2 0` to `3 3 5 0` (for example DSC-RX10M3, ILCE-6500, ILCE-7M3, ILCE-9M2), read from the bytes because the dumps under-report it | Open: absent on ILCE-7S firmware 3.20 (1582), present on ILCE-9 firmware 1.00 (1541) **[F]** |
| How files edited by Sony's software differ (tag 0x7240) | None on the site; needs a CC0 file edited in Imaging Edge | Open |
| The A100 firmware 1.00 thumbnail offset | An A100 file on firmware 1.00 | Open: 2346 is firmware 1.04 |
| Whether cRAW values exceed 16383 after the curve | A cRAW file of a clipped highlight | Settled: 63 of 115 files hold such values, the highest 16628. None reaches code 2047 **[F]** |
| Whether decoded pixels match a reference decoder | Any of the files checked | Settled for the 39 files of 16-bit words, the 115 of cRAW, the two of packed samples, the nine of ARW1 and the 19 of lossless Bayer tiles: every sample equals LibRaw's, but for five rows of ARW1 that it leaves at zero **[F]**. LibRaw does not write the 19 files of YCbCr tiles as stored. They equal the output of a decoder of my own **[F]**. Open for the layouts raw-files refuses |

Findings from these checks should be written back into the ARW pages with
the file id, its hash and what was measured.

## 7. Open questions about test data

- **Whether the catalog's license field can be relied on.** It is the
  only per-file license statement; check whether it can change after
  upload by comparing `set=noncc0` at intervals.
- **Whether raw.pixls.us ids and download URLs are stable.** CI pins by
  hash, but a moved file would turn into a skipped test; compare the
  catalog's URLs with `filelist.sha256` paths at intervals.

## Files checked

These 39 files were downloaded from raw.pixls.us, 36 in October 2026,
file 968 in December 2026 and files 2497 and 8021 in November 2026, and used for the sample checks behind the [F]
tags in the ARW pages. All are CC0 in the catalog. Each file's SHA-256
matched the catalog before any parsing, and its size matched the
catalog's MiB figure. All are little-endian TIFF with IFD0 at offset 8.
**[F]**

The checks used throwaway scripts written from the prose of these pages: a
bounds-checked TIFF walker, a JPEG marker walker, the SR2 keystream, the
MakerNote cipher, a cRAW block decoder and tone-curve builder, an ARW1
decoder, a lossless tile header reader and the SRF key chain. They are not
in the repository, and no code was taken from another project. No external
decoder was run on the files for these checks, so no result depends on
another implementation, and no pixel output was compared with a reference
decoder. ExifTool was run on the files later, only as a reader to compare
with, for the focus point ([section 2.2](#22-the-focus-point-of-each-file))
and the camera settings
([section 2.3](#23-the-camera-settings-of-each-file)). The ARQ (3255)
was deleted after measurement and downloaded again for those checks.
File 968 was read with the same kinds of script, and exiv2 was run on
it as a reader to compare with. So were files 2497 and 8021, with ExifTool as
the reader.

"Mode" is the catalog's label, with its remark where that adds the crop
or size; "Bytes" is the file size.

| Id | Body | Mode | Bytes | Used to check |
|---|---|---|---|---|
| 964 | SLT-A55 | 12-bit compressed | 16,973,824 | Model string `SLT-A55V`; MakerNote values four bytes after the IFD; 51 bytes after the preview's EOI |
| 968 | ILCE-7M2 | 12-bit compressed | 24,739,840 | Firmware 1.21; the camera's temperature, the battery level and the shots since power-up, enciphered; a color temperature of 2700 in 0xB021 |
| 1310 | ILCE-7RM2 | 12-bit compressed | 43,286,528 | 12-bit cRAW; RAWFileType 0; cipher shutter count; catalog megapixel column (42.56) |
| 1311 | ILCE-7RM2 | 12-bit uncompressed | 85,852,160 | 12-bit data at 14-bit scale; SonyRawFileType contradicts ExifTool's meaning; no plain 0x7310 |
| 1351 | DSC-F828 | SRF, 4:3 | 17,393,344 | SRF layout; key chain and DataKey; decrypted image is 14-bit; IFD1 640×480 JPEG |
| 1457 | NEX-5 | 12-bit compressed | 14,811,136 | ARW 2.2; unusual 0x7010 knots; padding after the preview's EOI |
| 1541 | ILCE-9 | 14-bit compressed | 24,890,112 | First plain 0x7310 and 0x7313; OffsetTime\*; 14-bit cRAW; cipher shutter count |
| 1542 | ILCE-9 | 14-bit uncompressed | 49,223,168 | 14-bit little-endian uncompressed; crop pairs; ColorMatrix 0x7800; FullImageSize |
| 1582 | ILCE-7S | 14-bit compressed, APS-C crop | 6,160,384 | Smallest file; 14-bit cRAW; APS-C keeps the SonyModelID; manual-lens LensModel |
| 2271 | DSLR-A200 | 12-bit compressed | 11,418,600 | ARW1 stream under Compression 32767 with 8 extra rows; Make with a trailing space; black level 4 |
| 2346 | DSLR-A100 | compressed | 10,137,572 | `SONY DSC` MakerNote header; 0x014A data pointer; little-endian Minolta block; ARW1 decode at 3881 columns |
| 2497 | DSLR-A390 | 12-bit compressed | 13,860,864 | ARW1 stream of 4600 × 3072 under Compression 32767; FileFormat `3 1 0 0`; five MakerNote values past its declared length |
| 2521 | DSLR-A700 | 8-bit compressed | 12,967,424 | cRAW in ARW 2.0 with BitsPerSample 8; thumbnail length is a slot size; 0x787F with count 1 |
| 3012 | DSC-RX100M6 | 12-bit compressed, 1:1 | 20,673,536 | 0x74C7 order (left, top); 1088×1080 preview |
| 3015 | DSC-RX100M6 | 12-bit compressed, 16:9 | 20,833,280 | 1920×1080 preview; aspect crop only in the Sony crop tags, Exif size and preview |
| 3221 | DSC-R1 | SR2, 14-bit uncompressed | 21,035,488 | SR2 keystream with its own key; big-endian raw words; GRBG; 0x7300 and 0x7303 |
| 3251 | ILCE-7RM3 | 14-bit uncompressed, pixel-shift frame | 85,513,216 | FileFormat `3 3 5 0` on firmware 3.00; 0x74C7 differs from DefaultCropOrigin; 0x7240 plus 6 points at the raw SubIFD |
| 3255 | ILCE-7RM3 | ARQ | 340,873,216 | Four samples per pixel, Photometric 32892, R-G-G2-B order; container identical to file 3251; PixelShiftInfo |
| 3751 | SLT-A99 | 12-bit compressed | 25,395,200 | Model string `SLT-A99V`; FileFormat `3 3 1 0` on firmware 1.02; the only Orientation 8 |
| 4051 | Hasselblad Lunar | 12-bit | 24,870,912 | Make `HASSELBLAD`; headerless MakerNote; SonyModelID 289; no "SONY" string |
| 4466 | ILCE-1 | 14-bit, lossless | 81,575,280 | IFD2 JPEG 8640×5760; SOF3 tiles stored column by column; 0x7038; RAWFileType 2; BodySerialNumber |
| 5418 | ILCE-7SM3 | 14-bit compressed | 15,468,544 | First FileFormat `4 0 0 0`; IFD2 JPEG 4240×2832; no 0x2010; SubSecTime\* |
| 5811 | DSC-RX100 | 12-bit compressed | 21,155,328 | FileFormat `3 3 0 0`; black level 800; MakerNote values right after the IFD |
| 5858 | DSLR-A900 | 12-bit compressed | 37,933,568 | Packed 12-bit, 1.5 bytes per pixel, little-endian nibble order; 0x7310 must be divided by 4 for this data |
| 6736 | ILCE-6700 | 14-bit, lossless | 43,720,704 | IFD2 JPEG 6192×4128; 117 tiles; 0x9050 layout d |
| 6929 | ILCE-7M4 | 14-bit, lossless L | 49,184,768 | IFD2 JPEG 7008×4672; 140 tiles; 0x7038 and DefaultCrop; Quality; HiddenInfo; cipher shutter count |
| 6930 | ILCE-7M4 | lossless M | 32,804,864 | YCbCr 4:2:0 raw; SOF3 precision 16 against BitsPerSample 15 |
| 6931 | ILCE-7M4 | lossless S | 22,933,504 | YCbCr 4:2:2 raw; IFD2 JPEG 3504×2336 |
| 6933 | ILCE-7M4 | 14-bit uncompressed, APS-C | 34,177,024 | 0x7010 all zero on ARW 4.0 uncompressed; APS-C keeps the SonyModelID |
| 6936 | ILCE-7M4 | 14-bit compressed, APS-C | 19,636,224 | 14-bit cRAW on ARW 4.0; Quality 3 on a Bayer APS-C file |
| 7361 | ILCE-9M3 | 14-bit compressed | 29,077,504 | FileFormat `5 0 0 0`; IFD2 JPEG 6000×4000; 0x9050 layout unclear |
| 7364 | ILCE-9M3 | lossless S | 16,367,616 | YCbCr 4:2:2 raw, 24 tiles; IFD2 JPEG 3008×2000 |
| 7835 | ILCE-1M2 | 14-bit lossy, APS-C | 22,757,376 | FileFormat `5 0 1 0`; IFD2 JPEG 5616×3744; 0x9050 block mostly `FF` (219 of 256 bytes) |
| 8021 | ZV-E10M2 | 12-bit, lossless | 32,579,584 | FileFormat `5 0 1 0`; 117 lossless tiles of 14-bit frames under BitsPerSample 12; 0xC61D 16380, where its highlights clip; an XMP packet with two ids beside the Rating |
| 8846 | ILCE-7M5 | 14-bit, full frame, compressed HQ | 23,232,512 | Compression 32766; one 7040×4688 tile; stream tag `A000`; Quality 5; 0xC61D 16383 |
| 8847 | ILCE-7M5 | 14-bit, full frame, compressed | 23,314,432 | Quality 4; RAWFileType 3 as on the HQ file |
| 8848 | ILCE-7M5 | 14-bit, APS-C, lossless | 22,233,088 | Lossless Compression 7 tiles in an ARW 6.0 file; 70 tiles |
| 8849 | ILCE-7M5 | 14-bit, APS-C, compressed HQ | 11,481,088 | ARW 6.0 header for 4640×3088; HQ file smaller than the standard one |
| 8850 | ILCE-7M5 | 14-bit, APS-C, compressed | 12,103,680 | Quality 4; 0x9050 shutter count at a different offset |

The full hashes and download URLs:

- 964 `f861454a49abe0345ff69887874d00617cdf0b96af96d605051e68deda424a08`
  https://raw.pixls.us/getfile.php/964/nice/Sony%20-%20SLT-A55%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 968 `c9a827adf0cd6fd14e47b1d6400c87ecc3e558642831e1ba34e310426ce01fd8`
  https://raw.pixls.us/getfile.php/968/nice/Sony%20-%20ILCE-7M2%20-%2012bit%2012bit%20compressed%20(3:2).arw
- 1310 `a606ebf1dcc6704f03f2966326c60a87dd6bdb3704464b3897c10349a10d3a19`
  https://raw.pixls.us/getfile.php/1310/nice/Sony%20-%20ILCE-7RM2%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 1311 `71e0888396ef52c7e6a990b4e72ebb4d8413a1fc1c35bada449870539cef6e39`
  https://raw.pixls.us/getfile.php/1311/nice/Sony%20-%20ILCE-7RM2%20-%2012bit%2012bit%20uncompressed%20(3:2).ARW
- 1351 `07739f94bcab0c7e198d418ac65172d0dce04bb84a7683ecffd0bfe4b32f6d79`
  https://raw.pixls.us/getfile.php/1351/nice/Sony%20-%20DSC-F828%20-%204:3.SRF
- 1457 `3b085569ac1fec37a1289ed5ea517497692a3ea14cea41953dd6e878abf230a3`
  https://raw.pixls.us/getfile.php/1457/nice/Sony%20-%20NEX-5%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 1541 `598bbc828c279528f504c51a10418521b17a90a25b198368f65e19cfda9e3711`
  https://raw.pixls.us/getfile.php/1541/nice/Sony%20-%20ILCE-9%20-%2014bit%2014bit%20compressed%20(3:2).ARW
- 1542 `22c2158c9796386dba28d7cf040a1ca70f4ec2c927ec50771b78bfb523e21c29`
  https://raw.pixls.us/getfile.php/1542/nice/Sony%20-%20ILCE-9%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW
- 1582 `a35ebb2fbec929daa5beb20d1ce5c15a8aac7b1a7a231455387f3df8a7442e07`
  https://raw.pixls.us/getfile.php/1582/nice/Sony%20-%20ILCE-7S%20-%2014bit%2014bit%20compressed%20(3:2).ARW
- 2271 `04eacd403d92e0c90da9d91b87615af8eda1afc963350d3ab774557c36763eef`
  https://raw.pixls.us/getfile.php/2271/nice/Sony%20-%20DSLR-A200%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 2346 `4df7981ac4baec9648b4f106751ea4b09a6e27bc70a15f8ef09bec051fec362d`
  https://raw.pixls.us/getfile.php/2346/nice/Sony%20-%20DSLR-A100%20-%20compressed%20(3:2).ARW
- 2497 `6a4b2d1eea77993d3a37d8aeb4b6a14523f372354b1aaa00e3d0bd4e2da695a6`
  https://raw.pixls.us/getfile.php/2497/nice/Sony%20-%20DSLR-A390%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 2521 `3159e28892bf0771d01525cd4b6190f9c15bbb19fa2fab6d2515ced0594e8f40`
  https://raw.pixls.us/getfile.php/2521/nice/Sony%20-%20DSLR-A700%20-%208bit%208bit%20compressed%20(3:2).ARW
- 3012 `53c5abad853f17d2c46d9f96f8ff4e0af0ea095193fecf61222a8bf9d8beb00b`
  https://raw.pixls.us/getfile.php/3012/nice/Sony%20-%20DSC-RX100M6%20-%2012bit%2012bit%20compressed%20(1:1).arw
- 3015 `fe9e4df604fefbcc0ed78fb4a1d9a58dbaa1f4011e3d119b3ee32fc583d43907`
  https://raw.pixls.us/getfile.php/3015/nice/Sony%20-%20DSC-RX100M6%20-%2012bit%2012bit%20compressed%20(16:9).arw
- 3221 `921c5f2513dd1671a9089e73fc778fc3573bc4cb70a3a555d0414661d0e62274`
  https://raw.pixls.us/getfile.php/3221/nice/Sony%20-%20DSC-R1%20-%2014bit%2014bit%20uncompressed%20(3:2).SR2
- 3251 `eaedff10f11b7bdd7908db40d8e1f541bd29a89369b897f181b87c29d549f0a4`
  https://raw.pixls.us/getfile.php/3251/nice/Sony%20-%20ILCE-7RM3%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW
- 3255 `67af1f9f4cff82bd182f3fc48e95d39ae7d8352595e3c72f3386c9dee114f27d`
  https://raw.pixls.us/getfile.php/3255/nice/Sony%20-%20ILCE-7RM3%20-%2014bit%2014bit%20uncompressed%20(3:2).ARQ
- 3751 `bc033b8b0df5b1ef603ead4b57f979b8a0a46e7a52d8b46ac6dfa22f86c243f8`
  https://raw.pixls.us/getfile.php/3751/nice/Sony%20-%20SLT-A99%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 4051 `029b1283a3d1226e08fc1eb3b81874347f5c128e437f78f853436fd6ba15873b`
  https://raw.pixls.us/getfile.php/4051/nice/HASSELBLAD%20-%20Lunar%20-%2012bit%20(3:2).ARW
- 4466 `4012536ee0f938d8c5c5e932bb7953a03134abbd9f3f4c664cb2526c1903d492`
  https://raw.pixls.us/getfile.php/4466/nice/Sony%20-%20ILCE-1%20-%2014bit%20(4:3).ARW
- 5418 `17e35d98d448b44164ecf414f980e9248b5829233e83a1adbee396b6c1a1a0c6`
  https://raw.pixls.us/getfile.php/5418/nice/Sony%20-%20ILCE-7SM3%20-%2014bit%2014bit%20compressed%20(3:2).ARW
- 5811 `579a485b5126a25cbd55cbd5dadfa7d09cf021c99cc7d4869f9e56e3f759390b`
  https://raw.pixls.us/getfile.php/5811/nice/Sony%20-%20DSC-RX100%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 5858 `ac7c1532df77c321e8010aa1be60c1b9f245b1ac0db6f38fe617a73aae81af50`
  https://raw.pixls.us/getfile.php/5858/nice/Sony%20-%20DSLR-A900%20-%2012bit%2012bit%20compressed%20(3:2).ARW
- 6736 `dc3e2ed22f46fcef778553767e0703bc37cfb043f107afe2d7e6e4dbca34200a`
  https://raw.pixls.us/getfile.php/6736/nice/Sony%20-%20ILCE-6700%20-%2014bit%20(4:3).ARW
- 6929 `851b43c2116c4139104a5036f83ac3b6a148789b2142214dd7192c13972b25b6`
  https://raw.pixls.us/getfile.php/6929/nice/Sony%20-%20ILCE-7M4%20-%2014bit%20(4:3).ARW
- 6930 `d453005714327addd75bcb99c1c6223173dc92f2a59542d82e6761ef0e0e7571`
  https://raw.pixls.us/getfile.php/6930/nice/Sony%20-%20ILCE-7M4%20-%204:3.ARW
- 6931 `cbbd0930c7d8706dff84c68a2004454266e6fd0d8354f5f76a106b5d776e0223`
  https://raw.pixls.us/getfile.php/6931/nice/Sony%20-%20ILCE-7M4%20-%204:3.ARW
- 6933 `bc0089c821a3711ebbeec3844cde5e5c247ac7cf9ca8ad9ae03a977b232216b2`
  https://raw.pixls.us/getfile.php/6933/nice/Sony%20-%20ILCE-7M4%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW
- 6936 `639a6d4db881f1359e3ea7e1137b314e59417d24e6d4d862b7202111a2c823b2`
  https://raw.pixls.us/getfile.php/6936/nice/Sony%20-%20ILCE-7M4%20-%2014bit%20(3:2).ARW
- 7361 `81b0b140f34356964fdb4adf5e202eb01d5e5e5a1b61b861954a183fc30d4bf0`
  https://raw.pixls.us/getfile.php/7361/nice/Sony%20-%20ILCE-9M3%20-%2014bit%20(3:2).ARW
- 7364 `3d9da593a027bdbf31589eb950b04be7ce3f3dc6105ca339c5b7702ffa7fefdd`
  https://raw.pixls.us/getfile.php/7364/nice/Sony%20-%20ILCE-9M3%20-%203:2.ARW
- 7835 `050c924e5f78afd8479aa442f17b8650e0a5ebfa5757e57368cb0dc865ca2417`
  https://raw.pixls.us/getfile.php/7835/nice/Sony%20-%20ILCE-1M2%20-%2014bit%20Lossy%20(3:2).ARW
- 8021 `49db06da969cf3894cf070d9171fe0ed4d0f125e16a87b5eba7eaec27cd75595`
  https://raw.pixls.us/getfile.php/8021/nice/Sony%20-%20ZV-E10M2%20-%2012bit%20(4:3).ARW
- 8846 `4e3a99cbcf2a348decaf3ca68c5de22b7a05eaa590f4e9184735c1f9c45213a7`
  https://raw.pixls.us/getfile.php/8846/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW
- 8847 `46d73475dfd8f96fd7e2f4d4a721a36cbbaba3d6ea95a4851809cd9d252b2a80`
  https://raw.pixls.us/getfile.php/8847/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW
- 8848 `51ad709cba01a5f05e3c723b779f6b5fda8fa7b378494dbb40b4d3d3aa5494a4`
  https://raw.pixls.us/getfile.php/8848/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(4:3).ARW
- 8849 `c16cae99d26a2f8ad183d31a23823310a994aa058d55cfe56e4f82ba56865f57`
  https://raw.pixls.us/getfile.php/8849/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW
- 8850 `8315af2a9889709f4c836dbaadc23d226847e5a0630fda212a9f896d5fe0569f`
  https://raw.pixls.us/getfile.php/8850/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW

### The ILCE-7RM6 files of RawDB

These twelve files were downloaded from dnglab's RawDB on 30 December 2026
and read for the ARW 6.0 tiles, the previews and the values of the MakerNote
that the pages name. All are CC0 in its catalog [6], and each file's SHA-256
matched the catalog's before any parsing. The body's firmware is 1.01. **[F]**

A small script of my own read them, written from these pages. The only other
program run on them was raw-files. It opens all twelve with their three previews,
decodes the four lossless ones without an error and refuses the eight
compressed ones as ARW 6.0. The decoded pixels were not compared with another
decoder. None is a sample of the tests.

The mode is Quality's (0x202E): 1 lossless, 4 Compressed, 5 Compressed (HQ).

| File | Mode | Bytes | SHA-256 |
|---|---|---|---|
| `ILCE-7RM6_APSC_land_RAW-C-HD.ARW` | Compressed (HQ), APS-C, landscape | 29,720,576 | `b60a7e752d2a8102ccbe6eebcfdbf533c6b0f2545739090873e9e8eb32cc0637` |
| `ILCE-7RM6_APSC_land_RAW-C.ARW` | Compressed, APS-C, landscape | 30,900,224 | `1c803304e63ec508b2b5f9d59d4a7e30ed279315b35fa4c5d75f959bed62198b` |
| `ILCE-7RM6_APSC_port_RAW-C-HD.ARW` | Compressed (HQ), APS-C, portrait | 28,758,016 | `0b6d782571e86868670f613de9fa1f1364623b24fbfd21b704b2c516d7a1c1cb` |
| `ILCE-7RM6_APSC_port_RAW-C.ARW` | Compressed, APS-C, portrait | 29,044,736 | `c41674a485ffcf6d873e20e545ae62936192d94e95be3d53548e93bc543ecfd4` |
| `ILCE-7RM6_FF_land_RAW-C-HD.ARW` | Compressed (HQ), full frame, landscape | 63,451,136 | `559fa26501d7813e56afecde2aea3d9965a99228162b194752d986193abb172c` |
| `ILCE-7RM6_FF_land_RAW-C.ARW` | Compressed, full frame, landscape | 63,844,352 | `d900d6cbe838be864269ad54de4a33fcac7eb3a3d4f91009739f770b8f85a23b` |
| `ILCE-7RM6_FF_port_RAW-C-HD.ARW` | Compressed (HQ), full frame, portrait | 62,640,128 | `81c709633cb8f6340e612c3f53bb6ec6b0cccfe5b713c67efb1e977ece9e266d` |
| `ILCE-7RM6_FF_port_RAW-C.ARW` | Compressed, full frame, portrait | 63,168,512 | `f4448485629c3f82ff1955fd046404350e9a1f09b346038574b89c074d7c50fd` |
| `ILCE-7RM6_APSC_land_RAW.ARW` | lossless, APS-C, landscape | 44,167,168 | `7aaf0b3941509d7364a6f03844783155ebc912d246d1c456e5cdb4693ec09fbc` |
| `ILCE-7RM6_APSC_port_RAW.ARW` | lossless, APS-C, portrait | 43,692,032 | `0f011933ee96525a39710daa50b59d39702b4ec5934fa0206742e2128c55f366` |
| `ILCE-7RM6_FF_land_RAW.ARW` | lossless, full frame, landscape | 100,851,712 | `5cb3c870bc961cf6b079d56c860d0cdf11acd1afd04e5fb8dbe041bcfd2d6201` |
| `ILCE-7RM6_FF_port_RAW.ARW` | lossless, full frame, portrait | 100,884,480 | `b1a4026aa6adbaa27973b8b3426d8b4aa0c1cae1845cf5102359327d3b069691` |

A file's URL is `https://rawdb.dnglab.org/api/download/Sony/ILCE-7RM6/`, then
`raw_modes/` for a lossless file or `arw6/` for a compressed one, then its
name.

## Sources

[1] raw.pixls.us home page, upload terms and JSON catalog —
    https://raw.pixls.us/ ,
    https://raw.pixls.us/json/getrepository.php?set=all ,
    https://raw.pixls.us/json/getrepository.php?set=noncc0 ,
    https://raw.pixls.us/json/getrepository-missing.php?set=missing **[P]**
[2] raw.pixls.us directory listings — https://raw.pixls.us/data/Sony/ ,
    https://raw.pixls.us/data/SONY/ , https://raw.pixls.us/data/HASSELBLAD/
    **[P]**
[3] raw.pixls.us hash list — https://raw.pixls.us/data/filelist.sha256
    **[P]**
[4] pixls.us, "New year, new raw samples website" (2017) —
    https://pixls.us/blog/2017/01/new-year-new-raw-samples-website **[S]**
[5] darktable, "rawsamples.ch replacement" (2017) —
    https://www.darktable.org/2017/01/rawsamples-ch-replacement/ **[S]**
[6] dnglab RawDB — https://rawdb.dnglab.org ; its catalog,
    https://rawdb.dnglab.org/api/sets , read on 30 December 2026; its
    license page and upload rules, in https://github.com/dnglab/rawdb
    **[P]**
[7] ExifTool, sample images — https://exiftool.org/sample_images.html
    **[P]**
[8] Test data of other projects — https://github.com/Exiv2/exiv2 (`test/data`),
    https://github.com/ianare/exif-py (`tests/resources/raw`),
    https://github.com/drewnoakes/metadata-extractor (`Tests/Data`),
    https://github.com/GraphiteEditor/Graphite/tree/master/libraries/rawkit
    (`tests/tests.rs`) **[P]**
[9] OSS-Fuzz, LibRaw and exiv2 projects —
    https://github.com/google/oss-fuzz/tree/master/projects/libraw ,
    https://github.com/google/oss-fuzz/tree/master/projects/exiv2 **[P]**
[10] Imaging Resource usage policy — https://imaging-resource.com/USAGE.HTM ;
    DxO sample raws —
    https://support.dxo.com/hc/en-us/articles/7618135612957 **[S]**
[11] The 39 sample files listed under [Files checked](#files-checked), by
    id, SHA-256 and URL
    **[F]**
