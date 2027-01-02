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
6. [What raw-files gives](#6-what-raw-files-gives)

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
  [85 files](../cr3/makernote-and-metadata.md#8-the-records). **[F]** raw-files takes the
  offset from [there](../cr3/makernote-and-metadata.md#how-some-numbers-count).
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

## 6. What raw-files gives

raw-files reads Canon's MakerNote in a CR2 as in a CR3, by the rules of the CR3 notes:
[the lens](../cr3/makernote-and-metadata.md#9-the-camera-and-the-lens),
[the settings](../cr3/makernote-and-metadata.md#what-raw-files-reads-of-the-settings),
[the processing](../cr3/makernote-and-metadata.md#what-raw-files-reads-of-the-processing),
[the state](../cr3/makernote-and-metadata.md#what-raw-files-reads-of-the-state) and
[the focus](../cr3/makernote-and-metadata.md#what-raw-files-reads-of-the-focus).
**One rule is new: a lens of 1 to 65535 mm is none**, as file 6457 shows. I ran raw-files on
all 138 files and compared it twice:

- **With scripts of mine**, which read each file apart from raw-files, by these notes. Every
  value is the same. **[F]**
- **With ExifTool 13.68**, run as a reader. These are the same on every file: the model, the
  two sizes, the focus mode, the AF area mode, the drive mode, the white balance, the
  shutter mode, the stabilization, auto ISO, and the crop of the aspect ratio. So is the raw
  size, where ExifTool's "n/a" is large. So are the three lens corrections, which ExifTool
  prints from VignettingCorr2 as settings. **[F]**

These are the differences in what I compared. raw-files gives no value there, or Exif's own:

| What | Files | Why |
|---|---|---|
| Exposure program | 21 | No Exif tag on many PowerShots. raw-files does not read the MakerNote's yet ([#486](https://github.com/kuolas/raw-files/issues/486)) |
| Exposure program | 11 | A scene mode, which ExifTool calls Easy. Exif names a program on ten, and none on one. `Scene` has the mode |
| Metering mode | 3 | The MakerNote says center-weighted. Exif says average or unknown, and its word stands |
| Lens name and focal lengths | 1 | File 6457 has 1 to 65535 mm, [no lens's range](../cr3/makernote-and-metadata.md#9-the-camera-and-the-lens), and ExifTool prints it |
| Camera temperature | 29 | Compacts have it in [another record](../cr3/makernote-and-metadata.md#14-what-is-left-out) |
| Long exposure noise reduction | 42 | ExifTool prints off for a 0 in FileInfo 8, which [may not be the setting](../cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing) |
| Distortion correction | 55 | ExifTool prints off from VignettingCorr. VignettingCorr2, which raw-files reads, does not have the number |
| Chromatic aberration correction | 32 | The same |
| Auto Lighting Optimizer, noise reductions, Highlight tone priority | 20 | ExifTool has them from CameraInfo and the custom functions, which raw-files [leaves out](../cr3/makernote-and-metadata.md#14-what-is-left-out) |
| Picture Style | 2 | The EOS-1D Mark II and 1Ds Mark II have [an older setting](../cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing) |
| Contrast, saturation and sharpness | 27 | raw-files gives them with the Picture Style alone. 21 files are of PowerShots, and six of DSLRs from before Picture Styles. Three of the six have a value other than 0 |
| Color tone | 6 | The same six DSLRs |
| Areas in focus | 2 | The EOS-1D Mark II and 1Ds Mark II have [a record of another layout](../cr3/makernote-and-metadata.md#the-layout) |
| Color space | 1 | On file 166 Exif says uncalibrated and 0x00B4 is not there. ExifTool gives the sRGB of another record, 0x4003. The older setting says Adobe RGB, so nothing is given |

**The focus areas lie where the pictures show it.** 108 files have one or more in focus. I
drew them on the JPEG pictures of seven files, of all three focus records, with areas far
from the middle. On six of them the areas lie on houses, hills, plants, water and a road,
and none on open sky. On the seventh, 1758 of the EOS M10, they lie on clouds and on a
beach. **[F]**

**The frame is not always of the picture's size.** On 33 of the 108 it has the picture's
shape at another scale, as on most small raws. **[F]**
