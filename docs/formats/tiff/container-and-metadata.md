# TIFF pictures: the container and the metadata

What a TIFF picture is, how raw-files tells one from a raw file, and
what it reads from one. Back to [the TIFF overview](README.md).

Claims carry the confidence tags of the TIFF notes
([README](README.md#confidence-tags)), which also says how files are
cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources) of the references page.

raw-files opens a TIFF picture as `Format::Tiff`, whatever camera wrote
it ([#302](https://github.com/kuolas/raw-files/issues/302)).

## Contents

1. [The Exif uncompressed file](#1-the-exif-uncompressed-file)
2. [How a picture is told from a raw file](#2-how-a-picture-is-told-from-a-raw-file)
3. [What raw-files reads](#3-what-raw-files-reads)
4. [Pixels as previews](#4-pixels-as-previews)

## 1. The Exif uncompressed file

### 1.1 What the standard defines

The Exif standard defines two kinds of picture file. A compressed file
is a JPEG, with the camera's data in its Exif segment
([the JPEG notes](../jpeg/README.md)). An uncompressed file is a TIFF
6.0 file that holds the picture as plain pixels. [1]

- **The picture is in the first IFD**, which the standard calls the 0th
  IFD. It is stored in one of two forms TIFF 6.0 defines: RGB, as its
  "RGB Full Color Images" (Section 6, p. 24), or YCbCr, as its "YCbCr
  Images" (Section 21, p. 89). [1] (4.5.1, p. 17) [2] **[P]**
- **Each sample is 8 bits.** RGB is sampled 4:4:4, and YCbCr 4:2:2 or
  4:2:0. [1] (4.4.3, p. 15) **[P]**
- **The pixels run in rows from the top**, each row from left to right.
  [1] (4.4.4, p. 16) **[P]**
- **The file's parts follow one another** in this order: the header, the
  0th IFD and its values, the 1st IFD and its values, the thumbnail's
  pixels, then the picture's. As in TIFF, where an IFD's values lie is
  not fixed. [1] (4.5.2, pp. 18 to 19, Figure 6) **[P]**
- **The camera's data is where a JPEG's Exif segment has it**: the
  standard tags in the 0th IFD, and the Exif IFD behind its pointer.
  [1] (4.5.2, p. 18) **[P]**
- **A YCbCr file adds three tags**: YCbCrCoefficients, YCbCrSubSampling
  and YCbCrPositioning. Everything else is recorded as in an RGB file.
  [1] (4.5.3, p. 20) **[P]**
- **The thumbnail is in the 1st IFD**, which the 0th IFD's next-IFD
  pointer leads to. A file need not have one, and then the pointer is
  zero. Beside an uncompressed picture, the thumbnail "shall not be
  recorded as JPEG compressed data": it is plain pixels too, in RGB or
  YCbCr. [1] (4.5.2, p. 19; 4.5.8, p. 25; Table 3, p. 26) **[P]**
- **PixelXDimension and PixelYDimension belong to a compressed file.**
  The standard calls each "specific to compressed data", and says that
  it "shall not exist in an uncompressed file". [1] (4.6.6.3.1 and
  4.6.6.3.2, p. 48) **[P]**
- **The file's name ends in `.TIF`.** [1] (4.8.3.1, p. 119) **[P]**

The standard's Annex A.1 gives a sample RGB file, entry by entry. It is
informative, not a rule. [1] (Tables 39 and 40, pp. 182 to 185) **[P]**

| Part | What the sample holds |
|---|---|
| The header | Big-endian (`MM`), with the 0th IFD at offset 8 |
| The 0th IFD | 20 entries. The picture is 640 by 480: ImageWidth and ImageLength (LONG), BitsPerSample 8, 8, 8, Compression 1, PhotometricInterpretation 2, SamplesPerPixel 3 and PlanarConfiguration 1. Its pixels lie in 96 strips of 5 rows, 9,600 bytes each (StripOffsets, RowsPerStrip, StripByteCounts). The other entries are ImageDescription, Make, Model, Orientation, XResolution, YResolution, ResolutionUnit, DateTime, Copyright and the Exif IFD's pointer. There is no NewSubfileType |
| The Exif IFD | 8 entries: ExifVersion, DateTimeOriginal, DateTimeDigitized, the three SubSecTime tags, FlashpixVersion and ColorSpace. Neither PixelXDimension nor PixelYDimension |
| The 1st IFD | 13 entries: a thumbnail of 80 by 60 in the same form, in one strip of 14,400 bytes |
| The pixels | The thumbnail's, then the picture's |

The tests build this file
([`tests/support/tiff_picture.rs`](../../../tests/support/tiff_picture.rs)).
Annex A.2 gives a YCbCr sample the same way (Tables 41 and 42, from
p. 185). No test builds it.

### 1.2 What Nikon's manual says

The D300S is one of the Nikon bodies that write such a file. Its manual
says [3] **[P]**:

- **The image quality TIFF (RGB)** records an uncompressed TIFF in RGB,
  at 8 bits a channel (p. 68).
- **The file's extension is `.TIF`** (p. 258).
- **The picture has one of the camera's three sizes**: 4,288 by 2,848,
  3,216 by 2,136 or 2,144 by 1,424 (p. 71).
- **A file takes about 36.6 MB, 20.6 MB or 9.3 MB** at those sizes
  (p. 394). Width times height times 3 bytes gives 36.6, 20.6 and 9.2
  MB. **[I]**
- **A TIFF taken in the Adobe RGB color space embeds an ICC profile**
  (p. 167).

No D300S file was read, so nothing here says how the D300S lays its
file out.

### 1.3 One file a D810 wrote

I read the directories of one TIFF that a Nikon D810 wrote, on 8
December 2026. Its Software is `Ver.1.00`. The
[README](README.md#confidence-tags) says why the file has no name here.
It is laid out as the standard says. **[F]**

| Part | What the D810 file holds |
|---|---|
| The header | Little-endian, with IFD0 at offset 8 |
| IFD0 | 23 entries. The picture is 7,360 by 4,912, with BitsPerSample 8, 8, 8, Compression 1 and PhotometricInterpretation 2. Its pixels are one strip of 4,912 rows and 108,456,960 bytes, which is 7,360 × 4,912 × 3, at offset 6,819,840. Among the other entries: Make, Model, Orientation, Software, DateTime, Artist, Copyright, an XMP packet of 12,288 bytes (tag 0x02BC, type BYTE), and the pointers to the Exif and GPS IFDs. There is no NewSubfileType and no SubIFDs tag |
| The Exif IFD | 36 entries, with a MakerNote and neither PixelXDimension nor PixelYDimension |
| The MakerNote | 6,748,688 bytes at offset 71,152, in the layout NEF files use: `Nikon`, a version of 2.11 and a TIFF header of its own. Its IFD has 60 entries. Its PreviewIFD (tag 0x0011) holds a baseline JPEG of 640 by 424, 134,377 bytes long. The MakerNote ends where the picture starts |
| IFD1 | 13 entries: a thumbnail of 160 by 120, with BitsPerSample 8, 8, 8, Compression 1 and PhotometricInterpretation 2, in one strip of 57,600 bytes at offset 13,552. There is no NewSubfileType |
| The file | 115,276,800 bytes |

Two things differ from the standard's sample, and neither breaks it.
The picture is one strip, where the sample has 96. And the file holds a
JPEG of the picture, inside the MakerNote, where a NEF of the same
maker keeps one too
([the NEF notes](../nef/container-and-previews.md#21-where-the-makernotes-preview-lies)).

## 2. How a picture is told from a raw file

### 2.1 Why the Make is not enough

A NEF and an ARW are TIFF files. raw-files tells a TIFF file that is
neither a DNG nor a picture, and whose first IFD is not in tiles
(section 2.2), by the Make of its first IFD.
It is a NEF when the Make starts with `NIKON`. It is an ARW when the
Make starts with `SONY`, or with `HASSELBLAD` beside the pointer to
Sony's private directory. A TIFF picture carries its camera's Make too. So the
Make cannot tell a camera's picture from its raw file, and what the
IFDs describe must.

A file built as the standard's sample, under the Make `NIKON
CORPORATION`, opened as a NEF before raw-files asked more than the
Make, and under `SONY` as an ARW
([#301](https://github.com/kuolas/raw-files/issues/301)).

### 2.2 The four points

A TIFF file is one whose header holds the number 42 after its
byte-order mark. raw-files refuses a file with any other number as no
TIFF file, before any point is asked.

A TIFF file is a picture when all four hold. raw-files then opens it as
`Format::Tiff`, whatever its Make. A NEF or an ARW is claimed only when
its file is no picture, so no file is taken for two formats.

1. **It is not a DNG.** A DNG holds DNGVersion in its first IFD, and is
   a raw file by that tag.
2. **The first IFD describes a picture:**
   - its samples are grayscale, RGB, YCbCr or CMYK:
     PhotometricInterpretation is 0 or 1 (grayscale), 2 (RGB), 6
     (YCbCr) or 5 (CMYK);
   - a pixel holds its colors' samples, one, three or four, and up to
     four more, such as an alpha channel or spot colors:
     SamplesPerPixel is 1 to 5 in grayscale, 3 to 7 in RGB or YCbCr,
     and 4 to 8 in CMYK;
   - a missing SamplesPerPixel is 1, as TIFF 6.0 has it;
   - every sample is 8 bits, every sample 16 or every sample 32:
     BitsPerSample gives one such value for each sample;
   - it is stored in strips, with a StripOffsets tag, or in tiles, with
     a tile tag, unless it is grayscale;
   - it is not marked as a reduced copy of another image:
     NewSubfileType is missing, or its bit 0 is clear;
   - it has a width and a height above zero.

   Compression is not asked: the picture may be compressed in any way,
   such as LZW, Deflate, PackBits or JPEG. Nor is SampleFormat: samples
   of floating point, as an editor may export a picture of high dynamic
   range, pass as integers do.
3. **No other IFD describes raw data.** An IFD does when:
   - its samples are a color filter array, the four-sample raw of Sony's
     ARQ files, or DNG's linear raw (PhotometricInterpretation 32803,
     32892 or 34892), whatever their width;
   - its samples are wider than the first IFD's;
   - it is stored in tiles;
   - it says it is the full-resolution image (NewSubfileType 0).

   The Exif, GPS and Interoperability IFDs hold no image and are not
   asked.
4. **The Exif IFD's PixelXDimension and PixelYDimension, where it holds
   both, equal the first IFD's width and height.**

raw-files asks point 4 before point 3: its two tags are held in their
entries, so it reads nothing more from the file. The NEF and ARW
readers ask the four points before they read the Make, so that a
picture opens as TIFF even when its Make is too long to read. In a NEF
or an ARW, the first IFD fails point 2 on tags held in their entries,
such as NewSubfileType, so asking costs no read.

The NEF and ARW readers also refuse a file whose first IFD has a tile
tag, of any type, before they read the Make. No NEF, NRW, ARW, SRF,
SR2 or ARQ file measured has one ([section 2.4](#24-the-measurement)).
**[F]** So a tiled file that is no picture, such as an editor's tiled
grayscale export, is refused under any Make, not taken for a raw file.

Each point has its reason:

- **Point 2 is the standard's definition, widened to editors'
  exports** ([section 1.1](#11-what-the-standard-defines)). A camera
  stores the picture uncompressed, three samples of 8 bits to a pixel.
  **[P]** An editor may export grayscale, CMYK, 16-bit or 32-bit
  samples, extra samples, tiles or compressed pixels under the camera's
  Make. Five of my own files are 16-bit exports, and Nikon's NX Studio
  and Adobe Photoshop write others ([section 2.4](#24-the-measurement)).
  **[F]** TIFF 6.0 makes bit 0
  of NewSubfileType the mark of "a reduced-resolution version of
  another image in this TIFF file", and 0 its default (Section 8,
  p. 36). [2] **[P]** So a first IFD that records 0 says what one
  without the tag says, and only bit 0 counts. **[I]**
- **A raw file's first IFD fails point 2.** In every NEF, NRW, ARW, ARQ
  and SR2 file measured it is marked as a reduced copy. In the one SRF
  file it holds 14-bit samples and no strips. **[F]**
  ([section 2.4](#24-the-measurement))
- **Point 2 leaves grayscale in tiles out.** The first IFD of 4 Leaf
  MOS raw files of raw.pixls.us holds tiled 16-bit grayscale raw data.
  **[F]**
- **Point 3 is for a raw file whose first IFD is a small picture that
  is not marked as a copy.** The Mamiya ZD file (562) has a first IFD
  of 144 by 192 in 8-bit RGB with NewSubfileType 0. Its first SubIFD
  is a color filter array of 4,016 by 5,344. **[F]**
- **Point 3 weighs samples against the first IFD's.** A 16-bit picture
  may keep a 16-bit thumbnail, which is no raw data beside it. **[I]**
  The Canon EOS-1D file (1958) holds 16-bit samples in IFD1 beside an
  8-bit first IFD, and point 3 still refuses it. **[F]**
- **Point 4 is for a raw file whose other IFDs say nothing of its raw
  data.** A Phase One IQ180 file (6392) has a first IFD of 644 by 480
  in 8-bit RGB with NewSubfileType 0, and an Exif IFD that records
  10,328 by 7,760. No IFD of its tree describes raw data. **[F]** The
  standard gives the two tags to a compressed file alone, so a camera's
  picture has neither. **[P]** A picture that holds them all the same,
  with its own size, passes. **[I]**

### 2.3 Tags that cannot be read

Damage costs only what it touches.

- **A tag of point 2 of another type or count is not read**, and then
  the file is no picture. ImageWidth, ImageLength, SamplesPerPixel,
  PhotometricInterpretation and NewSubfileType are each read as one
  SHORT or LONG. BitsPerSample is read only when it holds as many
  values as SamplesPerPixel says, at most eight. Only a missing
  NewSubfileType passes, and a missing SamplesPerPixel, which is 1.
  Compression is not read. Such a file may still be claimed as a NEF or
  an ARW, as it was before, unless its first IFD is in tiles.
- **StripOffsets and the tile tags count by their presence**, whatever
  their type. Whether the strips or tiles hold the pixels they should
  is not asked.
- **An IFD of point 3 whose role cannot be read says nothing.** It is
  one whose PhotometricInterpretation or NewSubfileType is not one
  SHORT or LONG, with no other sign of raw data
  ([tag-names.md, section 2](../tag-names.md#2-field-types)).
- **So does an IFD whose BitsPerSample cannot be read**, such as one
  over the cap on one value, or one of more than four values. Raw data
  has at most four samples to a pixel, so a longer BitsPerSample is not
  read at all: it would be read again by each step that asks every IFD
  ([#305](https://github.com/kuolas/raw-files/issues/305)). A tile tag
  or NewSubfileType 0 beside it does not change that.
  - A color filter array or Sony's four-sample raw is the exception:
    `is_raw` reads the PhotometricInterpretation first, and such an IFD
    is raw data.
  - The preview finder and the search for the raw size treat such an
    IFD in the same way.
- **A size tag of point 4 of another type or count is not held.** The
  Exif IFD then does not hold both, and point 4 passes.

### 2.4 The measurement

I ran the four points on 8 December 2026, with raw-files' own readers,
on every file that starts with a TIFF header. Point 2 then asked for a
camera's picture alone: uncompressed, three samples of 8 bits. On 9
December 2026 I ran them twice more, with a script of my own that walks
the IFDs, not raw-files. **[F]**

- The second run's point 2 took RGB or YCbCr, three samples to a pixel
  or four, all of 8 bits or all of 16, compressed or not, in strips.
- The third run asked points 2 and 3 as section 2.2 gives them. It gave
  the second run's counts, below: the same 50 public files pass point
  2, and the same 5 files of my archive are pictures.

| Files | TIFF files | Fail point 1 or 2 | Pass both, refused by 3 or 4 | Pictures |
|---|---|---|---|---|
| Public: my copy of [raw.pixls.us](https://raw.pixls.us/), every file | 1,084 | 1,034 | 50 | 0 |
| My own: raw files picked to cover my cameras' bodies and settings | 192 | 192 | 0 | 0 |
| My own: every NEF, NRW, ARW, SRF, SR2 and `.tif` file of my photo archive | 15,463 | 15,458 | 0 | 5 |

Of the 1,084 public files, 279 are DNGs. Each of them fails point 2 as
well, so point 1 decides for no public file. My archive also holds 458
DNGs, which the second and third runs left out: point 1 refuses them,
and each failed the first run's point 2 too.

The three runs agree on the public files, where the same 50 pass point
2, and on the 192 of my own, none of which passes it. raw-files built
with the second run's point 2, and again with the third's, opens none
of the 1,084 public files as TIFF: 289 open as NEF, 209 as ARW, and
the rest are refused. **[F]**

The 5 pictures of my archive are editors' exports of 16-bit RGB,
uncompressed, under a Nikon Make, written by Adobe Lightroom Classic
and by DxO's Silver Efex Pro 2 and Analog Efex Pro 2. Before point 2
was widened, raw-files opened them as NEF files. raw-files built with
the second run's point 2, and again with the third's, opens the 5 as
TIFF, and the other 15,458 files as NEF (12,297) or ARW (3,161).
**[F]**

Exports of Nikon's NX Studio, of 16-bit samples compressed with LZW,
are among copies of my files on another drive, which no count here
includes. They pass point 2 by the script, and raw-files built with
the second run's point 2 opens them as TIFF, each with no raw size and
one preview. **[F]**

Among the same copies are exports of Adobe Photoshop with no Make: CMYK
of 8 bits, and grayscale of 8 and of 16 bits. Each passes point 2 by
the script, as the third run asks it. **[F]**

The third run also asked for a tile tag in the first IFD of every NEF,
NRW, ARW, SRF, SR2 and ARQ file of the three sets: none of the 16,117
has one. **[F]** So the NEF and ARW readers refuse a tiled first IFD
([section 2.2](#22-the-four-points)).

The monochrome raw files of raw.pixls.us fail point 1 or 2. The Leica
M Monochrom's and M Monochrom (Typ 246)'s are DNGs. The first IFD of
the Pentax K-3 Mark III Monochrome's PEF holds 14-bit LinearRaw samples
(PhotometricInterpretation 34892), not grayscale. **[F]**

The first IFD of the public raw files of the two formats raw-files
reads, 498 files:

| Files | Count | The first IFD |
|---|---|---|
| NEF | 277 | NewSubfileType 1 |
| NRW | 12 | NewSubfileType 1 |
| ARW | 206 | NewSubfileType 1 |
| ARQ | 1 | NewSubfileType 1 |
| SR2 | 1 | NewSubfileType 1 |
| SRF | 1 | No NewSubfileType; BitsPerSample 14, 14, 14; no StripOffsets |

The 50 public files that pass points 1 and 2 are raw files of four
makers. Each has a first IFD in 8-bit RGB that is not marked as a
reduced copy: NewSubfileType is 0 on 49 of them and 2 on one.

| Maker | Files | The first IFD | Refused by | What refuses it |
|---|---|---|---|---|
| Phase One | 43 | 208 by 156 to 2,560 by 1,920 | Point 4 | The Exif IFD records another size: 10,328 by 7,760 on an IQ180 file (6392), 4,096 by 5,456 on a P25 file (7520), 11,664 by 8,750 on an iXM-100 file (3559) |
| Leaf | 4 | 608 by 456 | Point 4 | The Exif IFD records 7,320 by 5,484 (file 1972) |
| Mamiya | 1 | 144 by 192 | Point 3 | A SubIFD holds a color filter array (file 562). The Exif IFD has no size tags |
| Canon | 2 | 288 by 192 | Points 3 and 4 | IFD1 holds 16-bit samples, and the Exif IFD records 2,464 by 1,648 (the EOS-1D file, 1958; the other is the EOS-1Ds file, 3194) |

The 50 are named `.iiq` (35), `.tif` (14) and `.mef` (1). So a file's
name does not tell a picture either: 12 Phase One raw files and the two
Canon ones are named `.tif`.

### 2.5 What the points do not see

- **A raw format nobody measured** whose first IFD is a small picture
  not marked as a copy, whose other IFDs describe no raw data, and
  whose Exif IFD holds no size tags. Its file would be taken for a
  small picture. **[I]**
- **A TIFF of several pictures**, such as a scan of several pages. A
  second page marked as the full-resolution image (NewSubfileType 0) is
  raw data to point 3, so the file is no picture: under a Nikon or a
  Sony Make it is claimed as a raw file when its first IFD is in
  strips, and refused when it is in tiles, and under another Make it is
  refused. A page marked as a page (NewSubfileType 2), or not marked,
  is no raw data to point 3, whatever its width up to the first page's,
  so the file opens as a TIFF picture of its first page. **[I]**
- **A tiled pyramid**: a picture in tiles, with smaller copies of it in
  other tiled IFDs. Tiles in another IFD are raw data to point 3, so
  the file is no picture. Its first IFD is tiled, so it is refused
  under any Make. **[I]**
- **An editor's export of a shape point 2 does not take.** Under a
  Nikon or a Sony Make it is claimed as a raw file when its first IFD
  is in strips, and refused when it is in tiles. Under another Make it
  is refused. **[I]** The shapes:
  - five samples or more beyond the colors' own, such as five alpha or
    spot channels;
  - bilevel, of 1-bit samples;
  - a palette (PhotometricInterpretation 3);
  - CIE L\*a\*b\* (PhotometricInterpretation 8), and the ICC, ITU
    and LogLuv forms of it (9, 10, 32844, 32845);
  - CMYK of fewer inks than four, such as a duotone of two;
  - samples of another width than 8, 16 or 32 bits, such as 24-bit or
    64-bit floating point;
  - grayscale in tiles: the first IFD of 4 Leaf MOS raw files of
    raw.pixls.us holds tiled 16-bit grayscale raw data. **[F]**
- **A raw format whose header holds another number than 42.** 99 of
  the 112 ORF and ORI files of raw.pixls.us keep one 16-bit grayscale
  sample to a pixel, in strips, in their first IFD. They would pass all
  four points. **[F]** Their header starts `IIRO` or `IIRS`: the
  number 0x4F52 or 0x5352 where TIFF's holds 42. So raw-files refuses
  them as no TIFF file. Should the TIFF container accept those numbers,
  the test for a picture must ask for 42. A test pins this. **[I]**
- **SubfileType**, the tag NewSubfileType replaced in TIFF 6.0, is not
  asked: a first IFD marked as a reduced copy by SubfileType alone
  passes point 2. None of the 1,084 public files and 192 of mine of
  section 2.4 holds the tag in its first IFD. **[F]**
- **Damage that takes out both marks of a raw file.** A NEF whose first
  IFD loses its NewSubfileType entry to damage, and whose SubIFDs the
  walk cannot follow, passes all four points. It opens as a TIFF
  picture of its small first image, with the NEF's metadata and its
  MakerNote's JPEG. **[I]**
- **An IFD the walk does not reach** is not asked by point 3: one behind
  a damaged link, or deeper than the caller's `Limits` let the walk go.
  A raw file that only point 3 refuses, as the Mamiya ZD file, then
  passes, and opens as a small TIFF picture. **[I]**
- **A picture whose Exif IFD keeps the size tags of another picture**,
  as an editor may leave them after scaling the pixels. Point 4 refuses
  it: under a Nikon or a Sony Make it is claimed as a raw file, and
  under another Make it is refused. **[I]**
- **No camera's TIFF picture went through the four points.** The D810
  file's directories were read by a script
  ([section 1.3](#13-one-file-a-d810-wrote)), and raw-files did not
  open the file
  ([open-questions.md](open-questions.md#1-facts-to-establish-from-files)).

## 3. What raw-files reads

raw-files reads a TIFF picture as it reads a JPEG: the same metadata and
the same entries. Its previews are its own pixels and the JPEGs it holds.
The record on picture files decides what each gives
([ADR014](../../architecture-decisions/adr014-picture-files-as-formats-of-their-own.md)),
and the record on the API's shape what a preview may be
([ADR009](../../architecture-decisions/adr009-public-api-shape.md)).
The tests check each point on built files
([test-data.md](test-data.md#2-the-built-files)).

### 3.1 The metadata

- **The standard tags** of IFD0 and the Exif and GPS IFDs, read as in a
  raw file: the camera, the capture time, the exposure, the lens, the
  orientation and the rest.
- **The image size is the picture's**: the first IFD's ImageWidth and
  ImageLength, as the four points read them. The Exif IFD's
  PixelXDimension and PixelYDimension are not read, as in a JPEG.
- **No raw size**, no raw bit depth and no raw compression. A picture
  whose first IFD records NewSubfileType 0 says it is the
  full-resolution image, as raw data does, and still has no raw size.
  So does a picture of samples wider than 8 bits, or in tiles, as raw
  data is.
- **The MakerNote** is read by the reader of the maker IFD0's Make
  names, Nikon's, Sony's or Canon's, as in a JPEG. It adds what it records and
  the standard tags lack. A MakerNote of another maker is not read.
- **No JPEG quality or JPEG compression.** A TIFF picture holds no JPEG
  the camera wrote. Its MakerNote may still record the camera's JPEG
  setting, which is not the file's. **[I]**
- **The focus point** comes from the MakerNote, and is kept only when
  its frame has the picture's shape, as in a JPEG. An export cut to
  another shape gives none.
- **The XMP packet** of IFD0's tag 0x02BC, and **the IIM block** of
  IFD0's tag 0x83BB, or else of Photoshop's resources in tag 0x8649,
  are read as in a NEF. The D810 file holds an XMP packet there
  ([section 1.3](#13-one-file-a-d810-wrote)). **[F]**

### 3.2 The previews

- **The picture and the thumbnail** are previews, as the pixels the
  file stores, `PreviewFormat::Rgb8`, when each lies in the file as one
  run of uncompressed 8-bit RGB ([section 4](#4-pixels-as-previews)).
  An editor's picture is none when its pixels are not three 8-bit RGB
  samples, when it is compressed other than as one JPEG stream, or
  when it is in tiles. Such a file gives its
  thumbnail and its JPEGs, or no preview at all. A picture stored as
  one JPEG stream in one strip, with no JPEGTables, is a JPEG preview,
  whatever IFD0's NewSubfileType says. The picture is the largest preview whenever it is
  larger than every JPEG the file holds, as in the D810 file. The
  standard's sample gives both, and so would the D810 file, by what was
  written down of its directories. **[P]** **[I]**
- **The JPEGs the file holds** are previews too: those its IFDs
  declare, and the one in a Nikon MakerNote's PreviewIFD. The D810
  file holds one of 640 by 424 there. **[F]** Each is checked as every
  preview is.
- **Every preview takes IFD0's orientation**, the picture's.

### 3.3 The entries

The entries are those of every IFD of the tree, then those of the
MakerNote's IFDs, as in a NEF. A MakerNote IFD that cannot be read is
listed as skipped.

## 4. Pixels as previews

A TIFF picture holds its picture as pixels a caller can read as they
are: rows from the top, each pixel its red, green and blue bytes. So
raw-files offers them as a preview, in a format of its own,
`PreviewFormat::Rgb8`, with no media type and no file extension
([#302](https://github.com/kuolas/raw-files/issues/302)). The preview's
bytes are the pixels in the file, never bytes built for the caller, so
`Preview::byte_range` gives them, as it gives a JPEG's.

### 4.1 The rule

A directory gives a preview of pixels when every point holds:

- **It is not compressed.** Compression is 1, or missing, which TIFF
  6.0 reads as 1. [2] (Section 3, p. 17) **[P]**
- **Its pixels are 8-bit RGB.** PhotometricInterpretation is 2,
  SamplesPerPixel 3 and BitsPerSample 8, 8, 8: the Baseline RGB image of
  TIFF 6.0, and the Exif standard's uncompressed RGB primary image. [2]
  (Section 6, p. 24) [1] (4.5.2, p. 18) **[P]**
- **A pixel's samples lie together.** PlanarConfiguration is 1, or
  missing, which TIFF 6.0 reads as 1. [2] (Section 8, p. 38) **[P]**
- **It is stored in strips**, with no tile tag.
- **Its width and its height are above zero.**
- **Its strips are one run.** Each strip starts where the one before
  it ends, in the order StripOffsets lists them, and together they are
  exactly width × height × 3 bytes. A row of 8-bit samples ends on a
  byte, so no row is padded. [2] (Section 3, p. 17; Section 8, p. 40)
  **[P]**
- **The run lies inside the file**, and inside the block the directory
  was read in.

The preview's size is the directory's width and height, which the
run's length bears out. RowsPerStrip is not asked: the strips are what
a caller reads, however many rows each holds.

The first IFD of a TIFF picture gives its picture by this rule, whatever
its NewSubfileType says: an editor marks the picture as the
full-resolution image, as a raw file marks its raw data. Every other
directory that is not raw data, the thumbnail's among them, is asked as
well. Two directories that name the same pixels give one preview: the
picture, asked first.

The same rule gives the previews of pixels of the other formats, from
every directory that is not raw data: the thumbnail most NEF files keep
in IFD0
([../nef/container-and-previews.md, section 7.3](../nef/container-and-previews.md#73-the-thumbnail-of-pixels)),
and the thumbnail of a JPEG's Exif segment when it is uncompressed,
inside the segment
([../jpeg/container-and-metadata.md, section 6](../jpeg/container-and-metadata.md#6-the-thumbnail-in-ifd1)).
In a raw file, a directory that says it is the full-resolution image is
raw data, whatever its pixels, and gives no preview.

A CR2's sensor values have a rule of their own
([../cr2/container-and-previews.md, section 7](../cr2/container-and-previews.md#7-the-small-picture)).

The standard's sample of Annex A.1 stores its picture in 96 strips of 5
rows, one after the other, and its thumbnail in one strip. [1] (Tables
39 and 40, pp. 182 to 185) **[P]** The D810 file stores each in one
strip of exactly its size's length
([section 1.3](#13-one-file-a-d810-wrote)). **[F]**

### 4.2 What the rule leaves out

Each of these gives no preview, and the file still opens with its other
previews. The first five are editors' exports, which the four points
take for pictures ([section 2.2](#22-the-four-points)):

- **A picture of 16-bit samples**, as five of my own files are
  ([section 2.4](#24-the-measurement)), or of 32-bit samples. A caller
  would have to scale the samples to show it. **[F]** **[I]**
- **A compressed picture**, as Nikon's NX Studio exports one, with LZW.
  A caller would have to decode it. One stored as one JPEG stream is a
  JPEG preview instead (section 3). **[F]**
- **A picture with an alpha channel**, four samples to a pixel, or with
  other extra samples. A caller would have to drop them. **[I]**
- **A picture in grayscale or CMYK**, as Adobe Photoshop exports one
  ([section 2.4](#24-the-measurement)). A caller would have to convert
  it to show it. **[F]**
- **A picture in tiles.** A caller would have to join its tiles. **[I]**

No measured file is stored in any of these other ways:

- **A picture in YCbCr.** A caller would have to convert it to show
  it. The four points take such a file for a picture
  ([section 2.2](#22-the-four-points)). **[I]**
- **Strips that are not one run**, with a gap between two of them or
  listed out of order. A caller would have to join them. **[I]**
- **Planes of one sample each**, PlanarConfiguration 2, which TIFF 6.0
  does not recommend for interchange. [2] (Section 8, p. 38) **[P]**
- **Lists of strips that cannot be read**: one longer than the cap on
  one value, or one that would take the lists read while the file opens
  past the file's length. The lists of a sound file are distinct bytes
  of it and stay within that bound. IFDs that share lists may pass it,
  since each IFD counts them again; then the later IFDs give no preview
  of pixels ([#312](https://github.com/kuolas/raw-files/issues/312)).
  **[I]**

The color profile a TIFF picture may embed is not carried with the
preview. The metadata gives the picture's color space.

### 4.3 How large a picture is

A picture of pixels is large: the D810's is 108,456,960 bytes. **[F]**
A Nikon D850's or Z 7's, at 8256 by 5504, would be 136,323,072, more
than 128 MiB. **[I]** `Limits::max_preview_bytes` caps how many bytes
one preview may read, 256 MiB by default: a picture of up to 89 million
pixels. A larger one is listed with the previews, and read under a
raised cap. A caller that wants a small preview asks for one with
`CameraFile::preview_at_least`.
