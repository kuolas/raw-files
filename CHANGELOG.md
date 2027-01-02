# Changelog

All notable changes to raw-files are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and the version numbers follow [Semantic Versioning](https://semver.org/).
Before 1.0, a minor release (0.2.0, 0.3.0, ...) may change the public API,
and the changelog says what changed; a patch release (0.1.1, ...) never
does. An entry that can break a caller opens with **Breaking:**.

## [Unreleased]

### Added

- `Format::Cr2`, for the raw files of Canon's cameras before CR3
  ([#472](https://github.com/kuolas/raw-files/issues/472)).
  `Format::from_extension("cr2")` gives it. A CR2 gives:
  - its previews: the thumbnail and the JPEG picture, and on some compacts and EOS M
    bodies a third JPEG between the two. A small picture of the sensor's own values is
    one more, of a kind of its own (the next entry);
  - its standard metadata, its XMP packet, its IIM block and the entries of every
    directory;
  - from Canon's MakerNote, the values that a CR3 gives: the camera, the lens, how the
    camera was set for the shot and how it processed the picture, the camera's temperature
    and the place in a burst, the crop of the aspect ratio, and every area in focus;
  - the size of its raw data and of the photo, the bits of a sample, and one raw frame.
    A Dual Pixel RAW file has a second frame, with about half the light of the first;
  - its raw data, when that is a mosaic: the samples, their pattern, the place of the
    photo, and the black level and the white balance's gains that the file records.
    A multiple exposure gives no gains, since its samples seem to be balanced already.
    `CameraFile::read_raw_image` refuses Canon's small raws, sRAW and mRAW, by name;
  - the white level of such a mosaic as `Mosaic::recorded_white_level` alone, since
    the samples of most files do not clip there. `Mosaic::white_level` is `None`, so a
    program sets one before `Mosaic::balanced`.

  Such files were refused before, with the `UnknownFormat` error.
- `PreviewFormat::SensorRgb8` and `PreviewFormat::SensorRgb16`, for a preview that is
  the sensor's own red, green and blue, with one byte or two for each
  ([#472](https://github.com/kuolas/raw-files/issues/472)). Its colors are in no
  standard color space, so it is not ready to show. Only a CR2 has one.
- `PreviewFormat::is_ready_to_show`, which is `false` for these two kinds and `true` for
  `Jpeg` and `Rgb8`. A program that chooses from `CameraFile::previews` by a rule of its
  own asks it.
- `CameraSettings::raw_image_size`, `CameraSettings::jpeg_quality` and
  `CameraSettings::auto_iso` of Canon files
  ([#445](https://github.com/kuolas/raw-files/issues/445)). They were `None` before:
  - the raw size in a CR2, a CR3 and a DNG made from one. The small raws that Canon calls
    mRAW and sRAW are `RawImageSize::Medium` and `RawImageSize::Small`;
  - the quality in a JPEG;
  - auto ISO in all of them. Many files of EOS bodies hold a code of unknown meaning there,
    and give `None` still.
- The offset from UTC of `Metadata::capture_time` and `Metadata::digitized_time` in
  Canon files whose Exif tags have none
  ([#446](https://github.com/kuolas/raw-files/issues/446)). It is the time zone of the
  camera's clock, from Canon's MakerNote. A JPEG, a TIFF picture or a DNG of such a body
  gave its times without an offset before. Some older bodies, such as the EOS
  1100D, record no time zone, and their times have no offset still.

### Changed

- `CameraFile::largest_preview` and `CameraFile::preview_at_least` choose among the
  previews that are ready to show
  ([#472](https://github.com/kuolas/raw-files/issues/472)). `largest_preview` was the last
  of `CameraFile::previews`, and both gave `None` only for a file without previews. Now
  they also give `None` when no preview of the file is ready to show. Nothing changes for
  a file of the formats that 0.15.0 reads.

### Fixed

- A Canon file that records a lens of 1 to 65535 mm, named `1-65535mm`, gives no lens name
  and no range. Canon writes them for a lens that the camera does not know. A JPEG, a TIFF
  picture, a DNG and a CR3 gave them as they are, though none of the public ones holds them.

## [0.15.0] - 2027-01-01

The fifteenth release decodes the raw data of Nikon's High Efficiency and High
Efficiency\* files ([#461](https://github.com/kuolas/raw-files/issues/461)). It was
checked on files of the Z 9, Z 8, Z f, Z6III, Z5II, Z50II and ZR.

The decoder is behind a Cargo feature, `jpeg-xs`, which is off by default:

```sh
cargo add raw-files --features jpeg-xs
```

The data is a form of JPEG XS, which has a patent pool. The
[page on patents](https://github.com/kuolas/raw-files/blob/master/docs/PATENTS.md)
says what is known. A build without the feature reads these files as 0.14.0 did:
their previews and metadata, and not their raw data.

No public item is new, and none has changed. Nothing is marked **Breaking**. A
program that reads one handle from several threads waits less, as the entries
under Changed say.

The [API docs of 0.15.0](https://docs.rs/raw-files/0.15.0/raw_files/#the-cargo-feature)
say what the feature gives.

### Added

- The Cargo feature `jpeg-xs`, which decodes the raw data of Nikon's High Efficiency
  and High Efficiency\* files
  ([#461](https://github.com/kuolas/raw-files/issues/461)).
  `CameraFile::read_raw_image` then gives their `Mosaic`, of 14 bits.
  - The feature is off by default, since the data is a form of JPEG XS, which has a
    patent pool.
  - All 30 public files that were tried, of seven bodies, give the samples that LibRaw
    gives. So do 14,173 files of my own Z 9.
  - Damage that the decoder can tell costs up to 74 rows for each of the data's
    slices, which have 64 rows each. When the next slice cannot be found, it costs
    all that follow. The lost rows are zero, and `RawDamage` counts them as missing.
    Most wrong bits cannot be told, and change samples.
  - Data with a header that no measured file has gives `Unsupported`.
  - It decodes on one thread, in a little over half the time that LibRaw takes on one
    thread. LibRaw can also use several, and is then faster. These are the best times
    for opening a file and decoding its raw data, on a Ryzen 9 7900X:

    | File of raw.pixls.us | Raw data | raw-files | LibRaw, one thread | LibRaw, 24 threads |
    |---|---|---|---|---|
    | 5147, Z 9 | 8280 x 5520, High Efficiency\* | 430 ms | 817 ms | 244 ms |
    | 5148, Z 9 | 8280 x 5520, High Efficiency | 400 ms | 721 ms | 229 ms |
    | 7737, Z5II | 4000 x 2672, High Efficiency | 90 ms | 168 ms | 60 ms |

### Changed

- `CameraFile::read_raw_image` and `read_raw_frame` let other threads read from the
  same handle while they decode
  ([#458](https://github.com/kuolas/raw-files/issues/458)). They held its lock until
  the image was done, so a preview read on another thread waited for all of it. Now
  they take the lock for each read. A decode takes up to 256 KiB more memory, for a
  cache of its own.
- `CameraFile::read_raw_image` and `read_raw_frame` try a `seek` again when the
  reader fails it with `Interrupted`
  ([#458](https://github.com/kuolas/raw-files/issues/458)). They returned an `Io`
  error. A `read` that fails so was already tried again.
- The error for High Efficiency raw data says that the Cargo feature `jpeg-xs` is
  off, in a build without it. Its kind is `Unsupported`, as before.

## [0.14.0] - 2026-12-31

The fourteenth release opens Canon's CR3 files, as a sixth format
([#420](https://github.com/kuolas/raw-files/issues/420)). It gives their
previews, their metadata, their entries and the boxes they are built from.

It also reads Canon's MakerNote, in a CR3, a JPEG, a TIFF picture and a DNG made
from a Canon raw file. From it come the lens, how the camera was set, how it
processed the picture, the state it was in and where it focused.

`CameraFile::read_raw_image` refuses the raw data of a CR3, which is in Canon's
CRX compression. A CR3 taken with HDR PQ on holds its pictures as HEVC, and gives
no preview. The rest of such a file still reads.

Five entries under Changed are marked **Breaking**. Four change a name or a
signature, and the fifth what an enum is as an integer:

- The settings that hold either maker's value, such as `PictureStyle`, name their
  variants `Nikon` and `Sony`. A program that matches on one takes the new names.
- `CameraSettings::chromatic_aberration_compensation` is
  `chromatic_aberration_correction`, and gives a type of its own.
- `CameraSettings::long_exposure_noise_reduction` gives a
  `LongExposureNoiseReduction`, where it gave a `bool`.
- `Metadata::focus` and `Metadata::with_focus` are gone.
  `FocusPoints::primary_focus` gives the primary point.
- `HighIsoNoiseReduction::MediumHigh`, `High` and `Auto` are other numbers as
  integers. A program that stored one can store its `name()` instead.

A program that matches on `Format`, `Directory`, `LensIdentifier`,
`HighIsoNoiseReduction` or a setting that holds either maker's value meets new
variants in its wildcard arm. One that opens every file it is given gets CR3 files
too. One that shows `Camera::display_name` shows Canon's sales names, such as
"Canon EOS R6 Mark II".

The [API docs of 0.14.0](https://docs.rs/raw-files/0.14.0/raw_files/)
hold the rules of each item named below.

### Added

- `Format::Cr3`, for the raw files of Canon's cameras since 2018
  ([#420](https://github.com/kuolas/raw-files/issues/420)). 0.13.0 refused them
  with `UnknownFormat`. Its raw data is refused by the name of its compression,
  CRX, lossless or lossy. `Format::from_extension("cr3")` gives `Format::Cr3`. A CR3
  gives:
  - its previews, up to three JPEGs: a thumbnail, a preview and the full-size
    picture. A file taken with HDR PQ on holds HEVC pictures, and gives none;
  - every entry of its four directories: IFD0, the Exif and the GPS IFD, and
    Canon's MakerNote. They have the names that other files' have;
  - every entry of the directories in its timed metadata, a track of
    the file beside those of its pictures. Some of Canon's tags are only there, such as its record of the
    picture's colors. To list them, opening reads one to three more blocks of
    64 KiB, far from the others. On the 110 public files it reads 234 to
    395 KiB in all;
  - what the standard tags record: the camera, the times, the exposure, the lens,
    who made the picture and the orientation. A position is read too, though no
    measured file has one;
  - from Canon's MakerNote, the lens's identifier and many of the camera's settings;
  - the shutter count, from the timed metadata, on nine bodies: the EOS R5, R6, R6 Mark
    II, R7, R8, R10, R50 and RP, and the PowerShot G5 X Mark II;
  - its XMP packet, with the rating;
  - the size of the picture and that of its raw data, which `CameraFile::raw_frames`
    lists as one raw frame;
  - whether that raw data is compressed with loss, as
    `CameraSettings::raw_compression`;
  - the boxes it is built from.
- Canon's MakerNote is read in a JPEG, a TIFF picture and a DNG made from a Canon raw
  file ([#420](https://github.com/kuolas/raw-files/issues/420)). Bodies of every
  generation are read alike. Such a file now gives:
  - the lens's identifier, as `LensIdentifier::CanonEf` or `LensIdentifier::CanonRf`,
    which are new. The second is for an RF lens, whose number is from another list;
  - where Exif has none: the camera's serial number, its owner's name, the lens's
    model and its focal lengths;
  - the entries of the MakerNote, as `Directory::MakerNote`. A MakerNote that does not
    hold together is listed by `Entries::skipped_directories`;
  - how the camera was set. `CameraSettings` gains the white balance setting with its
    fine-tuning, a chosen color temperature and a PowerShot's preset slot. It also gains
    the shutter used, the focus mode, the AF-area mode, AF fine-tune, the stabilization,
    the release mode, bracketing, daylight saving time and the crop to APS-C. `Flash`
    gains its source, control, sync and compensation;
  - how the camera processed the picture:
    - its Picture Style, as `PictureStyle::Canon`. It holds a `CanonPictureStyle`: the
      style, such as Landscape, with its sharpness, contrast, saturation and color
      tone, the effects of a monochrome style, and the base of a user-defined one;
    - its Auto Lighting Optimizer, as `DynamicRangeOptimization::Canon`, which holds an
      `AutoLightingOptimizer`, and its HDR Mode, as `HighDynamicRange::Canon`, which
      holds a `CanonHdrMode`;
    - its special scene mode, or the auto mode it was in, as `Scene::Canon`, which holds
      a `SpecialSceneMode`;
    - the settings that Canon alone has, each a getter of `CameraSettings` with its
      `with_…` method: `highlight_tone_priority`, which gives a
      `HighlightTonePriority`, `hdr_pq`, `clarity`, `dual_pixel_raw` and
      `anti_flicker_shooting`;
    - whether the picture is a multiple exposure, as
      `CameraSettings::multiple_exposure`. A `MultipleExposure` says how many
      exposures there were, and how they were blended, as a
      `MultipleExposureBlendMode`;
    - whether it corrected the lens's peripheral illumination, distortion and chromatic
      aberration, as the `Canon` variants of `VignettingCorrection`,
      `DistortionCorrection` and `ChromaticAberrationCorrection`. All three hold a
      `LensAberrationCorrection`. The Digital Lens Optimizer has a getter of its own,
      `CameraSettings::digital_lens_optimizer`, which gives a `DigitalLensOptimizer`;
    - the high ISO and long exposure noise reductions. `HighIsoNoiseReduction` gains
      `Standard`, a step of Canon's;
  - the state the camera was in, as `CameraState`:
    - its temperature, on the bodies that write CR3 files and on EOS DSLRs, but for the
      oldest;
    - the picture's place in a burst, on some compacts;
    - its roll and its pitch, on the EOS R5 Mark II, R6 Mark III and R50 V;
  - where the camera focused, as `Metadata::focus_points`: every area in focus, with its
    size. The primary is the one area in focus, or the one that a compact camera names.
    Where another camera has several, the list has no primary. Before, every list that a
    file gave had one.
- `Camera::model` names Canon's bodies, from 169 Model texts, such as
  `EOS R6 Mark II` from `Canon EOS R6m2`
  ([#420](https://github.com/kuolas/raw-files/issues/420)). `Camera::display_name` then
  gives "Canon EOS R6 Mark II". Where Canon sells a body under a name a region, each
  text gives its own: `EOS 800D` or `EOS Rebel T7i`. The names are those of Canon's
  Camera Museum, listed in the
  [notes on camera names](docs/formats/camera-names.md#5-canon-bodies).
- `CameraSettings::image_area` gives the area of most Canon pictures, such as
  `ImageArea::FullFrame` for an uncropped one of an EOS R5
  ([#420](https://github.com/kuolas/raw-files/issues/420)). Canon's files do not record
  the format of the sensor, so it comes from the table of bodies. A raw file gives it
  whatever the aspect ratio. A JPEG that the camera cut to 16:9 or 1:1 gives the area of
  that shape. A body with an APS-H sensor, and most compacts, give none.
- `Metadata::aspect_crop` gives the part of a CR3's picture that the camera's aspect
  ratio keeps, such as 1:1, as a `Rectangle`
  ([#420](https://github.com/kuolas/raw-files/issues/420)). The previews and the image
  size are of the whole picture. `Metadata::with_aspect_crop` sets it.
- `CameraSettings::color_space` gives Adobe RGB for a Canon raw file and a DNG made from
  one. Their Exif tags say only "uncalibrated".
- A DNG's MakerNote is read under Exif's own tag where its private data has none
  ([#427](https://github.com/kuolas/raw-files/issues/427)). A program that merges raw
  files keeps it there. Adobe's software keeps it in the private data.
- `Directory::TimedExif` and `Directory::TimedMakerNote` name the directories of a
  CR3's timed metadata, each by the number of its record's type.
- `CameraFile::boxes` lists the boxes of a file, each a `FileBox`, and
  `CameraFile::read_box` reads one.
  - A `FileBox` gives its type, its place in the file and the boxes inside it.
  - `CameraFile::first_box` finds one by its type, and `FileBox::first_child` one
    inside another.
  - `BoxType` is the type of a box: four characters, or the 16 bytes of a box that
    a company defined. The module `box_types` has a constant for each type raw-files
    looks for.
- `Limits::max_boxes`, `Limits::max_box_depth` and `Limits::max_box_bytes` cap how
  many boxes are listed, how deep they nest, and how large a box `read_box` reads.
- `Format::from_extension("gpr")` gives `Format::Dng`, and
  `Format::Dng.extensions()` lists `gpr` beside `dng`
  ([#398](https://github.com/kuolas/raw-files/issues/398)). The raw files of
  GoPro's cameras are DNG files by their content, and 0.13.0 opened them. A
  program that chooses files by their extension passed over them. They give
  their metadata and their entries. No measured one holds a preview, and their
  raw data is not decoded.
- `DynamicRangeOptimization`, `VignettingCorrection`, `DistortionCorrection` and
  `ChromaticAberrationCorrection` have an `is_on()`, as `HighDynamicRange` has. It
  says whether the setting was on, whichever maker's it is.
- `SonyPictureStyle` holds Sony's `CreativeStyle` or its `CreativeLook`, and is
  what `PictureStyle::Sony` holds. It has a `setting_name()` and a `name()`, and
  each of the two converts into it with `From`.
- `ChromaticAberrationCorrection` holds the camera's correction of chromatic
  aberration. Its variant `Sony` holds a `LensCompensation`, and `Canon` a
  `LensAberrationCorrection`. Each converts into it with `From`. Its
  `setting_name()` is the maker's, such as Sony's "Chro. Aber. Comp.", and its
  `name()` is that of the choice, such as "Auto".

### Changed

- **Breaking:** A camera setting that holds either maker's value names its
  variants for the makers, `Nikon` and `Sony`
  ([#420](https://github.com/kuolas/raw-files/issues/420)). Each variant was named
  for the maker's setting. Canon calls some of its settings by the names of these
  enums, such as Picture Style, so its variants could not follow that rule. The
  types the variants hold stay, except for Sony's picture style:

  | Enum | 0.13.0 | Now |
  |---|---|---|
  | `PictureStyle` | `PictureControl(…)` | `Nikon(…)` |
  | `PictureStyle` | `CreativeStyle(…)` | `Sony(SonyPictureStyle::CreativeStyle(…))` |
  | `PictureStyle` | `CreativeLook(…)` | `Sony(SonyPictureStyle::CreativeLook(…))` |
  | `DynamicRangeOptimization` | `ActiveDLighting(…)` | `Nikon(…)` |
  | `DynamicRangeOptimization` | `DRangeOptimizer(…)` | `Sony(…)` |
  | `HighDynamicRange` | `Hdr(…)` | `Nikon(…)` |
  | `HighDynamicRange` | `AutoHdr(…)` | `Sony(…)` |
  | `VignettingCorrection` | `VignetteControl(…)` | `Nikon(…)` |
  | `VignettingCorrection` | `ShadingCompensation(…)` | `Sony(…)` |
  | `DistortionCorrection` | `AutoDistortionControl(…)` | `Nikon(…)` |
  | `DistortionCorrection` | `DistortionCompensation(…)` | `Sony(…)` |
  | `Scene` | `SceneMode(…)` | `Nikon(…)` |
  | `Scene` | `SceneSelection(…)` | `Sony(…)` |

  ```rust
  // 0.13.0
  if let PictureStyle::PictureControl(control) = style {}
  // Now
  if let PictureStyle::Nikon(control) = style {}
  ```

  The texts of `setting_name()` and `name()` are the same, such as "Picture
  Control", and so is every conversion with `From`. `Debug` writes the new names.
- **Breaking:** `CameraSettings::chromatic_aberration_compensation` is now
  `chromatic_aberration_correction`, and gives a `ChromaticAberrationCorrection`,
  where it gave a `LensCompensation`
  ([#420](https://github.com/kuolas/raw-files/issues/420)). Its variant `Sony`
  holds the `LensCompensation`. The setting has the shape of the vignetting and
  distortion corrections, so that another maker's can join it.
  `with_chromatic_aberration_compensation` is `with_chromatic_aberration_correction`,
  and takes the new type:

  ```rust
  // 0.13.0
  settings.chromatic_aberration_compensation() == Some(LensCompensation::Auto);
  settings.with_chromatic_aberration_compensation(LensCompensation::Auto);
  // Now
  settings.chromatic_aberration_correction()
      == Some(ChromaticAberrationCorrection::Sony(LensCompensation::Auto));
  settings.with_chromatic_aberration_correction(LensCompensation::Auto.into());
  ```
- **Breaking:** `CameraSettings::long_exposure_noise_reduction` gives a
  `LongExposureNoiseReduction`, `Off`, `On` or `Auto`, where it gave a `bool`
  ([#420](https://github.com/kuolas/raw-files/issues/420)). Canon's cameras have the
  third choice. `with_long_exposure_noise_reduction` takes the new type:

  ```rust
  // 0.13.0
  settings.long_exposure_noise_reduction() == Some(true);
  settings.with_long_exposure_noise_reduction(true);
  // Now
  settings.long_exposure_noise_reduction() == Some(LongExposureNoiseReduction::On);
  settings.with_long_exposure_noise_reduction(LongExposureNoiseReduction::On);
  ```
- **Breaking:** `Metadata::focus` and `Metadata::with_focus` are gone, and
  `FocusPoints::primary_focus` gives the primary point as a `Focus`
  ([#420](https://github.com/kuolas/raw-files/issues/420)). The list of a Canon file can
  have several points and no primary. `Metadata::focus` was then `None`, as for a file with
  no focus point. A `Focus` converts into a list of one point with `From`:

  ```rust
  // 0.13.0
  if let Some(focus) = metadata.focus() {
      let copy = Metadata::default().with_focus(focus);
  }
  // Now
  if let Some(focus) = metadata.focus_points().and_then(FocusPoints::primary_focus) {
      let copy = Metadata::default().with_focus_points(focus.into());
  }
  ```
- **Breaking:** `HighIsoNoiseReduction::MediumHigh`, `High` and `Auto` cast to an
  integer give 6, 7 and 8, where they gave 5, 6 and 7
  ([#420](https://github.com/kuolas/raw-files/issues/420)). Canon's `Standard`
  comes before them. The order of the steps stays, and so do their names.
- The error of a file that is no camera file says that it starts as no TIFF, JPEG
  or CR3 file does. A movie or a picture built from boxes, such as an MP4, has an
  error text of its own. The kind of both is `UnknownFormat`, as before.
- `CameraFile::read_raw_image` refuses the raw data of a GPR file by its name:
  "VC-5, the compression of GoPro's GPR files"
  ([#398](https://github.com/kuolas/raw-files/issues/398)). The error said that
  raw-files does not know the layout. Its kind is `Unsupported`, as before.

## [0.13.0] - 2026-12-29

The thirteenth release opens DNG files, as a fifth format
([#395](https://github.com/kuolas/raw-files/issues/395)). It gives their
previews, their metadata and their entries, and decodes the raw data they
store without loss as whole numbers of 8 to 16 bits. That comes as a mosaic,
or as one of two new kinds of raw image: `LinearRaw`, with every color at each
pixel, and `Monochrome`, with no color filter. A DNG can also ask a reader for
steps of processing, such as evening out shading. raw-files gives them as
values, and does none.

`CameraFile::read_raw_image` refuses any other raw data of a DNG, such as
lossy JPEG, JPEG XL, floating-point numbers or that of a GoPro's GPR file. The
file's previews and metadata still read.

Three entries under Changed are marked **Breaking**. Two change a signature,
and the third what an enum is as an integer:

- `Entry::count` and `Entry::value_len` are `u64`. A program that kept them as
  `u32` converts them.
- `ValueError::ZeroCropSide` is `ZeroRectangleSide`, and `CropOffGrid` is
  `RectangleOffGrid`. A program that names them takes the new names.
- `FieldType::Utf8 as u8` is another number. A program that stored it uses
  `FieldType::to_code`, the code the file stores, which stays.

A program that matches on `RawImage`, `Format` or `Make` meets new variants in
its wildcard arm. One that opens every file it is given gets DNG files too.

The [API docs of 0.13.0](https://docs.rs/raw-files/0.13.0/raw_files/)
hold the rules of each item named below.

### Added

- DNG files open, as `Format::Dng`, with their previews, their standard
  metadata and their entries
  ([#395](https://github.com/kuolas/raw-files/issues/395)). Until now a DNG was
  refused as a file of an unknown format.
  - Previews are the JPEGs a file holds and its uncompressed 8-bit RGB
    pictures. Many DNG files hold none.
  - Exif's tags are read from the first directory too, where many DNG files
    keep them, when the Exif directory does not hold them.
  - `Metadata::image_size` is the default crop, which a DNG counts from the
    corner of its active area. A crop in fractions counts when their values
    are whole. That holds for every format, though no NEF or ARW file measured
    writes its crop in fractions.
  - `CameraSettings::raw_bit_depth` is given for raw data of several samples a
    pixel too, when they all have the same depth.
    `CameraSettings::raw_compression` tells lossless JPEG from lossy, though
    both can have one code.
  - `Metadata::xmp` and `Metadata::iim` give the XMP packet and the IPTC block
    of the first directory.
  - Of a file that Adobe's software made from a Nikon or a Sony raw file, the
    camera's MakerNote is read too. It gives the settings, the lens, the camera's
    state, its entries, and the preview a Nikon camera keeps in it, as in the
    original file. The focus point is given where its frame has the shape of the
    DNG's picture. The menu settings and the diffraction compensation of some
    Nikon Z bodies are lost, since the software overwrites the firmware version
    they are found by. No other DNG gives what a MakerNote records.
  - `Format::from_extension("dng")` gives the format, and `Format::all` ends
    with it.
- `CameraFile::read_raw_image` decodes the mosaics and the linear raw of DNG
  files, of whole numbers of 8 to 16 bits, uncompressed or as lossless JPEG
  ([#395](https://github.com/kuolas/raw-files/issues/395)). Many phones, drones
  and Leica, Pentax, Ricoh and Sigma bodies write mosaics, and Adobe's
  converters. Any other layout of a DNG gives an error of kind `Unsupported` that
  names it.
  - Linear raw of three samples a pixel comes as a `LinearRaw`. Some Samsung and
    Apple phones write it. That of one sample comes as a `Monochrome`, as
    Leica's and Pentax's monochrome cameras write it.
  - A few phones write samples above the depth that the file states. Each is
    limited to it, and `RawImage::damage` counts them.
  - Samples stored in another order come back in rows: rows or columns in
    interleaved fields (RowInterleaveFactor, ColumnInterleaveFactor), the pixels of
    a tile in blocks (SubTileBlockSize), and a plane for each color. No measured
    file has any of these, so they are checked on built files alone. Blocks that
    the specification does not describe are refused.
  - The samples are those of the file's LinearizationTable, where it has one.
    `Mosaic::bit_depth` is theirs, and can be below or above
    `CameraSettings::raw_bit_depth`.
  - The pattern starts at the corner of the grid, where the file counts it from
    the corner of the active area.
  - The levels to develop with are those of BlackLevel, with its differences by
    row and column, and of WhiteLevel. A file that lacks one has the
    specification's default, and its recorded level is `None`. Under a
    LinearizationTable, the white level is the table's largest entry at or below
    the recorded one, and there is no default.
  - `Mosaic::white_balance_gains` are one over AsShotNeutral. A file that has
    AsShotWhiteXY in its place gives none.
  - `Mosaic::active_area` and `Mosaic::layout` are the file's.
  - `LinearRaw` and `Monochrome` have the same but a layout, by the same rules. A
    `LinearRaw` has a level for each sample of a pixel.
- A DNG in the 64-bit form of TIFF, BigTIFF, opens and decodes as any other
  ([#395](https://github.com/kuolas/raw-files/issues/395)). The specification has
  the form for files over 4 GiB. No measured file has it, so it is checked on built
  files alone. A BigTIFF file that is no DNG is refused, as before.
  - `FieldType` and `Value` have the three types of the form, `Long8`, `SLong8` and
    `Ifd8`. An entry of one is still left out in a file of the 32-bit form.
- `tags::tiff` has a constant for each of the 118 tags that chapter 4 of the
  DNG specification defines, such as `WHITE_LEVEL`. `Entry::name` gives their
  names ([#395](https://github.com/kuolas/raw-files/issues/395)). It had four
  of them. Some ARW files hold two of the others, CFAPlaneColor and
  WhiteLevel, whose entries now have a name.
- `Mosaic::active_area` is the part of the grid that light reached, and
  `Mosaic::set_active_area` sets it
  ([#395](https://github.com/kuolas/raw-files/issues/395)).
  `BalancedMosaic::active_area` gives its mosaic's. `LinearRaw` and
  `Monochrome` have one too. The image of a DNG gives the one its file records.
- `LinearRaw` is a raw image with every color at each pixel, linear and not
  developed. `Monochrome` is one with a sample a pixel and no color filter
  ([#395](https://github.com/kuolas/raw-files/issues/395)). Each is a new kind
  of `RawImage`, and converts into it with `From`. They hold what a `Mosaic`
  does, with these differences:
  - `LinearRaw::colors` says which color each sample of a pixel is. It has a
    black level and a white level for each of them.
  - `Monochrome` has neither a pattern nor gains.

  Only DNG files give them, and a program can build them.
- `Mosaic::opcode_list`, `LinearRaw::opcode_list` and
  `Monochrome::opcode_list` give the steps of processing that a DNG asks a
  reader to do, such as evening out shading or straightening what the lens bends
  ([#395](https://github.com/kuolas/raw-files/issues/395)). raw-files does none
  of them, and the samples stay those of the file.
  - An `OpcodeStage` picks one of the three lists: for the numbers as stored, for
    the samples that the levels have scaled, or for the demosaiced picture.
    `OpcodeStage::all` gives the three in order.
  - An `OpcodeList` holds each step as an `Opcode`: its number, version, flags and
    the bytes of its parameters. `Opcode::kind` names the 14 of the DNG
    specification, as an `OpcodeKind`, which `OpcodeKind::from_id` and `to_id`
    turn from and into its number.
  - `Opcode::parameters` reads those bytes, as an `OpcodeParameters`, for the six
    kinds that the files decoded hold: `WarpRectilinear`, `FixVignetteRadial`,
    `FixBadPixelsConstant`, `FixBadPixelsList`, `MapTable` and `GainMap`.
  - `GainMap::gain_at` gives the gain of any sample, worked out from the points of
    the map around it.
  - `Opcode::is_optional` says whether a reader may leave the step out.
  - `OpcodeList::missing_opcodes` counts the opcodes of a list that is cut short,
    or longer than `Limits::max_value_bytes`.
  - `set_opcode_list` sets a list on an image that a program builds, from opcodes
    that `Opcode::new` and `Opcode::with_flags` make.
- `CameraFile::raw_frames` lists the raw images a file holds of one scene, and
  `CameraFile::read_raw_frame` decodes one
  ([#395](https://github.com/kuolas/raw-files/issues/395)). A pixel shift shot
  in a DNG can hold four. A NEF or an ARW holds one, and a picture none.
  - A `RawFrame` gives its size and its `Directory`, whose entries say more.
    The DSLR-A100's has no directory.
  - `CameraFile::read_raw_image` gives the first, as before.
  - A raw frame that another file gave is refused as `Malformed`, unless this
    file has one of the same size and directory. That error has no
    `Error::offset`.
- `CfaLayout` says how the places of a mosaic lie on the sensor, in a
  rectangular grid or in one of the DNG specification's staggered ones
  ([#395](https://github.com/kuolas/raw-files/issues/395)). `Mosaic::layout`
  and `BalancedMosaic::layout` give it, and `Mosaic::set_layout` sets it. It is
  `CfaLayout::Rectangular` for every file measured.
- `BlackLevels` can differ by column and by row, as a DNG file records it
  ([#395](https://github.com/kuolas/raw-files/issues/395)).
  - `BlackLevels::with_column_deltas` and `with_row_deltas` set the
    differences, and `column_deltas` and `row_deltas` give them.
  - `BlackLevels::level_at` adds them to the tile's level, so a level can be
    below zero. `Mosaic::balanced` counts them too.
  - `BlackLevels::largest_level_in` gives the largest level of an area, which
    the scale of development starts from.
  - `ValueError::BlackLevelDeltaOutOfRange` refuses a difference that leaves a
    place without a finite level.
- `RawImage::active_area` and `RawImage::opcode_list` give what `Mosaic`,
  `LinearRaw` and `Monochrome` hold, with no match on the kind
  ([#395](https://github.com/kuolas/raw-files/issues/395)). A `YCbCr` has
  neither.
- `Mosaic::set_samples` puts other samples in a mosaic and leaves the rest as it
  was, so that a program can fill in bad pixels and then balance it
  ([#395](https://github.com/kuolas/raw-files/issues/395)). `LinearRaw` and
  `Monochrome` have it too.
- `CameraFile::limits` gives the limits a file is read under, which
  `Mosaic::balanced` can be given
  ([#395](https://github.com/kuolas/raw-files/issues/395)).
- `Rectangle::from_size` gives the rectangle that covers a whole image, for a
  method that asks for a part of one, such as `BlackLevels::largest_level_in`
  ([#395](https://github.com/kuolas/raw-files/issues/395)).
- `Make` has the makers of the still cameras that write DNG: `Fujifilm`, `Leica`,
  `Light`, `Panasonic`, `Pentax`, `Ricoh`, `RicohImaging`, `Samsung` and `Yi`
  ([#395](https://github.com/kuolas/raw-files/issues/395)).
  - `RicohImaging` is the maker of the later Pentax and Ricoh bodies, which write
    one Make text.
  - `Camera::make` gives `Sigma` now, from the text `SIGMA`, and `Hasselblad` from
    `Hasselblad` too.
  - The Make text of a phone, a drone, an action camera or a scanner gives none.
    The notes on camera names list those texts.

### Changed

- **Breaking:** `Entry::count` and `Entry::value_len` are `u64`, where they were
  `u32` ([#395](https://github.com/kuolas/raw-files/issues/395)). The 64-bit form
  of TIFF counts in 64 bits.
- **Breaking:** `ValueError::ZeroCropSide` is now `ZeroRectangleSide`, and
  `ValueError::CropOffGrid` is `RectangleOffGrid`
  ([#395](https://github.com/kuolas/raw-files/issues/395)). One rule holds the
  crop and the active area of a raw image, and their texts say "the rectangle".
- **Breaking:** `FieldType::Utf8` cast to an integer gives 16, where it gave 13,
  since three types of the 64-bit form of TIFF come before it
  ([#395](https://github.com/kuolas/raw-files/issues/395)). The order of the
  types stays, and so do their codes.
- `Mosaic::balanced` takes the largest black level of the places the grid has.
  Until now it took that of the tile, which differs for a mosaic smaller than
  its tile alone.
- `Debug` of `BlackLevels` writes how many differences there are.
- The texts of `ValueError::SampleCountMismatch`, `NoGainForColor` and
  `WhiteLevelOutOfRange` hold for a `LinearRaw` too.

## [0.12.0] - 2026-12-23

The twelfth release decodes the raw sensor data of NEF, NRW and ARW files
([#364](https://github.com/kuolas/raw-files/issues/364)).
`CameraFile::read_raw_image` gives the samples as the file stores them, not
demosaiced. With them come the color filter pattern, the place of the
picture, the levels and the white balance gains as shot, where the file
records them. It reads Nikon's and Sony's compressed raws, lossless and
lossy, their uncompressed ones, and those of Nikon's compact cameras.
`Mosaic::balanced` prepares the samples for a program that demosaics for
itself. raw-files has no demosaic algorithm, and develops no picture. A few
layouts stay refused, High Efficiency NEF and ARW 6.0 among them.

Two entries under Changed are marked **Breaking**. Both change a size, and no
signature. A program that stored these sizes reads them again:

- `Metadata::raw_size` of a Sony file in lossless compression is smaller, by
  the padding of its tiles.
- `Metadata::raw_size` and `image_size` of the DSLR-A200, A230, A290, A300,
  A330, A350, A380 and A390 are 8 rows taller.

The [API docs of 0.12.0](https://docs.rs/raw-files/0.12.0/raw_files/)
hold the rules of each item named below.

### Added

- `Rectangle` is a corner and a size on an image, in pixels as stored.
  `RawImage::default_crop` gives the place of the picture as one
  ([#364](https://github.com/kuolas/raw-files/issues/364)).
- `Samples` holds the samples of a raw image in a vector of their kind,
  unsigned 16-bit numbers. It is `#[non_exhaustive]`, so that
  floating-point samples can follow without a break.
- `Plane` is one grid of samples with its size, such as an image's luma.
  It always holds one sample for each place.
- `CfaPattern` is the pattern of a color filter array, and gives the
  `CfaColor` of any place of the grid. It takes a tile of up to 6 × 6
  colors, and prints as `RGGB`.
- `BlackLevels` gives the black level of any place of a mosaic. It takes a
  tile of levels, as `CfaPattern` takes one of colors. They are `f32`,
  finite and not below zero. A mosaic lends both, and neither is `Copy`, since
  a larger tile may follow.
- `WhiteBalanceGains` holds the gain of each color, which makes white come
  out white. `CameraSettings::white_balance` stays the camera's setting.
- `RawDamage` says how many samples of a raw image the decoder knows to be
  lost, and where in the file the damage starts. A wrong value inside the range
  is not counted, since nothing tells it from a sound one. A program can build
  one, to test what it does with a damaged picture.
- `Mosaic` is a raw image behind a color filter array: its samples, their
  depth and pattern, and what develops them. The levels come in pairs, one
  to develop with and one as the file records it. Its `set_…` methods, and
  those of `YCbCr`, change the image in place, so that a refused value never
  costs the samples.
- `YCbCr` is a raw image the camera already demosaiced: a plane of luma and
  two smaller planes of chroma, as the file stores them.
  `ChromaSubsampling` says how much smaller, 4:2:2 or 4:2:0.
- `RawImage` is the raw data of a file, decoded and not developed: a
  `Mosaic` or a `YCbCr` image. Each of them converts into it with `From`.
  These types can be built and tested without a file.
- `ValueError` has seventeen new variants, one for each rule the types of a
  raw image hold their arguments to.
- `CameraFile::read_raw_image` reads a file's raw data into a `RawImage`,
  and gives `None` for a picture. It decodes uncompressed 14-bit samples in
  16-bit words, of NEF, ARW and SR2 files, with their pattern and the place
  of the picture. The entries below name the other layouts it decodes. Any
  that none names is `Unsupported`, and the error's text names it. The
  previews and the metadata of such a file still read.
- `CameraFile::read_raw_image` decodes Nikon's compressed raw data, lossless
  and lossy, at 12 and 14 bits. Nikon's DSLRs, Nikon 1 and Z bodies and the
  Coolpix A write it, some of them as medium and small raws too. High
  Efficiency stays `Unsupported`. Where the codes end before the picture
  does, the image's damage counts the samples it lacks.
- `CameraFile::read_raw_image` gives a Nikon mosaic its black level and its
  white balance gains as shot. `Mosaic::black_levels` is on the samples'
  scale, and `recorded_black_levels` holds the file's numbers, of 14-bit
  units also at 12 bits. The Z bodies and the later DSLRs record a black
  level, and nearly every body gains.
- `CameraFile::read_raw_image` gives a Sony mosaic its black level, its white
  level and its white balance gains as shot. The black level and the gains
  come from Sony's encrypted directory, read with the raw data and never when
  a file is opened. The white level is the DNG standard's WhiteLevel, which
  files from version 2.3.3 of Sony's format on record.
- `Mosaic::balanced` makes a mosaic ready for a program that demosaics for
  itself. It gives a `BalancedMosaic` of `f32` samples, with the black level
  removed, the range up to the white level scaled to 1.0 and each color
  multiplied by the gain the caller passes. Nothing is clipped, and
  `clip_point` gives the number that every clipped sample of a color reaches.
  A mosaic with no black or white level is refused with a `ValueError`, which
  has five new variants.
- `CameraFile::read_raw_image` gives a mosaic the levels raw-files measured,
  where the file records none. They cover the D300S, D3200, D600, D7100,
  D7200, Z 9 and ILCE-7M2, each at the bit depth, the compression and the ISO
  settings of the files measured. The
  [notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/measured-levels.md)
  list them. `recorded_black_levels` and `recorded_white_level` stay `None`.
- `CameraFile::read_raw_image` decodes Sony's lossy compressed raw data,
  which most Sony bodies from the DSLR-A700 on write. Its samples are the
  values of the curve the file stores, and take 15 bits on nearly every
  body. The white level to develop with is the curve's value for the
  recorded one, 16372, where the samples clip. ARW 6.0 stays `Unsupported`.
- `CameraFile::read_raw_image` decodes packed samples of 12 and 14 bits, the
  uncompressed raw data of many Nikon DSLRs and Z bodies. The DSLR-A850 and
  the DSLR-A900 write them too. The D100's white balance gains come from its
  ColorBalance. The D1's mosaic has none: its picture was not made with the
  numbers it records.
- `CameraFile::read_raw_image` decodes the raw data of the NRW files that
  Nikon's compact cameras write: the Coolpix A1000, B700, P330, P340, P950,
  P1000, P1100, P6000, P7000, P7100, P7700 and P7800. The samples take 12 bits.
  The P330, P7700 and P7800 store them in the upper bits of 16, and are given
  so. It decodes the NEF files of the Coolpix E5400, E5700, E8400 and E8800
  too. The tags of the P6000 and the E5700 give a pattern that is one row off.
  `Mosaic::pattern` gives that of the samples. Seven of the bodies record a
  black level, on the scale of the samples, and all but the E5700 their gains.
- `CameraFile::read_raw_image` decodes Sony's lossless compressed raw data at
  its full size, which 13 of Sony's bodies are known to write, the ILCE-1 the
  first. The image
  leaves out what the tiles hold past the raw data. A damaged tile costs its
  own samples, and the image's damage counts them.
- `CameraFile::read_raw_image` gives the raws that a camera has already
  demosaiced as a `YCbCr` image: Sony's lossless medium and small sizes, 4:2:0
  and 4:2:2, and the small raw of the D4S and the D810. The planes hold what
  the file stores, and nothing is converted to RGB. `YCbCr::chroma_zero` gives
  the number of a place without color, which Sony's files record as 16384. It
  is `None` for Nikon's, which record none.
- `CameraFile::read_raw_image` decodes the lossless raw data of Sony's first
  DSLRs: the DSLR-A100, A200, A230, A290, A300, A330, A350, A380 and A390. Their
  samples take 12 bits. Data that ends early costs the columns on the left, and
  the image's damage counts them. The DSLR-A100's file records its gains and no
  level.
- `Metadata::raw_size` and `image_size` give the size of a DSLR-A100's raw data,
  3880 × 2608. They were `None`, since its file has no directory for the raw
  data.
- `Limits::with_max_raw_image_bytes` caps the bytes that the samples of a
  decoded raw image take, 512 MiB by default. `max_raw_image_bytes` reads
  the cap back. `Mosaic::balanced` takes the limits as an argument, and holds
  its own samples to the same cap.
- `CameraSettings::raw_image_size` gives `Medium` for a Nikon medium raw, such
  as those of the D500, D6, D850, Z 6 and Z 7
  ([#368](https://github.com/kuolas/raw-files/issues/368)).

### Changed

- **Breaking:** `Metadata::raw_size` leaves out the padding of Sony's
  lossless tiles. It is the size Sony records for the raw data in them, such
  as 8664 × 5784 on the ILCE-1, where it was 8704 × 6144. `image_size` stays
  the same where the default crop lies inside that size, as on every file
  measured.
- **Breaking:** `Metadata::raw_size` and `image_size` count all the rows that the
  DSLR-A200, A230, A290, A300, A330, A350, A380 and A390 store. The files record
  8 more than their raw directory says, such as 2608 on the DSLR-A200, where
  both were 2600.
- `CameraSettings::raw_compression` names how Sony's first DSLRs store their raw
  data, where it was `None`: `Lossless` on the DSLR-A100, A200, A230, A290,
  A300, A330, A350, A380 and A390, and `Uncompressed` on the DSLR-A850 and A900.
  `raw_bit_depth` is 12 on the DSLR-A100
  ([#386](https://github.com/kuolas/raw-files/issues/386)).

### Fixed

- `Metadata::raw_size` is `None` when a Z 6, Z 7 or Z 50 file's raw
  directory cannot be read. It gave the size of a small copy of the raw
  data, which these files keep in another directory. `image_size` and the
  raw settings followed it ([#370](https://github.com/kuolas/raw-files/issues/370)).
- The same holds for a Coolpix E5700 file, whose small copy does not say that
  it is reduced ([#372](https://github.com/kuolas/raw-files/issues/372)).
- `CameraSettings::raw_compression` is `Uncompressed` on a Coolpix A1000 file,
  where it was `None`. The camera records the compression of its raw data as a
  LONG, and TIFF 6.0 as a SHORT; the reader takes both
  ([#389](https://github.com/kuolas/raw-files/issues/389)).

## [0.11.0] - 2026-12-21

The eleventh release reads the rest of full metadata
([#50](https://github.com/kuolas/raw-files/issues/50)), and opens the
TIFF pictures cameras write. The new values are more capture settings,
how the camera made its JPEG, the XMP and IPTC fields, what enciphered
and encrypted blocks hold, Nikon's menu settings and the lens by name. A
preview may now be pixels, as a TIFF picture and most NEF thumbnails
store them. The handle on an open file is named `CameraFile`, and it
reads through `&self`. New methods give four things a viewer wrote for
itself: a focus turned with the picture, a focus area's corner, a menu
setting's whole path, and an exposure time or a number of EV as text.
raw-files is now licensed under the GPL-3.0-or-later.

Fourteen entries under Changed are marked **Breaking**. Nine change
0.10.0's signatures, and each says what a caller does:

- `RawFile` is `CameraFile`.
- `CameraFile::read_value`, `read_preview` and `read_preview_into` take
  `&self`; remove the `mut` the compiler reports as unused. A handle
  over a reader that is `Sync` and not `Send` is no longer `Sync`.
- `Entries::skipped` is `Entries::skipped_entries`.
- The AF-area mode is `CameraSettings::focus_area_mode`;
  `FocusPoints::area_mode` and `with_area_mode` are removed.
- `FineTune` is `WhiteBalanceFineTune`.
- A `Flash` is built with `Flash::fired()` or `Flash::not_fired()`, not
  `Flash::new(bool)`, and `Flash::fired` is `Flash::has_fired`.
- `PreviewFormat::mime_type` and `PreviewFormat::extension` return an
  `Option`, `None` for pixels.
- `Value::bytes` is `Value::as_bytes`, and `Value::text` is
  `Value::to_text`, which returns a `Cow`; `into_owned` gives the
  `String`.
- A getter of `Limits` named by its path, such as `Limits::max_ifds`,
  takes `&Limits`; drop the `.copied()` before `.map`.

Four change a result, not a signature:

- `Format::from_extension` knows `tif` and `tiff`. A program that took
  every file it knows for a raw file asks `Format::is_raw` too.
- A TIFF picture opens, as `Format::Tiff`, where 0.10.0 refused it or
  opened it as a NEF or an ARW. A program asks `Format::is_raw` before
  it takes a file that opens for a raw file.
- The small thumbnail of most NEF files is a preview of pixels. A
  program that saves a preview as a JPEG asks `Preview::format` first.
- Each link the walk does not follow counts toward `Limits::max_ifds`.
  A file whose directories and such links pass the cap fails with
  `LimitExceeded`; no camera file measured comes near the default.

The fourteenth is the license: a program that uses raw-files and is
distributed now meets the GPL's terms, where it met MIT OR Apache-2.0's.
The [API docs of 0.11.0](https://docs.rs/raw-files/0.11.0/raw_files/)
hold the rules of each item named below.

### Added

- `DateTime::to_local_nanoseconds` and `DateTime::to_unix_nanoseconds`
  each give a number to sort times by
  ([#103](https://github.com/kuolas/raw-files/issues/103)). A caller
  built one from seven getters before:
  - the local number orders the pictures of one camera's clock;
  - the Unix number orders times from any clocks, and is `None` for a
    time without an offset from UTC.

  `DateTime` itself still has no order.
- `Orientation::rotation_degrees` and `Orientation::is_mirrored` give
  an orientation's two parts: a turn clockwise of 0, 90, 180 or 270
  degrees, then a mirror left to right or none
  ([#149](https://github.com/kuolas/raw-files/issues/149)). A program
  applies an orientation, or names it in its own language, without
  matching the eight variants.
- The module `tags` gives a constant for each tag `Entry::name` has a
  name for, 219 in all, one module per kind of directory
  ([#106](https://github.com/kuolas/raw-files/issues/106)). A lookup
  reads as what it looks for:

  ```rust
  // 0.10.0
  entries.entry(Directory::Exif, 0x9003) // DateTimeOriginal
  // 0.11.0
  entries.entry(Directory::Exif, tags::exif::DATE_TIME_ORIGINAL)
  ```

  Each constant comes from the same row as the name `Entry::name`
  gives, so the two cannot disagree.
- `Value::display` gives a short form of a value to print, so a list of
  entries is one `println!` per entry
  ([#148](https://github.com/kuolas/raw-files/issues/148)):

  ```rust
  for entry in file.entries() {
      println!("{} {}", entry.name().unwrap_or("?"), file.read_value(entry)?.display());
  }
  ```

  What each type prints:
  - text: as `Value::to_text` cleans it, each control character escaped;
  - numbers: in decimal;
  - fractions: as they print;
  - UNDEFINED bytes: in hexadecimal.

  A long value stops after 16 values, or 80 characters of text, and
  gives its length; a precision such as `{:.4}` sets the number. The
  form is for people and may change. `Value` itself has no `Display`.
- `Entries::skipped_directories` lists each directory a file links to
  that raw-files could not read, as a `SkippedDirectory`
  ([#92](https://github.com/kuolas/raw-files/issues/92)). Such a
  directory left no trace before, so a caller could not tell it was
  there. Each one gives:
  - the listed directory that holds the link, and the link's tag;
  - where the link leads, when that is known;
  - why, as an `ErrorKind`: `LimitExceeded` when a cap of `Limits`
    stopped the reader, so that a larger limit may list it, and
    `Malformed` for damage.

  ```rust
  for skipped in file.entries().skipped_directories() {
      println!("{} links to a directory left out: {}", skipped.parent(), skipped.kind());
  }
  ```

  Of the public files measured, the Sony DSLR-A100's list two, some
  Nikon Coolpix NRWs and COOLSCAN NEFs one, and one damaged JPEG one. A
  Nikon MakerNote's PreviewIFD tag that is not one LONG is listed too,
  with no offset; no file measured writes one
  ([#185](https://github.com/kuolas/raw-files/issues/185)).
- `Limits::max_jpeg_markers` caps how many markers one walk over a JPEG
  stream reads, which was a fixed 1,024
  ([#144](https://github.com/kuolas/raw-files/issues/144)):
  - its default is still 1,024, so nothing changes under the default;
  - `Limits::unlimited()` now raises it to `u32::MAX`, and
    `with_max_jpeg_markers` sets it;
  - each fill byte before a marker counts as one marker. The JPEG
    standard allows any number of them. A JPEG file or a preview with
    more before its frame header than the cap allows is now read under
    a raised cap.
- A JPEG from a Nikon Coolpix E700, E800, E900 or E950 now lists its
  MakerNote's entries in `CameraFile::entries`, under
  `Directory::MakerNote`
  ([#42](https://github.com/kuolas/raw-files/issues/42)). Those bodies
  write a MakerNote of their own layout, after the 8 bytes
  `Nikon\0\1\0`, which raw-files did not read. Its tags are numbered
  in a scheme of their own, and no file confirms what they record, so
  `Metadata` gains no value from them. The layout is read only in a
  little-endian Exif segment, the case of every file known.
- `Metadata::placed_focus_layout` gives the layout of the body's
  autofocus points placed on the file's picture, as a
  `PlacedFocusLayout`
  ([#65](https://github.com/kuolas/raw-files/issues/65)):
  - a viewer draws the grid on any preview with its `scaled_to`, a
    crop's included, where `Metadata::focus_layout` stays in the
    table's frame;
  - a crop shot in manual focus or in live view has it too, where the
    crop's window was known before only from the points the camera
    used.
- `FocusAreaMode::Pinpoint`, named "Pinpoint": Nikon files whose
  AFInfo2 records area-mode code 192 give it through
  `CameraSettings::focus_area_mode`, where they gave no mode before
  ([#63](https://github.com/kuolas/raw-files/issues/63)). A code is
  named where the list for the record's version and detection method
  holds it, and every list but the Nikon 1 bodies' holds 192. Z 9
  frames shot in pinpoint AF write the code, NEF and JPEG alike; the
  public Z6III samples write it too.
- `CameraSettings::focus_mode` gives how the camera focused, a
  `FocusMode`: by hand, or in which autofocus mode, such as continuous
  AF ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon
  and Sony files give it from their MakerNote, raw and JPEG alike:
  - Nikon's FocusMode text: `MANUAL`, `AF-S`, `AF-C`, `AF-A` and
    `AF-F`;
  - Sony's FocusMode code: manual focus, AF-S, AF-C, AF-A, DMF and
    AF-D, continuous AF with a depth map assisting.

  Its names are "Manual focus", "Single AF", "Continuous AF",
  "Automatic AF", "Full-time AF" and "Direct manual focus".
- `CameraSettings::focus_area_mode` names many more modes, and
  `FocusAreaMode::Zone` is given, from Nikon's and Sony's MakerNotes
  ([#214](https://github.com/kuolas/raw-files/issues/214)):
  - Nikon's AFInfo2: the codes of the list its published documentation
    gives for the version and the detection method, such as the
    dynamic-area sizes, group area, wide area and live view's subject
    tracking, and at the Nikon 1 versions, 0200 and 0201, which record
    no focus point. Face priority and plain contrast detection, which
    no variant names, give `None`. Under hybrid detection at versions
    0100 to 0301, for which the documentation gives no list, the codes
    both lists share and the mirrorless codes are named, and the DSLR
    codes 0 to 18 give `None`;
  - Nikon's AFInfo, on the bodies before AFInfo2: single and dynamic
    area, the closest subject, group dynamic, and single and dynamic
    area with the wide focus frame;
  - Sony's AFAreaModeSetting, by the codes of the body's family: wide,
    center, flexible spot, zone, expanded flexible spot, the A-mount
    adapter's flexible spot and center, a custom AF area, and on the SLT
    bodies local and spot.

  A list is read whole once the measured files hold part of it, so
  codes no measured file holds are named with their list. A few pairs
  named before now give `None`, and no measured file records any of
  them:
  - the DSLR codes 0, 5, 8 and 9 in versions 0400 to 0402, whose list
    holds the mirrorless codes alone;
  - 193 and 197 in versions 0100 to 0301 under a detection method the
    documentation does not name (byte 4 above 2).

  The notes mark each code as confirmed by a frame, observed on files,
  or documented only.
- `CameraSettings::af_fine_tune` gives AF fine-tune, an `AfFineTune`:
  whether it was on and, when it was, its value in the camera's steps
  ([#214](https://github.com/kuolas/raw-files/issues/214)). It is built
  with `AfFineTune::on()` or `AfFineTune::off()`. For a zoom tuned at
  both ends, `AfFineTune::tele_value` gives the value at the long end,
  and `with_tele_value` sets it. Nikon files give it from their
  MakerNote's AFTune, the long end's value under its "On (Zoom)" code;
  which saved lens the value belongs to is not given. Sony files give
  none: they record their AF micro adjustment only in enciphered or
  unread blocks.
- `CameraSettings::stabilization` gives the camera's image
  stabilization, a `Stabilization`: whether it was on and, when the file
  records one, its mode, a `StabilizationMode`: normal, active or
  sport. It is built with `Stabilization::on()` or
  `Stabilization::off()`, and `with_stabilization` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give it from their MakerNote's VRInfo at versions 0100, 0101 and 0200,
  the mode from each version's list of codes. Sony files give it from
  their ImageStabilization, on or off, with no mode. Which kind of
  stabilization it was, in the lens or the body, is not given.
- `CameraSettings::auto_iso` says whether auto ISO was on, and
  `with_auto_iso` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give it from bit 5 of their MakerNote's ShootingMode, but the D70's,
  whose bit 5 has another meaning; the Coolpix bodies from their
  ISOSelection text, `AUTO` or `MANUAL`. Sony files give it from the
  ISO setting of the enciphered record 0x9401
  ([#247](https://github.com/kuolas/raw-files/issues/247)), at the five
  record versions whose files check the setting's place, on the 17
  bodies whose measured files write them. Each file's record must check
  itself too: a set ISO must agree with Exif's, and under auto ISO
  Exif's ISO must lie between the bounds the photographer gave it. In
  the camera's auto and scene modes, which record no bounds, Sony's
  plain ExposureMode must name a mode in which the camera chooses the
  ISO, as Sony's guides say of Intelligent Auto, Superior Auto, Sweep
  Panorama and Scene Selection
  ([#255](https://github.com/kuolas/raw-files/issues/255)). Other files
  give none: the other versions and bodies, a zero setting with no
  bounds in any other mode, and the older bodies, which record the ISO
  setting in a plain block whose layout raw-files does not read.
- `CameraSettings::exposure_fine_tune` gives the photographer's
  fine-tuning of the camera's metering, in EV as recorded, and
  `with_exposure_fine_tune` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give it from their MakerNote's ExposureTuning, three bytes read as a
  count times a factor over a divisor, so that `fd 01 06` is -3/6 EV; a
  zero factor or divisor gives `None`
  ([#225](https://github.com/kuolas/raw-files/issues/225)). Sony files
  give it from their ExposureStandardAdjustment, one SRATIONAL.
- `CameraSettings::release_mode` gives how the shutter was released, a
  `ReleaseMode`: a single frame, continuous, the self-timer or a remote.
  `CameraSettings::bracketing` gives whether the picture is one of a
  bracketed series, a `Bracketing`: off, or the exposure, the white
  balance or the dynamic range varied. Each has its `with_…` builder
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give both from their MakerNote's ShootingMode. Nikon's single frame,
  quiet release and mirror up set none of its release bits, and read
  as `Single`. Sony files give both from their ReleaseMode: a bracket
  gives no release mode, and its code 5, which files contradict, gives
  neither. Where the MakerNote gives no bracketing, Exif's ExposureMode
  2, auto bracket, gives `Exposure`.
- `CameraSettings::daylight_saving_time` says whether the camera's
  clock was on daylight saving time, and `with_daylight_saving_time`
  sets it ([#214](https://github.com/kuolas/raw-files/issues/214)).
  Nikon files from the D300 on give it from their MakerNote's
  WorldTime, whose time zone already gives older bodies' capture time
  its offset. Sony files give none.
- `Metadata::digitized_time` gives when the picture was stored as
  digital data, and `with_digitized_time` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). It comes
  from Exif's DateTimeDigitized, with its own fraction of a second and
  offset, by the capture time's rules. On older Nikon bodies the offset
  is the time-zone setting of the camera's clock, as for the capture
  time. A camera writes the capture time here too, unless it stores the
  picture later, as when it makes a JPEG from a raw file. The capture
  time never falls back on it.
- `Flash::red_eye_reduction` says whether red-eye reduction was on, and
  `Flash::return_light` whether the camera detected the light the
  flash sent back, `None` when the file does not say or the flash did
  not fire; each has its `with_…` builder
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Both come
  from Exif's Flash, beside whether the flash fired and its mode. Exif
  gives red-eye reduction one bit, whose clear value reads "no red-eye
  reduction mode or unknown", so `false` also means not known.
- `Flash::source` gives which flash fired, a `FlashSource`: the
  camera's own or an external unit. `Flash::control` gives how its
  output was controlled, a `FlashControl`: TTL, auto aperture, manual
  or repeating. Each has its `with_…` builder
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give both from their MakerNote's FlashType text, such as
  `Built-in,TTL-BL` or `Optional,M`; commander mode is not given. Sony
  files give an external flash from their FlashAction. A file without
  Exif's Flash still gives no flash.
- `Flash::sync` gives when in the exposure the flash fired, a
  `FlashSync`: front curtain, rear curtain, slow sync or slow
  rear-curtain sync, and `with_sync` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give it from their MakerNote's FlashSetting text, such as `NORMAL` or
  `REAR SLOW`. Its red-eye reduction text, `RED-EYE`, gives front-curtain
  sync and turns `Flash::red_eye_reduction` on.
- `Flash::compensation` gives the flash compensation the photographer
  set, in EV as recorded, and `with_compensation` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give it from their MakerNote's FlashExposureComp, four bytes read as a
  count times a factor over a divisor, so that `fa 01 06 00` is -6/6 EV;
  a flash unit's own setting, which Nikon records beside it, is not
  given. Sony files give it from their FlashExposureComp, one
  SRATIONAL, such as `-7/10`. A recorded zero is a compensation of
  zero.
- `CameraSettings::raw_bit_depth` gives how many bits each sample of the
  raw data holds, as the file records it, and `with_raw_bit_depth` sets
  it ([#214](https://github.com/kuolas/raw-files/issues/214)). It is the
  BitsPerSample of the IFD that gives the raw size, when that is one
  value: 12 or 14 on most Nikon and Sony raw files. Sony's medium and
  small raws in YCbCr record three values and give none, and a JPEG
  gives none.
- `CameraSettings::raw_compression` gives how the raw data is
  compressed, a `RawCompression`: uncompressed, lossless, lossy, or
  Nikon's High Efficiency and High Efficiency with its star, and
  `with_raw_compression` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). It comes from
  the raw data's Compression: TIFF's 1 is uncompressed whatever the
  maker. Nikon's compressed form is refined by the MakerNote's
  NEFCompression, or on the Z bodies that write none by the code at byte
  10 of its tag 0x0051, read only at the 24 bytes every measured file
  holds; NEFCompression's code 8, a small raw, gives none.
  Sony's 7 is lossless, its 32767 lossy where the data takes one byte a
  pixel, and the ILCE-7M5's 32766 lossy. A JPEG gives none.
- `CameraSettings::jpeg_quality` gives the quality step of the JPEG the
  camera wrote, a `JpegQuality`, in its maker's own words, and
  `with_jpeg_quality` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Its variants
  list each maker's steps from the smallest files to the finest detail,
  so the order ranks one maker's steps and says nothing across makers.
  Nikon JPEGs give it from their MakerNote's Quality text, `FINE`,
  `NORMAL` or `BASIC`; a Nikon raw file gives none, and so does a JPEG
  whose Quality says `RAW`. Sony files give it from the first of their
  tag 0x202E's second value, tag 0x0102 in a JPEG and JPEGQuality that
  names a step, so a Sony raw file shot with a JPEG gives that JPEG's
  step. The ILCE-7M2 records it in no plain tag and gives none.
- `CameraSettings::jpeg_compression` gives how Nikon's JPEG compression
  was set, a `JpegCompression`: size priority or optimal quality, the Z
  bodies' starred step. `with_jpeg_compression` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon JPEGs
  give it from their MakerNote's JPGCompression; a raw file gives none,
  as it gives no JPEG quality.
- `WhiteBalance::preset_slot` gives the slot of a custom white balance,
  and `with_preset_slot` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Nikon files
  give it from their MakerNote's WhiteBalance text, the number after
  `PRESET`: `PRESET1` is slot 1, which NX Studio calls "d-1". The text is
  read by its form, as a chosen color temperature's is, so the D3X's
  `PRESET0` gives the custom mode and slot 0; a bare `PRESET` gives the
  custom mode and no slot.
- `WhiteBalance::fluorescent_lamp` gives the kind of fluorescent lamp a
  white balance was set for, a `FluorescentLamp`, and
  `with_fluorescent_lamp` sets it
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Every file
  gives it from Exif's LightSource, 12 to 16, the five kinds Exif names,
  from daylight to warm white, under a manual white balance, as the mode
  reads it; a MakerNote that names a mode other than fluorescent drops
  it. Sony's MakerNote tag 0x0112, which repeats it, is not read.
- `CameraSettings::contrast`, `saturation` and `sharpness` give the
  direction of the contrast, saturation and sharpening the camera
  applied, as Exif records them
  ([#230](https://github.com/kuolas/raw-files/issues/230)). Each has its
  `with_…` builder and its enum:
  - `Contrast` and `Sharpness`: normal, soft or hard;
  - `Saturation`: normal, low or high.

  They are read from Exif's tags of the same names for every maker, raw
  and JPEG alike, and a code Exif reserves gives `None`. Each gives a
  direction only: a maker's finer value belongs to its picture style.
- `CameraSettings::scene_capture_type` gives the type of scene the
  camera was set for, a `SceneCaptureType`: standard, landscape,
  portrait or night scene. `with_scene_capture_type` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - It is read from Exif's SceneCaptureType for every maker, raw and
    JPEG alike.
  - Standard is a type the camera recorded, not the absence of one.
  - A code Exif reserves gives `None`, as the 4, 5, 6 and 64 that some
    phones write do.
  - On the Nikon files measured it follows the Picture Control more
    than the mode.
- `CameraSettings::custom_rendered` says whether the camera processed
  the picture in a special way, and `gain_control` gives its gain
  adjustment, a `GainControl`
  ([#230](https://github.com/kuolas/raw-files/issues/230)). Each has its
  `with_…` builder.
  - They are read from Exif's CustomRendered and GainControl for every
    maker, raw and JPEG alike. A code Exif reserves gives `None`,
    as the 3 and 4 that Apple's phones write in CustomRendered do.
  - `GainControl` names none, low gain up, high gain up, low gain down
    and high gain down. Exif's "None" is the variant `NoAdjustment`,
    whose name is "None".
  - Bodies mark a custom process for different things. Every Nikon Z 9
    file measured is marked. The D3200 and D7200 mark only the files
    whose long exposure noise reduction ran.
- `CameraSettings::picture_style` gives the picture style the camera
  processed the picture in, a `PictureStyle` under its maker's own name.
  `with_picture_style` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Its first variant is Nikon's `PictureControl`. It gives the name and
    the base as the file records them, with no list of names. It also
    gives the adjustment kind, quick adjust, sharpening, contrast,
    brightness, saturation, hue, the filter effect, the toning and the
    toning's saturation.
  - Each value is a `PictureControlValue`: `Auto`, or `Steps` as
    recorded. A value the camera marks not available gives `None`.
  - It is read from Nikon's PictureControlData, or from the Coolpix
    bodies' copy under 0x00BD, at the versions files hold, each of its
    own length. A record of another version or length gives no style.
  - Version 0100 is 58 bytes long, and its values count whole steps.
  - Version 0200 is 68 bytes long and adds clarity. Its values count
    quarter steps, as `Steps` keeps them: five steps are `20/4`.
  - Versions 0300, 0301, 0302 and 0310 are 108 bytes long, count
    quarter steps too and add mid-range sharpening.
    `PictureControl::quick_sharp` gives the Z bodies' Quick sharp, in
    quick adjust's place. This record's adjustment kind and Quick sharp
    are read two bytes before the places documented for them, where the
    files hold them.
  - Quick adjust and Quick sharp count whole steps: every measured file
    gives them a divisor of 1.
  - Sony's `CreativeStyle` and `CreativeLook` are its other variants,
    each with its name as recorded and its contrast, saturation and
    sharpness as the camera's steps. They are read from Sony's
    CreativeStyle (0xB020) and 0x2004 to 0x2006. A file that also
    records any of the look's further values (0x2032 to 0x2036) gives a
    Creative Look. A Creative Look's sharpness is 4 by default, where a
    Creative Style's is 0.
  - `CameraSettings::contrast`, `saturation` and `sharpness` link to it
    for a maker's finer values.
  - `PictureStyle::setting_name` gives the maker's word for the setting,
    and `PictureStyle::name` the style's name. Each maker's type
    converts into a `PictureStyle` with `From`.
- `CameraSettings::dynamic_range_optimization` gives how the camera
  kept detail in highlights and shadows, a `DynamicRangeOptimization`
  under its maker's own name. `with_dynamic_range_optimization` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Its first variant is Nikon's `ActiveDLighting`, read from
    ActiveD-Lighting (0x0022). Its steps are off, low, normal, high,
    extra high, extra high 1 to 4 and auto.
  - Sony's `DRangeOptimizer` is its other variant, read from 0xB025.
    Its steps are off, standard, advanced auto, auto, advanced levels 1
    to 5 and levels 1 to 8. 0xB04F, which repeats it, is not read.
  - `DynamicRangeOptimization::setting_name` gives the maker's word for
    the setting, and `name` the step's name. Each maker's type converts
    into it with `From`.
- `CameraSettings::high_dynamic_range` says whether the camera combined
  exposures into one picture of a high dynamic range, a
  `HighDynamicRange` under its maker's own name.
  `with_high_dynamic_range` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Its first variant is Nikon's `Hdr`, on or off, read from the record
    HDRInfo (0x0035) at versions 0100, 0101 and 0200.
  - Where HDR is on, `Hdr` gives the parts its version records. Version
    0200 gives an `HdrStrength`. Versions 0100 and 0101 give an
    `HdrExposureDifferential`, auto or a number of EV, and an
    `HdrSmoothing`.
  - Nikon's DSLRs and Z bodies record it in their JPEGs alone.
  - Sony's `AutoHdr` is its other variant, read from the first half of
    0x200A. It gives an `AutoHdrExposureDifference`, auto or a number of
    EV in halves. Whether the camera made the HDR picture, the second
    half, is not read.
  - `HighDynamicRange::setting_name` gives the maker's word for the
    setting, and `is_on` whether it was on. Each maker's type converts
    into it with `From`.
- `CameraSettings::high_iso_noise_reduction` gives how strongly the
  camera reduced the noise of pictures at high sensitivities, a
  `HighIsoNoiseReduction`. `with_high_iso_noise_reduction` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Both makers call the setting High ISO NR, so one list holds both
    makers' steps, as `JpegQuality` does.
  - Nikon's is read from 0x00B1: off, minimal, low, medium low, normal,
    medium high or high.
  - Sony's is read from 0x2009: off, low, normal, high or auto. A Sony
    raw file's 0 gives `None`, since it holds 0 where its JPEG holds
    the step.
- `CameraSettings::long_exposure_noise_reduction` says whether the
  camera was set to subtract a dark frame from long exposures;
  `multi_frame_noise_reduction`, whether Sony's camera combined a burst
  into one picture. Each has its `with_…` builder
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Nikon's text in 0x0095 says whether the reduction ran on the
    picture, not how the camera was set. So its `FPNR` gives on, and
    its `OFF` gives `None`.
  - Sony's long exposure setting is the low half of 0x2008, read from
    a LONG or an SLONG. Whether the dark frame was taken, its high
    half, is not read.
  - Sony's multi-frame noise reduction is read from 0x200B. Nikon has
    no such setting.
- `CameraSettings::vignetting_correction` gives how the camera
  corrected the drop in brightness toward the picture's edges, a
  `VignettingCorrection` under its maker's own name.
  `with_vignetting_correction` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Its first variant is Nikon's `VignetteControl`, read from 0x002A:
    off, low, normal or high.
  - `VignettingCorrection::setting_name` gives the maker's word for the
    setting, and `name` the step's name. Each maker's type converts
    into it with `From`.
- `CameraSettings::distortion_correction` gives how the camera
  corrected the lens's distortion, a `DistortionCorrection` under its
  maker's own name. `with_distortion_correction` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Its first variant is Nikon's `AutoDistortionControl`, read from
    byte 4 of the record DistortInfo (0x002B) at version 0100, of 16
    bytes: off, on, or on for underwater.
  - `DistortionCorrection::setting_name` gives the maker's word for the
    setting, and `name` the choice's name. Each maker's type converts
    into it with `From`.
- Sony's three lens compensations are read, each a `LensCompensation`,
  off or auto, from 0x2011 to 0x2013, in a raw file and a JPEG alike
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - The shading compensation is the `ShadingCompensation` variant of
    `VignettingCorrection`, and the distortion compensation the
    `DistortionCompensation` variant of `DistortionCorrection`. Their
    `setting_name` is "Shading Comp." and "Distortion Comp.", Sony's
    words.
  - `CameraSettings::chromatic_aberration_compensation` gives the
    third, a setting Nikon records in no plain tag.
    `with_chromatic_aberration_compensation` sets it.
  - The fixed-lens bodies' "n/a" gives `None`. The raw SubIFD's own
    correction codes are not read: they are not the menu's settings.
- `CameraSettings::scene` gives the scene the photographer set the
  camera for, or its auto mode, a `Scene` under its maker's own name.
  `with_scene` sets it
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - Its first variant is Nikon's `SceneMode`, the camera's own text as
    it writes it, such as `PORTRAIT`, `AUTO` or `AUTO(FLASH OFF)`, read
    from 0x00AB, else from the Coolpix bodies' 0x008F. A blank text,
    as under the program, priority and manual modes, gives `None`.
  - raw-files keeps no list of Nikon's scene texts.
  - `Scene::setting_name` gives the maker's word for the setting, and
    `name` the scene's name. `Scene` is `Clone` and not `Copy`.
  - Exif's scene capture type stays a value of its own.
- Sony's Scene Selection is the second variant of `Scene`, a
  `SceneSelection`, read from 0xB023 in a raw file and a JPEG alike
  ([#230](https://github.com/kuolas/raw-files/issues/230)).
  - The variants are the documentation's list, read whole, with Sony's
    own word where the SLT-A99's manual has one, such as
    `SportsAction` and `HandHeldTwilight`.
  - The auto modes are kinds of the scene: `IntelligentAuto`,
    `AutoPlus` and `SuperiorAuto`.
  - Sony's 0, "Standard", which the files hold under the program,
    priority and manual modes, gives `None`, as Nikon's blank text
    does.
  - Its `setting_name` is "Scene Selection", and `SceneSelection`
    converts into `Scene` with `From`.
- `Xmp` holds every property of an XMP packet in XMP Part 1's data
  model, with a type for each of its parts
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - A property is an `XmpProperty`: a namespace URI, a local name and
    an `XmpValue`. The prefix a packet writes is not kept.
  - An `XmpValue` is one of four `XmpForm`s, with its qualifiers:
    simple text, a URI, a structure of fields, or an array of an
    `XmpArrayKind`.
  - `XmpForm` and `XmpArrayKind` are not `#[non_exhaustive]`: ISO
    16684-1 fixes both, so a match needs no wildcard arm.
  - `XmpArrayKind` orders as listed, and its `name` and `Display` give
    "Bag", "Seq" and "Alt", the RDF elements that write the arrays.
  - `Xmp` iterates, counts and looks a property up by namespace and
    name, as `Entries` does. Every value can be built without a packet,
    for a caller's tests.
- The module `namespaces` gives the URIs of seven XMP namespaces, those
  of the rating, the label, IPTC Core and two qualifiers, so that a
  lookup says what it looks for
  ([#237](https://github.com/kuolas/raw-files/issues/237)):

  ```rust
  xmp.property(namespaces::DC, "subject")
  ```
- `Xmp::from_bytes` reads an XMP packet with an XML reader of raw-files'
  own, which takes no dependency
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - It reads UTF-8 alone, with the packet wrapper and an XML
    declaration. NUL bytes after the end are ignored.
  - XML that is not well-formed fails with `ErrorKind::Malformed`,
    whose message names what was found and where.
  - A property that breaks XMP Part 1's rules is left out, and the
    others stand. An `rdf:Description` that breaks them itself costs
    every property it holds. A repeated property gives its first value.
- `Limits::max_xml_depth` caps how deep an XMP packet's XML nests, and
  `Limits::max_xmp_values` how many values one packet gives
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - Their defaults are 64 levels and 10,000 values. The measured packets
    reach 22 levels and 357 values.
  - A packet past either cap fails with `ErrorKind::LimitExceeded`.
  - `Limits::unlimited()` lifts both. Its docs say why the cap on depth
    also guards the stack.
- `Xmp` reads structures and arrays: a property, field or item may hold
  either, nested as deep as the XML allows
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - A structure is read in each of XMP Part 1's three forms: an
    `rdf:Description`, `rdf:parseType="Resource"`, or simple fields as
    attributes.
  - `rdf:Bag`, `rdf:Seq` and `rdf:Alt` give the three `XmpArrayKind`s,
    their `rdf:li` items in order.
  - RDF that XMP forbids anywhere inside a property costs that property
    alone.
- `Xmp` reads a value's qualifiers, which `XmpValue::qualifiers` gives
  in the packet's order
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - `xml:lang` gives a value of any form its language, which
    `XmpValue::language` gives as written.
  - `rdf:value` gives a value whose other fields qualify it.
  - A typed node is read as a structure, its type kept as the qualifier
    `rdf:type`.
- `Xmp::open` and `Xmp::from_reader` read an XMP sidecar, by its path
  or from a reader, beside `Xmp::from_bytes`
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - Each reads at most `Limits::max_value_bytes`, and fails with
    `ErrorKind::LimitExceeded` past it.
  - `Options::open_xmp`, `Options::xmp_from_bytes` and
    `Options::xmp_from_reader` read under other limits.
  - raw-files never looks for a sidecar: the caller names it.
    `Xmp::open`'s docs show both names tools give one.
- `Metadata::xmp` gives the XMP packet a NEF or ARW file embeds, read
  and parsed when the file is opened
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  `Metadata::with_xmp` sets it.
  - The packet is IFD0's tag 0x02BC, of type BYTE or UNDEFINED, as XMP
    Part 3 gives it. Another type gives none.
  - It is read wherever it lies. One among the directories `open` walks
    costs no read, and every measured packet lies there; one elsewhere
    costs one read.
  - A packet over `Limits::max_value_bytes`, or one that does not parse,
    gives none, and the file opens. Its bytes stay readable from IFD0's
    entry, through `CameraFile::read_value`, under a cap that holds them.
  - It is given apart from the Exif texts of `Metadata::authorship`.
- `Metadata::xmp` gives a JPEG file's XMP packet too: its first APP1
  segment that starts with `http://ns.adobe.com/xap/1.0/` and a zero
  byte ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - A second XMP segment is ignored, as a second Exif segment is.
  - Long segments after the packet can cost one read, where the
    reader's cache no longer holds the packet's block.
  - Extended XMP's segments are not joined to the packet.
  - A packet that does not parse gives none, and is not reachable
    through raw-files: a JPEG's segments are not entries.
- `Xmp::rating` gives the rating a photographer gave the picture, from
  `xmp:Rating`, as a `Rating`
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - -1 is `Rating::Rejected`, 0 `Rating::Unrated`, and a number above
    0 and at most 5 `Rating::Stars`, kept as written: `2.5` is 25/10.
  - Any other text gives `None`, as does a missing rating, though XMP
    says to read one as 0. Nothing is clamped into range.
  - `Rating::default()` is `Rating::Unrated`, XMP's reading of a missing
    rating, so `rating().unwrap_or_default()` reads as XMP says.
  - `Rating` has no order, since `3` and `3.0` are two values: a caller
    sorts by `Rating::to_f64`. `Rating::stars` builds a number of stars,
    and refuses one out of range with the new
    `ValueError::StarsOutOfRange`.
  - `Rating` is not `#[non_exhaustive]`: XMP allows these three cases
    alone.
- `Xmp::label` gives the label, from `xmp:Label`, cleaned as every text
  is ([#237](https://github.com/kuolas/raw-files/issues/237)).
- `Xmp::iptc_core` gives the IPTC Photo Metadata Standard 2025.1's Core
  properties a packet holds, as an `IptcCore`, under the IPTC's names
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - Its texts: the creator's job title, the credit line, the description
    writer, the headline, the instructions, the intellectual genre, the
    job ID, the source, the sublocation, the city, the province or
    state, the country and the country code.
  - Its lists: the keywords, the creators, the scene codes and the
    subject codes. A list written as one text is a list of one.
  - Its language alternatives, each a `LanguageAlternative`: the title,
    the description, the copyright notice, the rights usage terms, and
    the two accessibility texts. A text is found by its language without
    regard to case, and `default_text` gives the `x-default` text, else
    the first. It iterates as `(language, text)` pairs, through
    `LanguageAlternativeIter`. A `&str` or a `String` converts into
    a `LanguageAlternative`, as its `x-default` text.
  - Texts are cleaned as every text is, and an empty text or item is
    left out. An item with no language takes its array's, as XML's
    `xml:lang` is inherited. A value in another form than the
    standard's costs only itself.
  - The values come from the packet alone. Nothing is merged with
    Exif's texts in `Metadata::authorship`. The docs give the Metadata
    Working Group's rule for a caller that wants one value.
  - `Xmp::with_property` reads them again, so they never disagree with
    the properties. `IptcCore` and `LanguageAlternative` have `with_…`
    methods for a caller's tests. The six of `IptcCore` that set a
    language alternative also take a text as it is:
    `with_title("A title")`.
  - No committed or downloaded sample file holds an IPTC Core value, so
    the reader is checked on packets built in the tests, in the shapes
    of a darktable sidecar and a Lightroom packet among others.
- `IptcCore::creator_contact_info` gives how to reach the creator, as a
  `CreatorContactInfo` of eight texts: the address, city, province or
  state, postal code, country, phone, email and web URL
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - It is read from the structure in any of XMP's three forms.
  - Each part is one text as recorded: the standard leaves how several
    addresses or numbers are separated to the program that shows them.
- `IptcCore::date_created` gives when the picture was created, from
  `photoshop:DateCreated`, as a `DateTime`
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - A fraction of a second gives its subseconds with its digits, and
    `Z` or `+hh:mm` its offset. A time written without one has none.
  - A truncated date, which XMP allows, gives `None`: a year, a month,
    a date alone, or a time to the minute. No measured file holds one.
- `Iim` holds every dataset of an IPTC block, the older form of what
  editors write beside XMP, in IIM 4.2's terms
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - Each dataset is an `IimDataset`: its key, which is its record number
    and its dataset number, and its bytes, as recorded.
  - `Iim` iterates and counts as `Entries` does. `dataset` gives the
    bytes of the first dataset of a key, and `datasets` those of every
    one, as keywords repeat.
  - `Iim::is_utf8` says whether dataset 1:90 declares the block's texts
    UTF-8.
  - `Iim::from_bytes` reads a block. A dataset past the end, a byte
    other than 0x1C where a dataset should start, or IIM's extended
    length, which no measured block uses, is damage and costs the
    block. NUL bytes after the last dataset are padding, and any other
    byte after them is damage too.
  - `Limits::max_iim_datasets` caps the datasets of one block, at 1,000
    by default, and `Options::iim_from_bytes` reads under other limits.
  - `Iim::with_dataset` adds a dataset, for a caller's tests.
- `IimKey` names an IIM dataset by its two numbers, and the module
  `datasets` has a constant for each dataset raw-files reads
  ([#343](https://github.com/kuolas/raw-files/issues/343)):

  ```rust
  iim.datasets(datasets::KEYWORDS)
  ```

  - There are 22 constants: 1:90, which declares the character set, and
    the 21 datasets IPTC Core is read from. Each has the name IIM 4.2
    gives the dataset, such as `datasets::KEYWORDS` for 2:25.
  - The key of any other dataset is written out:
    `IimKey { record: 2, number: 63 }`.
  - A key prints as IIM writes it, such as `2:05`.
- `Iim::iptc_core` gives the IPTC Core properties an IIM block holds,
  in the `IptcCore` that `Xmp::iptc_core` gives from a packet, each
  from the dataset IPTC 2025.1 names for it
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  - A text is read as UTF-8, and bytes that are not UTF-8 become
    U+FFFD, whether or not 1:90 declares UTF-8. It is cleaned as every
    text is.
  - The keywords, the creators and the subject codes are lists, one
    dataset for each item; of any other repeated dataset, the first
    stands.
  - The title, the description and the copyright notice are each a
    language alternative of one `x-default` text.
  - The intellectual genre is the name after the colon of 2:04, and a
    subject code the code after the first colon of 2:12, as IPTC
    2025.1 writes them: `000:Actuality` gives `Actuality`, and
    `IPTC:01002003` gives `01002003`.
  - The date created needs 2:55, `CCYYMMDD`, and 2:60, `HHMMSS` with or
    without an offset. A date in another form, such as the `CCYY-M-DD`
    some editors write, gives none.
  - The creator's contact info, the rights usage terms, the scene codes
    and the two accessibility texts have no dataset, and are never
    given.
  - Nothing is merged with XMP or Exif, and Photoshop's MD5 digest of
    the block is not checked.
- `Metadata::iim` gives the IPTC block a NEF, ARW or JPEG file embeds,
  read when the file is opened
  ([#237](https://github.com/kuolas/raw-files/issues/237)).
  `Metadata::with_iim` sets it.
  - In a NEF or ARW file, the block is IFD0's tag 0x83BB, else resource
    1028 of Photoshop's image resources in IFD0's tag 0x8649. Each is
    read as its bytes when it is of type UNDEFINED, BYTE or LONG: the
    one public file with 0x83BB writes it as LONG.
  - In a JPEG file, it is resource 1028 of the APP13 segments that
    start with `Photoshop 3.0` and a zero byte, joined in file order,
    since a long list of resources is split over several segments.
  - Where two blocks are found, as when a program appended a segment of
    its own, the first stands, as for a second Exif or XMP segment.
    Where the joined list holds none, each segment's own list is walked
    alone, so a first list without a block does not hide the second's.
  - A block or a joined list over `Limits::max_value_bytes`, damaged
    resources before the block, and a damaged block give none, and the
    file opens. A NEF's or ARW's block stays readable from IFD0's entry,
    through `CameraFile::read_value`, under a cap that holds it.
  - No committed or downloaded sample file holds a block, so the reader
    is checked on files built in the tests.
- `CameraFile::read_deciphered_value` gives a MakerNote record that its
  maker hides, deciphered, in a NEF, ARW or JPEG file
  ([#247](https://github.com/kuolas/raw-files/issues/247)).
  `CameraFile::read_value` still gives its bytes as recorded, and no
  entry is marked.
  - Sony's 0x2010, 0x900B, 0x9050, 0x9400 to 0x9406, 0x940A, 0x940C,
    0x940E and 0x9416 are deciphered by its substitution cipher, which
    has no key.
  - Nikon's ShotInfo, ColorBalance and LensData are decrypted at the
    versions that encrypt them. The key is found when the file is
    opened, through two tables measured on files or from values the
    file records in the clear. On every file measured, opening reads no
    block more for it.
  - The second table is whole. The first holds 234 of its 256 entries,
    measured on the samples of raw.pixls.us and on Nikon JPEG files of
    Wikimedia Commons
    ([#284](https://github.com/kuolas/raw-files/issues/284)). A file
    whose entry is empty is read by its own key.
  - ColorBalance is decrypted at the Z bodies' versions 0800 to 0803,
    from byte 4, and at the COOLPIX A's 0601, from byte 284: the starts
    measured on files
    ([#250](https://github.com/kuolas/raw-files/issues/250)). The one
    COOLPIX A file measured is read with the tables' key.
  - ColorBalance is decrypted at 0225 to 0228 from byte 4, where the
    files show it starts, and not from byte 284, which the published
    documentation gives
    ([#298](https://github.com/kuolas/raw-files/issues/298)).
  - Any other entry gives `None`, and so does one of Nikon's records at
    a plain version or with no version. A Nikon version whose
    encryption is not known, or a file that gives no key, gives an
    error of kind `Unsupported`, which no file gave before.
- `Lens::firmware` gives the version of the lens's firmware, a new
  `FirmwareVersion` of two numbers, such as 1 and 1 for 1.01, and
  `with_firmware` sets one
  ([#247](https://github.com/kuolas/raw-files/issues/247)).
  - A Nikon Z lens on a Nikon body gives it, from Nikon's LensData,
    decrypted. It is read only where the record's own check passes: no
    F-mount lens is recorded there, and the focal length it records
    equals Exif's, where Exif records one. A Z lens behind a
    teleconverter, which no measured file shows, may fail that check.
  - An E-mount lens on a Sony body gives it, from the enciphered record
    0x940C. It is read only where the lens number that record holds
    equals the one a second record, 0x9050 or 0x9416, names for an
    E-mount lens. Of the 144 public files with an E-mount lens, 88 give
    it, on 38 bodies. The others give none:
    - the records hold 0 or differ, as on most of the ILCE-7RM2's and on
      every ILCE-7M5's and ILCE-1M2's;
    - a body writes no second record that names a lens, as the
      ILCE-7RM4A;
    - a body writes no 0x940C, as the NEX-5.
  - The file stores the version as a 16-bit number. Its high byte is
    read as the major number and its low byte as the minor, as stored.
    No documentation says which is which, so `FirmwareVersion` has no
    text form of its own, and a caller prints it as it needs.
  - Versions order by the major number, then the minor.

  Equality and the hash of `Lens` take it in, so a file's lens is not
  equal to one built without its firmware. A test that builds one sets
  it.
- `Lens::identifier` gives the identifier the file records for its lens,
  a new `LensIdentifier`, and `with_identifier` sets one
  ([#263](https://github.com/kuolas/raw-files/issues/263)). It is what
  the lens reports to say which lens it is, as recorded. It is one of
  four kinds:
  - the eight bytes of an F-mount lens on a Nikon body;
  - a Z-mount lens's number, on a Nikon body;
  - an E-mount lens's number, on a Sony body;
  - the A-mount lens number a Sony body records, which may be an
    adapter's.

  Of the 508 public Nikon and Sony files measured, 363 give one. Most
  Nikon DSLRs record no lens model, and their files say which lens it was
  by the identifier alone.

  Equality and the hash of `Lens` take it in, so a file's lens is not
  equal to one built without its identifier. A test that builds one sets
  it.
- `Make::Sigma` names Sigma, the maker of one of the lenses the table
  of lenses holds
  ([#263](https://github.com/kuolas/raw-files/issues/263)). `Make` is now
  the maker of a camera or of a lens. `Camera::make` never gives Sigma:
  no file raw-files has read is from a Sigma camera, so it has no Make
  text.
- `Lens::make` and `Lens::model` give a lens's maker and the name its
  maker sells it under, such as `Make::Nikon` and
  `AF-S NIKKOR 50mm f/1.4G`
  ([#263](https://github.com/kuolas/raw-files/issues/263)). Most Nikon
  DSLRs record no lens model, and these name the lens from its
  identifier.
  - They come from a table of raw-files' own, by the whole identifier,
    on any body. It holds 14 lenses, 12 F-mount and 2 E-mount, each with
    a file, a statement of which lens it is, and its maker's page for
    the name; the notes on lens names list them.
  - The two are `Some` together. Each is `None` for a lens the table
    does not hold, and always for a Sony A-mount number, which several
    lenses or an adapter may report.
  - Another lens that reports a listed identifier gets the same name,
    until a file shows it and the row goes.
  - Both are computed from the identifier each time: `with_identifier`
    sets what they read, and they have no `with_…` of their own. The
    recorded LensMake and LensModel name no row.
- `Lens::display_name` gives a lens's name to show a person
  ([#263](https://github.com/kuolas/raw-files/issues/263)). It is the
  first of three:
  1. the lens's maker and name joined by a space, where the table of
     lenses has the lens, such as `Nikon AF-S NIKKOR 50mm f/1.4G`;
  2. the model the file records, such as `NIKKOR Z 24-70mm f/4 S`;
  3. a text built from the lens's range when all four values are known,
     such as `35mm f/1.8G` or `VR 70-300mm f/4.5-5.6E`. Each number is
     written by value, rounded to two decimals. An F-mount identifier's
     lens type adds `VR ` and the letter `E`, `G` or `D`. On every
     measured file that also records a model for an F-mount lens, the
     text equals it. The spelling is raw-files' own for every maker, so a
     Sony camera's fixed lens reads `10.4-37.1mm f/1.8-4.9`, not Sony's
     `F1.8-4.9`.

  It is `None` when the file gives none of the three, as for a Sony
  A-mount lens's number alone. It is a text to show, not to match on: a
  program that compares lenses uses `make`, `model` or `identifier`.
  Most Nikon DSLRs record no lens model, and their lenses now have a
  text all the same.
- `Exposure::subject_distance` gives how far away the subject was,
  from Exif's SubjectDistance, as a new `SubjectDistance`: a distance
  in meters as stored, or infinity, and `with_subject_distance` sets one
  ([#247](https://github.com/kuolas/raw-files/issues/247)).
  - Exif says infinity by a numerator of 0xFFFFFFFF, whatever the
    denominator, so the reader tests the numerator first. A numerator
    of 0, a distance the camera did not know, gives `None`, and so does
    a denominator of 0.
  - `SubjectDistance::to_meters` gives a number to sort by, infinity
    for `Infinity`.
  - No Nikon or Sony file measured records the tag, so the reader is
    checked on files built in the tests. The focus distance Nikon's
    LensData holds is not read: no documentation gives its scale.
- `CameraSettings::aps_c_capture_setting` gives Sony's APS-C capture
  setting as a new `ApsCCapture`, `Off` or `On`, and
  `with_aps_c_capture_setting` sets one
  ([#247](https://github.com/kuolas/raw-files/issues/247)). A full-frame
  body set to it records the APS-C area of its sensor.
  - It is the menu setting, not the area the picture uses:
    `CameraSettings::image_area` stays `None` for Sony. The menu's
    automatic setting has no documented value, so an `Off` may be it. A
    cropped ILCE-7S raw gives `Off`.
  - It is read from the enciphered record 0x9050, on the ILCE-7,
    ILCE-7M2, ILCE-7R, ILCE-7S and SLT-A99V alone, where the file's own
    record agrees with its Exif exposure time. No raw of those bodies
    measured gives `On`.
  - Other bodies give `None`. An APS-C body has no such setting. On the
    later full-frame bodies, no files show which place of the record
    holds it, if one does.
- `Metadata::camera_state` gives a new `CameraState`, the state the
  camera was in when it took the picture, and `with_camera_state` sets
  one ([#247](https://github.com/kuolas/raw-files/issues/247)). It holds
  what is neither the camera's identity, which `Camera` holds, nor a
  setting the photographer made, which `CameraSettings` holds.
  - `CameraState::shutter_count` gives how many times the camera had
    released its shutter, and `CameraState::mechanical_shutter_count`
    how many of those releases were its mechanical shutter's.
    `with_shutter_count` and `with_mechanical_shutter_count` set them.
  - Nikon's files give both from the MakerNote's ShutterCount and
    MechanicalShutterCount, as recorded. The first is on every DSLR and
    mirrorless body measured but the D1 family and the D100. The second
    is on the Z bodies, the D6, D780 and D850 and some Nikon 1 bodies,
    and is 0 on the Z 8 and Z 9, which have no mechanical shutter.
  - Sony's files give the count that the enciphered record 0x9050
    holds, on the 52 bodies whose files check its layout a, b or c. Each
    file's record must check itself too: its exposure time must agree
    with Exif's within a third of a stop, or the file gives no count.
    Sony counts exposures: the three pictures of a white balance or DRO
    bracket share one count. The ILCE-6700, 7CM2, 7CR and ZV-E1 count
    the mechanical shutter's releases alone, and give that count
    instead. Other bodies give none, the compacts among them.
- `CameraState::ambient_temperature` gives the temperature around the
  camera and `CameraState::camera_temperature` the camera's own, on
  Sony files, with `with_ambient_temperature` and
  `with_camera_temperature` to build them
  ([#247](https://github.com/kuolas/raw-files/issues/247)). Each is a
  whole number of degrees Celsius, which can be below zero.
  - The ambient temperature is read from the enciphered record 0x9402,
    on the 54 bodies whose files check it. The record's own focus mode
    must agree with the one the file records in the clear. A 0 is no
    reading, and gives `None`.
  - The camera's temperature is read from the enciphered record
    0x9403, on the ILCE-7M2 alone. No file can check it, and only that
    body's files show how it behaves.
  - Each record must start with the byte its body's measured files
    write, which stands in for the firmware.
- `CameraState::battery_level` gives the battery's level on ILCE-7M2
  files, and `with_battery_level` sets one
  ([#247](https://github.com/kuolas/raw-files/issues/247)). It is the
  number the enciphered record 0x9406 holds, as stored. It behaves as
  a percentage, but reaches 108 on the files measured, so it is not
  cut at 100. Other bodies give `None`: no file can check the value,
  and only the ILCE-7M2's files show how it behaves.
- `CameraState::roll`, `CameraState::pitch` and `CameraState::yaw`
  give how the camera was held, on Nikon files, with `with_roll`,
  `with_pitch` and `with_yaw` to build them
  ([#247](https://github.com/kuolas/raw-files/issues/247)). Each is an
  angle in degrees, from 0 up to 360, as a `Rational`: the 32-bit
  number the file stores, over 65,536.
  - They are read from the encrypted ShotInfo, on the D7200, the Z 9
    and the Z 30. These are the bodies whose files single out the
    record's place: a picture taken with the camera turned a quarter
    turn records a roll near 90 or 270 there, as its orientation says.
  - Turning the picture counterclockwise by the roll sets it upright.
    A camera held almost level records a roll near 0 or near 360, so a
    caller folds the number before it levels a picture.
  - Only the roll is checked. The pitch and the yaw are read beside
    it, and the D7200 records neither.
  - Opening a file reads no more for them: on every file measured, the
    bytes lie in blocks that opening had already read.
- `CameraState::sequence_number` gives a picture's place in its burst
  or bracket, 1 for the first frame, and `with_sequence_number` sets
  one ([#247](https://github.com/kuolas/raw-files/issues/247)). A
  picture taken alone gives `None`.
  - A Sony file gives its plain MakerNote tag SequenceNumber (0xB04A),
    in which 84 of the 108 Sony bodies measured record a number. It
    numbers the frames of a bracket too.
  - A Nikon file gives the burst's shot number from the plain MakerNote
    record 0x0056, which the recent Z bodies write: the Z 8, Z 9, Z f,
    Z5II, Z6III and Z50II among the files measured. The record is read
    only at the 16 bytes every measured file holds.
- `CameraState::shots_since_power_up` gives how many shots the camera
  had taken since it was switched on, on ILCE-7M2 files, and
  `with_shots_since_power_up` sets one
  ([#247](https://github.com/kuolas/raw-files/issues/247)). It is the
  number the enciphered record 0x9400 holds. Other bodies give `None`:
  no file can check the value, and only the ILCE-7M2's files show how
  it behaves.
- `Metadata::menu_settings` gives the settings of the camera's menus,
  its custom settings among them, as a list, `MenuSettings`, and
  `with_menu_settings` sets one
  ([#247](https://github.com/kuolas/raw-files/issues/247)).
  - Each `MenuSetting` gives the number the file records, an `i64`
    that holds a signed field below zero, and, where Nikon's guides
    give one, that number's name, such as `OFF`.
    `MenuSetting::origin` gives the place the number comes from, a
    `MenuSettingOrigin`: `SettingsRecord` for 0x004E, `MenuBlock` for a
    Z body's menu block
    ([#282](https://github.com/kuolas/raw-files/issues/282)).
  - The two places count their codes apart, and within 0x004E, codes
    differ by body. So two numbers compare where they have one origin
    and come from one body, and other settings compare by the name.
  - A `MenuItem` names the setting in the words of Nikon's guides, the
    Z 9's first. `MenuItem::menu` and `MenuItem::under` say where it
    sits, a custom setting first under its group: Number of shots is in
    both Auto bracketing and Self-timer.
  - The list iterates, counts and gives a setting by its item, as
    `Xmp` and `Iim` do.
  - It is read from the plain MakerNote record 0x004E, which the D6,
    D7500, D780 and D850 and the Z 5, Z 6, Z 6II, Z 7, Z 7II, Z 30,
    Z 50 and Z fc write: 144 settings, each named in the notes on menu
    settings. Where the documentation gives a list per group of bodies,
    a value is named for the body the Model names.
  - A setting the record holds twice with two values is left out: the
    D780 gives no Output data depth.
  - The notes name each coded value one by one, or say why it has no
    name. A setting whose value is a plain count, such as Maximum shots
    per burst, has none. Roles included, 996 codes of 0x004E and 299 of
    the menu blocks have a name. Among them are the sensitivities, the
    minimum shutter speeds and the bracketing programs and increments.
    The increments, and a menu block's bracketing programs, are named
    only in AE or flash bracketing
    ([#273](https://github.com/kuolas/raw-files/issues/273)).
  - It is also read from the menu block of the encrypted ShotInfo of
    the Z 9 at firmware 01.00 and 05.30, and of the Z 8 and the Z6III at
    01.00: 74 to 96 settings, among them Diffraction compensation and
    the playback buttons' roles. The block is read only at those
    firmware texts, at the block's measured length, and where its
    copies of the image area, auto ISO and time zone agree with the
    file's plain values; a later firmware may move its settings. A file
    whose block passes takes its list from the block alone.
  - Interval and Intervals×shots/interval, each held in two or three
    numbers, are not read.
- `CameraSettings::diffraction_compensation` says whether Nikon's
  diffraction compensation was on, as an `Option<bool>`, and
  `with_diffraction_compensation` sets it
  ([#247](https://github.com/kuolas/raw-files/issues/247)). The camera
  set to it reduces the softening that diffraction brings at small
  apertures.
  - It is read from the same byte of the menu block as the list's
    Diffraction compensation, so the two agree: on the Z 9 at firmware
    01.00 and 05.30, and the Z 8 and the Z6III at 01.00, where the
    block passes its checks. Every measured file whose block is read
    gives `Some(true)`.
  - No plain tag records it, nor 0x004E. A file whose block is not
    read gives `None`, never `Some(false)`: one of another firmware, or
    whose block fails its checks; the D6, whose record of it no check of
    files supports yet; and the other Z bodies.
- TIFF pictures open, as `Format::Tiff`: the uncompressed pictures some
  cameras write in place of a JPEG, and editors' exports
  ([#302](https://github.com/kuolas/raw-files/issues/302),
  [#303](https://github.com/kuolas/raw-files/issues/303),
  [#314](https://github.com/kuolas/raw-files/issues/314)). The Exif
  standard calls a camera's an uncompressed file.
  - A file is one when its first directory holds the picture itself,
    and nothing in it describes raw data. Any maker's file opens.
  - The picture is grayscale, RGB, YCbCr or CMYK, with up to four
    samples beyond the colors', such as an alpha channel, all of 8, 16
    or 32 bits. It is compressed or not, in strips, or in tiles unless
    it is grayscale. So an editor's export of these shapes opens as
    TIFF under a Nikon or a Sony Make, not as a NEF or an ARW
    ([#303](https://github.com/kuolas/raw-files/issues/303),
    [#314](https://github.com/kuolas/raw-files/issues/314)).
  - Its metadata is read as a JPEG's: the standard tags and, from a
    Nikon or a Sony camera, the MakerNote. The image size is the
    picture's, and there is no raw size.
  - Its previews are its picture and its thumbnail, as the pixels the
    file stores (`PreviewFormat::Rgb8`), and the JPEGs it holds, such as
    the small one in a Nikon MakerNote. A picture stored as one JPEG
    stream is a JPEG preview. A picture whose pixels are not three 8-bit
    RGB samples, compressed in another way, in tiles, in planes of one
    sample each, or in strips that do not follow one another, is no
    preview, and the file still opens. Such a file may have no preview
    at all.
  - A bilevel, palette or CIE L\*a\*b\* TIFF is no TIFF picture, nor one
    of five or more samples beyond its colors'. It is refused as
    before. Under a Nikon or a Sony Make it is still taken for a NEF or
    an ARW when its first directory is in strips, and refused when it
    is in tiles.
- `PreviewFormat::Rgb8` is a preview of pixels, as the file stores them,
  where every preview was a JPEG stream
  ([#302](https://github.com/kuolas/raw-files/issues/302)):
  - its bytes are rows from the top, each pixel its red, green and blue
    bytes, with no padding, so its byte length is its width times its
    height times 3;
  - its size is the one its directory gives, which that length bears
    out;
  - `Preview::byte_range` gives where the pixels lie in the file, as it
    does for a JPEG. raw-files neither builds nor converts any bytes.

  A TIFF picture's picture and thumbnail are such previews, and so is
  the small thumbnail of most NEF files (under Changed). A program
  that saves a preview to a file encodes the pixels first, with an
  image library: the `image` crate's `RgbImage::from_raw` takes them as
  they are.
- `Focus::turned_by`, `FocusPoints::turned_by` and
  `PlacedFocusLayout::turned_by` turn a focus with an `Orientation`, as
  a viewer turns a preview upright
  ([#354](https://github.com/kuolas/raw-files/issues/354)). A viewer
  wrote this for itself before:
  - the frame, each center and each area turn, and nothing else
    changes;
  - nothing is rounded, so turning adds no error to that of
    `scaled_to`, and an orientation then its inverse give the focus
    back.
- `Focus::top_left`, `FocusPoint::top_left` and
  `FocusLayoutPoint::top_left` give the top-left corner of a focus area,
  where a viewer starts to draw it
  ([#354](https://github.com/kuolas/raw-files/issues/354)). It is
  `x - w / 2` and `y - h / 2` in whole numbers, so an odd side's half
  pixel goes toward the center, as `Focus`'s docs have said.
- `MenuItem::path` gives a menu setting's whole path: its menu's name,
  the items above it, then its name
  ([#354](https://github.com/kuolas/raw-files/issues/354)). Two
  settings may share a name, but no two share a path, so a list of
  settings names each one apart:

  ```rust
  // Photo shooting menu > Auto bracketing > Number of shots
  println!("{}", item.path().join(" > "));
  ```

  A caller built it before from `menu`, `under` and `name`. `Menu::name`
  is now a `const fn`.
- `Rational::display_exposure_time`, `SignedRational::display_ev` and
  `Rational::display_ev` print an exposure time and a number of EV as a
  person reads them, through `ExposureTimeDisplay` and `EvDisplay`
  ([#354](https://github.com/kuolas/raw-files/issues/354),
  [#358](https://github.com/kuolas/raw-files/issues/358)). A fraction
  still prints as the file stores it:

  ```rust
  println!("{}", exposure_time.display_exposure_time()); // 10/3200: 1/320 s
  println!("{}", exposure_bias.display_ev()); // -4/6: -0.7 EV
  ```

  The forms:
  - a time shorter than a second is `1/N s`, N to a tenth under 10;
  - a longer one is its seconds to a tenth, such as `8 s`;
  - a number of EV is its sign and the number to a tenth, such as
    `+0.3 EV`, and zero is `0 EV`, with no sign;
  - a number of EV in an unsigned fraction has no sign, such as `3 EV`.

  `Exposure::exposure_bias`, `CameraSettings::exposure_fine_tune` and
  `Flash::compensation` give a signed number of EV, and
  `Hdr::exposure_differential` and `AutoHdr::exposure_difference` an
  unsigned one. A caller wrote these forms for itself before.

### Changed

- **Breaking:** raw-files is now licensed under the GNU General Public
  License, version 3 or any later version (GPL-3.0-or-later), instead of
  MIT OR Apache-2.0. A program that uses raw-files and is distributed
  must now meet the GPL's terms, which include giving its source under
  the same license; a program under GPL-2.0-only cannot use it.
  Releases up to 0.10.0 keep MIT OR Apache-2.0. Most of the readers
  whose documentation and source raw-files studied for facts are under
  the GPL or the LGPL, and GPL-3.0 is a license all of them can meet.
- **Breaking:** `RawFile` is now `CameraFile`. The handle opens JPEG
  files too, for which `Format::is_raw` is false, and the docs already
  called it an open camera file. Rename the type wherever it is
  imported or written, such as `RawFile<File>` in a field. No method's
  name or arguments changed, and `Debug` writes the new name:

  ```rust
  // 0.10.0
  use raw_files::RawFile;
  let file = RawFile::open("photo.nef")?;

  // 0.11.0
  use raw_files::CameraFile;
  let file = CameraFile::open("photo.nef")?;
  ```

  A file opens and reads as before
  ([#107](https://github.com/kuolas/raw-files/issues/107)).
- **Breaking:** `CameraFile::read_value`, `read_preview` and
  `read_preview_into` take `&self`, no longer `&mut self`, so a program
  reads a value or a preview while it goes through `entries()` or
  `previews()`, with no copy of the list:

  ```rust
  let file = CameraFile::open("photo.nef")?;
  for entry in file.entries() {
      let value = file.read_value(entry)?;
  }
  ```

  Remove the `mut` on the handle that the compiler now reports as
  unused, and any copy such as `file.previews().to_vec()` made only to
  read. The reader sits behind a lock inside the handle, so threads
  that share a handle read in turn, and the handle is `Sync` when its
  reader is `Send`: a handle over a reader that is `Sync` and not
  `Send` is no longer `Sync`
  ([#89](https://github.com/kuolas/raw-files/issues/89)).
- **Breaking:** `Entries::skipped` is now `Entries::skipped_entries`,
  beside the new `skipped_directories`
  ([#92](https://github.com/kuolas/raw-files/issues/92)). It still
  counts the entries left out of one directory. Rename the call:

  ```rust
  // 0.10.0
  let left_out = entries.skipped(Directory::MakerNote);
  // 0.11.0
  let left_out = entries.skipped_entries(Directory::MakerNote);
  ```
- **Breaking:** each link the walk does not follow now counts toward
  `Limits::max_ifds`, as a directory it reads does, so the list of
  directories left out stays as bounded as the directories read
  ([#92](https://github.com/kuolas/raw-files/issues/92)). These were free
  before, and each now counts once per position it leads to:
  - a link into the TIFF header;
  - a link past the largest offset, or a SubIFDs value that cannot be
    read, once per directory and tag;
  - a SubIFD of a directory at the depth cap.

  A file whose directories and dead links together pass the cap now
  fails with `LimitExceeded`, where it opened before. No camera file
  comes near: the most measured in one file is 9, under the default 256.
- **Breaking:** the AF-area mode is now a camera setting,
  `CameraSettings::focus_area_mode`; `FocusPoints::area_mode` and
  `FocusPoints::with_area_mode` are removed
  ([#214](https://github.com/kuolas/raw-files/issues/214)). The mode is
  how the camera was set, not a part of the points:
  - it is given whether or not the file gives focus points, and under
    manual focus too, where a viewfinder shot of a body without a table,
    a manual-focus shot and a point that cannot be placed gave none
    before;
  - `FocusAreaMode` keeps its path, `raw_files::FocusAreaMode`, and
    gains `Zone`, named "Zone": an area the photographer placed, in
    which the camera chose.

  Read the mode from the settings, and build it there in a test:

  ```rust
  // 0.10.0
  let mode = metadata.focus_points().and_then(|points| points.area_mode());
  // 0.11.0
  let mode = metadata.camera_settings().focus_area_mode();
  ```
- **Breaking:** `FineTune`, the white balance's shift, is now
  `WhiteBalanceFineTune`
  ([#214](https://github.com/kuolas/raw-files/issues/214)). The crate
  now gives two more fine-tunings, `AfFineTune` and
  `CameraSettings::exposure_fine_tune`, so the name says which one it
  is. Rename the type wherever it is imported or written. Its methods
  keep their names, and so do `WhiteBalance::fine_tune` and
  `with_fine_tune`:

  ```rust
  // 0.10.0
  let shift = FineTune::new(amber_blue, green_magenta);
  // 0.11.0
  let shift = WhiteBalanceFineTune::new(amber_blue, green_magenta);
  ```
- **Breaking:** a `Flash` is built with `Flash::fired()` or
  `Flash::not_fired()`, no longer `Flash::new(bool)`, and whether it
  fired is `Flash::has_fired`, no longer `Flash::fired`
  ([#214](https://github.com/kuolas/raw-files/issues/214)). The call
  says what it builds, as `Stabilization::on()` does:

  ```rust
  // 0.10.0
  let flash = Flash::new(true).with_mode(FlashMode::Fill);
  assert!(flash.fired());
  // 0.11.0
  let flash = Flash::fired().with_mode(FlashMode::Fill);
  assert!(flash.has_fired());
  ```
- **Breaking:** `Format::from_extension` returns `Some(Format::Tiff)`
  for `tif` and `tiff` where it returned `None`, and `Format::all`
  lists `Format::Tiff`
  ([#302](https://github.com/kuolas/raw-files/issues/302)). A program
  that took every file whose extension `from_extension` knows for a raw
  file now takes TIFF files too. It should ask `Format::is_raw` as
  well.
- **Breaking:** opening a TIFF picture succeeds, as `Format::Tiff`
  ([#301](https://github.com/kuolas/raw-files/issues/301),
  [#302](https://github.com/kuolas/raw-files/issues/302),
  [#303](https://github.com/kuolas/raw-files/issues/303),
  [#314](https://github.com/kuolas/raw-files/issues/314)). 0.10.0
  refused one with the `UnknownFormat` error. Under a Nikon or a Sony
  Make it opened one as a NEF or an ARW, with `Format::is_raw` true,
  and gave its picture as the raw size, or no size at all. A NEF or an
  ARW is now told from a picture by what its directories describe, not
  by the Make alone. A program that took every file that opens for a
  raw file should ask `Format::is_raw`. A TIFF file whose first
  directory is in tiles and that is no picture is now refused with
  `UnknownFormat` under a Nikon or a Sony Make too, where 0.10.0 opened
  it as a NEF or an ARW.
- **Breaking:** `PreviewFormat::mime_type` and `PreviewFormat::extension`
  return `Option<&'static str>`, `None` for pixels, which are no file of
  their own ([#302](https://github.com/kuolas/raw-files/issues/302)).
  A JPEG stream still gives `image/jpeg` and `jpg`. Not every preview is
  a JPEG stream any more: a TIFF picture's largest preview is its
  pixels, so a program that saved the largest preview as a `.jpg` asks
  `Preview::format` first. A program that saved every preview under its
  extension saves only those that have one, and hands pixels to an image
  library:

  ```rust
  // 0.10.0
  let name = format!("preview.{}", preview.format().extension());
  // 0.11.0
  if let Some(extension) = preview.format().extension() {
      let name = format!("preview.{extension}");
  }
  ```
- **Breaking:** the thumbnail most NEF files keep in IFD0, uncompressed,
  is now a preview of pixels, `PreviewFormat::Rgb8`
  ([#302](https://github.com/kuolas/raw-files/issues/302)). So is a
  JPEG's Exif thumbnail when it is stored uncompressed. 236 of the
  277 NEF files of raw.pixls.us keep one, 160 by 120 pixels on every
  body but Nikon's film scanners. Such a NEF lists one more preview, of
  160 by 120, so `CameraFile::preview_at_least` with a box of up to 160
  by 120 gives pixels where it gave a JPEG. A program that saves that
  preview as a JPEG asks `Preview::format` first. A NEF's largest
  preview is still its largest JPEG. A NEF that holds no JPEG, such as
  a D1's, now has one preview, its thumbnail, where it had none.
- **Breaking:** `Value::bytes` is now `Value::as_bytes`, and
  `Value::text` is now `Value::to_text`, which returns
  `Option<Cow<'_, str>>` where it returned `Option<String>`
  ([#343](https://github.com/kuolas/raw-files/issues/343)). The names
  follow the Rust API Guidelines: `as_` for a view that costs nothing,
  `to_` for a conversion that costs something. The bytes and the text
  are the same as before. A text that is already UTF-8 is now borrowed
  from the value, not copied, so the value must outlive it:

  ```rust
  // 0.10.0
  let text = file.read_value(&entry)?.text();
  // 0.11.0
  let value = file.read_value(&entry)?;
  let text = value.to_text();
  ```

  Code that needs a `String` calls `into_owned`:

  ```rust
  // 0.11.0
  let text: Option<String> = value.to_text().map(|text| text.into_owned());
  ```

  Code that only compares the text still writes `as_deref`, as in
  `value.to_text().as_deref() == Some("SONY")`.
- **Breaking:** the getters of `Limits`, such as `Limits::max_ifds`, take
  `&self` again, where 0.10.0 made them take `self`
  ([#343](https://github.com/kuolas/raw-files/issues/343)). The getters
  of the other structs take `&self`, and `Limits` now follows them. It is
  still `Copy`. A method call, `limits.max_ifds()`, compiles as before.
  Only a getter named by its path changes, back to the form 0.9.0 had:

  ```rust
  // 0.10.0
  let caps: Vec<u32> = all_limits.iter().copied().map(Limits::max_ifds).collect();
  // 0.11.0
  let caps: Vec<u32> = all_limits.iter().map(Limits::max_ifds).collect();
  ```
- Every public function with no effect but its result is now
  `#[must_use]`, as the standard library marks its own
  ([#343](https://github.com/kuolas/raw-files/issues/343)). Getters,
  constructors and conversions are such functions. A call that drops the
  result, such as `preview.size();` alone on a line, gives the
  `unused_must_use` warning. A build that denies warnings stops at it
  until the result is used or the call is removed.
- `Limits::default()` lets one preview take 256 MiB, where it let one
  take 128 MiB
  ([#302](https://github.com/kuolas/raw-files/issues/302)). A TIFF
  picture's picture is a preview of pixels, and a 45.7 megapixel
  camera's, such as the Nikon D850's or Z 7's, is 136,323,072 bytes.
  A preview of up to 256 MiB, which failed to read, now reads. A
  program that kept the old bound on what `CameraFile::read_preview`
  allocates sets it again:

  ```rust
  let limits = Limits::default().with_max_preview_bytes(128 * 1024 * 1024);
  ```
- A tag that raw-files reads only at an exact count is now skipped,
  unread, when it holds another count
  ([#109](https://github.com/kuolas/raw-files/issues/109)). A tag of
  another type was already skipped before its value was read. These
  tags were read whole and then counted: Nikon's CropArea, ISO, Lens,
  WorldTime and CropHiSpeed, and a DNG default crop. A hostile file now
  costs less reading. A source that fails at such a value no longer
  makes opening the file fail.
- A BitsPerSample of more than four values, in an IFD of a NEF, ARW,
  TIFF or JPEG file, is no longer read when raw-files asks whether the
  IFD holds raw data
  ([#305](https://github.com/kuolas/raw-files/issues/305)). Raw data
  has at most four samples to a pixel, and several steps ask every IFD
  each time a file opens. A file of 1 MB with 255 IFDs sharing one
  BitsPerSample of 1 MiB took 1,276 reads of 1.34 GB to open, and now
  takes one. What such an IFD holds is unknown, as for a BitsPerSample
  that cannot be read: it gives no preview and no raw size, and it no
  longer keeps a file from being taken for a TIFF picture.
- A JPEG preview stored as the one strip of an IFD is now read only
  from a StripOffsets and a StripByteCounts of one SHORT or LONG each
  ([#305](https://github.com/kuolas/raw-files/issues/305)). A list of
  another count or type is not read. A source that fails at one no
  longer makes opening the file fail.
- The lists of strips that previews of pixels read while one file
  opens now add up to at most the file's length
  ([#312](https://github.com/kuolas/raw-files/issues/312)). A list
  longer than 4,096 bytes, the longest read the reader caches, was read
  again for each IFD that named it. Past the bound a list is not read,
  and its IFD gives no preview of pixels. A file of 2.1 MB with 255 IFDs
  sharing two lists of 1 MiB took 511 reads of 535 MB to open, and now
  takes 3 reads of 2.2 MB.
- A JPEG-compressed image's one strip is no longer a preview when its
  IFD holds JPEGTables
  ([#303](https://github.com/kuolas/raw-files/issues/303)). The strip
  then leaves its tables out, as TIFF Technical Note 2 allows, and no
  decoder reads it alone, so the preview it gave could not be shown. An
  editor may compress a TIFF picture so. No file measured holds
  JPEGTables.
- Nine standard tags of one number are now read only as one SHORT or
  LONG, or one IFD for a pointer
  ([#158](https://github.com/kuolas/raw-files/issues/158)). Each was
  read by its first value, whatever its count. A tag of another count
  or type is no longer read:
  - an Exif, GPS or Interoperability IFD tag: its directory is not
    read, and `Entries::skipped_directories` lists the link, with no
    offset, counted toward `Limits::max_ifds` as every link it lists;
  - JPEGInterchangeFormat or JPEGInterchangeFormatLength: the directory
    gives no preview through them;
  - PhotometricInterpretation or NewSubfileType: unless another tag
    says the directory holds raw data, what it holds is unknown, so it
    gives no preview and no raw size, as a directory whose tags cannot
    be read;
  - Compression: the directory gives no preview from its strip;
  - IFD0's Orientation: the previews and the metadata take
    `Orientation::NoTransforms`, as for a missing tag.

  No file measured writes one of the nine at another count, so none
  changes.
- `Entry::name` now gives "SubIFDs" for tag 0x014A in IFD0, the IFDs
  chained after it and the SubIFDs
  ([#90](https://github.com/kuolas/raw-files/issues/90)). The name comes
  from Adobe's *PageMaker 6.0 TIFF Technical Notes* (1995), read for it
  as the other documents were: no other reader's tables were used. The
  same notes define field type 13, which `FieldType::Ifd` still shows
  as "IFD".
- A JPEG's previews now take only the large thumbnails of its
  Multi-Picture Format (MPF) list, the first of each class
  ([#53](https://github.com/kuolas/raw-files/issues/53)). Every other
  image the list holds was a preview before:
  - a gain map, so that `CameraFile::preview_at_least` could give a
    phone's gain map in place of the picture;
  - a frame of a panorama, of a stereo pair or of a set of views;
  - an original kept from before an edit, which could be the largest
    preview;
  - an image of undefined type, and a second large thumbnail of a
    class.

  A list costs at most five images to check, where a hostile one cost
  4,091. No camera JPEG measured lists another image, so none changes.
- `Camera::model` now names four more Nikon bodies: the D300S, D3200,
  D3300 and D7100
  ([#214](https://github.com/kuolas/raw-files/issues/214)). Public files
  show each one's Model text, and Nikon's manual gives its name. Their
  files now show as "Nikon D300S" and so on through
  `Camera::display_name`, where they showed the recorded text, such as
  "NIKON D300S", before.
- `CameraSettings::image_area` now gives the body's sensor format where
  a Nikon file records its crop as "off", or records no crop
  ([#214](https://github.com/kuolas/raw-files/issues/214)). It does so
  for the bodies raw-files' table holds: full frame on the D600, APS-C
  on the D300S, D3200, D3300 and D7100. The format
  comes from Nikon's manual for each body, as the notes on camera names
  record. Such a file gave `None` before, so a caller that took `None`
  for an older body now gets a value, and cannot tell it from one the
  file recorded. A crop the file names still comes first, such as the
  D600's DX crop, and a Sony file still gives `None`. So does a file
  whose MakerNote holds no crop and an entry too damaged to read, and
  one that records "off" beside a cropped size smaller than the
  original.
- `CameraSettings::raw_image_size` now gives `Large` for a Nikon raw
  file that records no raw size, when the body offers only one
  ([#214](https://github.com/kuolas/raw-files/issues/214)). raw-files'
  table says so of the D600, D300S, D3200, D3300 and D7100. Such a file
  gave `None` before. `Large` then also means a body that offers no
  other size, and a caller cannot tell it from a size the file
  recorded. A JPEG still gives `None`, since it holds no raw data, and
  so do a TIFF image a Nikon body writes and a file whose MakerNote holds
  an entry too damaged to read.
- `CameraSettings::shutter` now gives the shutter a Sony body used
  ([#247](https://github.com/kuolas/raw-files/issues/247)). Sony
  records it only in the enciphered record 0x9050, which is read on the
  52 bodies whose files check its layout a, b or c, where the file's
  own record checks its exposure time against Exif's. Such a file gave
  `None` before.
  - Three zero words in the record give `Electronic`, whatever the
    electronic front curtain setting.
  - Any other words give `ElectronicFrontCurtain` where the setting is
    on and `Mechanical` where it is off. Where the enciphered 0x9400
    holds a shutter type that ExifTool's documentation names, it says
    mechanical with the setting off, and never with it on, on every
    file measured.
  - Older bodies that record no setting, such as the NEX-7, give `None`
    for such a release. So do the ILCE-6700, 7CM2, 7CR and ZV-E1, whose
    record holds no such words, and the bodies whose files check no
    layout of the record, such as the compacts and the ILCE-9M3.
- `North` is no longer `#[non_exhaustive]`: Exif defines exactly two
  references for a direction, true north and magnetic north, as it
  defines exactly eight orientations. A match on it needs no wildcard
  arm, and a wildcard arm written for 0.10.0 is now unreachable, which
  the compiler warns of. A program built with warnings denied removes
  the arm.
- The `Debug` form of `CameraFile` shows the limits the file is read under
  ([#343](https://github.com/kuolas/raw-files/issues/343)).
- The `Debug` form of `DateTime` names its digits `subsecond_digits`, as
  the getter is named
  ([#343](https://github.com/kuolas/raw-files/issues/343)). It wrote
  `subsec_digits`.

### Fixed

- A tag that raw-files reads by its first value is now read from that
  value alone when the file gives it many
  ([#114](https://github.com/kuolas/raw-files/issues/114),
  [#109](https://github.com/kuolas/raw-files/issues/109)). Such tags
  are the three tags of the ISO, the exposure time, the f-number, the
  focal length, the exposure bias, and the width and height of the raw
  size.
  One longer than the cap on one value (`Limits::max_value_bytes`) was
  refused, taking its value with it. A shorter one was copied whole to
  use its first value.
- A Nikon MakerNote's small preview is found only when the pointer to
  it, its offset and its length are each one LONG
  ([#110](https://github.com/kuolas/raw-files/issues/110)). That is how
  Nikon writes them. Each was read as the first value of any SHORT,
  LONG or IFD entry. So a pointer written as two SHORTs was read as its
  first SHORT. Every other value of a MakerNote already had its type
  and count checked.

## [0.10.0] - 2026-11-11

The tenth release makes the API consistent before full metadata is
built on it. A function that refuses its arguments now says which rule
they broke, in a `ValueError`. Every setter is a `with_…` method.
`Entries` gives its lists as slices, as `RawFile::previews` does. A
fraction of the raw view is a `Rational`, as a fraction of the metadata
is. `Camera::display_name` gives a camera's name to show, and
`Orientation`, `PreviewFormat` and `ErrorKind` each gain a name.

Nine entries under Changed are marked **Breaking**. Eight change
0.9.0's signatures, and each says what a caller does:

- The functions that refuse their arguments return
  `Result<_, ValueError>`, not `Option`; `.ok()` gives the `Option`
  back.
- `Value::Rational` and `Value::SRational` hold `Rational` and
  `SignedRational`, not pairs; code that matches them names the fields.
- `Options::limits(limits)` is `Options::with_limits(limits)`.
- `FocusPoints::primary` gives `Option<FocusPoint>`, not a reference.
- `FieldType::code` is `FieldType::to_code`.
- `Latitude::to_degrees` and `Longitude::to_degrees` are
  `to_decimal_degrees`.
- `Entries::directories` and `Entries::in_directory` return slices, not
  iterators.
- `Limits` is `Copy`, and its getters take `self`.

The ninth marked entry says that `Limits::max_value_bytes` now bounds
every value raw-files reads. Only a caller who changes the cap sees it.
The [API docs of 0.10.0](https://docs.rs/raw-files/0.10.0/raw_files/) hold
the rules of each item named below.

### Added

- `Camera::display_name` gives a camera's name to show a person, for
  every file that records a Model. It is the maker's name and the
  body's, such as `Nikon Z6III`, where raw-files has both. For any
  other body it is the Model as the file records it, such as
  `NIKON D7200`. `Camera::model` is unchanged: `None` for a body the
  table of names does not hold
  ([#104](https://github.com/kuolas/raw-files/issues/104)).
- `ValueError` is the error of a function that refuses its arguments.
  It has one variant per rule, such as `ValueError::CenterOffFrame`,
  and its `Display` text says the rule
  ([#105](https://github.com/kuolas/raw-files/issues/105)).
- `Options::limits()` reads back the limits that files are opened
  under: `Limits::default()` until `Options::with_limits` sets others
  ([#107](https://github.com/kuolas/raw-files/issues/107)).
- `Orientation`, `PreviewFormat` and `ErrorKind` each have a `name`,
  which `Display` writes. Fourteen other enums of the crate, such as
  `Format` and `Make`, already do. Their docs sent a caller to `Debug`
  before ([#107](https://github.com/kuolas/raw-files/issues/107)):
  - An orientation says what a viewer does to the stored pixels, such
    as `Rotate 90 degrees clockwise`, for an information panel.
  - A preview's encoding is `JPEG`, as `Format::Jpeg`'s name is.
  - An error's category is lowercase with no final period, such as
    `malformed file`, so that it reads in front of an error's own
    text: `malformed file: bad tag at byte 12`. An error's own text
    still does not name its category.
- `Size::area` gives how many pixels a size has, as a `u64` that
  cannot overflow. `Size`'s docs already told a caller to compare areas
  to tell which of two pictures is larger, since sizes order by width
  first ([#150](https://github.com/kuolas/raw-files/issues/150)).

### Changed

- **Breaking:** every function that refuses its arguments returns
  `Result<_, ValueError>` where it returned `Option`. A refusal now
  says which rule it broke. The functions are `Rational::new`,
  `SignedRational::new`, `DateTime::new`, `DateTime::with_subseconds`,
  `DateTime::with_offset_minutes`, `Latitude::north` and `south`,
  `Longitude::east` and `west`, `Altitude::above` and `below`,
  `Direction::new`, `Focus::new`, `Focus::with_size`,
  `Focus::scaled_to`, `FocusPoints::new`, `FocusPoints::with_point`,
  `FocusPoints::with_primary_index`, `FocusPoints::scaled_to` and
  `FocusLayout::new`. A test that builds values with `?` returns a
  `Result` in place of an `Option`:

  ```rust
  // 0.9.0
  fn focus(frame: Size, center: Point, area: Size) -> Option<Focus> {
      Focus::new(frame, center, FocusOrigin::Recorded)?.with_size(area)
  }
  assert_eq!(Rational::new(1, 0), None);

  // 0.10.0
  fn focus(frame: Size, center: Point, area: Size) -> Result<Focus, ValueError> {
      Focus::new(frame, center, FocusOrigin::Recorded)?.with_size(area)
  }
  assert_eq!(Rational::new(1, 0), Err(ValueError::ZeroDenominator));
  ```

  Code that wants the old `Option` calls `.ok()`. When several rules
  are broken, the first in the order the function's docs list is
  returned. Lookups and getters, such as `Format::from_extension` and
  `FocusLayout::point`, still return `Option`. What the readers give
  for a file is unchanged
  ([#105](https://github.com/kuolas/raw-files/issues/105)).
- **Breaking:** `Value::Rational` holds a `Vec<Rational>` and
  `Value::SRational` a `Vec<SignedRational>`, where they held pairs of
  numbers. A fraction of the raw view now has the type a fraction of
  the metadata has, with `Display`, `reduced` and `to_f64`. Code that
  read a pair names the fields, or lets the fraction print itself:

  ```rust
  // 0.9.0
  let shown: Vec<String> = match &value {
      Value::Rational(pairs) => pairs.iter().map(|(n, d)| format!("{n}/{d}")).collect(),
      _ => Vec::new(),
  };

  // 0.10.0
  let shown: Vec<String> = match &value {
      Value::Rational(fractions) => fractions.iter().map(Rational::to_string).collect(),
      _ => Vec::new(),
  };
  ```

  Each fraction is still as the file records it: a zero denominator is
  kept, and each sign stays on the number that carries it. The bytes
  read are unchanged. So are the values of `Metadata`, which never hold
  a zero denominator. Only `{:?}` of a value changes, writing each
  fraction's fields
  ([#102](https://github.com/kuolas/raw-files/issues/102)).
- **Breaking:** `Limits::max_value_bytes` now bounds the values
  raw-files reads for itself, for the metadata and the previews, as
  well as those `RawFile::read_value` reads. Before, those values had a
  fixed cap of their own, 1 MiB, the default of `max_value_bytes`. Only
  a caller who changes the cap sees a difference:
  - `Limits::unlimited()` now lifts the cap on every value.
  - Under a lowered cap, a longer value of the metadata is `None`, and
    a preview or a directory located by one is left out. A RAW file, or
    any TIFF file but a DNG, whose Make is longer than the cap fails to
    open with `LimitExceeded`. A JPEG file still opens, without what its
    MakerNote gives
    ([#113](https://github.com/kuolas/raw-files/issues/113)).
- **Breaking:** `Options::limits(limits)` is now
  `Options::with_limits(limits)`. Every setter of the crate is now a
  `with_…` method, and `Options::limits()` reads the limits back:

  ```rust
  // 0.9.0
  let options = Options::new().limits(Limits::unlimited());

  // 0.10.0
  let options = Options::new().with_limits(Limits::unlimited());
  ```

  A file opened with the same limits is read as before
  ([#107](https://github.com/kuolas/raw-files/issues/107)).
- **Breaking:** `FocusPoints::primary` returns `Option<FocusPoint>`
  where it returned `Option<&FocusPoint>`. This breaks code that
  compares it with a reference or passes it to a function taking one.
  Every lookup of a `Copy` value now gives it by value, as
  `Metadata::focus` does:

  ```rust
  // 0.9.0
  assert_eq!(points.primary(), points.points().first());
  let number = points.primary().and_then(FocusPoint::number);

  // 0.10.0
  assert_eq!(points.primary(), points.points().first().copied());
  let number = points.primary().and_then(|point| point.number());
  ```

  The point given is the same
  ([#150](https://github.com/kuolas/raw-files/issues/150)).
- **Breaking:** `FieldType::code()` is now `FieldType::to_code()`. It
  pairs with `FieldType::from_code`, as `Orientation::to_exif` pairs
  with `from_exif`:

  ```rust
  // 0.9.0
  let code = entry.field_type().code();

  // 0.10.0
  let code = entry.field_type().to_code();
  ```

  The codes are the same
  ([#150](https://github.com/kuolas/raw-files/issues/150)).
- **Breaking:** `Latitude::to_degrees()` and `Longitude::to_degrees()`
  are now `to_decimal_degrees()`. `degrees()` beside them gives only
  the degrees part as recorded. The `f64` returned has std's own
  `to_degrees`, which converts radians:

  ```rust
  // 0.9.0
  let (lat, lon) = (location.latitude().to_degrees(), location.longitude().to_degrees());

  // 0.10.0
  let (lat, lon) = (
      location.latitude().to_decimal_degrees(),
      location.longitude().to_decimal_degrees(),
  );
  ```

  The numbers are the same. `Altitude::to_meters` keeps its name, since
  `meters()` beside it is the whole value
  ([#150](https://github.com/kuolas/raw-files/issues/150)).
- **Breaking:** `Entries::directories` returns `&[Directory]` and
  `Entries::in_directory` returns `&[Entry]`, where they returned
  iterators. This breaks code that calls an iterator's methods on them
  or iterates the directories by value. Both lists are now slices, as
  `RawFile::previews` is, with a length and indexing:

  ```rust
  // 0.9.0
  for directory in entries.directories() {
      let count = entries.in_directory(directory).count();
  }

  // 0.10.0
  for &directory in entries.directories() {
      let count = entries.in_directory(directory).len();
  }
  ```

  The directories and their entries are the same, in the same order.
  `in_directory` of a directory the file lacks is an empty slice
  ([#150](https://github.com/kuolas/raw-files/issues/150)).
- **Breaking:** `Limits` is `Copy`, and its five getters, such as
  `Limits::max_ifds`, take `self` where they took `&self`. A getter
  called by path with a reference breaks:

  ```rust
  // 0.9.0
  let caps: Vec<u32> = all_limits.iter().map(Limits::max_ifds).collect();

  // 0.10.0
  let caps: Vec<u32> = all_limits.iter().copied().map(Limits::max_ifds).collect();
  ```

  So, rarely, does a closure without `move` that uses a `Limits` by
  value. It now borrows the value where it moved it, so it cannot
  outlive it. `Limits` holds only numbers, so a caller no longer clones
  it to open files with the same caps through several `Options`.
  `Options::limits()`, new in this release, gives it by value.
  `Options` stays only `Clone`, so that an option that cannot be copied
  can join it ([#150](https://github.com/kuolas/raw-files/issues/150)).
- The `UnknownFormat` error for a TIFF file of an unknown format has a
  message that ends in "recognizes". It ended in "recognises". The docs
  and the messages are now spelled the American way, as the API's
  names are.

## [0.9.0] - 2026-11-10

The ninth release is the second step towards full metadata: who made a
picture and where it was taken. `Metadata::authorship` gives the
artist, the copyright notice, the photographer, the editor, the title,
the description and the comment. `Camera::owner_name` gives the name of
the camera's owner. `Metadata::location` gives the position, with the
altitude, the GPS time, the image direction and the map datum.

Each is given as the file records it, a person's name and the place a
picture was taken among them. Nothing is hidden, and there is no option
to hide it: a program that shows or shares them decides what to keep.
A GPS IFD is no location: many cameras write one that holds only its
version. A file has a location only when it records a sound position.
No file checked records a photographer, an editor, a title or the name
of a camera's owner, so those readers are checked on built files only.

Nothing in 0.8.0's API was removed or changed in signature, and no
entry is marked **Breaking**. A NEF or ARW whose Make is of type UTF-8
is now read where it was refused. So is the MakerNote of a camera JPEG
with such a Make. On the NEFs checked, opening one that records a
position reads one more block (see Changed). The
[API docs of 0.9.0](https://docs.rs/raw-files/0.9.0/raw_files/) hold
the rules of each item named below.

### Added

- `Metadata::authorship` gives who made the picture and what they wrote
  about it, in an `Authorship`, from NEF, ARW and JPEG files alike. The
  artist, the copyright notice and the description come from IFD0. The
  photographer, the editor, the title and the comment come from the
  Exif IFD. Each text is given as the file records it, cleaned as every
  text is, with nothing hidden. A blank field, as a camera writes one
  its owner has not set, is `None`. The description and the comment are
  free text, with no 255-byte limit and their line breaks kept. Sony's
  copies of IFD0's texts in IFD1 and IFD2 are not read, nor anything in
  a MakerNote. The docs of each getter name its tag and say what else
  gives `None`. `Metadata::with_authorship` and the `with_…` methods of
  `Authorship` build one for a program's tests.
- `Camera::owner_name` gives the name of the camera's owner, from the
  Exif IFD's CameraOwnerName, of type ASCII or UTF-8. It names whoever
  owns the body, not whoever took the picture. Its text is cleaned as
  every text is and held to 255 bytes, and it is `None` when blank.
  `Camera::with_owner_name` sets it.
- `Metadata::location` gives where the picture was taken, in a
  `Location`, from the GPS IFD of NEF, ARW and JPEG files alike. Its
  position is a `Latitude` and a `Longitude`. Each holds the degrees,
  minutes and seconds the file records as fractions, with its
  hemisphere, and `to_degrees` gives signed decimal degrees. When the
  file records them, a location also has the `Altitude`, the GPS time
  in UTC, the image direction, a `Direction` from true or magnetic
  `North`, and the map datum. Everything is given as recorded, nothing
  rounded or hidden.
  A GPS IFD without a sound position gives no location. So a GPS IFD of
  only its version, a Sony file without a fix and a Coolpix file's
  blank tags give none. Each other part needs both its tags, and a
  damaged one costs only itself. The docs of `Metadata::location` say
  what a sound position is, and the getters of `Location` what each
  part needs. GPSVersionID, GPSStatus and the other GPS tags are not
  read; `RawFile::entries` gives them. `Metadata::with_location`,
  `Location::new` and its `with_…` methods, and the checked
  constructors of the coordinates, the altitude and the direction build
  one for a program's tests.

### Changed

- The camera's Make and Model, the Software, LensMake and LensModel are
  now read from type UTF-8 as from type ASCII. Exif 3.1 gives each as
  "ASCII or UTF-8". The cleaning is the same, and so is the limit of
  255 bytes, counted as stored. So a NEF or ARW whose Make is of type
  UTF-8 is now claimed by its reader, where it was refused as of no
  known format. A camera JPEG's MakerNote with such a Make is read too.
  The serial numbers and the capture time, which Exif gives as ASCII
  alone, are read only from type ASCII, as is every text of a maker's
  MakerNote. No file checked writes the UTF-8 type, so no value read
  from one changes.
- Opening a file whose GPS IFD records a position now reads the
  location's values. On the NEFs checked they lie past the blocks
  opening read before, so opening reads one more 64 KiB block. That is
  448 KiB in all on a Nikon Z 9's NEF, where 0.8.0 read 384 KiB. It is
  one more block on each of the 6 NEFs of raw.pixls.us that record a
  position. On the ARW and JPEG files checked, and on the files without
  a position, it reads nothing more, and neither do the authorship's
  texts. No `Limits` cap counts these reads. Each value is read under
  the bound on any one value, as every value of the metadata is.

## [0.8.0] - 2026-11-09

The eighth release is the first step towards full metadata. It gives
every entry of the TIFF directories that raw-files walks in a NEF, an
ARW or a camera JPEG, as the file records it. A Nikon or Sony
MakerNote's entries are among them. A standard tag comes with the name
a published standard gives it, and an entry's value is read when asked
for.

Nothing in 0.7.0's API was removed or changed in signature. Opening a
file reads more than it did. One entry under Changed is marked
**Breaking**: the GPS IFD now counts towards the cap on directories.
The [API docs of 0.8.0](https://docs.rs/raw-files/0.8.0/raw_files/)
hold the rules of each item named below.

### Added

- `RawFile::entries` gives every entry of every TIFF directory that
  raw-files walks, as the file records it. Four types come with it:
  `Entries`, `Entry`, `Directory` and `FieldType`. Listing the entries
  reads nothing from the file. The method's docs name the directories,
  and those of `Entries` say which entries are left out.
- `RawFile::read_value` reads an entry's value from the file, as a
  `Value` with one variant per field type. A value is read each time it
  is asked for. `Value::text` gives a text value cleaned as the
  metadata's text is, without its 255-byte limit. The docs of `Value`
  say how numbers and fractions are given.
- `Entry::name` gives the name a published standard gives the entry's
  tag in its kind of directory. Tag 0x9003 of the Exif IFD is
  `DateTimeOriginal`. The 218 names come from five documents, which the
  method's docs list, and
  [`docs/formats/tag-names.md`](https://github.com/kuolas/raw-files/blob/v0.8.0/docs/formats/tag-names.md)
  records each with its document and page. A tag has no name where no
  document names it. An Exif tag written in IFD0 has none there, and a
  maker's tags have none anywhere.
- `Limits::max_value_bytes` bounds the bytes one entry's value may
  take. The default is 1 MiB, the bound the metadata's values already
  have, and `Limits::with_max_value_bytes` sets another. A longer value
  fails only its own read, with `LimitExceeded`.

### Changed

- **Breaking:** the GPS IFD now counts towards `Limits::max_ifds`,
  since opening a file now also reads it. This matters with a cap set
  at a file's count of directories under 0.7.0. A raw file may then be
  refused, and a JPEG may lose what its Exif segment holds. The GPS IFD
  is read after the chain of directories, so that its entries can be
  listed. An IFD it shares with the chain stays there. On most older
  NEFs this reads one more 64 KiB block.
- Opening an ARW now also reads the table of Sony's private directory,
  SR2Private, so that its entries can be listed. The table lies at the
  offset that IFD0's DNGPrivateData holds. Its values are read only
  when asked for. On 89 of the 245 public ARW-family files measured,
  this reads one more 64 KiB block.
- An entry of Exif 3.0's UTF-8 type (129) is kept, where it was left
  out as one of an unknown type. The metadata still reads text only
  from ASCII entries.

## [0.7.0] - 2026-11-03

The seventh release names the camera's maker and the name the body is
sold under, from raw-files' own table of names. Both stand beside the
Make and Model texts the file records. The camera's and the lens's
values are plain values, as the exposure's are. A D600 Medium JPEG's
autofocus points are placed in the window of the frame its picture
shows, and a D600's 3D-tracking area mode is named.

Five entries are marked **Breaking**, four under Changed and one under
Removed. They change some of 0.6.0's signatures. The camera's values
move from `Metadata` to a `Camera`, and `Metadata::lens` gives a
`&Lens`. The recorded texts are named `recorded_make` and
`recorded_model`, and `LensBuilder` is gone. The
[API docs of 0.7.0](https://docs.rs/raw-files/0.7.0/raw_files/) hold
the rules of each item named below.

### Added

- `Camera::make` gives the camera's maker as a `Make`: `Nikon`, `Sony`,
  `Hasselblad` or `Canon`. It is recognized from the whole Make text the
  file records, case included. `NIKON CORPORATION` and `NIKON` are
  Nikon, `SONY` Sony, `HASSELBLAD` Hasselblad and `Canon` Canon, and any
  other text gives `None`. `Make` has a `name` that `Display` writes,
  spelled as each maker writes its own name, and orders as its variants
  are listed. `make()` is read from the recorded Make each time it is
  asked for, with no setter of its own. So a program's tests set the
  recorded text with `with_recorded_make`.
- `Camera::model` gives the name the maker sells the body under, without
  the brand, spelled as the maker writes it. A file whose Model is
  `NIKON Z6_3` gives `Z6III`, and one whose Model is `ILCE-7M2` gives
  `α7 II`. It comes from raw-files' table of the bodies the notes on
  camera names list with their evidence. They are the Nikon D600, Z 9,
  Z 6, Z 30, Z f, Z fc, Z50II, Z5II and Z6III, and the Sony α1, α1 II,
  α6000, α6700, α7 II, α7 III, α7 IV, α7 V, α7R II, α7R III, α7S,
  α7S III, α9 and α9 III. Any other body gives `None`, never the
  recorded text, which `recorded_model` still gives. `model()` is read
  from the recorded make and Model each time it is asked for, with no
  setter of its own.

### Changed

- **Breaking:** `Metadata::lens` gives a `&Lens`, as
  `Metadata::exposure` gives a `&Exposure`, instead of an
  `Option<&Lens>`. A file that describes no lens gives a lens whose
  every value is `None`, as `Lens::default()` is. So 0.6.0's
  `metadata.lens().and_then(|lens| lens.model())` is
  `metadata.lens().recorded_model()` now. An `if let Some(lens)` on it
  fails to compile rather than change meaning. A program that asked
  whether the file describes a lens at all, with 0.6.0's
  `metadata.lens().is_some()`, compares with the empty lens:
  `*metadata.lens() != Lens::default()`.
- **Breaking:** `Metadata::make`, `Metadata::model` and
  `Metadata::serial_number` move to a `Camera`, which
  `Metadata::camera` gives as `Metadata::lens` gives a `Lens`. They are
  `Camera::recorded_make`, `Camera::recorded_model` and
  `Camera::serial_number` there. The first two give the text as the
  file records it, cleaned as before. So 0.6.0's `metadata.model()` is
  `metadata.camera().recorded_model()` now. A program's tests build a
  camera from `Camera::default()` through `with_recorded_make`,
  `with_recorded_model` and `with_serial_number`. They set it with
  `Metadata::with_camera`, in place of 0.6.0's `Metadata::with_make`,
  `Metadata::with_model` and `Metadata::with_serial_number`.
- **Breaking:** `FocusLayout::model` is `FocusLayout::recorded_model`.
  Its text is the Model as the file records it, such as `NIKON D600`,
  as `Camera::recorded_model` gives it.
- **Breaking:** `Lens::make` and `Lens::model` are
  `Lens::recorded_make` and `Lens::recorded_model`, with their setters
  `with_recorded_make` and `with_recorded_model`. They give the text as
  the file records it, as `Camera`'s do. They leave the plain words for
  the lens's name that a table of lenses is to give. 0.6.0's
  `lens.model()` is `lens.recorded_model()`.
- `Lens` is built as `Exposure` is, from the empty `Lens::default()`
  through `with_…` methods, each storing its value as given. They are
  `with_recorded_make`, `with_recorded_model`, `with_serial_number`,
  `with_min_focal_length`, `with_max_focal_length`,
  `with_f_number_at_min_focal_length` and
  `with_f_number_at_max_focal_length`.
- Nikon files name the DSLR area-mode code 9, under phase detection,
  through the viewfinder, as `FocusAreaMode::Tracking`. D600 frames
  shot in 3D-tracking write it. `FocusPoints::area_mode` gave `None`
  for such a file before.

### Removed

- **Breaking:** `LensBuilder` and `Lens::builder` are gone. A program's
  tests start from `Lens::default()` and write
  `.with_recorded_model(…)` for `.model(…)`, and so on for every value,
  with no `build()` call and no `?` after it.

### Fixed

- A Nikon D600 JPEG at the Medium size, 4512x3008, shot through the
  viewfinder ([#62](https://github.com/kuolas/raw-files/issues/62)),
  gives the autofocus points it names, where it gave none. They are
  placed from the D600's table. Its picture is not the whole 6016x4016
  frame scaled, but the 6010x4006 window centered in it. The table now
  holds that window for that size, as measured on RAW+JPEG pairs.
  The frame of `Metadata::focus` and `Metadata::focus_points` is that
  window, 6010x4006, every center moved back by its origin, (3, 5). So
  a point scaled from that frame onto the JPEG lands where the camera's
  picture shows it. The NEF of the same shot still gives the 6016x4016
  frame, and `Metadata::focus_layout` stays in it, as on a crop. A DX
  JPEG at a smaller size still gives none.
  An export of a D600 JPEG cut or scaled to exactly 4512x3008 is read
  as a Medium JPEG, its points placed in the window. On a cut, they are
  by far misplaced. An export scaled from a Medium JPEG to another size
  gives none. The exception is one about 750 pixels tall or less, small
  enough for the whole frame to pass the shape rule. Its point is
  placed in the whole frame, off by under a pixel.

## [0.6.0] - 2026-10-29

The sixth release places on the picture a DSLR's autofocus point, which
a shot through the viewfinder names only by number. It does so from
raw-files' own table of the body's points, the Nikon D600's first. The
focus API reaches its full shape: where a point came from, the points
the camera used with the area mode, and the layout of the body's
points.

The API is also made more consistent before more is built on it. Four
entries are marked **Breaking**, three under Changed and one under
Removed. They change some of 0.5.0's signatures: `Focus::new` takes the
origin, and `RawFile::preview_at_least` a `Size`. `Limits` names its
setters `with_…` and reads its caps back, and `Preview::width` and
`Preview::height` are gone. The
[API docs of 0.6.0](https://docs.rs/raw-files/0.6.0/raw_files/) hold
the rules of each item named below.

### Added

- `Focus::origin` says where a focus point came from, as a
  `FocusOrigin`. `Recorded` is a position the camera measured and
  wrote. `Table` is a point the camera named by number that raw-files
  placed from its table of the body's autofocus points. `Focus::new`
  takes it (see Changed) and `Focus::scaled_to` keeps it. `FocusOrigin`
  has a `name` that `Display` writes, "Recorded" and "Placed from a
  table", and orders as its variants are listed.
- `Metadata::focus_points` gives the autofocus points the camera used,
  as a `FocusPoints`. It holds every point in one frame, each a
  `FocusPoint` with its number when the file gives one, its center, its
  area when recorded and whether focus was confirmed when the file says.
  It says which of them is the primary, which `Metadata::focus` gives as
  a `Focus` and `FocusPoints::primary_index` by its place in the list.
  It gives the area mode, a `FocusAreaMode`: "Single point", "Dynamic
  area", "Auto area" or "Tracking", with a `name` that `Display` writes,
  ordered as its variants are listed. And it says where the points came
  from. `FocusPoints::scaled_to` places every point on a preview as
  `Focus::scaled_to` places one.
  A program's tests build a list with `FocusPoints::new`, `with_point`,
  `with_primary_index` and `with_area_mode`, each point with
  `FocusPoint::new` and its `with_number`, `with_size` and
  `with_in_focus`. A list of one point comes from a `Focus` with
  `From`. `Metadata::with_focus_points` sets a list, and
  `Metadata::with_focus` sets a list of that one point.
- NEF, ARW and JPEG files give the position the camera recorded as a
  list of one point, the primary, with no number. Nikon files give the
  area mode from AFInfo2's area-mode byte, on every version read. They
  give it for the codes that frames shot in a known mode confirmed,
  under the detection method the file records. The DSLR codes are 0
  single point, 5 dynamic area and 8 auto area, under phase detection,
  through the viewfinder. The mirrorless codes are 193 single point and
  197 auto area, under any detection method, and 207 tracking, under
  contrast or hybrid detection. Any other code, or a DSLR code in live
  view, gives `None`. Sony files give no area mode.
- `Metadata::focus_layout` gives the layout of the body's autofocus
  points, as a `FocusLayout`. A viewer can draw the grid from it, and
  mark on it the points the camera used. It holds the Model it is for,
  the frame its points are measured in, the body's full-size output, and
  every point. Each point is a `FocusLayoutPoint` with the camera's
  number for it, the center of its box and the box's size.
  `FocusLayout::point` finds a point by its number. `FocusLayout::new`
  builds one from a `static` array of points, which
  `FocusLayoutPoint::new` can fill since it is `const`. The docs of
  `FocusLayout::new` list what it refuses. A program's tests set it with
  `Metadata::with_focus_layout`. The readers give a layout only from a
  table of the body's points, and `None` for a body whose table is not
  in raw-files.
- NEF and JPEG files of the Nikon D600 give its layout of 39 autofocus
  points (`Metadata::focus_layout`), whatever the shot. That holds
  through the viewfinder, in live view, in manual focus or on a crop.
  The layout depends on the Model alone. So a file whose MakerNote is
  missing or cannot be read, such as an editor's re-save, gives it too.
  The table was measured by the project on frames shot with a D600 and
  read in Nikon's NX Studio, as the NEF notes record it.
- NEF and JPEG files of the Nikon D600 shot through the viewfinder give
  the autofocus point the camera names by number, placed from that
  table. `Metadata::focus` gives the point's center and its box of
  164x164 in the 6016x4016 frame. Its origin is `Table`, and nothing is
  said of whether focus was confirmed. `Metadata::focus_points` gives
  every point that the file's record of the points used names, one bit
  per point, and the primary. Each comes with its number, in number
  order, with the area mode: single point, dynamic area or auto area.
  On the DX crop the points are placed in the crop's window, 3936x2624,
  the size of the NEF's full-size preview and of its JPEG. A crop-mode
  JPEG at a smaller size gives none.
  A Medium JPEG, 4512x3008, gives none either. Its shape, exactly 3:2,
  is further from the 6016x4016 frame than the one pixel of rounding by
  which a JPEG's point must fit its picture. A Small JPEG, 3008x2008,
  half the frame, keeps its point. A shot through the viewfinder of any
  other body gives no focus point, since raw-files has no table of its
  points.

### Changed

- **Breaking:** `Focus::new` takes where the point came from, a
  `FocusOrigin`, as its third argument. So every focus value says where
  it came from when it is built. A program that built a focus with
  0.5.0's `Focus::new(frame, center)` writes
  `Focus::new(frame, center, FocusOrigin::Recorded)` for the same
  value.
- **Breaking:** `RawFile::preview_at_least` takes the box as a `Size`,
  as `Focus::scaled_to` takes a frame, so that a size has one form
  across the API. 0.5.0's `preview_at_least(1024, 768)` is
  `preview_at_least(Size { width: 1024, height: 768 })`.
- **Breaking:** the setters of `Limits` are named after the cap they
  set, as every `with_…` method is: `with_max_ifds`,
  `with_max_ifd_entries`, `with_max_ifd_depth` and
  `with_max_preview_bytes`. The names they had, `max_ifds`,
  `max_ifd_entries`, `max_ifd_depth` and `max_preview_bytes`, now read
  each cap back and take no argument. So 0.5.0's
  `Limits::default().max_ifds(64)`, which is
  `Limits::default().with_max_ifds(64)` now, fails to compile rather
  than set nothing.

### Removed

- **Breaking:** `Preview::width` and `Preview::height` are gone.
  `Preview::size` gives both, as `preview.size().width` and
  `preview.size().height`.

## [0.5.0] - 2026-10-26

The fifth release reads the camera's settings beside the exposure, for
a viewer's information panel. They come from the Exif tags and from the
plain tags of Nikon's and Sony's MakerNotes, in NEF, ARW and JPEG
files. It also reads the focal length in 35 mm terms and the software
that wrote the file.

Nothing in 0.4.0's API was removed or changed in signature. One entry
under Changed is marked **Breaking**: the Interoperability IFD now
counts towards the cap on directories. With a very low cap, a raw file
may now be refused, and a JPEG lose its Exif metadata. The
[API docs of 0.5.0](https://docs.rs/raw-files/0.5.0/raw_files/) hold
the rules of each item named below.

### Added

- `Metadata::camera_settings` gives a `CameraSettings`: how the camera
  was set for the shot, each value optional. It holds:
  - the white balance (`WhiteBalance`: its mode, its color temperature
    in kelvin and its fine-tuning, `FineTune`);
  - the exposure program and the metering mode;
  - the flash (`Flash`: whether it fired and its mode);
  - the shutter used, and Sony's electronic front curtain setting;
  - the image area, the raw image size and the color space.

  The enums `WhiteBalanceMode`, `ExposureProgram`, `MeteringMode`,
  `FlashMode`, `Shutter`, `ImageArea`, `RawImageSize` and `ColorSpace`
  name each setting's choices in words that fit any maker. Each has a
  `name` that `Display` writes, and orders as its variants are listed,
  so a program can use them as sorted keys. A program's tests build all
  of these through their `with_…` methods,
  `Metadata::with_camera_settings`, `FineTune::new` and `Flash::new`.
- NEF, ARW and JPEG files give the settings their Exif tags record.
  They are the exposure program, the metering mode, the flash, the
  white balance mode and the color space. The white balance mode comes
  from Exif's auto or manual, and the kind of light a manual one was
  set for. The color space is sRGB or, from the `R03` index of a DCF
  option file, Adobe RGB. A code Exif does not define, or its "not
  defined" and "unknown", gives `None`.
- NEF files and the JPEGs of Nikon cameras give the rest from Nikon's
  MakerNote:
  - the white balance setting, such as a preset or a chosen color
    temperature, in place of Exif's when the MakerNote names one;
  - the color temperature of the white balance the camera applied,
    which the D5, the D850, the D780 and the Z bodies record. Where that
    is missing or 0, it is the number of a chosen color temperature,
    such as `3230K`, the one temperature older bodies record;
  - the fine-tuning;
  - the shutter used;
  - the image area;
  - the raw image size, in a raw file only;
  - the color space, when Exif records none, as in every Nikon raw file
    checked.

  The single fine-tuning value of the D1 family, the D70, the D100 and
  the D200 gives `None`, since no file shows its axis.
- The files of the ARW family (ARW, SRF, SR2 and ARQ) and the JPEGs of
  Sony cameras give settings from Sony's MakerNote too:
  - the white balance setting, such as custom, or underwater, which Exif
    calls auto, in place of Exif's when the MakerNote names one;
  - the color temperature under a chosen color temperature or a custom
    white balance, the only settings under which the files checked
    record one;
  - the fine-tuning;
  - the electronic front curtain setting: the menu setting, never the
    shutter used.

  The shutter used, the image area and the raw image size are `None` on
  Sony files. Sony records the first two only in enciphered blocks, and
  gives an APS-C raw the raw size code of a medium one. The DSLR-A100,
  A200, A700 and A900, the SLT-A55V, the NEX-5, the DSC-F828 and the
  DSC-R1 record no fine-tuning. The white balance mode of the
  DSLR-A100, the DSC-F828 and the DSC-R1 is Exif's.
- Every fine-tuning is signed as its getters are named, whatever the
  maker. `FineTune::amber_blue` is positive towards blue and
  `FineTune::green_magenta` positive towards magenta. So a viewer can
  show or compare two files' shifts without knowing how each maker signs
  them. Every color temperature is read from 1 to 99,999 K: a recorded
  0, which means none was recorded, and a larger number give `None`.
- `Exposure::focal_length_in_35mm_film` and `Metadata::software` are
  read from NEF, ARW and JPEG files. The first is the focal length in
  35 mm terms the camera recorded, in whole millimeters, from Exif's
  FocalLengthIn35mmFilm. It is the focal length that would give the
  same field of view on a full-frame camera, so that pictures from
  bodies with different sensor sizes compare. A recorded 0, which a
  camera writes when it does not know it, gives `None`. The second is
  IFD0's Software, cleaned of padding as every text value. It is the
  camera's firmware version, such as `Ver.01.00` or `ILCE-7M4 v2.00`,
  or the name of a program that rewrote the file.
  `Exposure::with_focal_length_in_35mm_film` and
  `Metadata::with_software` build them for a program's tests.

### Changed

- **Breaking:** the Exif IFD's Interoperability IFD, read for the color
  space, counts as one more directory under `Limits::max_ifds`. A file
  that holds one, as most Sony-family sample files do, needs one
  directory more than under 0.4.0. So a cap set just high enough for it
  then fails a raw file with `LimitExceeded`. A JPEG still opens, as
  for any cap crossed in its Exif segment, but without what that
  segment holds: its Exif metadata, the MakerNote's settings and focus
  point, and the Exif thumbnail. The default cap, 256, is far above
  what any file checked needs.

## [0.4.0] - 2026-10-23

The fourth release opens JPEG files, as cameras and editors write them,
as a format of their own. They give their previews, their Exif metadata
and, from Nikon and Sony cameras, the focus point. `Format::is_raw`
tells raw formats from the others. The headerless MakerNote of the
Nikon D1 family is read.

Nothing in 0.3.0's API was removed or changed in signature. Two entries
under Changed are marked **Breaking**: a JPEG's extension is now known,
and opening a JPEG now succeeds. The
[API docs of 0.4.0](https://docs.rs/raw-files/0.4.0/raw_files/) hold
the rules of each item named below.

### Added

- JPEG files open, as `Format::Jpeg`: the pictures a camera writes
  beside its raw files or instead of them, and the JPEGs an editor
  exports. They are recognized by their content like every other
  format. A program gets from one what it gets from a raw file. Its
  previews are the file itself and the smaller images it holds. These
  are the Exif thumbnail, the images of its Multi-Picture Format (MPF)
  list and, from Nikon bodies such as the D70, one more small JPEG. Its
  metadata is what its Exif segment records, with the picture's size
  and no raw size.
  In a Nikon or a Sony camera's JPEG, the maker's MakerNote adds the
  focus point. In a Nikon camera's, it also adds what Exif lacks, such
  as the serial number, the ISO, the lens's range and the offset from
  UTC. On a Nikon crop mode (DX, 1:1, 16:9) the point is placed on the
  picture. A focus point is given only when its frame has the picture's
  shape. An export cut to another shape gives none, except one cut from
  a Nikon crop-mode JPEG, whose point may then be misplaced. A JPEG
  whose Exif segment is missing or cannot be read still opens, with the
  file itself and its MPF images as previews and its image size.
- NEF files of the Nikon D1 family give the ISO and the lens's range
  where their Exif tags lack them. Those of the D1H and the D1X give a
  preview, their only JPEG, where they gave none. A JPEG file whose
  Nikon MakerNote has the D1 family's layout is read the same way. On
  the early Coolpix JPEGs checked, from Wikimedia Commons, that gives
  nothing beyond the Exif values. The small JPEG some of them hold is
  not given, as it lies outside the MakerNote.
- `Format::is_raw` is true for NEF and ARW and false for JPEG. So a
  program can tell raw files from other pictures without matching every
  `Format`.
- Eight camera JPEGs from Wikimedia Commons check the JPEG reader: every
  preview, the metadata, and the focus point or that there is none.
  They are of five Sony bodies, two Nikon bodies and a Canon, under
  CC0, a public-domain dedication or CC BY.
  `scripts/fetch-samples.sh jpeg` downloads them.

### Changed

- **Breaking:** `Format::from_extension` returns `Some(Format::Jpeg)`
  for `jpg` and `jpeg` where it returned `None`, and `Format::all`
  lists `Format::Jpeg`. A program that took every file whose extension
  `from_extension` knows for a raw file now takes JPEGs too. It should
  ask `Format::is_raw` as well.
- **Breaking:** opening a JPEG file succeeds, as `Format::Jpeg`, where
  0.3.0 returned the `UnknownFormat` error. That holds for
  `RawFile::open`, `from_bytes` and `from_reader`, and the same on
  `Options`. A program that took every file that opens for a raw file,
  or that matched `format()` assuming NEF or ARW, should ask
  `Format::is_raw`.

## [0.3.0] - 2026-10-21

The third release reads where the camera focused, from Nikon NEF and
Sony ARW files, next to the previews and the metadata. Public
constructors let a program build every metadata value in its own tests.
No entry is marked **Breaking**. The
[API docs of 0.3.0](https://docs.rs/raw-files/0.3.0/raw_files/) hold
the rules of each item named below.

### Added

- `Metadata::focus` gives where the camera focused, as it recorded it,
  with the `Focus` and `Point` types. It holds the center of the focus
  area, the area's size when the file records one, the frame the two
  are measured in, and whether the camera confirmed focus.
  `Focus::new`, `with_size` and `with_in_focus` build one, and
  `Focus::scaled_to` places it on any preview.
  Nikon mirrorless bodies and Nikon DSLRs in live view give a focus
  point, read from the MakerNote's AFInfo2 block. On a crop mode it is
  placed inside the cropped picture. Sony bodies from the ILCE-7RM2 on
  give one too, read from the MakerNote's FocusLocation. They give the
  area's size from the ILCE-7SM3 on, and nothing about whether focus
  was confirmed.
  A file that records no position gives `None`. So does a Nikon DSLR
  shot through the viewfinder or a Sony body before the ILCE-7RM2,
  which record at most an autofocus point's number or a mask of points.
  So do a manual-focus shot, an AFInfo2 version raw-files does not
  know, and a Nikon crop whose point cannot be placed on the cropped
  picture.
- NEF previews and metadata are checked on ten more CC0 Nikon sample
  files, 33 NEF files in all. The focus point is checked on every one
  of the 33. The ten are of the D5 and the D5600 in live view, of the
  Z5II, Z50II and Z6III in their 1:1 and 16:9 crop modes, of a Z fc
  shot in manual focus and of a rotated Z 30 shot.
- Public constructors and builders let a program build the values
  raw-files reads in its own tests. The constructors are those of
  `DateTime` (`new`, `with_subseconds`, `with_offset_minutes`),
  `Rational` and `SignedRational` (`new`). The builders are a builder
  for `Lens` (`Lens::builder` and its `LensBuilder`), and `with_…`
  builders on `Metadata` and `Exposure`. The constructors give `None`
  for a date or time that does not exist, a fraction with a zero
  denominator or a lens with no value. The builders store what they are
  given.
- `Size` and `Point` print as text (`Display`), `8256x5504` and
  `(4905, 2461)`, as the Rust API Guidelines ask of such types.

## [0.2.0] - 2026-10-19

The second release reads the basic metadata of Nikon NEF and Sony ARW
files, next to the previews, when a file is opened. No entry is marked
**Breaking**. The
[API docs of 0.2.0](https://docs.rs/raw-files/0.2.0/raw_files/) hold
the rules of each item named below.

### Added

- `RawFile::metadata` gives the metadata of NEF and ARW files, with the
  `Metadata`, `Exposure`, `Lens`, `DateTime`, `Rational` and
  `SignedRational` types. It holds:
  - the camera make, model and serial number;
  - the capture time, with sub-seconds and offset from UTC when
    recorded;
  - the orientation;
  - the exposure: ISO, exposure time, f-number, focal length and
    exposure compensation, as stored;
  - the lens: make, model, serial number, and focal-length and aperture
    range;
  - the sizes of the raw data and of the visible image (on Nikon files,
    the crop area the camera records).

  On Nikon bodies whose standard tags lack them, the serial number, ISO
  and lens range come from the MakerNote. On those, the offset from UTC
  comes from the camera's time-zone setting.
- `DateTime::subsecond_digits` gives how many sub-second digits the file
  recorded. So a time without sub-seconds can be told from one whose
  recorded digits are zeros, without formatting them.
- NEF previews are checked on 20 more sample files of 18 Nikon bodies,
  from the D1H to the Z6III. The metadata is checked on all 23 NEF
  sample files.
- The metadata of the 36 Sony-family sample files is checked, as their
  previews were in 0.1.0.
- `Options` compares and hashes, `Limits` hashes, and `Format`,
  `PreviewFormat`, `ErrorKind`, `Orientation` and `Size` order. The
  Rust API Guidelines ask this of such types. The `Debug` form of
  `RawFile` shows the metadata.

## [0.1.0] - 2026-10-14

The first release reads the embedded JPEG previews of Nikon NEF and
Sony ARW files. The
[API docs of 0.1.0](https://docs.rs/raw-files/0.1.0/raw_files/) hold
the rules of each item named below.

### Added

- The project is licensed under the MIT license or the Apache License,
  version 2.0, at your option.
- The library builds with Rust 1.95 or later.
- `Error` has an `ErrorKind` category and the byte offset when known,
  with the `Result` alias.
- `Limits` holds the caps on what a file can make the library walk or
  allocate.
- `Orientation` is the Exif orientation a viewer must apply to a
  preview, and `Size` a width and height in pixels.
- `Preview` is one embedded preview: where its bytes are in the file,
  its size, format and orientation. `PreviewFormat` says how its bytes
  are encoded, with a media type and a file extension.
- `Format` names the RAW formats the library knows, with a name, the
  file extensions and a lookup by extension for file pickers.
- `RawFile` opens a RAW file by path, from bytes or from any reader
  that can seek, and detects its format from its content. It lists the
  file's previews smallest first, picks the largest or the smallest at
  least a given size, and reads one, exactly as stored. A file of no
  format the library knows is refused with the `UnknownFormat` error.
- `Options` opens files with custom `Limits`.
- The embedded JPEG previews of Nikon NEF files are read: those in IFD0
  and the SubIFDs, and the one the MakerNote points at. Each is sized
  from its own frame header, with IFD0's orientation.
- The embedded JPEG previews of Sony ARW files are read, and those of
  the SRF, SR2 and ARQ files of the same family. They are those in IFD0,
  IFD1 and, on bodies writing FileFormat 4.0 and later, the full-size
  one in IFD2. Each is sized from its own frame header, with IFD0's
  orientation.
- A DNG is of no known format, whatever camera maker its Make names.
  Converters and the phones that write DNG keep the maker's name.

[Unreleased]: https://github.com/kuolas/raw-files/compare/v0.15.0...HEAD
[0.15.0]: https://github.com/kuolas/raw-files/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/kuolas/raw-files/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/kuolas/raw-files/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/kuolas/raw-files/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/kuolas/raw-files/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/kuolas/raw-files/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/kuolas/raw-files/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/kuolas/raw-files/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/kuolas/raw-files/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/kuolas/raw-files/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/kuolas/raw-files/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/kuolas/raw-files/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/kuolas/raw-files/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/kuolas/raw-files/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/kuolas/raw-files/releases/tag/v0.1.0
