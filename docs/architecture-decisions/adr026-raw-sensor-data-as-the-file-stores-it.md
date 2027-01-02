# ADR026: Raw sensor data as the file stores it

- Status: Accepted
- Builds on: [ADR009](adr009-public-api-shape.md), the shape of the
  public API; [ADR010](adr010-decoding-ends-at-a-linear-image.md),
  decoding ends at a linear image;
  [ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md),
  what the file records and what raw-files reads into it
- Date: 2026-12-22
- Revision: 23, 2027-01-02
- Issue: #364; linear raw, several frames, the active area and opcode
  lists, for DNG #395; the raw data of a CR3 #420; High Efficiency #461; the raw
  data of a CR2 #472

## Context

A raw file holds the samples the camera's sensor recorded.
[ADR010](adr010-decoding-ends-at-a-linear-image.md) decided that
raw-files decodes them, and develops them as far as a linear image. It
puts the samples in scope, with their pattern, levels, crop and white
balance. It does not say how a program gets them.

Two kinds of program need them:

- one that has raw-files develop the picture, which needs everything
  development reads;
- one that demosaics for itself, which needs the samples and the same
  facts about them.

We counted what the 498 NEF, NRW, ARW, SR2, SRF and ARQ files in our
copy of [raw.pixls.us](https://raw.pixls.us/) hold, on 2026-12-22. The
copy was made on 2026-11-03. The count read tags and sizes, and decoded
no sample.

| The samples | Files |
|---|---|
| A mosaic: one sample a pixel, behind a color filter array | 473 |
| YCbCr with reduced chroma: Nikon's small raw, Sony's medium and small raws | 21 |
| Red, green and blue at each pixel, from a film scanner | 2 |
| Four samples a pixel, merged from several shots (ARQ) | 1 |
| Encrypted, their layout not yet confirmed (SRF) | 1 |

The files also showed:

- **The pattern.** Every file that records a pattern records a tile of
  2 × 2. One Coolpix body's colors are yellow, cyan, green and magenta.
- **The picture's rectangle.** 122 of the 289 Nikon files record it, as
  CropArea. 127 of the 209 Sony files do, as the DNG standard's
  DefaultCrop tags.
- **The black level.** 159 of the 289 Nikon files record one, and 130
  record none, the D600's among them. The DSC-R1 and Sony's
  bodies from the DSLR-A200 on record one, in an encrypted directory.
- **The white level.** We know of no NEF tag that records one. Sony
  files can record two that disagree, 15360 and 16383.
- **The units.** A recorded level is not always on the samples' scale:
  12-bit samples can come with a black level in 14-bit units.
- **The size.** The largest mosaic has 9600 × 6376 samples. They take
  116.7 MiB at 16 bits each. The ARQ file's
  samples take 324.7 MiB.

We counted the 260 DNG files of the same copy on 2026-12-24, and 973 of
my own beside them. The public files hold:

| The samples | Files |
|---|---|
| A mosaic of whole numbers, uncompressed or as lossless JPEG | 228 |
| Three colors at each pixel, stored in the same two ways | 15 |
| One sample a pixel and no color filter, stored in the same two ways | 5 |
| Floating-point numbers | 6 |
| JPEG with loss | 5 |
| JPEG XL | 1 |

My own hold one layout, a mosaic as lossless JPEG. The DNG files differ
from the others in these ways:

- **Several raw images.** Five pixel shift files hold four mosaics of one
  scene, all of one size.
- **More than one directory of raw data.** Each of my files also holds an
  enhanced image, which a program demosaiced from the mosaic. It has the
  mosaic's size, and comes after it.
- **The levels.** Every number comes from a tag, or from a default of the
  specification. Seventeen files have a black level for each of three
  colors, nine of them in a tile of 2 × 2.
- **The active area.** On 90 files, the part of the sensor that light
  reaches leaves a border. The pattern, the black levels and the crop count
  from its corner.
- **Opcode lists.** An opcode is a step of processing that the file asks a
  reader to do, such as multiplying by a map of gains. 138 files hold one or
  more. On 46 public files and 947 of mine, one is not marked as optional.
- **The pattern.** One file has a tile of 6 × 6.
- **The size.** The largest takes 369.6 MiB, with three samples a pixel.

The 110 public CR3 files hold a mosaic in a compression of Canon's own, which the
published description of the format calls CRX. It is lossless on 59 files and
lossy on 51. Each file also has a small raw image. For Dual Pixel RAW, 16 files
hold a second one at full size. We read what the files say of this data, on
2026-12-29, and decoded none of it.

The 138 public CR2 files store their raw data as lossless JPEG. We decoded them all
with a script of our own, on 2027-01-01. 107 hold a mosaic. The other 31 are small
raws, with luma and two color differences. They showed:

- **The layout.** The samples of the JPEG fill the image in vertical slices, one
  after the other.
- **Several raw images.** One file, of Dual Pixel RAW, holds a second mosaic of the
  first one's size. Above its black level it has half the first one's signal. So it is
  an image of its own, and not a difference.
- **The black level.** 98 mosaics record four numbers, one for each color, and two
  more a single one. Seven record none. The samples no longer have the differences
  between the four.
- **The white level.** 93 mosaics record one, and 57 of these have clipped samples. They
  clip at that level on three files, above it on 40 and below it on two. On the other 12 the
  level is not on the samples' scale.
- **The white balance.** The samples of a multiple exposure seem to be balanced
  already. One of the two such files shows it. The numbers of a small raw hold a white
  balance too. It need not be the one as shot, and the file records which it is.
- **The small raws are linear**, on the 28 that could be compared with the small
  picture beside them. Nikon's and Sony's are not.

The format notes give the layouts
([NEF](../formats/nef/raw-data.md), [ARW](../formats/arw/raw-data.md),
[DNG](../formats/dng/raw-data.md), [CR2](../formats/cr2/raw-data.md),
[CR3](../formats/cr3/raw-data.md)).

We read how other libraries give raw data, in their documentation alone,
on 2026-12-22. The pages of LibRaw and Android state no version:

- **The call.** rawler 0.8.0, rawloader 0.37.2 and libopenraw
  0.4.0-alpha.13 each return an owned `RawImage` from one call.
- **The kinds of image.** rawler and rawloader have one type for a
  mosaic and for RGB, with a count of components a pixel. So has rawpy
  0.28.0, whose calls for one sample are "Only usable for flat RAW
  images".
- **The samples.** rawler and rawloader wrap them in an enum,
  `Integer(Vec<u16>)` or `Float(Vec<f32>)`.
- **The border.** rawpy's `raw_image` "Includes margin", and its sizes
  say where the picture lies. rawler gives an `active_area` and a
  `crop_area`. Android's camera2 states the origin: "(0,0) is the
  top-left of the full pixel array".
- **The levels.** rawpy gives a `white_level` and a
  `camera_white_level_per_channel`, "read from raw file metadata, if it
  exists".
- **Damage.** LibRaw keeps a "count of non-fatal data errors (out of
  range, etc)". kamadak-exif 0.6.2 can return a partial result with the
  errors it met.
