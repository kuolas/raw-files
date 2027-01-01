# CR2: the metadata

Where a CR2 keeps its metadata, and what these notes add to those on Canon's
MakerNote. Back to [the CR2 overview](README.md), which says what the confidence tags
mean and how files are cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources).

## Contents

1. [The standard tags](#1-the-standard-tags)
2. [The GPS directory](#2-the-gps-directory)
3. [The XMP packet](#3-the-xmp-packet)
4. [The MakerNote](#4-the-makernote)
5. [The sensor's size and the picture's place](#5-the-sensors-size-and-the-pictures-place)

## 1. The standard tags

- **The first directory has the camera's maker and model**, the orientation, the date,
  the resolution and two pointers. **[F]** The list is in
  [container-and-previews.md, section 3](container-and-previews.md#3-the-tags-of-each-directory).
- **Make is `Canon`** on every file. **[F]**
- **The Exif directory is on all 138 files.** Its size tags, PixelXDimension and
  PixelYDimension, give the size of the photo. On a small raw that is the small
  size. **[F]**
- **The Exif directory leads to an Interoperability directory** on every file. **[F]**
- **No file has Exif's offsets from UTC**, tags 0x9010 to 0x9012. **[F]** The
  MakerNote's TimeInfo records the time zone on
  [85 files](../cr3/makernote-and-metadata.md#8-the-records). **[F]**
- **Artist and Copyright are on 109 files**, and often empty. **[F]**

## 2. The GPS directory

103 files have one. **[F]**

| What it holds | Files |
|---|---|
| The version of the GPS tags alone | 101 |
| A position | 1: 1357 (PowerShot S100) |
| 29 entries that hold no position | 1: 1183 (EOS 7D) |

- **So a GPS directory does not mean that the file has a position.** **[F]**
- **The entries of file 1183 make no sense.** The letters for north or south and east or
  west are empty, and its fractions are such as 3/81 and 1/2147614721.
  A reader that takes the numbers alone gets a place near 0, 0. **[F]**

## 3. The XMP packet

97 files have one, as tag 0x02BC of the first directory. **[F]**

- **It takes 8,192 bytes on all 97**, most of them the spaces that leave room for an
  editor. **[F]**
- **It holds one property**, `xmp:Rating`, and the rating is 0 on every file. **[F]**
- **The other 41 files** are of older bodies. No model name has files of both kinds.
  **[F]**

No file shows a rating that someone gave. So whether a camera writes it here, in
Canon's MakerNote or in both is not known from these files.

## 4. The MakerNote

It is the value of Exif's MakerNote tag (0x927C), as in a Canon JPEG. Its offsets
count from the start of the file. **[F]** The [CR3 notes](../cr3/makernote-and-metadata.md#7-where-the-makernote-lies)
describe its layout and its records, which are the same in both formats:

| To read of | See |
|---|---|
| Its layout, and the offset at its end | [section 7](../cr3/makernote-and-metadata.md#7-where-the-makernote-lies) |
| The records, and how many files have each | [section 8](../cr3/makernote-and-metadata.md#8-the-records) |
| The camera and the lens | [section 9](../cr3/makernote-and-metadata.md#9-the-camera-and-the-lens) |
| The settings | [section 10](../cr3/makernote-and-metadata.md#10-the-settings) |
| The picture style and the processing | [section 11](../cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing) |
| The camera's state | [section 12](../cr3/makernote-and-metadata.md#12-the-cameras-state) |
| The focus | [section 13](../cr3/makernote-and-metadata.md#13-the-focus) |

It has 7,388 to 76,646 bytes. **[F]**

## 5. The sensor's size and the picture's place

The record SensorInfo (0x00E0) is on all 138 files: 17 numbers of type SHORT, the first
the record's length in bytes. The names are ExifTool's. [4] **[S]** **[F]**

| Number | What it is |
|---|---|
| 1, 2 | The sensor's width and height |
| 5, 6 | The first column and row of the picture |
| 7, 8 | The last column and row of the picture |
| 9 to 12 | The same four of a masked border |

- **The borders give the size that Exif gives**, on all 138 files. The last column
  and row belong to the picture. **[F]**
- **The raw directory's own size**, where it has one, is this size too. That is on 44
  files. **[F]**
- **On a small raw the numbers are the small image's.** On 24 of the 31, the picture is
  the whole of it. **[F]**
- **The masked border is four zeros on 119 files.** On the other 19 it bounds
  [pixels without light](raw-data.md#4-the-sensors-borders). **[F]**
