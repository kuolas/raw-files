# CR2: the container and the previews

How a CR2 file is recognized, which directories it has, and where its pictures lie.
Back to [the CR2 overview](README.md), which says what the confidence tags mean and
how files are cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources).

Every count is over the 138 public CR2 files, unless a sentence says otherwise. All
numbers are little-endian, except those inside a JPEG.

## Contents

1. [The header](#1-the-header)
2. [The directories](#2-the-directories)
3. [The tags of each directory](#3-the-tags-of-each-directory)
4. [The JPEG picture](#4-the-jpeg-picture)
5. [The thumbnail](#5-the-thumbnail)
6. [The second JPEG of some files](#6-the-second-jpeg-of-some-files)
7. [The small picture](#7-the-small-picture)
8. [Where everything lies in the file](#8-where-everything-lies-in-the-file)

## 1. The header

A CR2 starts with a TIFF header. [2] (Section 2) **[P]** Eight bytes of Canon's own
follow it: **[F]**

| Bytes | What they hold | On every file |
|---|---|---|
| 0 to 1 | The byte order | `II`, little-endian |
| 2 to 3 | The number of a TIFF file | 42 |
| 4 to 7 | The offset of the first directory | 16 |
| 8 to 9 | The name of the format | `CR` |
| 10, 11 | The major and the minor version | 2 and 0 |
| 12 to 15 | The offset of the directory of the raw data | That of the fourth directory |

The published description gives the same meanings. [1] (2.3) **[S]**

- **The four bytes `43 52 02 00` mark a CR2.** Of the 2,020 files in the copy of
  raw.pixls.us, these 138 have `CR` there, and no other. **[F]**
- **A file's name can mislead.** Four more files are called `.cr2`. One is a DNG (941,
  PowerShot S2 IS). Three have no TIFF header at all (747, 2664 and 2813). **[F]**

## 2. The directories

The directories form one chain: each gives the offset of the next, as TIFF has it.
[2] (Section 2) **[P]** 137 files have four, and file 980 has five. **[F]**

| Directory | What it describes | Files |
|---|---|---|
| First | The [JPEG picture](#4-the-jpeg-picture), the camera, and the pointers to the Exif and GPS directories | 138 |
| Second | The [JPEG thumbnail](#5-the-thumbnail) | 138 |
| Third | The [small picture](#7-the-small-picture) | 138 |
| Fourth | The raw data | 138 |
| Fifth | The second raw image of Dual Pixel RAW | 1 |

The chain ends after the last one, with an offset of 0. **[F]**

### Which directory has raw data

**Two tags together tell it: 0xC5D8 and 0xC5E0.** They are on the fourth directory of
all 138 files and on the fifth of file 980. **[F]**

- No other directory has either of them. I looked in the chain and the SubIFDs of every
  file of the copy that is built as TIFF is. 1,084 have TIFF's own number 42, and 548 a
  maker's number in its place. **[F]**
- **The other private tags do not tell it.** 0xC640 is missing on two files. 0xC6C5 is
  missing on 12, and the third directory has it too. **[F]**
- **The TIFF tags do not tell it either.** The directory has no
  PhotometricInterpretation, no BitsPerSample and no NewSubfileType. Its size is
  on 44 files alone. **[F]**
- **Samples wider than 8 bits are a false sign.** In a CR2 they are those of the small
  picture, on 127 files. **[F]**

The header gives the first raw directory. The one right after it in the chain is a second
raw image when it has both tags. **[I]** That rests on file 980 alone, where the second has
the size, the slices and the pattern of the first. **[F]** It records its own, so a reader
can check each image by itself. **[I]**

## 3. The tags of each directory

Canon has published no names for its private tags. ExifTool's documentation names three,
and says what two hold. [3] **[S]** What follows is what the files show.

### The first directory

14 to 19 entries. **[F]**

| Tag | Name | Files | What it holds |
|---|---|---|---|
| 0x0100, 0x0101 | ImageWidth, ImageLength | 138 | The size of the JPEG picture |
| 0x0102 | BitsPerSample | 138 | 8, 8, 8 |
| 0x0103 | Compression | 138 | 6, TIFF's older kind of JPEG |
| 0x010E | ImageDescription | 28 | 31 spaces |
| 0x010F, 0x0110 | Make, Model | 138 | `Canon`, and the camera's name |
| 0x0111, 0x0117 | StripOffsets, StripByteCounts | 138 | Where the JPEG picture lies |
| 0x0112 | Orientation | 138 | 1 on 134 files, 8 on 4 |
| 0x011A, 0x011B, 0x0128 | XResolution, YResolution, ResolutionUnit | 138 | 72 or 180 dots per inch |
| 0x0132 | DateTime | 138 | |
| 0x013B, 0x8298 | Artist, Copyright | 109 | Often empty |
| 0x02BC | XMP | 97 | The [XMP packet](makernote-and-metadata.md#3-the-xmp-packet) |
| 0x8769 | The Exif pointer | 138 | |
| 0x8825 | The GPS pointer | 103 | |

### The second directory

Two entries on every file: JPEGInterchangeFormat (0x0201) and
JPEGInterchangeFormatLength (0x0202). **[F]**

### The third directory

11 entries on 12 files, and 13 on 126. **[F]**

| Tag | Name | Files | What it holds |
|---|---|---|---|
| 0x0100, 0x0101 | ImageWidth, ImageLength | 138 | The size of the small picture |
| 0x0102 | BitsPerSample | 138 | 16, 16, 16 on 127 files, and 8, 8, 8 on 11 |
| 0x0103 | Compression | 138 | 1 on 117 files, and 6 on 21. It is uncompressed on all |
| 0x0106 | PhotometricInterpretation | 138 | 2, RGB |
| 0x0111, 0x0117 | StripOffsets, StripByteCounts | 138 | One strip |
| 0x0115, 0x0116, 0x011C | SamplesPerPixel, RowsPerStrip, PlanarConfiguration | 138 | 3, all the rows, and 1 |
| 0xC5D9 | | 138 | 2 |
| 0xC6C5 | | 126 | 3 |
| 0xC6DC | | 126 | Four numbers: [the photo's place in the small picture](#which-part-holds-the-photo) |

### The fourth directory

5 to 9 entries. **[F]**

| Tag | Name | Files | What it holds |
|---|---|---|---|
| 0x0100, 0x0101 | ImageWidth, ImageLength | 44 | The [sensor's size](makernote-and-metadata.md#5-the-sensors-size-and-the-pictures-place) |
| 0x0103 | Compression | 138 | 6. The data is a lossless JPEG |
| 0x0111, 0x0117 | StripOffsets, StripByteCounts | 138 | One strip |
| 0xC5D8 | | 138 | 1 on 135 files, and 0 on the EOS 20D, EOS-1D Mark II and EOS-1D Mark II N |
| 0xC5E0 | | 138 | 1 on 101 files, and 3 on 37. ExifTool calls it CR2CFAPattern. In two rows of two, 1 is red, green, green, blue, and 3 is green, blue, red, green. [3] **[S]** |
| 0xC640 | | 136 | Three numbers. ExifTool calls it RawImageSegmentation, for an image stored in slices. They are the number of slices less one, the width of each but the last, and the width of the last. [3] **[S]** |
| 0xC6C5 | | 126 | 1 on the 95 mosaics that have it, and 4 on the 31 small raws. ExifTool calls it SRawType. [3] **[S]** |

- **0xC5E0 is not always 1**, as the published description has it. [1] (2.7) **[S]** It is
  3 on 37 files. **[F]**
- **0xC640 is missing on** the EOS 20D and the EOS-1D Mark II. **[F]**
- **0xC6C5 is missing on** the 12 files whose third directory lacks it too. They are
  the 11 whose small picture has 8 bits, and the PowerShot G9. **[F]**

The fifth directory of file 980 has the nine tags of its fourth, with the same values
but for the strip. It has one more, 0xC6DD: 256 numbers of type SHORT, all 0. **[F]**

## 4. The JPEG picture

The strip of the first directory holds a baseline JPEG (marker `SOF0`) of three
components and 8 bits. Its color is at half the width, 4:2:2. Its size tags give
the JPEG's own size. All of that holds on every file. **[F]**

There are 24 sizes, from 1536x1024 to 8688x5792. Against the size of the photo, which
Exif gives: **[F]**

| The JPEG is | Files | Which |
|---|---|---|
| Of the same size | 70 | 69 mosaics, and the small raw of the EOS 40D |
| Smaller, by 1.75 to 3.25 times | 38 | Mosaics, all of older DSLRs and of compacts |
| Larger | 30 | The other 30 small raws |

- **On a small raw the JPEG has the full size**, however small the raw image is. The
  raw image has a half of its width on 15 files, three quarters on 12 and 0.69 on
  three. **[F]**
- **On the EOS 5DS and 5DS R it is a little smaller beside a small raw**: 8640x5760,
  against 8688x5792 beside a RAW. **[F]**
- **The orientation applies to every picture of the file.** All are stored as the
  sensor saw them. The four files of orientation 8 have pictures wider than high. They
  are 135, 158, 1185 and 1230. **[F]**
- **The longest strip** has 7,832,779 bytes. **[F]**

## 5. The thumbnail

A baseline JPEG of 160x120 on every file, 4:2:2 too. **[F]**

- **It has black bars** where the photo is 3:2, on 122 files. The MakerNote's
  ThumbnailImageValidArea (0x0013) gives the picture's place there: rows 7 to 112.
  On the other 16, of compacts with photos of 4:3, its four numbers are 0. The name is
  ExifTool's. [4] **[S]** **[F]**
- **The recorded range can be longer than the JPEG.** **[F]**

| After the end marker, `FF D9` | Files |
|---|---|
| Nothing | 103 |
| 1 to 15 bytes, up to a length that is a multiple of 16 | 16 |
| [A second JPEG](#6-the-second-jpeg-of-some-files), with filling before it | 19 |

- **The filling is not always zeros.** On three of the 16 files it is, and on 13 it is
  other bytes. **[F]**
- **No thumbnail is cut short.** **[F]**

## 6. The second JPEG of some files

On 19 files, the strip of the JPEG picture and the range of the thumbnail each hold two
JPEGs. They are compacts from the PowerShot S110 on, and the EOS M3, M5, M6, M10 and
M100. **[F]**

The first of the two has an `APP2` segment with an index of pictures, the
[Multi-Picture Format](../jpeg/container-and-metadata.md#7-the-multi-picture-format)
of camera JPEGs. **[F]**

| | In the strip of the JPEG picture | In the range of the thumbnail |
|---|---|---|
| The first JPEG | The JPEG picture, type 0x030000 | The thumbnail, type 0x030000 |
| The second | 1620x1080 on 14 files, and 1440x1080 on 5. Type 0x010002 | 160x120. Type 0x010002 |
| It starts | 13 to 503 bytes after the first ends | At byte 8,704 of the range |
| It ends | With the strip | With the range |

- **The second JPEG has a small Exif segment** in front of its picture. **[F]**
- **The second JPEG can be cut to the camera's aspect ratio**, where the first is not. File 1694
  of the PowerShot S120 was set to 3:2. Its first JPEG is 4:3, as its sensor, and its second
  is 3:2 and shows less at the top and at the bottom. It is the one file of the 19 that
  records such a ratio. **[F]**
- **The second thumbnail is as long as the first**, to the byte, on 18 of the 19 files.
  **[F]**
- **Type 0x010002** is that of a large thumbnail of up to 1920x1080. For a second
  thumbnail of 160x120 it is no true description. **[F]**

**What a reader can give of them.** From a camera JPEG, raw-files gives the whole file as a
preview, and each [large thumbnail of its index](../jpeg/container-and-metadata.md#73-which-images-are-previews)
as another. It reads no index inside a thumbnail. From a CR2 it gives the same:

- the JPEG picture, with the strip's whole range;
- its second JPEG, as a preview of its own, when it lies wholly inside the strip;
- the thumbnail, with its whole range, and its second JPEG not listed.

On 8 of the 19 files the first JPEG is 5184 to 6000 pixels wide. The second JPEG is then
the one JPEG between that and the thumbnail. **[F]** The index itself is not among the
entries that raw-files lists
([ADR014](../../architecture-decisions/adr014-picture-files-as-formats-of-their-own.md)).

## 7. The small picture

The third directory describes an RGB picture that is not compressed, whatever
Compression says. The strip has exactly the width times the height times three
samples, on all 138 files. **[F]** The published description says so too. It also says that
no white balance was applied. [1] (2.6) **[S]** On many files
[the three colors have different gains](#what-its-numbers-are). **[F]**

- **The samples** have 16 bits on 127 files, the low byte first. They have 8 bits on
  11. **[F]**
- **The numbers of 16 bits** use 14 of them at most: 14 on 100 files, 13 on 23 and 12 on
  4. **[F]**
- **The bodies with 8 bits** are the EOS 20D, 30D, 350D, 400D, 5D, 1D Mark II, 1D Mark
  II N and 1Ds Mark II. Three files are of the 350D and the 400D under other names.
  **[F]**
- **There are 40 sizes.** The smallest is 352x234, and the largest 668x448. The widest is
  670x432. **[F]**

### What its numbers are

I compared it with the raw samples of the same file, on the 107 mosaics. LibRaw decoded
them, run as a program. In the 16-bit kinds, each pixel comes from the mean of the samples
of its color in one square of the sensor. **[F]**

| Kind | Files | The numbers |
|---|---|---|
| 16 bits, as stored | 20 | The means themselves |
| 16 bits, times 4 | 19 | The means times 4, so that 12 bits fill 14. Compacts, and the EOS 1000D under three names |
| 16 bits, with a gain for each color | 57 | The means, with the signal above black multiplied |
| 8 bits | 11 | The signal above black, through a curve |

- **The 16-bit kinds are linear**, and the black level is in them. **[F]**
- **The gains are a white balance**, and not always the one as shot. **[F]** Green has 0.875 on every one of the 57
  files, and red and blue more. **[F]** Against the balances that ExifTool finds in the
  MakerNote: **[F]**

| The balance | Files within 2% of it | Half of the files are within |
|---|---|---|
| WB_RGGBLevelsMeasured, which the camera measured | 33 | 0.7% |
| WB_RGGBLevelsAuto | 31 | 1.4% |
| WB_RGGBLevelsAsShot, which the photo was taken with | 27 | 2.2% |

- **23 of the 57 match none of the three within 2%**, and 13 none within 5%. **[F]**
- **The MakerNote records the gains**, in a set of its own that ExifTool lists as unknown. It
  gives the three gains of all 57 files within 0.6%. **[F]** See
  [the balance that the camera applied](raw-data.md#the-balance-that-the-camera-applied).
- **Two bodies have files of two kinds.** The EOS 6D has one as stored (1427) and one with
  gains (799). The EOS 5D Mark IV has one as stored (986) and two with gains (980 and
  983). **[F]**
  - The two as stored are multiple exposures, by the MakerNote's
    [MultiExp](../cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing).
    No other of the 138 files records one. **[F]**
  - So a multiple exposure seems to be stored without the gains. **[I]** Its raw samples
    [seem to be balanced already](raw-data.md#multiple-exposures). The
    two other bodies with more than one mosaic, the EOS 7D and 5D Mark II, have one kind
    each. **[F]** No tag was found that names the kind.
    But of all the files without gains, only these two have the set that records them. **[F]**
- **The curve of the 8-bit kind** is the same for all 11 files and all three colors, but
  for one. The blue of file 135 (EOS-1Ds Mark II) is 12 to 16% higher in the dark part. It
  is the one sign of a gain. **[F]** On even areas of the pictures:

| Signal above black, of 12 bits | 100 | 200 | 400 | 600 | 800 | 1000 | 1500 | 2000 |
|---|---|---|---|---|---|---|---|---|
| The small picture's number | 25 | 50 | 95 | 123 | 141 | 155 | 181 | 204 |

So it is the signal divided by 4 at first, and then bends. **[F]**

**No kind is a picture to show as it is.** The colors are the sensor's own, in no
standard color space, and the 16-bit kinds are linear. **[I]**

The small pictures of the 31 small raws have 16 bits. On 28 of them the numbers follow
[the small raw's own](raw-data.md#what-the-numbers-are), and so have the same white balance in
them. **[F]** On the other three the two pictures do not lie alike. **[F]**

**The black level is not in them as it is beside a mosaic.** On 26 of the 31 their lowest number
is 0 to 42, where the file records a black of 512 or 2048. On the other five it is 507 to 527,
about half of the 1023 or 1024 that the file records. These are 1594, 1595, 1793, 1794 and 2102,
of the EOS 5D Mark II, 50D and 40D. **[F]**

### Which part holds the photo

The small picture can hold more than the photo. On the 107 mosaics: **[F]**

| It shows | Files |
|---|---|
| The photo's rows and columns | 51 |
| All the rows and columns of the sensor | 29 |
| The photo's rows, and all the columns of the sensor | 27 |

On two of the 29, of the EOS 2000D and the EOS Rebel T7, the first 7 of the sensor's 4,051
rows are left out. **[F]**

One pixel is a square of 8 to 16 samples a side. On the 11 files of 8 bits the side is
not always a whole number. **[F]**

**0xC6DC seems to give the photo's place**: its width, its height, its first column and
its first row. **[I]** It is not exact. **[F]**

- Its four numbers are 0 on 26 files: 23 compacts and three EOS M bodies.
- On the 69 mosaics where it is set, it is within one pixel of the borders in
  [SensorInfo](makernote-and-metadata.md#5-the-sensors-size-and-the-pictures-place) on
  49. On the other 20 it is off by up to 6 pixels.
- On 13 files it reaches past the small picture, by up to 9 pixels.
- On 24 of the 31 small raws it is the whole of the small picture.

Nothing in a file says how far off it is. raw-files is not to read it, until
[#454](https://github.com/kuolas/raw-files/issues/454) decides how a preview says which
part of it holds the photo. **[I]**

## 8. Where everything lies in the file

On 130 files, the directories and their values come first, and then the pictures. The
first picture starts between bytes 11,264 and 80,600. **[F]**

| Order | Files |
|---|---|
| The directories, then the thumbnail, the JPEG picture, the small picture and the raw data | 130 |
| The same, with the thumbnail before the third directory | 2, both EOS 40D |
| Each picture after its own directory | 6, all 8-bit files |

- **So the fourth directory can lie far into the file**: up to byte 3,655,712 on those
  six. A reader has to follow the offsets, and cannot expect the directories in one
  block at the start. **[F]**
- **The raw data comes last** on every one of the 138. On file 980, the second raw image
  follows the first. **[F]**
- **Three files have bytes after it** that no directory describes. An EOS 20D (1018) and
  an EOS 5D (1346) have 160. An EOS 40D (2101) has one, a zero. **[F]**
- **No two structures overlap.** **[F]**
- **The order is no rule.** A file outside the 138 has
  [the raw data before two of the pictures](test-data.md#two-files-of-rawdb). **[F]**
