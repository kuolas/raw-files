# DNG: the container, the previews and the metadata

How a DNG file is recognized, which directories it holds, and where its
previews and its metadata lie. Back to [the DNG overview](README.md), which
says what the confidence tags mean and how files are cited. Numbers in
brackets point to the [Sources](licenses-and-references.md#sources).

The counts are over the 260 public DNG files, unless a sentence says
otherwise.

## Contents

1. [What a DNG file is](#1-what-a-dng-file-is)
2. [The directories](#2-the-directories)
3. [Previews](#3-previews)
4. [The Exif tags](#4-the-exif-tags)
5. [Names of the camera](#5-names-of-the-camera)
6. [The MakerNote and the private data](#6-the-makernote-and-the-private-data)

## 1. What a DNG file is

- **A DNG is a TIFF 6.0 file.** Its header gives the byte order, and a
  reader supports both. [1] (p. 13) **[P]** 226 files are little-endian and
  34 big-endian. **[F]**
- **DNGVersion marks it.** The tag is 0xC612, in the first directory, of
  type BYTE, with four values. Every DNG has it. [1] (p. 24) **[P]** One
  file has five values, 1, 4, 0, 0, 0 (3214). **[F]**
- **DNGBackwardVersion** (0xC613) gives the oldest version of the
  specification a reader may follow. A reader "should not attempt to read a
  file" that names a version above its own. Without the tag, it is
  DNGVersion with its last two values set to zero. [1] (p. 24) **[P]**
- **The versions in the files** run from 1.0 to 1.7. The oldest version for
  a reader is 1.4 at most, and 21 files do not give it. **[F]**
- **The extension is `.DNG`**, and `.TIF` is allowed. [1] (p. 13) **[P]**
- **Other extensions hold DNG files too.** The copy of raw.pixls.us has 17
  `.gpr` files, [GoPro's](#gopros-gpr-files), and two DNG files under Canon's
  extensions (941 and 4811). None is in the counts of these pages, unless a
  sentence says so. raw-files opens each as a DNG. **[F]**
- **A 64-bit form exists**, for files over 4 GiB. Its header has 43 in place
  of 42, and its offsets and counts take 64 bits. [1] (pp. 18 and 19) **[P]** No
  public file has it, nor one of mine. **[F]** raw-files reads it, as the next
  section says.

### The 64-bit form

The specification lists what differs from the 32-bit form. [1] (pp. 18 and 19)
**[P]**

| | 32-bit | 64-bit |
|---|---|---|
| The number after the byte-order mark | 42 | 43 |
| What follows it | the offset of the first directory | the numbers 8 and 0, of 16 bits each, then that offset |
| The header | 8 bytes | 16 bytes |
| The count of a directory's entries | 16 bits | 64 bits |
| An entry | 12 bytes | 20 bytes |
| The count of an entry's values, and its value field | 32 bits each | 64 bits each |
| The offset of the next directory | 32 bits | 64 bits |

It adds three types, 16 to 18
([the tag names, section 2](../tag-names.md#2-field-types)). The specification
says that the form does not depend on the version of DNG. raw-files reads these
points into the text: **[I]**

- **A value of up to 8 bytes lies in its entry**, since that is what the value
  field holds. The BigTIFF design says so [8].
- **The new types stand where a number is an offset or a length**: the lists of
  strips and tiles, the offset and length of a JPEG preview, and the pointers to
  other directories. The BigTIFF design names the lists and the SubIFDs tag [8].
  Any other number, such as ImageWidth, keeps the types its tag has. SHORT and LONG
  stay valid for offsets too.
- **A file of the 32-bit form does not have the new types.** An entry of one is
  left out there, as one of any unknown type.
- **A block inside the file has the 32-bit form**, such as a converted MakerNote.

The reader is checked on built files alone, some with everything but the header
past 4 GiB.

### GoPro's GPR files

GoPro calls GPR "an extension of DNG" that holds VC-5 compression [9]. **[P]**
The 17 public files are of eight cameras: the HERO5 to HERO11 Black, and the
FUSION. All that follows is what they hold. **[F]**

- **DNGVersion is 1.3.0.0, and DNGBackwardVersion 1.1.0.0.** Yet the DNG
  specification has no code for their compression. So a file's version does not
  tell a reader that it cannot read the raw data.
- **The first directory describes the raw data itself**, a mosaic of 16-bit
  samples. There is no SubIFD and no second directory.
- **No file holds a preview.** So a viewer has nothing to show of a GPR file.
- **All have an Exif directory**, and seven a GPS directory. None has a
  MakerNote.
- **ImageDescription is the file's path on the camera's card**, such as
  `C:\DCIM\100GOPRO\GOPR0055.GPR`. It says nothing of the picture. raw-files
  gives it as the description all the same.
- **Orientation is 2, a mirror image, on 13 files**: those of the HERO5 to HERO8
  Black and the FUSION. It is 1 on the other four. raw-files gives it as
  recorded.

How the raw data is stored is in
[raw-data.md, section 12](raw-data.md#vc-5-in-gopros-gpr-files).

### Files that are not what their name says

**Two of the 262 public files named `.dng` are JPEG files.** File 3978 is a
plain one. File 3839 is a JPEG whose Exif segment holds what a DNG's first
directory would, DNGVersion and the raw data's tags included. Its picture
is a JPEG all the same. raw-files opens both as JPEG files. **[F]**

## 2. The directories

NewSubfileType says what an image directory holds. [1] (p. 20) **[P]** It is
one LONG on every image directory but three files' raw data's. HDRMerge wrote
those as one SLONG (883, 884 and 885). raw-files reads both. TIFF gives a
missing one the value 0, and no file leaves it out of an image's directory.
[2] (p. 36) **[P]** **[F]**

| NewSubfileType | What it holds | Files |
|---|---|---|
| 0 | The raw data at its full size | 260 |
| 1 | A preview or a smaller copy | 190 |
| 65537 | Another rendering, not the first to show | 2 |
| 16 | An enhanced image: raw data already demosaiced | 1 |
| 65540 | A mask for a part of the picture, such as the sky | 1 |
| 4, 5, 8, 9 | A mask of transparent pixels, or a depth map | 0 |

- **Where the raw data's directory is.** It is the first SubIFD of the
  first directory on 164 files, and the first directory itself on 96.
  **[F]** The specification recommends a small picture in the first
  directory and does not require it. [1] (p. 13) **[P]**
- **Five files hold four raw images.** They are pixel shift shots of the
  Pentax K-1, K-1 Mark II and K-70 (files 2474, 3348, 7128, 7132 and 1753).
  The four directories of the chain each hold a thumbnail and a SubIFD with
  one raw image. The four images of a file have one size. **[F]** raw-files
  gives each as a raw frame (`CameraFile::raw_frames`).
- **The entries of a directory are not always in order.** They are not in
  the first directory of three files. **[F]**
- **One file's first directory leads to bytes that are no directory** (3974).
  They lie inside the file and read as 65,535 entries, nearly all of a type
  that does not exist. The raw data is in the first directory, and can be
  read. **[F]**

My own 973 files are all conversions by Adobe's software, of raw files from
my ILCE-7M2 (950), D7200 (20) and D600 (3). Each holds an enhanced image and
three smaller copies of it, in JPEG XL. **[F]**

## 3. Previews

| Beside the raw data | Files |
|---|---|
| A JPEG preview | 114 |
| No JPEG, and uncompressed RGB of 8 bits | 71 |
| No JPEG, and uncompressed YCbCr | 3 |
| No JPEG, and uncompressed grayscale of 16 bits | 2 |
| Nothing | 70 |

- **A preview is a rendered picture**: grayscale, RGB or YCbCr. Its
  PhotometricInterpretation is 1, 2 or 6. The specification has YCbCr for
  JPEG previews. [1] (p. 22) **[P]** Four files store it uncompressed (2738,
  3214, 3552 and 3563). **[F]**
- **75 files hold a JPEG about as wide as the raw data**, nine tenths of it
  or more. **[F]**
- **A smaller copy in linear raw is no preview.** It has
  PhotometricInterpretation 34892 and holds the camera's own colors. Three
  copies in file 7023, two in file 1383 and all of mine are such. **[F]**
- **BitsPerSample of a preview can be wrong.** Four files write 8, 0, 8 for
  uncompressed RGB (1043, 1193, 1950 and 2685), and one writes numbers above
  17,000 (667). Three write 4, 2, 0 or a single 12 for uncompressed YCbCr
  (2738, 3552 and 3563). **[F]**

- **A JPEG preview may be missing where its tags put it.** Four files
  declare one, and the bytes there are none (1421, 3024, 3025 and 4709).
  **[F]**
- **Other data can follow the JPEG** inside its declared length. Six files
  round the length up to a multiple of 512 bytes (1951, 2489, 3204, 7823,
  7872 and 8041). **[F]**

### What raw-files gives

A preview is a directory with NewSubfileType 1 and a rendered
PhotometricInterpretation, stored as a JPEG or as uncompressed 8-bit RGB.

| What raw-files gives of the 260 files | Files |
|---|---|
| A JPEG preview, some with pixels too | 110 |
| Pixels alone | 71 |
| No preview | 79 |

- **A wrong BitsPerSample does not cost the preview.** The five files with
  one hold exactly three bytes for each pixel, and are sound pictures. All
  samples of a DNG have one depth, of 8 bits or more. [1] (p. 20) **[P]** So
  three samples in three bytes are of 8 bits each. raw-files goes by that
  length, unless the tag states another depth: three equal numbers from 9
  to 32. **[F]**
- **Another rendering is no preview.** The specification has a program show
  one only when asked for it. [1] (p. 20) **[P]** On the two files that have
  one (6949 and 7273), it is the same picture between black bars. **[F]**
- **Uncompressed YCbCr and 16-bit grayscale are no previews.** A caller would
  have to convert them. Six files hold one (2738, 3214, 3215, 3552, 3563 and
  4272). **[F]**

## 4. The Exif tags

A DNG may keep Exif's tags in an Exif directory, as Exif has it, or in the
first directory, as TIFF/EP has it. The specification allows both and
prefers the first. [1] (p. 14) **[P]**

| Where | Files |
|---|---|
| In an Exif directory | 209 |
| In the first directory alone | 42 |
| In neither | 9 |

23 of the 209 files keep some of the tags in the first directory too.
**[F]** The count looked for the exposure time, the f-number, the ISO
speed, the original date, the focal length and the MakerNote.

- **A tag in one directory alone.** Six files with an Exif directory keep the
  original date in the first one (752, 753, 974, 1372, 2915 and 2988). Three
  keep the metering mode there (3024, 3025 and 4709). **[F]**
- **A tag in both** has the same value on all but three files. Two round the
  exposure time differently (4171 and 4172). The third gives another date
  too, an hour and a second away (1188). **[F]**
- **No file keeps a fraction of a second or an offset from UTC** in the first
  directory. **[F]**

Some files write a value in a form that Exif does not allow. ExifTool, run on
them, shows these values. raw-files gives none of them, as in any format:
**[F]**

| Value | Written as | Files |
|---|---|---|
| The exposure time and the f-number | Signed fractions | 3045 |
| The exposure bias | Unsigned fractions | 2061, 2599 and 3229 |
| The original date | Numbers of one digit, or `-` between them | 1421, 3045 and 4709 |

raw-files reads a tag from the Exif directory, and from the first one when the
Exif directory does not hold it.

- **Orientation** is required. [1] (p. 23) **[P]** Two files leave it out
  (1529 and 2989), and one writes 9, where TIFF's values end at 8 (1110).
  **[F]**
- **XMP** is in the first directory of 53 files, as IFD0's tag 0x02BC in the
  [XMP notes](../xmp-and-iptc.md). 42 write it as BYTE and 11 as UNDEFINED.
  On three it is too short to be a packet: four bytes or fewer (1087, 2317
  and 2318). One more file has a packet in another directory, that of a mask
  (4264). **[F]**
- **An IPTC block** is on no file, in either of the two tags for it. **[F]**
- **A GPS directory** is on 87 files. **[F]**

## 5. Names of the camera

- **Make and Model** are TIFF's own tags. The files write 49 texts of
  the Make, once the spaces that pad some are trimmed. Some makers have
  several, such as `LGE` and `LG Mobile`. 11 files write none. **[F]** Which
  texts name a maker is on the page of
  [camera names](../camera-names.md#2-makers).
- **UniqueCameraModel** (0xC614) is a name for the camera that is the same
  in every market, with its maker's name in it. The specification requires
  it. [1] (p. 25) **[P]** Three files leave it out (2061, 2599 and 3229).
  **[F]**

## 6. The MakerNote and the private data

- **The MakerNote** has its Exif tag on 61 files. None is a file of a Nikon
  or a Sony camera. **[F]**
- **DNGPrivateData** (0xC634) is the block a writer keeps its own data in.
  It starts with a text that names the writer, and its offsets count from
  its own start. [1] (p. 41) **[P]** 82 files have one: 36 start with
  `PENTAX `, 10 with `Adobe`, 32 with eleven other texts, and 4 with no
  text. **[F]**

### What Adobe's converters keep

Adobe's converters move the original file's MakerNote into DNGPrivateData.
A converted file has no MakerNote tag. ExifTool's documentation names the
blocks inside, and `MakN` is the one with the MakerNote. [4] **[S]** It does
not give the layout. The following is measured on the 10 public files and
on my 973. **[F]**

| Bytes | What they hold |
|---|---|
| 6 | `Adobe` and a zero byte |
| then, for each block: 4 | The block's name, in ASCII |
| 4 | The length of the block's data, big-endian |
| that many | The data |

The blocks fill DNGPrivateData to its last byte on every file. `MakN` is the
first of them on every file that has it. No block has an odd length, so the files do not show whether one would be padded.

A `MakN` block's data starts with six bytes:

| Bytes | What they hold |
|---|---|
| 2 | The byte order of the original file, `II` or `MM` |
| 4 | Where the MakerNote began in the original file, big-endian |
| the rest | The MakerNote, as the camera wrote it |

- **The blocks found.** Nine public files hold `MakN`: seven of Canon's,
  one of Fujifilm's and one of Nikon's (1988, from a D80). The Fujifilm file
  also holds `RAF `. The tenth, a Panasonic file, holds `Pano` alone. All of
  mine hold `MakN`, and my Sony ones also `SR2 `.
- **The byte order can differ from the DNG's.** File 1988 is little-endian,
  and its MakerNote is big-endian.
- **A Nikon MakerNote has a TIFF header of its own**, so its offsets need
  nothing from outside the block.
- **A Sony MakerNote counts its offsets from the start of the original
  file.** Less the number the block gives, each is a place in the block.
  On my 950 files, every value lies inside it. No public DNG was converted
  from a Sony file, so this rests on mine alone.

ExifTool's documentation warns that a converter can lose what a MakerNote
points at outside itself. It names Sony and Olympus. [4] **[S]** My files
show no such loss, for the 35 tags whose values lie at an offset. **[F]**

### What raw-files reads of it

raw-files reads the MakerNote when IFD0's Make names Nikon, Sony or Canon, as it
reads that of a NEF, an ARW or a CR3. Where DNGPrivateData has no `MakN` block, it
reads the one under Exif's tag. Six public files have one there, all merged from
Canon files by one program, and their offsets are right for the DNG
([notes on Canon's MakerNote](../cr3/makernote-and-metadata.md#7-where-the-makernote-lies)).
No file of a Nikon or a Sony camera has shown one there. **[F]**

- **What the MakerNote gives** in the original file, such as the settings and the
  lens, it gives here, but for [what needs Nikon's firmware](#what-needs-nikons-firmware). A code that means one thing in a raw file and another in a JPEG has its
  meaning in a raw file.
- **The picture's size, the depth and the compression** are those the DNG's own
  tags give. Nikon's CropArea does not change the size.
- **The focus points** are given when their frame has the shape of the DNG's
  picture, to within one pixel of rounding.
- **The small JPEG of a Nikon MakerNote** is one of the previews. It lies whole
  inside the block on the 24 Nikon files. **[F]**
- **The entries** are listed as those of any MakerNote.

I have the original raw file of each of my 973 files. The two give the same
value for everything that only the MakerNote records. **[F]** They are 950 files of an
ILCE-7M2, 20 of a D7200 and 3 of a D600. What differs is what the converter
writes:

| Value | Files that differ |
|---|---|
| The software, the depth of the samples, the size of the picture | 973 |
| The compression of the raw data | 950 |
| The exposure time or the f-number, as another fraction of the same value | 443 |
| The lens's name, which these NEF files do not record | 23 |
| The width of the raw data, 46 pixels less on a D600 | 3 |
| The orientation | 1 |

#### What needs Nikon's firmware

A converter puts its own name in IFD0's Software, where a Nikon body writes its
firmware. raw-files uses that text for two things, which a converted file would lack:

- the menu settings of some Z bodies, such as the Z 8 and the Z 9, whose place
  depends on the firmware. The diffraction compensation is one of them;
- the key of Nikon's encrypted records, on the few files where nothing else gives
  it. The lens's identifier and the camera's angles come from those records.

No file at hand shows either. The key is found on all 24 Nikon files.