- **The cap.** The default is 512 MiB in image 0.25.10 and 256 MiB in
  tiff 0.11.3.
- **The planes.** v_frame 0.7.0 holds a video frame as a luma plane, two
  chroma planes and a `subsampling` value.

The DNG standard (1.7.1.0, chapter 5) maps stored raw values to linear
reference values. They "encode zero light as 0.0, and the maximum useful
value" as 1.0. Its steps are linearization, black subtraction, rescaling
and clipping, and none of them balances the white.

## Decision

We will give **the samples as the file stores them, decoded and not
developed, in one owned image that holds what the file says about
them**: their size, pattern, levels, crop and white balance.

- **One call.** `CameraFile::read_raw_image` decodes the raw data and
  returns `Result<Option<RawImage>>`. The image no longer needs the
  file. A file that holds no raw data, a JPEG or a TIFF picture, gives
  `Ok(None)`, as [ADR009](adr009-public-api-shape.md) says of what a
  file does not contain. So an error always means that something went
  wrong.
- **A list of frames, for a file with several.** A raw frame is one of the
  raw images a file holds of one scene. `CameraFile::raw_frames` lists them
  in the order of `Entries::directories`, and `CameraFile::read_raw_frame`
  reads one, as
  `previews` and `read_preview` do. A `RawFrame` gives its size and the
  `Directory` that describes it, whose entries say more. The DSLR-A100's has
  none, nor has a CR3's, so that is an `Option`. A picture lists no frame.
  `read_raw_image` gives the first, and the sizes in `Metadata` are the first
  frame's.
- **A NEF or an ARW lists one frame**, the raw image whose size is the raw
  size ([ADR011](adr011-metadata-from-standard-tags.md)). A small copy
  beside it is no frame. A raw file whose raw directory cannot be read lists
  none, and `read_raw_image` gives the error.
- **A CR3 lists one frame**, its full-size raw image, whose size is the raw size
  ([ADR011](adr011-metadata-from-standard-tags.md)). A file with no raw size lists
  none, and `read_raw_image` gives the error. The small one is no frame, as
  no smaller copy is. The second image of a Dual Pixel RAW file is not listed. It has
  the size of the first and no directory either, so nothing would tell the two
  apart. Nor was it decoded, to show that it is what a CR2's is.
