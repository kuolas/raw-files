# Roadmap

The big picture: what raw-files aims for, what it reads so far, and
what comes next. Bugs and smaller requests live in the
[issue tracker](https://github.com/kuolas/raw-files/issues).

Where this roadmap says *I* or *my own*, it is me, Alvaro Kuolas, who
maintains raw-files, writing about my own cameras. Their files stay
private.

## The goal

raw-files aims for a well-made API: ergonomic, idiomatic Rust that
follows the
[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) and
that a person can read and understand. It strives for an API that is
complete, not for support of every camera body. Cameras of different
makers record much the same things, so one API can serve them all
without every body being read first.

The work aims first at mirrorless cameras, such as Nikon Z, Sony
E-mount Alpha and Canon EOS R bodies. Bodies are added as the
opportunity comes: when I have one at hand, or when a contributor sends
files of it. No camera's support is promised, and none is scheduled.

## Capabilities

What raw-files gives is grouped in five capabilities: previews,
metadata, focus points, raw sensor data and the developed image.
Together they are the whole of what it means to give. Decoding ends at
the developed image, and the creative edit stays with the application
([ADR010](architecture-decisions/adr010-decoding-ends-at-a-linear-image.md)).

A capability is a lasting area of work, not a step towards a finish.
Each grows with every body and format it learns to read, so none is
ever complete for every body.

Each capability raw-files gives starts from `CameraFile`, the handle
on an open file, and names the methods that give it. The
[API documentation](https://docs.rs/raw-files) gives each type's rules,
and the [format notes](formats/README.md) what each body records.

### Previews

The previews a file holds, returned as the file stores them, without
decoding the raw data: JPEG streams, and pixels where the file stores
them as they are, such as a TIFF picture's own picture or the small
thumbnail of most NEF files. A CR2 also holds a small picture of the sensor's
own values, which is not ready to show. `PreviewFormat::is_ready_to_show`
tells such pixels from a picture, and `CameraFile::largest_preview` passes
them over.
`CameraFile::previews` lists them, and `CameraFile::read_preview` reads
one. Each format's notes say where its previews lie:
[NEF](formats/nef/container-and-previews.md),
[ARW](formats/arw/container-and-previews.md),
[JPEG](formats/jpeg/container-and-metadata.md),
[TIFF](formats/tiff/container-and-metadata.md#4-pixels-as-previews),
[DNG](formats/dng/container-and-metadata.md#3-previews),
[CR3](formats/cr3/container-and-previews.md#5-the-three-pictures) and
[CR2](formats/cr2/container-and-previews.md#4-the-jpeg-picture). A picture
stored as HEVC, as some CR3 files hold theirs, is not given yet. It comes with
HEIF.

### Metadata

What a viewer or a file renamer needs next to the preview, as
`CameraFile::metadata` gives it. The
[API documentation](https://docs.rs/raw-files) lists every value, and
`CameraSettings` says which settings a maker's files leave out.

- **Where it comes from.** The standard TIFF and Exif tags, and the
  MakerNote for what only the MakerNote records. A camera JPEG's comes
  from its Exif segment, and from its MakerNote on Nikon, Sony and Canon
  cameras. A Canon CR3's comes from the standard tags, from its MakerNote, and from
  the box that describes its raw data. A Canon CR2's comes from the standard tags, from
  its MakerNote, and from the header of its raw data.
- **What is read of Canon's MakerNote.** The camera's serial number and owner, the
  lens, how the camera was set for the shot, how it processed the picture, the state it
  was in and where it focused, on bodies of every generation
  ([#420](https://github.com/kuolas/raw-files/issues/420)).
- **What it is checked on.** The files each format's notes list, such
  as the
  [NEF metadata section](formats/nef/makernote-and-metadata.md#8-viewer-metadata).

**Full metadata** is every metadata value a file records, so that a
program needs no second reader beside raw-files. It came before raw
sensor data
([ADR016](architecture-decisions/adr016-full-metadata-before-raw-data.md)),
and raw-files reads the groups its issue lists
([#50](https://github.com/kuolas/raw-files/issues/50)).

raw-files gives these steps of it:

1. **Every entry a file records**, from `CameraFile::entries`. That is
   each entry of the TIFF directories raw-files walks, as the file
   records it
   ([ADR023](architecture-decisions/adr023-every-entry-a-file-records.md)).
   A `Directory` names each directory walked, those in the timed metadata of a
   Canon CR3 included. An entry's tag comes with
   the name a published specification gives it, where one does
   ([the tag names](formats/tag-names.md)). A MakerNote record that a
   maker enciphers or encrypts is read deciphered by
   `CameraFile::read_deciphered_value`.
2. **Who made a picture**, from `Metadata::authorship` and
   `Camera::owner_name`: the artist, the copyright notice and the other
   texts `Authorship` lists, and the camera owner's name.
3. **Where it was taken**, from `Metadata::location`, with the parts
   `Location` lists.
4. **More of how the camera was set**, from `Metadata::camera_settings`,
   with the settings `CameraSettings` lists, and
   `Metadata::digitized_time`.

Steps 2 and 3 read the standard tags alone
([ADR011](architecture-decisions/adr011-metadata-from-standard-tags.md),
[#97](https://github.com/kuolas/raw-files/issues/97)). They are
checked on the files the format notes count. A text no measured file
records is checked on files built in the tests
([NEF notes, section 8.8](formats/nef/makernote-and-metadata.md#88-authorship)).

Step 4 adds these values
([ADR011](architecture-decisions/adr011-metadata-from-standard-tags.md),
[#214](https://github.com/kuolas/raw-files/issues/214)):

- on `CameraSettings`: the focus mode, the AF-area mode, AF fine-tune,
  the stabilization, auto ISO, the exposure fine-tuning, the release
  mode, bracketing, daylight saving time, the raw bit depth and
  compression, and the JPEG quality and compression. The AF-area mode
  is given whether or not a file gives a focus point. Canon's raw size, JPEG quality and
  auto ISO are read since [#445](https://github.com/kuolas/raw-files/issues/445);
- on `Flash`: its red-eye reduction, return light, source, control,
  sync and compensation;
- on `WhiteBalance`: its preset slot and fluorescent lamp;
- on `Metadata`: the digitized time, beside the capture time. Both take
  their offset from UTC from the camera's clock where Exif has none, on Nikon files
  and, since [#446](https://github.com/kuolas/raw-files/issues/446), on Canon files.

A Nikon body that records no image area or raw size gets them from a
table of bodies, for the bodies the table holds. A Canon body gets its image
area from it. Each fact in it comes from the maker's published documents
([ADR022](architecture-decisions/adr022-names-as-their-makers-write-them.md),
[the table](formats/camera-names.md)). The format notes say what each
file records and where each code's meaning comes from
([NEF](formats/nef/makernote-and-metadata.md#810-more-capture-settings),
[ARW](formats/arw/makernote-and-metadata.md#910-more-capture-settings)).
A list of codes that published documentation gives is read whole once
the files hold part of it, and the notes mark each code as confirmed by
a frame, observed on files, or documented only.

**How the camera made its JPEG** is read too, as values of
`CameraSettings`
([ADR011](architecture-decisions/adr011-metadata-from-standard-tags.md),
[#230](https://github.com/kuolas/raw-files/issues/230)).

Exif's contrast, saturation, sharpness, scene capture type, custom
rendering and gain control are read for any maker, from Exif alone. The
picture style is read from each maker's MakerNote: a `PictureStyle`
holds Nikon's Picture Control in its `Nikon` variant, Sony's Creative
Style or Creative Look in its `Sony` one, or Canon's Picture Style in its
`Canon` one, with its values. So are six more values, each holding any
maker's setting:

| Value | Nikon | Sony | Canon |
|---|---|---|---|
| `DynamicRangeOptimization` | Active D-Lighting | D-Range Optimizer | Auto Lighting Optimizer |
| `HighDynamicRange` | HDR | Auto HDR | HDR Mode |
| `VignettingCorrection` | Vignette control | Shading compensation | Peripheral illumination correction |
| `DistortionCorrection` | Auto distortion control | Distortion compensation | Distortion correction |
| `ChromaticAberrationCorrection` | | Chromatic aberration compensation | Chromatic aberration correction |
| `Scene` | Scene mode, as the camera writes it | Scene Selection | Special scene mode |

The noise reductions are read as well: the high ISO one, in one list of
every maker's steps, the long exposure one, and Sony's multi-frame one. The
settings that Canon alone has, such as Highlight tone priority and Clarity,
have getters of their own.

Each of these settings keeps its maker's own name and kinds, as the
picture style does. Where several makers have a setting for one thing,
one value holds any maker's, in the picture style's shape. The
format notes say what each file records
([NEF](formats/nef/makernote-and-metadata.md#811-picture-style-and-processing),
[ARW](formats/arw/makernote-and-metadata.md#911-picture-style-and-processing),
[CR3](formats/cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing),
[JPEG](formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment)).

**What a photographer or a program adds** is read too: the rating,
the label, and the IPTC fields, such as the title, the keywords and the
creators
([ADR024](architecture-decisions/adr024-xmp-and-iptc.md),
[#237](https://github.com/kuolas/raw-files/issues/237)).

- `Metadata::xmp` gives the XMP packet a file embeds, and
  `Metadata::iim` its older IPTC block. Each is given apart: nothing is
  merged between them, or with Exif's texts.
- A caller hands in an XMP sidecar, by its path, its bytes or a
  reader, through `Xmp::open`, `Xmp::from_bytes` or `Xmp::from_reader`.
  Opening a file still reads that file alone.
- An `Xmp` gives every property a packet holds, by its namespace and
  name, with its structures, arrays and qualifiers. An `Iim` gives
  every dataset of a block.
- `Xmp::rating` and `Xmp::label` give the rating and the label.
  `Xmp::iptc_core` and `Iim::iptc_core` each give the IPTC Core
  properties, under the IPTC's names, as an `IptcCore`.

The [XMP and IPTC notes](formats/xmp-and-iptc.md) say what files hold,
and name what raw-files does not read
([section 13](formats/xmp-and-iptc.md#13-named-gaps)).

**The camera's state** is read too, as a `CameraState`
([ADR011](architecture-decisions/adr011-metadata-from-standard-tags.md),
[#247](https://github.com/kuolas/raw-files/issues/247)):

- the shutter counts, from Nikon's plain tags, an enciphered record
  of Sony's and, on nine bodies, the timed metadata of a Canon CR3;
- the temperature around the camera, the camera's own, the battery
  level and the shots since power-up, from Sony's enciphered records, and the
  camera's own temperature from Canon's MakerNote;
- the camera's roll, pitch and yaw, from Nikon's encrypted ShotInfo, and its
  roll and pitch from the MakerNote of recent Canon bodies;
- the picture's place in a burst or bracket, from the three makers' plain
  tags.

**What else a maker records only in enciphered or encrypted blocks** is
read where the files check it
([ADR025](architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)):

- on `CameraSettings`, for Sony files: the shutter used, the APS-C
  capture setting and auto ISO;
- on `Lens`: the version of the lens's firmware.

`Exposure` also gives the subject distance, from Exif alone: no
documentation gives the scale of the distance LensData holds. The format
notes say what each file
records, and name what raw-files does not read
([NEF](formats/nef/makernote-and-metadata.md#125-what-the-view-leaves-out),
[ARW](formats/arw/makernote-and-metadata.md#145-what-the-view-leaves-out)).

**The lens by name** is read from the identifier a file records for
its lens
([ADR022](architecture-decisions/adr022-names-as-their-makers-write-them.md),
[#263](https://github.com/kuolas/raw-files/issues/263)):

- `Lens::identifier` gives the identifier, from Nikon's LensData or from
  Sony's or Canon's MakerNote, as recorded;
- `Lens::make` and `Lens::model` give the lens's maker and its name, for
  the lenses raw-files' table holds. A Sony A-mount number names no
  lens, and the table has no row for a Canon one;
- `Lens::display_name` gives a text to show: the maker's name and the
  lens's, else the model the file records, else a text built from the
  lens's whole range.

The page of [lens names](formats/lens-names.md) records every row of
the table and how to send a lens.

**Nikon's menu settings** are read as one list,
`Metadata::menu_settings`
([ADR011](architecture-decisions/adr011-metadata-from-standard-tags.md),
[#247](https://github.com/kuolas/raw-files/issues/247)), from the
plain record 0x004E, or from the menu block that the encrypted ShotInfo
of the Z 8, Z 9 and Z6III holds, at the firmware whose files were
measured and where the file checks it. Each setting, and each value the
guides name, is named as Nikon's guides name it, on the
[settings page](formats/nef/menu-settings.md). One of them, diffraction
compensation, is also a camera setting,
`CameraSettings::diffraction_compensation`, read from the same byte.

One group is not scheduled:

- what editing software, such as Nikon's, writes into the file, read
  from the same directories.

One more group waits for a camera file that records it. Exif 3.1 has
four tags that say what the camera applied to the picture:

- whether it corrected the distortion, the chromatic aberration and the
  shading (DistortionCorrection, ChromaticAberrationCorrection and
  ShadingCorrection);
- whether it reduced the noise, and how strongly (NoiseReduction).

No file I have measured records one. `CameraSettings` gives the makers'
menu settings for the same things. Until a file records these tags,
they have no getter: `CameraFile::entries` would give one as an entry.

### Focus points

Where the camera focused, in coordinates that place it on a preview, to
judge sharpness where the photographer focused. `Metadata::focus_points` gives
it, and its docs say which shots give none.

- **Read from the MakerNote** of Nikon mirrorless bodies, Nikon DSLRs
  in live view, Sony bodies from the ILCE-7RM2 on, and Canon cameras. With the point
  come the points the camera used. A Canon camera records every area in focus, and
  often not which is the primary
  ([ADR012](architecture-decisions/adr012-focus-points-as-the-camera-records-them.md)).
- **From a camera JPEG**, of a Nikon, Sony or Canon body, only when the
  point's frame has the picture's shape.
- **From a table of the body's points**, for a shot that records only
  a point's number, such as a DSLR's through the viewfinder. The project
  measures each table on the body itself
  ([ADR017](architecture-decisions/adr017-per-body-tables-measured-by-the-project.md),
  [ADR018](architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)).

The Nikon D600 is the first body measured. Its shots through the
viewfinder give their points placed from its table, and its files the
layout of its 39 points, also placed on each picture, a crop's
included. The table is checked on frames of my own D600,
stripped of their pixels
([the session](formats/nef/autofocus-points.md#21-the-session)).

A shot of another body that records only a number gives no point. A
body's table joins when I have the body at hand, or when a contributor
sends RAW + JPEG frames of it to measure.

### Raw sensor data

The samples the sensor recorded, decoded and not demosaiced, with what
a program needs to develop them, for NEF, NRW, ARW, DNG and CR2 files
([#364](https://github.com/kuolas/raw-files/issues/364),
[#395](https://github.com/kuolas/raw-files/issues/395),
[#472](https://github.com/kuolas/raw-files/issues/472)).

`CameraFile::read_raw_image` gives the samples as the file stores them,
the border around the picture included, with their color filter pattern
and the picture's rectangle. The image also has the black level, the white
level and the white balance gains the file records. Where a file records no
level, raw-files gives the one it measured on files of the body, for the
bodies [the levels' page](formats/measured-levels.md) lists. More join as
their files are measured. The white level of a CR2 is given as recorded alone, since
the samples of few files clip there
([CR2 notes](formats/cr2/raw-data.md#the-white-level)). raw-files decodes these layouts:

- Nikon's compressed raw, lossless and lossy;
- Sony's lossy compressed raw;
- Sony's lossless compressed raw at its full size;
- the lossless raw of Sony's first DSLRs, the DSLR-A100 and the DSLR-A200 to
  A390;
- Nikon's High Efficiency and High Efficiency\*, in a build with the Cargo
  feature `jpeg-xs`;
- samples of 14 bits in 16-bit words: the uncompressed raw of many Nikon
  DSLRs and Sony bodies, and the DSC-R1's SR2;
- packed samples of 12 and 14 bits: the other uncompressed raw of Nikon's
  DSLRs and Z bodies, and that of the DSLR-A850 and A900;
- the raw of Nikon's compact cameras: the NRW files, and the NEF files of the
  Coolpix E5400, E5700, E8400 and E8800;
- Sony's lossless medium and small raws, and the small raw of the D4S and the
  D810. The camera has already demosaiced them, so they come as a plane of luma
  and two of chroma;
- the mosaics of Canon's CR2, in lossless JPEG. Of a Dual Pixel RAW file, both raw images are given;
- the mosaics and the linear raw of DNG files, of whole numbers of 8 to 16 bits,
  uncompressed or as lossless JPEG, with their linearization table applied.

`Mosaic::balanced` makes the samples ready for a program that demosaics for
itself: the black level removed, scaled to white, and the colors balanced.

A DNG can ask a reader for further steps, such as evening out shading.
`Mosaic::opcode_list` gives them, with the parameters of the kinds that files
hold, and raw-files does none.

It does not decode these:

- Sony's ARW 6.0;
- the encrypted raw of SRF files, and the four samples a pixel of ARQ files;
- the RGB pixels of a film scanner's NEF;
- Canon's CRX, the compression of every CR3;
- the small raws of Canon's CR2, which come next;
- any other layout of a DNG, such as lossy JPEG, JPEG XL, floating-point
  numbers or VC-5, the compression of GoPro's GPR files.

Such a file still gives its previews and metadata, and its raw data is
refused with an error that names the layout
([ADR026](architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).

### Developed image

The sensor data developed to a linear image, plus the color model that
converts it to a standard color space. Not started.

## Formats

raw-files opens seven formats, and refuses any other file with the
`UnknownFormat` error:

- **NEF**, Nikon's raw format, with the NRW files of Coolpix cameras
  ([format notes](formats/nef/README.md)).
- **ARW**, Sony's raw format, with the SRF, SR2 and ARQ files of the
  same family and the ARW files of Hasselblad's Sony-built bodies
  ([format notes](formats/arw/README.md)).
- **JPEG**, as a camera writes it beside its raw file or instead of it
  ([ADR014](architecture-decisions/adr014-picture-files-as-formats-of-their-own.md),
  [format notes](formats/jpeg/README.md)).
- **TIFF**, the picture some cameras write uncompressed in place of a
  JPEG, and editors export
  ([ADR014](architecture-decisions/adr014-picture-files-as-formats-of-their-own.md),
  [format notes](formats/tiff/README.md)).
- **DNG**, Adobe's published raw format, which cameras, phones, drones,
  scanners and converters write, with the GPR files of GoPro's cameras: its
  previews, its standard metadata, the MakerNote kept of a Nikon, a Sony or a
  Canon raw file, its entries, and the mosaics and linear raw it stores as whole numbers
  without loss
  ([#395](https://github.com/kuolas/raw-files/issues/395),
  [ADR028](architecture-decisions/adr028-reading-a-published-format.md),
  [format notes](formats/dng/README.md)).
- **CR3**, the raw format of Canon's newer cameras: its previews, its standard
  metadata, its entries and the boxes it is built from. Of Canon's MakerNote, the
  camera, the lens, the settings of the shot, the picture's processing, the camera's
  state and the focus points are read
  ([#420](https://github.com/kuolas/raw-files/issues/420),
  [format notes](formats/cr3/README.md)).
- **CR2**, the raw format of Canon's cameras before CR3: its previews, its standard
  metadata, its entries, and the mosaics of its raw data. Of Canon's MakerNote the same is
  read as of a CR3's. The small raws come next
  ([#472](https://github.com/kuolas/raw-files/issues/472),
  [format notes](formats/cr2/README.md)).

Each format's test data lists the files it is checked on, and which of
them CI downloads: [NEF](formats/nef/test-data.md#2-what-is-committed-and-what-is-downloaded),
[ARW](formats/arw/test-data.md#2-what-is-committed-and-what-is-downloaded),
[JPEG](formats/jpeg/test-data.md#2-the-sample-files),
[TIFF](formats/tiff/test-data.md#2-the-built-files),
[DNG](formats/dng/test-data.md#the-sample-files),
[CR3](formats/cr3/test-data.md#which-files-are-samples) and
[CR2](formats/cr2/test-data.md#which-files-are-samples).

Other formats come in this order. Formats that are alike are together, so
that one makes the next easier to read:

1. **Canon**: the rest of CR2 ([format notes](formats/cr2/README.md)), and the raw data
   of CR3 ([format notes](formats/cr3/raw-data.md)).
2. **Metadata in an embedded JPEG**: Fujifilm's RAF, then Panasonic's RW2,
   with Leica's RWL and the older `.raw` files of both.
3. **TIFF with a MakerNote of its own**: the ORF of Olympus and OM System,
   with ORI, then Pentax's PEF.
4. **Medium format**: Phase One's IIQ, then Hasselblad's 3FR and FFF.
5. **Other TIFF formats**: Samsung's SRW, then KDC, DCR, MOS, ERF and MEF.
6. **Formats with a container of their own**: CRW, MRW and X3F.
7. **HEIF**, the pictures some cameras write in place of a JPEG.

What the formats share was seen in how their files are laid out. How each
stores its raw data is not measured yet, and may change the order. The order
is a plan, not a promise. A change of direction is recorded in the
architecture decisions.

## Releases

One line per release. The [CHANGELOG](../CHANGELOG.md) has each
release's changes.

- **0.1.0**: previews of NEF and ARW files.
- **0.2.0**: their metadata, most of what a viewer or a file renamer
  needs.
- **0.3.0**: focus points, the position the camera records.
- **0.4.0**: plain JPEG files, as a third format
  ([#23](https://github.com/kuolas/raw-files/issues/23)).
- **0.5.0**: the camera's settings
  ([#26](https://github.com/kuolas/raw-files/issues/26)).
- **0.6.0**: a DSLR's autofocus point, placed from a table of the
  body's points ([#57](https://github.com/kuolas/raw-files/issues/57)).
- **0.7.0**: the body's maker and sales name, plain camera and lens
  values, and two D600 focus changes
  ([#49](https://github.com/kuolas/raw-files/issues/49),
  [#33](https://github.com/kuolas/raw-files/issues/33),
  [#62](https://github.com/kuolas/raw-files/issues/62),
  [#63](https://github.com/kuolas/raw-files/issues/63)).
- **0.8.0**: every entry a file records, the first step of full
  metadata ([#50](https://github.com/kuolas/raw-files/issues/50)).
- **0.9.0**: who made a picture and where it was taken, the second
  step of full metadata
  ([#97](https://github.com/kuolas/raw-files/issues/97)).
- **0.10.0**: the API made consistent before full metadata is built on
  it ([#102](https://github.com/kuolas/raw-files/issues/102),
  [#104](https://github.com/kuolas/raw-files/issues/104),
  [#105](https://github.com/kuolas/raw-files/issues/105),
  [#107](https://github.com/kuolas/raw-files/issues/107),
  [#150](https://github.com/kuolas/raw-files/issues/150)).
- **0.11.0**: the rest of full metadata
  ([#50](https://github.com/kuolas/raw-files/issues/50)): more capture
  settings ([#214](https://github.com/kuolas/raw-files/issues/214)), how
  the camera made its JPEG
  ([#230](https://github.com/kuolas/raw-files/issues/230)), the XMP and
  IPTC fields ([#237](https://github.com/kuolas/raw-files/issues/237)),
  what enciphered and encrypted blocks hold, the camera's state and
  Nikon's menu settings among it
  ([#247](https://github.com/kuolas/raw-files/issues/247)), and the lens
  by name ([#263](https://github.com/kuolas/raw-files/issues/263)). Also
  the TIFF pictures cameras write
  ([#302](https://github.com/kuolas/raw-files/issues/302)), the handle
  named `CameraFile`, the layout of a body's points placed on the
  picture, and four things a viewer wrote for itself
  ([#354](https://github.com/kuolas/raw-files/issues/354)).
- **0.12.0**: the raw sensor data of NEF, NRW and ARW files, decoded, and a
  mosaic balanced for a program's own demosaic algorithm
  ([#364](https://github.com/kuolas/raw-files/issues/364)).
- **0.13.0**: DNG as a fifth format, with the raw data it stores as whole
  numbers without loss, and the steps of processing it asks for
  ([#395](https://github.com/kuolas/raw-files/issues/395)).
- **0.14.0**: Canon's CR3 as a sixth format, without its raw data, and Canon's
  MakerNote, in JPEG, TIFF and DNG files too
  ([#420](https://github.com/kuolas/raw-files/issues/420)).
- **0.15.0**: the raw data of Nikon's High Efficiency files, decoded behind a
  Cargo feature, `jpeg-xs`, which is off unless a build turns it on
  ([#461](https://github.com/kuolas/raw-files/issues/461)).
- **Next**: the other [formats](#formats), Canon's CR2 first, as many as
  possible before the developed image. It is a plan, not a promise.

## Open questions

- **When the raw data of CR3 comes.** It comes in the release that reads CR2,
  or in a later one.

Ideas and camera support requests are welcome as
[feature requests](https://github.com/kuolas/raw-files/issues/new/choose).
