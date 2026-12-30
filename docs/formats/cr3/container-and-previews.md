# CR3: the container and the previews

How a CR3 file is recognized, which boxes and tracks it holds, and where its
pictures lie. Back to [the CR3 overview](README.md), which says what the
confidence tags mean and how files are cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources).

Every count is over the 110 public CR3 files, unless a sentence says otherwise.
All numbers in boxes are big-endian. The TIFF blocks and the timed metadata are
little-endian.

## Contents

1. [The file](#1-the-file)
2. [How a box is read](#2-how-a-box-is-read)
3. [Canon's box](#3-canons-box)
4. [The tracks](#4-the-tracks)
5. [The three pictures](#5-the-three-pictures)
6. [The files whose pictures are HEVC](#6-the-files-whose-pictures-are-hevc)

## 1. The file

A CR3 follows the ISO base media file format, ISO/IEC 14496-12 [1]. It starts
with an `ftyp` box, which names the kind of file by a *brand* of four
characters. [1] (5.2) **[P]**

- **The brand `crx ` marks a CR3.** It has a space at its end. On every file it
  is the major brand, the minor version is 1, and the compatible brands are
  `crx ` and `isom`. **[F]**
- **Canon's raw movies have the same brand**, by the published description of
  the format. The version text of [Canon's box](#3-canons-box) starts with
  `CanonCRM` there. [2] **[S]** No such file was read.
- **No other file of the copy starts with an `ftyp` box.** **[F]**

The boxes of the file itself, in order: **[F]**

| Box | Files | What it holds |
|---|---|---|
| `ftyp` | 110 | The brands, in 24 bytes |
| `moov` | 110 | The metadata and the tracks. It starts at byte 24 and has 20,800 to 90,088 bytes |
| `uuid`, `be7acfcb-97a9-42e8-9c71-999491e3afac` | 110 | The [XMP packet](makernote-and-metadata.md#3-the-xmp-packet) |
| `uuid`, `eaf42b5e-1c98-4b88-b9fb-b7dc406e4d16` | 110 | The [preview](#5-the-three-pictures) |
| `free` | 48 | Nothing. It has 8 to 496 bytes |
| `mdat` | 110 | The data of the tracks |

- **Nothing follows `mdat`.** **[F]**
- **`mdat` starts between bytes 285,168 and 1,206,991.** What comes before
  it is enough to list the boxes and the four TIFF blocks of Canon's box. The
  [timed metadata](makernote-and-metadata.md#4-the-timed-metadata) lies inside
  `mdat`. **[F]**
- **The largest box beside `mdat`** is a preview's, of 1,108,623 bytes. Four
  files have one over 1 MiB. **[F]**

## 2. How a box is read

A box starts with its size in 32 bits and its type, four characters. The size
counts the header too. [1] (4.2.2) **[P]**

| Size | What it means | Files |
|---|---|---|
| 1 | The size follows the type, in 64 bits | `mdat` on all 110, and no other box |
| 0 | The box runs to the end of the file. Only the last box of the file itself may say so | 0 |
| Any other | The size of the box | All other boxes |

- **A `uuid` box** has 16 more bytes of type after its header. A company uses
  one for boxes of its own. [1] (4.2.2) **[P]**
- **A box of an unknown type is skipped.** [1] (4.2.2) **[P]**
- **Some boxes start with a version and flags**, one byte and three. [1] (4.2.2)
  **[P]**

Some boxes hold other boxes. In a few, the boxes start after some bytes: **[F]**

| Box | Bytes before the boxes inside it |
|---|---|
| `moov`, `trak`, `mdia`, `minf`, `dinf`, `stbl`, and Canon's box | 0 |
| The preview's `uuid` box | 8, which are `00000000 00000001` on every file |
| `stsd`, `dref` | 8: version, flags and a count |
| `CCTP` | 12 |
| `CRAW` inside `stsd` | 82 |
| `CDI1`, `HEVC` | 4: version and flags |
| `THMB`, `PRVW` of version 1 | 16 |

**The versions.** `stsd`, `dref`, `CDI1` and `HEVC` have version 0 on every file.
**[F]** The standard defines `dref` in version 0 alone. It has a reader take
version 1 of `stsd` for version 0. [1] (8.5.2.3, 8.7.2.2) **[P]**

Read that way, a file has 102 to 147 boxes. The deepest is nine levels down,
where the file's own boxes are the first level. **[F]**

## 3. Canon's box

The first box inside `moov` is a `uuid` box of type
`85c0b687-820f-11e0-8111-f4ce462b6a48`. It holds the same nine boxes on every
file, in this order: **[F]**

| Box | What it holds |
|---|---|
| `CNCV` | A version text of 30 characters |
| `CCTP` | A `CCDT` box for each picture track, with the track's number and a code for its role |
| `CTBO` | Where the boxes after `moov` lie |
| `free` | Nothing |
| `CMT1`, `CMT2`, `CMT3`, `CMT4` | The [four TIFF blocks](makernote-and-metadata.md#1-the-four-tiff-blocks) |
| `THMB` | The [thumbnail](#5-the-three-pictures) |

The published description names these boxes. [2] ExifTool's documentation names all
but `CTBO`, `CCDT` and `free`. [3] **[S]**

**The version texts.** The six files whose pictures are HEVC are those of
`CanonCR3_003`. **[F]**

| Text | Files |
|---|---|
| `CanonCR3_001/00.09.00/00.00.00` | 43 |
| `CanonCR3_001/00.10.00/00.00.00` | 21 |
| `CanonCR3_001/00.11.00/00.00.00` | 21 |
| `CanonCR3_001/01.09.00/00.00.00` | 18 |
| `CanonCR3_001/01.11.00/00.00.00` | 1 |
| `CanonCR3_003/00.11.00/00.00.00` | 4 |
| `CanonCR3_003/00.10.00/00.00.00` | 2 |

The description lists two more. `CanonCR3_002` is of an earlier HEVC file, and
`CanonCR3_001/01.09.00/01.00.00` of a burst of pictures in one file. [2] **[S]**

**`CTBO`** has a count, then records of a number, an offset and a size.

- Records 1, 2 and 3 give the XMP box, the preview's box and `mdat`. Each equals
  the box's own place on every file. **[F]**
- Record 4 is zero on every file. Record 5 is zero on the 98 files that have
  one. **[F]**
- A reader has no need of it, since the boxes give their own places. **[I]**

## 4. The tracks

After Canon's box, `moov` has an `mvhd` box and then the tracks, each a `trak`
box. 94 files have four and 16 have five. **[F]**

| Track | Handler | Sample description | What its data is |
|---|---|---|---|
| 1 | `vide` | `CRAW` with a `JPEG` box, or with an `HEVC` box on six files | The full-size picture |
| 2 | `vide` | `CRAW` with `CMP1` and `CDI1` | A small raw image |
| 3 | `vide` | The same | The full-size raw image |
| 4 | `meta` | `CTMD` | The [timed metadata](makernote-and-metadata.md#4-the-timed-metadata) |
| 5, on 16 files | `vide` | `CRAW` with `CMP1` and `CDI1` | The second image of [Dual Pixel RAW](raw-data.md#4-dual-pixel-raw) |

The boxes from `trak` down to the data are those of the standard: **[P]** **[F]**

| Box | Clause of [1] | What it gives |
|---|---|---|
| `hdlr` | 8.4.3 | The handler, which says what kind of track it is |
| `stsd` | 8.5.2 | The sample description, which says how the data is coded |
| `stsz` | 8.7.3 | The size of each *sample*, the standard's word for one unit of data |
| `co64` | 8.7.5 | Where the data starts, in 64 bits, counted from the start of the file |

- **Every track has one description and one sample.** That holds for all 456
  tracks. **[F]**
- **Every track's data lies in the same file, in one chunk.** The standard also lets
  a track name another file, in `dref`, and split its samples into several chunks,
  in `stsc`. [1] (8.7.2, 8.7.4) **[P]** No track does either. **[F]**
- **The size stands in either form of `stsz`.** Its first number after the version and
  flags is the size of every sample, or 0 when a table of sizes follows the count.
  [1] (8.7.3) **[P]** 306 tracks have the table, and 150 the one size. **[F]**
- **Every sample lies inside `mdat`**, in the order of the tracks. The first
  starts with `mdat`'s content. Up to 504 bytes lie between two samples, and up to
  6 after the last. **[F]**
- **The width and height** of a `CRAW` description are its two 16-bit numbers at
  bytes 24 and 26 of its content. For the full-size raw image they do
  [not always give the raw size](raw-data.md#2-the-sizes). **[F]**

A file of a burst has several samples a track, by the description. [2] **[S]** No
public file is one.

### The tables that place a track's data

Each table is of version 0, the only one the standard defines. After the version and
the flags, it holds: [1] (8.7.3, 8.7.5) **[P]**

| Box | Fields | Tracks |
|---|---|---|
| `stsz` | A size of 32 bits, then the count of samples in 32 bits. When the size is 0, one size of 32 bits for each sample follows | 456 |
| `stz2`, in its place | Three reserved bytes, a byte that says how many bits each size takes, and the count in 32 bits. Then the sizes, of 4, 8 or 16 bits. Two of 4 bits share a byte, the first in its high bits | 0 |
| `stco`, in place of `co64` | The count of chunks in 32 bits, then an offset of 32 bits for each | 0 |
| `co64` | The same, with offsets of 64 bits | 456 |

- **An offset counts from the start of the file**, whatever box the data lies in. It
  can be outside `mdat`. [1] (8.7.5.1) **[P]** None is. **[F]**
- **A sample description says which entry of `dref` has its data.** After six
  reserved bytes it has the entry's number in 16 bits, counted from 1. [1] (8.5.2.3)
  **[P]** The number is 1 on every track. **[F]**
- **The lowest flag of that entry says that the data is in the same file.** [1]
  (8.7.2.3) **[P]** Each `dref` has one entry, of type `url `, with that flag set.
  **[F]**
- **`stsc` says which description the samples of a chunk have**, and how many there
  are in the chunk. [1] (8.7.4.3) **[P]** On every track it pairs the one sample with
  the one description. **[F]**

## 5. The three pictures

On 104 files: **[F]**

| Picture | Where | Size |
|---|---|---|
| Thumbnail | `THMB`, in Canon's box | 160x120 |
| Preview | `PRVW`, in the preview's `uuid` box | 1620x1080 on 96, 1440x1080 on the 8 of the PowerShot SX70 HS |
| Full-size picture | The sample of track 1 | 14 sizes, from 3408x2272 to 8192x5464 |

Each is a baseline JPEG (marker `SOF0`) of three components and 8 bits. Each has
the size its box or its description states. **[F]**

When its version is 0, `THMB` holds: **[F]**

| Bytes | What they hold |
|---|---|
| 0 to 3 | Version 0 and flags 0 |
| 4 to 5 | Width |
| 6 to 7 | Height |
| 8 to 11 | The length of the JPEG |
| 12 to 13 | 1 or 2 |
| 14 to 15 | 0 |
| from 16 | The JPEG |

`PRVW` has the same in another order: **[F]**

| Bytes | What they hold |
|---|---|
| 0 to 3 | Version 0 and flags 0 |
| 4 to 5 | 1 |
| 6 to 7 | Width |
| 8 to 9 | Height |
| 10 to 11 | 1 or 2 |
| 12 to 15 | The length of the JPEG |
| from 16 | The JPEG |

- **The number that is 1 or 2** is 1 on 93 files and 2 on 11, in both boxes. What
  it means is not known. **[F]**
- **The box can be longer than its JPEG**, by up to 7 bytes in both. After a
  thumbnail these bytes are not always zero. **[F]**
- **The JPEG ends at its stated length**, with its end marker, `FF D9`. **[F]**
- **The JPEGs carry no Exif data**, nor any other application segment. The
  orientation stands in `CMT1` alone. **[F]**
- **The pictures are stored as the sensor saw them.** File 5907 is the one with an
  orientation other than 1. Its orientation is 8, and its pictures are wider than
  high. **[F]**
- **The thumbnail has black bars** where the picture is 3:2. The MakerNote's
  ThumbnailImageValidArea (0x0013) gives the picture's place: rows 6 to 113 on
  those 96 files, and all 120 rows on the other 8. The name is ExifTool's. [3]
  **[S]** **[F]**

The pictures show the whole frame, even when the camera was set to another aspect
ratio
([the metadata, section 5](makernote-and-metadata.md#5-the-pictures-size-and-the-aspect-ratio)).

## 6. The files whose pictures are HEVC

Six files hold no JPEG. Four are of an EOS R8 (6585, 6587, 6588 and 6589), and two
of an EOS R5 Mark II (7881 and 7882). They are the only ones that record HDR PQ as
on, in the MakerNote's CameraSettings. ExifTool names that value. [3] **[S]**
**[F]**

`THMB` and `PRVW` then have version 1. Both start alike: **[F]**

| Bytes | What they hold |
|---|---|
| 0 to 3 | Version 1 and flags 0 |
| 4 to 5 | 2 |
| 6 to 7 | Width |
| 8 to 9 | Height |
| 10 to 11 | `FFFF` |
| 12 to 15 | The length of the boxes that follow |
| from 16 | The boxes |

| Box | What it holds |
|---|---|
| `CISZ` | The size of the coded picture: version and flags, then the width and the height in 32 bits each |
| `hvcC` | The configuration that an HEVC decoder needs |
| `colr` | The color space: codes 9, 16 and 9, and full range |
| `pixi` | The depth: three channels of 10 bits |
| `IMGD` | The length of the rest of the box, in 32 bits, then the coded picture |

| Picture | Shown size | Coded size, in `CISZ` |
|---|---|---|
| Thumbnail | 320x214 | 320x320 |
| Preview | 1620x1080 | 1664x1080 |
| Full-size, EOS R8 | 6000x4000 | 12 tiles of 2048x1024 |
| Full-size, EOS R5 Mark II | 8192x5464 | 24 tiles of 2048x960 |

- **The full-size picture is a grid of tiles.** The `HEVC` box of the track's
  description holds `GRID`, `CISZ`, `hvcC`, `colr` and `pixi`. Its
  data is the track's sample, not an `IMGD` box. **[F]**
- **The coded data is a run of units**, each with its length in 32 bits before it.
  A thumbnail has one unit and a preview four. In the full-size picture, each tile
  is such a run with the length of the whole run before it, as in `IMGD`. **[F]**
- **None of these pictures stands alone.** Its data needs the `hvcC` box beside it,
  and the full-size one its grid. raw-files gives a preview as bytes that are a
  whole picture. So such a file will have no preview at first, and its metadata
  will be given all the same. **[I]**

The content of `GRID`: **[F]**

| Bytes | What they hold | EOS R8 | EOS R5 Mark II |
|---|---|---|---|
| 0 to 3 | Version 0 and flags 0 | 0 | 0 |
| 4 to 7 | The number of tiles | 12 | 24 |
| 8 to 9 | 0 | 0 | 0 |
| 10 | The rows, less one | 3 | 5 |
| 11 | The columns, less one | 2 | 3 |
| 12 to 13 | The picture's width | 6000 | 8192 |
| 14 to 15 | The picture's height | 4000 | 5464 |

The meaning of bytes 10 and 11 is inferred. Rows and columns make the number of
tiles, and the tiles cover the picture. **[I]**