- **A CR2 lists one frame, and a second where a directory describes one.** Canon's
  header gives the offset of the raw directory. Two tags are on raw directories alone,
  0xC5D8 and 0xC5E0
  ([CR2 notes](../formats/cr2/container-and-previews.md#which-directory-has-raw-data)).
  - The first frame is the directory of the chain at that offset, if it has both
    tags. Its size is the raw size. A file without such a directory, or without a raw
    size, lists no frame, and `read_raw_image` gives the error.
  - The second is the next directory of the chain, if it has both tags and gives a
    size. That is its size, and its data is checked against its own tags. The
    `Directory` of each tells the two apart.
  - Canon's SensorInfo gives the size of the first frame and the picture's place in it.
    That place is the crop of the second frame too, when it has the same size. In one of
    another size nothing says where the picture lies, and it has no crop.
  - The one file with a second frame is a Dual Pixel RAW file. That frame is no other
    shot. It holds about half the light of the first. `CameraSettings::dual_pixel_raw`
    tells such a file from one with several shots.
- **A DNG's frames are the raw images at full size**: its directories with
  NewSubfileType 0 whose samples are a mosaic or linear raw. An enhanced
  image is no frame, nor is a smaller copy. A directory that gives no width
  or height is passed over, so that a damaged one hides no other.
- **A frame is listed whether or not raw-files decodes it.** A DNG that takes
  a reader of a newer version of the specification lists its frames too. Their
  sizes are as sound as `Metadata::raw_size`, and reading one gives the error.
- **Two frames are equal when their size and their directory are.** A frame
  that another file gave reads the equal one of this file, or gives
  `Malformed` when there is none. No byte of this file is wrong then, so the
  error has no offset.
- **Four kinds of image.** `RawImage` is a `#[non_exhaustive]` enum of
  four records:
  - `Mosaic` holds samples behind a color filter array;
  - `LinearRaw` holds every color at each pixel, linear and in the camera's
    own colors;
  - `Monochrome` holds one sample a pixel, with no color filter;
  - `YCbCr` holds a picture the camera already demosaiced, as luma and two
    color differences. A white balance is in its numbers.

  Each has the getters that are true of it. What a caller needs before it
  reads a sample is also a method of `RawImage`: the size, the active area, the
  crop, the opcode lists and the damage. A program that had to match on the
  kind for a list would need an arm for kinds added later, and that arm could
  only say that there is none.
- **Linear raw keeps a pixel's samples together**, as every file stores
  them. `LinearRaw` takes one to four colors a pixel, and its `colors` says
  which color each sample is. A DNG has red, green and blue. The DNG
  specification also lets a file store a plane for each color, which no file
  does. raw-files brings such planes together.
- **Samples through an enum.** `Samples` is a `#[non_exhaustive]` enum
  of sample kinds, with unsigned 16-bit samples as its one kind. They
  lie in rows from the top, with no padding, and are not scaled to 16
  bits. A curve the file stores for its samples is applied as part of
  decoding, and so is a DNG's LinearizationTable. The bit depth is then that
  of the largest number the table gives. The image gives its buffer up
  without a copy. Three Coolpix bodies store samples of 12 bits in the upper
  bits of 16-bit words, and a half below
  them where the camera filled in a sample. The words are given as stored, with
  a depth of 16 bits.
- **The whole stored grid.** An image of any kind holds the stored
  grid, the border included. Its size is what the file records for its raw
  data, and `Metadata::raw_size` is that of the first frame. Sony's lossless
  tiles hold more: they are whole, whatever the size of the raw data in them. Sony's
  SonyRawImageSize gives that size, and what the tiles hold past it is not
  given. The DSLR-A200 and seven bodies after it store 8 rows more than their raw
  directory says, and they are ordinary samples. A block in Sony's private
  directory records the size of the sensor, which counts them. So that is the
  size. A CR2's is the one that Canon's SensorInfo gives. Each of its samples is given
  at the place where the file has it.
  `default_crop` gives the picture's `Rectangle` in it. It is `None` when
  the file records no rectangle inside the grid.
- **The active area is given beside the crop.** `active_area` is the part of
  the grid that light reached, on `Mosaic`, `BalancedMosaic`, `LinearRaw` and
  `Monochrome`. It is `None` when the file records none. A program that
  demosaics for itself leaves the samples outside it out of the picture. A CR2
  records none. The masked border that 19 of the files record is a narrow part of
  what is dark, and not the whole of it.
- **The DSLR-A100** has no raw directory. The same kind of block gives its size,
  the length of its data and its gains, and its public file is the evidence for
  the rest. Its samples and its JPEG show the pattern, RGGB. The data holds one
  column more than the block says, and it is the last one stored. It is not
  given. A file whose block differs in anything but the gains and the length is
  refused.
- **One origin.** Every coordinate counts from the grid's top-left
  sample: those of the crop, the active area, the pattern and the black
  levels. A crop therefore never shifts the pattern. DNG counts the crop, the
  pattern and the black levels from the active area's corner. raw-files
  shifts them to the grid's. The areas and places in an opcode's parameters
  are given as the file records them. `GainMap::gain_at` takes a place of the
  grid and the active area, as the levels and the pattern take a place of the
  grid.
- **The pattern.** `CfaPattern` gives the `CfaColor` at any position of
  the grid. It is the pattern the samples have. Two Coolpix bodies record one
  that is a row off, as their samples and pictures show, and get the right one. A CR2
  names its pattern by a code, and the files show two codes.
  `Mosaic::layout` says whether the places form a rectangular grid or a
  staggered one, by the names of DNG's CFALayout. The samples are stored the
  same way in both.
- **A tile is lent, not copied.** `CfaPattern` and `BlackLevels` each hold a
  tile and give it as a slice. They are `Clone` and not `Copy`, and the getters
  of an image return them by reference. So `mosaic.pattern().colors()` lasts as
  long as the image, and a larger tile can follow without a break.
- **The levels are a pair**, as
  [ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)
  has it:
  - `black_levels` and `white_level` are the levels to develop with, on
    the samples' scale;
  - `recorded_black_levels` and `recorded_white_level` are what the file
    records, in its own units.

  `LinearRaw` has a tile of black levels and a white level for each sample of
  a pixel. A black level that differs by column or row, as DNG's
  BlackLevelDeltaH and BlackLevelDeltaV have it, is part of `BlackLevels`.
  `BlackLevels::level_at` adds the difference. A difference can be negative, and
  take a level below zero. Every level is a finite number. A DNG gives
  differences for its active area alone. raw-files gives the border the smallest
  of them, so that the largest level of the grid is the active area's.

  Where a DNG records no level, the specification's default is the level to
  develop with, unless a table changes the scale
  ([ADR028](adr028-reading-a-published-format.md)). A NEF, an ARW or a CR2 may
  record no level to develop with. raw-files then gives the one it measured on
  sample files of the body. The format notes give the files and the
  method ([measured levels](../formats/measured-levels.md)). It covers the
  bit depth, the compression and the ISO settings of those files, and no
  other file. No level is copied from another project's table
  ([ADR017](adr017-per-body-tables-measured-by-the-project.md)). A body
  with no tag and no measured level gives `None`.
- **An image's optional values are set in place.** A `set_…` method of
  a decoded image takes `&mut self`, and a refused value leaves the image
  as it was. raw-files' other records are built with `with_…` methods, which
  take the record and lose it with a refused value. Such a record is a few
  numbers. A decoded image is up to hundreds of MiB, and a program sets a
  level on one that a file gave.
- **The samples are set in place too.** `set_samples` puts others in a
  `Mosaic`, a `LinearRaw` or a `Monochrome`, and leaves the rest as it was. The
  first opcode list comes before the levels, so a program that does it has to
  balance the samples it gives. Built again by hand, the image would lose any
  value that a later version of raw-files adds.
- **What a white level means.** From it on, a sample may be clipped. The
  colors of an image do not all clip at one value, nor do all files of a
  body. So a measured white level is the lowest value at which any color of
  any measured file clips.
- **Sony's white level is the DNG standard's WhiteLevel**, where a file
  records it. The samples of every uncompressed or lossless file that has it
  and shows clipped highlights clip at that value. Sony's own WhiteLevel, in the encrypted
  directory, is 15360 on every file. No file's samples clip there, and those
  above it still measure light. A number that never changes says nothing of a file.
  So it is no level of this pair, and raw-files does not give it
  ([ARW notes](../formats/arw/raw-data.md#white-level)).
- **Canon's black level is four numbers as recorded, and one to develop with**
  ([CR2 notes](../formats/cr2/raw-data.md#the-black-level)).
  - `recorded_black_levels` gives each of the four at the places of its color. Where
    the file records the average alone, it gives that one, for the whole grid.
  - `black_levels` gives the average that the file records, at every place. That is
    where the samples without light lie. Where no average is recorded, it is the
    mean of the four.
  - Where samples of 12 bits come with version 5 of Canon's record, ColorData, its
    levels are in units of 14 bits. So the level to develop with is a quarter of the
    recorded one. Three files are so. Other versions record it on the samples' scale.
- **The second raw frame of a CR2 has the levels and the gains of the first.** The file
  records them once. In the one public file, the second frame has the same black level, and
  each color about half of the first's signal
  ([CR2 notes](../formats/cr2/raw-data.md#9-the-second-raw-image)).
- **Canon's white level is given as recorded, and not to develop with**
  ([CR2 notes](../formats/cr2/raw-data.md#the-white-level)).
  - `recorded_white_level` gives the higher of the two that a file can record, in
    the file's own units. It is what the camera wrote, and the samples need not clip
    there.
  - `white_level` is `None`, unless one was measured on files of the body. That
    holds also where the file records one. On 40 of the 57 files with clipped samples
    it would give up light that the samples measure. On an EOS 50D it is above the value
    where they clip, and nothing in the file says so.
  - It is unlike Sony's own WhiteLevel, which is given in neither place. Canon's has
    46 values on 93 files, and a file records no better one. Where a file of Sony's
    records a level that its samples confirm, that one is given.
- **Where a curve gives the samples, they clip at its step under the
  recorded white level.** Sony's lossy compression stores 16383 and 16380 as
  one code, whose sample is 16372. So that is the level to develop with. The
  coding is lossy: a clipped sample beside dark ones can come out above that
  level, and likely also below it, by up to 256. A DNG's table is such a
  curve. On eight files it ends below the recorded white level. We read the
  samples of six. Five have clipped ones, which lie at the table's last number.
  Without a table, a DNG's white level is the recorded one, also where it is
  above every sample. The specification says it is on their scale.
- **Sony's encrypted directory**, which holds the black level, is read with
  the raw data and never when the file is opened.
  `CameraFile::entries` does not list it
  ([ADR025](adr025-enciphered-and-encrypted-blocks.md)).
- **The white balance as shot.** `white_balance_gains` gives the numbers
  that balance the colors as the camera would have, and `None` when the
  file records none. The plain words "white balance" stay with the
  camera's setting. A DNG's come from AsShotNeutral. One that records
  AsShotWhiteXY in its place gives none, since turning it into gains takes
  the color model. A `Monochrome` has no gains. A CR2's come from Canon's
  ColorData, and on the PowerShot G9, which writes none, from its WBInfo
  ([CR2 notes](../formats/cr2/raw-data.md#7-the-white-balance)). A multiple exposure
  in a CR2 gives none, although the file records some. Its samples seem to be
  balanced, so a program would balance them twice.
- **A balanced mosaic.** `Mosaic::balanced` gives a `BalancedMosaic`, a
  type of its own, for a program that demosaics for itself. It holds
  floating-point samples, the pattern and the rectangle:
  - the black level is removed and the samples are rescaled, as the DNG
    standard's black subtraction and rescaling do. As there, each place
    has its own black level, and the whole grid has one scale: the range
    from the grid's largest black level to the white level becomes 1.0;
  - each color is then multiplied by its gain, which the caller passes;
  - nothing is clipped, where the standard clips at 1.0. Negative
    values are kept, and each color's clip point, its gain, is given.
    Every sample at the white level or above reaches it.

  The gains are always an argument, so this record sets no default
  white. An image with no black or white level is refused with a
  `ValueError`, and so is one whose white level is not above its black
  level. A program that has levels of its own sets them first. The
  balanced mosaic also says what damage its mosaic had, since a demosaic
  algorithm may be given nothing else.
- **Opcode lists are given and never applied.** `opcode_list` gives each of
  a DNG's three lists, on `Mosaic`, `LinearRaw` and `Monochrome`. An `Opcode`
  has its number, its name where the specification has one, its version, its
  flags and its bytes. `Opcode::parameters` reads those bytes, for the six kinds
  that decoded files hold. They are the file's own numbers, and bytes that do not
  hold a kind's layout give `None`. `GainMap::gain_at` works out the gain of one
  sample, since a map stores only a few. Each list asks for something this image does not do:
  - the first changes the numbers as stored, before the linearization table.
    The samples of a file with such a table are already past that point;
  - the second works on the samples after the levels. A map of gains there
    would leave `BalancedMosaic` without one clip point for each color;
  - the third works on the demosaiced picture. That is development, and
    [ADR010](adr010-decoding-ends-at-a-linear-image.md) leaves lens
    correction out of raw-files.

  `BalancedMosaic` gives no list, since it is at none of these three points.
- **A list that is not whole says so.** A list can hold a step the file says not to
  leave out. One that ends before its last opcode gives those that are whole,
  and `OpcodeList::missing_opcodes` says how many are not. So does one longer
  than `Limits::max_value_bytes`, which is read up to that cap. These give no list:
  - a value too short for the count of its opcodes, since nothing says that one
    is missing;
  - a value of another type than the specification's bytes;
  - a value that runs past the end of the file. Its entry is left out like any
    other, and `Entries::skipped_entries` counts it.
- **YCbCr as three planes.** The luma and the two chroma planes are
  given at their stored sizes, with how the chroma is reduced. The
  image's size is the luma's. No sample is filled in, and none is
  converted to RGB.
- **Canon's small raws are such an image**, its planes as the stream codes them.
- **What the numbers of a YCbCr image are differs by maker.** The docs of `YCbCr`
  say it for each:
  - Nikon's and Sony's are not linear, and have a white balance applied.
  - Canon's are linear. The white balance in them can be another than the one as
    shot. ColorData records the gains of both
    ([CR2 notes](../formats/cr2/raw-data.md#the-balance-in-the-numbers)).
    `YCbCr::applied_white_balance_gains` gives those in the numbers, and
    `YCbCr::as_shot_white_balance_gains` those as shot. They are for red, green and
    blue. So a program first turns the planes into these colors. Then it divides by
    the first gains, and multiplies by the second.
  - Both are `None` for Nikon and Sony. Their numbers are not linear, so a program
    could not use them so.
- **The chroma's zero.** `chroma_zero` gives the number of a place without
  color, one for both planes.
  - For Sony it is what the file records: 16384 in ReferenceBlackWhite, on every file
    we have.
  - A CR2 records none, and the files show it. It is 16384 too. On the 28 files that
    could be compared with the small picture beside them, a place without color lies
    within 8 of that number.
  - It is `None` for Nikon's small raw, which records none. Two files are too few to
    show it.
- **No level of the luma is given.** Sony's ReferenceBlackWhite records 0 for
  black and 16383 for white. No file's luma starts at the one or clips at the
  other, so they are no levels to develop with. `CameraFile::entries` lists the
  tag. Canon records none. Its files show a black of 0, but for the one of an EOS
  40D, where it is 512. The docs say so, and one file is too few for a level of that
  body.
- **Canon's YCbCr samples take 15 bits**, as their JPEG says.
- **Sony's YCbCr samples take 15 bits**, though each tile's JPEG says 16. No
  sample of a file is above 15 bits, and the chroma's zero is their middle. A
  sample above them is out of range, and counted.
- **Damage is reported on the image**, as a damaged directory is listed
  as skipped ([ADR023](adr023-every-entry-a-file-records.md)).
  - A wrong structure is an error of kind `Malformed`, and gives no
    image. Examples are a strip outside the file and a curve that does
    not cover its range. Two more are of a CR2: slices that do not add up to the
    image, and a JPEG with another count of samples than the image has.
  - A JPEG whose headers do not hold together is one too, in a CR2. In a DNG or a Sony
    file it costs the samples of its strip or tile, and the others are given. A CR2
    has one JPEG for the whole image, so no sample would be left. Its header also
    tells a mosaic from a small raw.
  - Damage inside the data does not fail the read. A value outside its
    range takes the nearest value inside it and is counted. A sample
    that cannot be decoded is left at zero and counted.
  - `damage` gives both counts and where the damage starts. It is
    `None` when decoding met none.
  - A limit that is a step of decoding is no damage, and is not counted. The last
    step of High Efficiency holds each value to a range, and sound files go past
    both of its ends
    ([the notes](../formats/nef/high-efficiency.md#11-the-last-step)).
  - A wrong value inside the range is not counted, since nothing tells it
    from a sound one. We know of no checksum in a NEF or an ARW. A DNG can
    record one, and raw-files does not check it
    ([ADR028](adr028-reading-a-published-format.md)). The docs of `RawDamage`
    say so.
- **Memory is bounded.** `Limits::max_raw_image_bytes` bounds the bytes
  of the decoded samples, 512 MiB by default. A larger image is refused
  with `LimitExceeded`. Compressed data is read in pieces, so it needs no
  cap. Nor do the values a decoder works on beside the samples, if the width of
  the image bounds them. For High Efficiency these are the coefficients of one
  slice, which is 64 rows, and of the few rows that the next one shares with it.
  A balanced mosaic takes twice the bytes of its mosaic, and the
  same cap bounds its samples, counted on their own. `Mosaic::balanced`
  takes the `Limits` as an argument. It reads no file, so above the cap it
  gives a `ValueError`, as for any argument it refuses.
- **What is refused.** A raw layout raw-files does not decode gives an
  error of kind `Unsupported`, and the file's previews and metadata
  still read. These are refused:
  - Nikon's High Efficiency and High Efficiency\*, in a build without the Cargo
    feature `jpeg-xs`. With it, those whose header is not the one of the files, or
    whose size is of a kind that no file shows
    ([ADR029](adr029-high-efficiency-by-our-own-decoder.md));
  - ARW 6.0, whose decoding raises legal questions
    ([ARW](../formats/arw/open-questions.md#1-decisions-for-the-maintainers));
  - CRX, the compression of a CR3's raw data, lossless or lossy, whose decoding
    needs a decision on its sources first. The error names it;
  - a CR2 whose JPEG has another shape than the five of the public files, by its
    components, its sampling and its bits
    ([CR2 notes](../formats/cr2/raw-data.md#1-the-stream)). So is one whose pattern
    has another code than the two. The error names the shape or the code. A CR2 is
    also refused where its JPEG has another predictor than the files', leaves out
    bits or restarts, and where its data lies in several strips. The JPEG standard
    describes the first three, but no specification says that a CR2 follows it, and
    the small raws do not;
  - ARQ and a film scanner's NEF, whose samples a `LinearRaw` can hold,
    until a decoder reads them, and SRF, until its layout is confirmed on a
    file;
  - a DNG's floating-point numbers, whole numbers of more than 16 bits, JPEG
    with loss, JPEG XL, and VC-5, the compression of GoPro's GPR files. Nor is
    a DNG decoded with another count of samples a pixel than one or three;
  - a layout that only another program's source describes, until a file
    shows it ([ADR013](adr013-clean-room-and-third-party-code.md)).

  Within these bounds, a layout that the DNG specification defines and no
  file shows is decoded ([ADR028](adr028-reading-a-published-format.md)).

Rejected:

- **A description first, then the samples into the caller's buffer**, as
  previews are read. The samples would travel apart from what describes
  them, and development would take two arguments. `Metadata` already
  describes the raw data without decoding it.
- **`Unsupported` for a file with no raw data.** A JPEG would get the
  error that a raw file raw-files cannot decode gets.
- **One record with a value naming its layout**, as rawler and rawloader
  have. A caller could read YCbCr samples as a mosaic without a check,
  and a mosaic's pattern and levels would be optional.
- **One `LinearRaw` with one sample a pixel or three**, as DNG has it. The
  colors and the gains would mean nothing on a monochrome camera's file.
- **Three planes for linear raw.** No file stores them, and every file would
  be copied.
- **A count of samples a pixel** beside `LinearRaw::colors`, whose length it is.
- **`Rgb` as its name.** ARQ has four samples a pixel, and
  `PreviewFormat::Rgb8` already means a rendered picture's pixels.
- **A balanced `LinearRaw`.** It would be nearly the developed image, in a
  second shape. A scaled `Monochrome` would be it, since nothing is left to
  demosaic or to balance.
- **The samples lent as `&mut`.** A program could write one that does not fit in
  the image's bit depth, and the slice would hold it to one kind of `Samples`.
- **The levels, the gains and the bit depth on `RawImage`.** The levels have two
  shapes. No gains would mean "unknown" for a mosaic and "nothing to balance"
  for a `Monochrome`. A floating-point image would have no bit depth.
- **A count of frames, and a read by number.** Each fact about a frame, such
  as its size, would take a getter with a number of its own. A number past
  the end would need an answer.
- **A frame that also holds its directory's place in the file**, so that one of
  another file is refused more often. It would still not be a tie to the file,
  and two frames that look the same would not be equal.
- **The first frame alone.** The other three shots of a pixel shift file
  would be out of reach.
- **Both images of a CR3's Dual Pixel RAW as frames**, told apart by their place in
  the list. A frame reads the equal one of its file, and the two would be equal.
- **A CR2's second raw image left out, as a CR3's is.** Its directory tells it from
  the first, and the file shows what it holds.
- **A kind on `RawFrame`**, such as another shot or half of each pixel. raw-files
  does not know why a DNG has several frames, so it could not say the kind of
  theirs.
- **The largest raw directory as a DNG's frame**, as in a NEF or an ARW. An
  enhanced image can be as large as its mosaic. Only their order in the file
  would then tell the two apart, where NewSubfileType says it.
- **The opcode lists as entries alone.** Every program would write the same
  reader for them. One that did not would never learn that a list holds a
  step the file says not to leave out.
- **An error for an opcode list longer than the cap.** It would cost the
  samples, for a list that raw-files does not apply.
- **No list where one is cut short or longer than the cap**, as with other
  values. A program could not tell it from a file that asks for nothing.
- **Opcodes applied as part of decoding.** The samples would no longer be
  what the file stores.
- **A getter of its own for the black level's differences.** A program that
  did not know of it would take `BlackLevels::level_at` for the whole level.
- **No level below zero**, whatever the differences. A DNG's BlackLevel is 0 by
  default and its differences are signed, so a sound file would lose its black
  level.
- **The active area's largest black level as the scale of a balanced mosaic**,
  as the DNG standard has it. A clipped sample of the border could then come out
  below its color's clip point.
- **The active area as the crop of a DNG with no crop tags.** The file does
  not say that it is the picture.
- **A plain slice of 16-bit samples.** It is the simplest thing true of
  every NEF and ARW file. A floating-point image, such as a DNG file can
  hold, would break it.
- **The whole size of Sony's lossless tiles**, as LibRaw's
  `unprocessed_raw` gives it. Past the size Sony records lie a few columns
  close to copies of the last two, and then zeros: 4 to 22 of every 100
  samples of a file. A zero in an image means a sample that is missing.
- **The samples of an EOS-1D Mark III two columns further left**, as LibRaw gives
  them. The first two samples of a row do hold light of the row above. But the
  borders that the file records fit its picture only where the samples are stored.
- **The tiles up to their last column that is not zero.** It is as wide as
  the body's uncompressed files are. But no tag says where it ends.
- **The size the raw directory says for the DSLR-A200's raw data**, 2600 rows.
  Samples that are as sound as the others would be thrown away. The DSLR-A100,
  whose block says the same as the DSLR-A200's, would come out larger.
- **All 3881 columns of the DSLR-A100**, with the pattern GRBG, as LibRaw gives
  them. No tag records that width.
- **2607 rows for the DSLR-A100.** Every second sample of its last row belongs
  to another place. But the file records 2608 rows, the other half of the row
  is sound, and the row lies outside the picture.
- **Counting those samples as missing.** A sound file would report damage.
- **Those three bodies' samples shifted to 12 bits.** The halves would be lost,
  and the samples no longer be what the file stores.
- **A pattern and black levels that are `Copy`**, given by value. A slice of
  one could not outlive the statement that asked for it. The black levels take
  152 bytes, copied at each call.
- **Only the picture, with the pattern shifted to match.** The border is
  lost, and a file that records no rectangle comes whole anyway.
- **One getter whose value names its source**, for the levels. It would
  be a second shape for what ADR021 settled, and the file's own units
  would be lost.
- **Only the levels the file records.** A D600 file would give no black
  level.
- **Canon's four black levels to develop with.** They would put into the samples a
  difference that the camera has taken out.
- **Canon's average as the recorded black level.** The four that the file records
  would be lost.
- **A black level from a CR2's masked border.** Only 19 files say where it is, and a
  program can work one out from the samples it gets.
- **Canon's recorded white level to develop with**, for every body or for all but
  those where it is known to be wrong. Of the 93 files that record one, 36 have no
  clipped sample that could show a wrong one.
- **No recorded white level for Canon**, since the samples do not confirm it. A
  program would not learn of a level that differs from file to file.
- **Canon's levels scaled by the bit depth alone.** Other files of 12 bits record
  their black level on the samples' scale.
- **Sony's own WhiteLevel as the recorded one**, beside the DNG tag's as the
  one to develop with. It is the same number on every file, and the DNG tag's is
  recorded too.
- **The top of the 14-bit scale** for a Sony file with no DNG WhiteLevel.
  Files of such bodies clip at 16383, 16380, 16376 and 16368. A level above
  where the samples clip would make clipped ones pass for measured.
- **The recorded white level as it is**, for samples that a curve gives.
  Clipped samples lie below it and would pass for measured.
- **The lowest number a clipped sample decodes to**, for such samples. It
  puts the coding's error into the level of every file, and gives up light
  that most blocks measure exactly.
- **The value at which most of a body's files clip**, as its measured white
  level. Samples that others clip lower would pass for measured. My D600's
  blue clips at 15406 in some files and at 16383 in others.
- **The white level found in each file.** A file with no clipped sample shows
  none, and two shots of one body would be scaled differently.
- **A white level for each color.** It would keep the light that some colors
  measure above the lowest one. But which value a color clips at varies by
  file, and no tag that raw-files knows of says it.
- **A measured level for every file of its body.** The level depends on the
  bit depth, the compression and the ISO setting. A level can be added later
  without a break, where one taken back is a loss.
- **`white_balance` for the gains**, or `white_balance_multipliers`. The
  first is one word for a setting and for numbers. The second is long.
- **The pattern as those two bodies record it.** Every color would come out
  wrong, with nothing to show it. `CameraFile::entries` lists the tag.
- **`FilterPattern` or `ColorFilterPattern`** for the pattern. "Filter"
  alone also means a lens filter, and the second is long. The standards'
  own name is CFAPattern.
- **`Rect`.** Other libraries use it, but no type name of raw-files is
  shortened.
- **The balanced mosaic only with development.** A program with a
  demosaic algorithm of its own would write these steps itself.
- **`with_…` methods that take the image**, as the other records have. A
  refused level cost the decoded samples. A program that wanted to go on had
  to copy them first.
- **An error that hands the image back**, as `String::from_utf8`'s does. The
  error would keep hundreds of MiB alive wherever it is passed on.
- **A type for the white level, checked when it is built**, as `BlackLevels`
  is. It would serve the white levels alone: whether a crop, a gain or a count
  of damage is sound depends on the image.
- **Linear values without a white.** Such a program would still multiply
  by the gains and work out each color's clip point.
- **A balanced mosaic as shot by default.** It would set a default white
  here, which belongs to development. It would also fail on a file that
  records no gains.
- **An option that makes damage an error.** A switch set when the file
  is opened would change a read made later, and every decoder would be
  tested both ways. A caller that wants this refuses an image whose
  `damage` is not `None`.
- **Damage always an error.** One bad block would lose the picture.
- **A cap of 256 MiB**, twice the largest mosaic. The ARQ file's samples
  take more, so the default would have to be raised to read such a file.
- **Caps on the width and the height.** They limit a shape, where
  `Limits` bounds allocations.
- **A balanced mosaic under no limit**, since its mosaic was read under
  one. At the default cap, one file could take 512 MiB and then 1 GiB
  more.
- **A mosaic that remembers the cap it was read under.** It would hold a
  policy beside its samples. One built by a program would need a cap from
  somewhere, and two mosaics of the same samples might not be equal.
- **The default limits, with a second method for others**, as `Xmp` and
  `Iim` are read from bytes. The short call would pass a cap the program
  had lowered, and refuse an image read under a raised one.
- **A cap of its own for the balanced mosaic.** A program that bounds
  memory would have two caps to set for one use of it.
- **A scale for each place of the black levels' tile.** The white level
  would be exactly 1.0 at every place, but equal light would give unequal
  numbers at two places of one color.
- **Canon's small raws as a `LinearRaw`**, since they are linear. The file does not
  hold red, green and blue. The way back to them differs by body, and Canon has not
  described it.
- **`white_balance_gains` for the gains of a YCbCr image**, those in it or those as
  shot. On a mosaic that name gives gains still to apply. A program would balance
  such an image twice.
- **One getter for the gains still to apply to a small raw**, those as shot divided by
  those in it. No file records that number.
- **The gains in a small raw alone.** They tell a program that the balance is not the
  one as shot, and not how to get there.
- **Three samples a pixel for YCbCr**, the chroma repeated. It gives
  samples the file does not hold, in up to twice the memory.
- **The chroma's zero as half the range**, 2 to the power of the bit depth
  less one. It is so on the files we have. But an image that a program builds
  may have any depth that holds its samples, and would get a zero that nobody
  gave. Canon's is given because its files show it.
- **A zero for each chroma plane.** Every file records the same number for
  both.
- **A recorded zero beside one to develop with**, as the levels have. The one
  recorded is on the samples' scale already.
- **2048 as the zero of Nikon's small raw.** No tag records it. We have two
  files, and only one shows gray places to measure it on. A zero can be added
  later without a break, where one taken back is a loss.
- **The recorded levels of Sony's luma**, given as they are. A program would
  take 16383 for white, and lose light that the files hold above it.
- **16 bits for Sony's YCbCr samples.** A wrong sample, such as damage gives,
  would pass for a sound one.

## What this decision does not cover

- **Development**: the demosaic algorithm, highlights, the color model
  and the white it balances with, which are
  [ADR010](adr010-decoding-ends-at-a-linear-image.md)'s subject.
- **How High Efficiency is decoded, and from which sources.** That is
  [ADR029](adr029-high-efficiency-by-our-own-decoder.md)'s decision.
- **ARW 6.0.** It needs a decision of its own on its legal questions first.
- **How CRX is decoded, and from which sources.** What is known of it was
  published by people who studied the files, not by Canon.
- **The second image of a CR3's Dual Pixel RAW.** It waits for the decoding of CRX,
  which shows whether it is an image like a CR2's. Listing it also takes something more
  in `RawFrame` that tells two frames of one size apart, such as the track.
- **An RGB conversion of YCbCr.** The readers disagree on it, and it
  waits for files that show which is right. Sony's files record the
  coefficients of the luma, and no more of it. Canon's record none, and the CR2 notes
  give what the files showed.
- **The black and the white of a YCbCr image's luma.** They wait for files
  that show them, as does a chroma zero for Nikon's small raw. For Canon's black,
  more files of an EOS 40D would.
- **Where a chroma sample lies between the places it goes with.** Sony's files
  record it, in YCbCrPositioning. A getter can be added without a break.
- **A YCbCr image whose chroma halves an odd side.** No file has one, and it is
  refused.
- **A second sample kind.** It joins `Samples` when raw-files decodes data
  that needs one, such as the floating-point numbers some DNG files hold.
- **The color a DNG records**: its matrices, illuminants and profiles. They
  belong to development, and are entries until then. So are its masked areas,
  its scale and the further crop a user can undo.
- **What the parameters of an opcode mean for a picture.** raw-files reads
  them. A program that applies them follows the specification.
- **Where the places in the first list's opcodes count from.** The specification
  does not say, and no file measured shows it. In the other two lists they count
  from the active area's corner, as the format notes show.
- **Each type's full signatures.** The API documentation gives them, by
  the rules of ADR009.
- **How a level is measured.** The format notes give the method beside
  each value.
- **Sony's own WhiteLevel.** A getter of its own can give it when a program
  needs it.
- **Whether the six columns a D100 file stores past its recorded width belong
  to the grid.** Three of them are picture, and no tag counts them. The answer
  waits for what more files show they hold. `Metadata::raw_size` follows it, so
  it always agrees with the image's size.
- **The half of the DSLR-A100's last row that is out of place.** The image gives
  it as it is stored, and reports no damage. A second file would show whether
  it always is so.
- **A crop for a body whose files record none.** One measured on sample
  files of the body, as a level is, can be added without a break: a
  `None` becomes a rectangle.
- **A read into a buffer the caller reuses.** It can be added without a
  break when a program needs one.
- **Where a decoder's fixed tables come from.** NEF's Huffman lists have
  a decision of their own.

## Consequences

- A program that demosaics for itself needs no other library to read a
  file, and one that has raw-files develop reads the same image.
- A program matches on `RawImage` before it reads samples, so it cannot
  take YCbCr for a mosaic. Each match needs an arm for kinds added
  later.
- A caller that wants the picture alone applies `default_crop` itself.
- A program that shows a DNG well has more to do than demosaic it. The lists
  say what, and `Opcode::is_optional` which steps the file lets it skip.
- A program that reads `read_raw_image` alone gets one shot of a pixel shift
  file, and learns of the others from `raw_frames`.
- Two files of one Sony body can differ in width. An uncompressed one is as
  wide as its ImageWidth says, 8 to 40 columns wider than a lossless one.
  Those columns are close to copies of the last two before them.
- A program checks `damage` for the damage that decoding met. An image
  without it is not proven whole. A program that does not check may show a
  picture with missing rows.
- A body whose files record no level gives none until sample files of it
  are measured. Until then its mosaic is balanced only with levels from
  the caller.
- So `Mosaic::balanced` refuses a CR2 until the program sets a white level, but for a
  body with a measured one. Seven of the public mosaics need a black level too. The
  recorded white level is there to start from, where it is on the samples' scale. The
  docs say what the samples showed of it.
- A balanced mosaic takes twice the bytes of the mosaic's 16-bit samples,
  and the mosaic keeps its own. So a mosaic of more than half the cap is
  read, and is balanced only under a raised cap.
- New kinds of image and of samples are added without a break.
