# DNG: the raw data

How a DNG file stores its raw data, and the tags that say how to read it.
Back to [the DNG overview](README.md), which says what the confidence tags
mean and how files are cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources).

The counts are over the 260 public DNG files, and come from tags, sizes and
stream headers. A sentence says so where samples were read. My own 973 files
are all of one layout: a 16-bit mosaic, as lossless JPEG in tiles. **[F]**

raw-files decodes the mosaics and the linear raw of whole numbers of 8 to 16
bits, uncompressed or as lossless JPEG. It refuses every other layout by its
name.

## Contents

1. [The layouts](#1-the-layouts)
2. [Strips and tiles](#2-strips-and-tiles)
3. [Uncompressed samples](#3-uncompressed-samples)
4. [Lossless JPEG](#4-lossless-jpeg)
5. [The linearization table](#5-the-linearization-table)
6. [The pattern](#6-the-pattern)
7. [The levels](#7-the-levels)
8. [The areas](#8-the-areas)
9. [The white as shot](#9-the-white-as-shot)
10. [Opcode lists](#10-opcode-lists)
11. [Color](#11-color)
12. [Other compressions](#12-other-compressions)
13. [What the specification has and no file shows](#13-what-the-specification-has-and-no-file-shows)
14. [What LibRaw gives](#14-what-libraw-gives)

## 1. The layouts

PhotometricInterpretation tells the two kinds of raw data. 32803 is a
mosaic, behind a color filter array. 34892 is linear raw, which holds every
color at each pixel, from the sensor or already demosaiced. [1] (p. 22)
**[P]** Files with no color filter use it too, with one sample a pixel.
**[F]**

| Raw data | Stored as | Files |
|---|---|---|
| Mosaic | Uncompressed | 159 |
| Mosaic | Lossless JPEG | 69 |
| Mosaic | JPEG with loss, 12 bits | 3 |
| Mosaic of floating-point numbers | Uncompressed, or Deflate | 6 |
| Linear raw, three samples a pixel | Uncompressed | 5 |
| Linear raw, three samples a pixel | Lossless JPEG | 10 |
| Linear raw, three samples a pixel | JPEG with loss, 8 bits | 2 |
| Linear raw, three samples a pixel | JPEG XL | 1 |
| Linear raw, one sample a pixel | Uncompressed | 3 |
| Linear raw, one sample a pixel | Lossless JPEG | 2 |

Compression names the coding, and raw-files gives it as the raw compression:

| Compression | Coding | Raw compression |
|---|---|---|
| 1 | Uncompressed | Uncompressed |
| 7 | JPEG, lossless on 81 files and with loss on three (4439, 4440 and 7317) | As the frame header of the first stream says |
| 8 | Deflate, on three files of floating-point numbers (883 to 885) | Lossless |
| 34892 | JPEG with loss | Lossy |
| 52546 | JPEG XL | None: it codes with loss or without, and the one file does not say (7783) |

The specification gives the codes. [1] (p. 21) **[P]** BitsPerSample is one
number for each sample of a pixel, and the numbers agree on every file.
**[F]**

The files of one sample a pixel and no filter are three monochrome cameras'
(974, 1087 and 7081) and two film scans (3215 and 4272). **[F]** raw-files gives
them as a `Monochrome` image, and those of three samples as a `LinearRaw`. It
decodes no linear raw of another count of samples, and none whose samples differ
in depth. No file has either. **[F]**

## 2. Strips and tiles

| Data | Files |
|---|---|
| One strip | 158 |
| Several strips | 54 |
| Tiles | 48 |

- **The data lies inside the file on every file**, by the offsets and the
  lengths its directory gives. **[F]**
- **The offsets rise from piece to piece** on all but one file, the Light
  L16's (2153). **[F]**
- **The samples of a pixel lie together.** PlanarConfiguration is 1, or
  absent, which means the same. **[F]** The other value, 2, puts each color in a
  plane of its own ([section 13](#a-plane-for-each-color)).
- **The samples of a strip or tile are rows of the image**, from the left. **[F]**
  Three tags can ask for another order
  ([section 13](#the-order-of-the-samples)).

## 3. Uncompressed samples

A depth other than 8, 16 or 32 bits is packed, always from the highest bit
of each byte down, whatever the byte order. [1] (p. 20) **[P]** So the other
three are stored in whole bytes, in the file's byte order. **[I]**

| Bits a sample | Files |
|---|---|
| 8 | 4 |
| 10 | 23 |
| 12 | 51 |
| 14 | 6 |
| 16 | 83 |

The counts take in linear raw, and leave out floating-point numbers.

- **A row starts at a whole byte**, as TIFF has it. [2] **[P]** No file tests
  it: on each, the bits of a row fill whole bytes. No row is padded beyond that.
  **[F]**
- **The words of a big-endian file are big-endian.** Neighboring samples of
  files 2318, 3215 and 4272 are at least 20 times closer when read so.
  **[F]**
- **A strip can be longer than its samples.** Three Leica files have 224
  bytes more (1797, 1951 and 2489), and six of the Sigma fp have 8 or 12
  (7278 to 7283). All are fewer than the file's rows. **[F]** raw-files passes
  over them. It refuses a strip or tile with a byte or more for each of its rows,
  since its rows may be padded, or its samples lie in wider words.
- **A strip's stated length can be too short.** File 5140, of a Hasselblad
  L2D-20c, gives 41,775,360 bytes for 5,376 by 3,956 samples of 16 bits,
  which take 42,534,912. The samples are all there: the picture goes on past
  the stated end, and the grid ends exactly where the file does. The stated
  length is that of the 5,280 columns of its active area. **[F]**
  raw-files reads one strip whose samples end where the file does, whatever
  length it states. Any other strip or tile that is too short is malformed.

## 4. Lossless JPEG

Compression 7 means a JPEG stream a strip or tile. For raw data it is the
lossless process of T.81, with Huffman codes, whose frame header is SOF3.
[1] (p. 21) [3] (Annex H) **[P]** 81 files hold it. All pieces of a file have
the same header. **[F]**

**The stream's shape need not be the piece's.** Only the count of samples
must agree. This lets a mosaic's samples be predicted from others of their
color. [1] (p. 21) **[P]**

| The stream against its strip or tile | Files |
|---|---|
| Two components, half as wide | 62 |
| One component, twice as wide with half the rows | 8 |
| The same shape | 11 |

The samples follow one another in the same order in both. So one row of the
second kind holds two rows of the image. **[F]**

- **The predictor** is 1 on 72 files, 6 on 8 and 7 on one (4264). The eight
  are those of the second shape. **[F]**
- **Restart markers** are on eight files, all of Samsung phones. Their
  intervals are 8,160, 58,368 and 64,000: one row, or 16. **[F]** I decoded each
  interval of the eight on its own, with a program written apart from raw-files.
  No marker is missing or out of turn. Each interval holds exactly its samples,
  and ends within the last byte before its marker. **[F]**
- **Three of the eight hold samples above their stream's precision** (6697, 6734
  and 7150). The precision is 14 bits, 12 and 14. It is the same as
  BitsPerSample, and the white level is the largest number of so many bits.

  | File | Samples above | Largest, and the largest the precision allows |
  |---|---|---|
  | 6697 | 4,391 of 149,817,600 | 16838, 16383 |
  | 6734 | 7,489 of 27,024,000 | 4183, 4095 |
  | 7150 | 742 of 149,817,600 | 16488, 16383 |

  The camera wrote them so: the coding is sound on both sides of them. **[F]**
  raw-files limits each to the largest number, which is the white level, and
  counts it as damage of the image.
- **The stream's precision can be below BitsPerSample.** Five Apple files
  say 16 bits and code 12, and three Leica files say 16 and code 14. **[F]**
  raw-files gives the stream's as the depth of the samples.
- **A stream holds one to three tables of codes.** **[F]**

**Files before DNG 1.1 can differ from T.81.** The category 16 of T.81 holds one
difference, -32768, whose code no bits follow. [3] (Table H.2) **[P]** Adobe's
first software wrote 16 bits after it all the same. The specification asks
readers to do as it did, for files below version 1.1. [1] (p. 123) **[P]**

Three files are of version 1.0 with 16-bit lossless JPEG. I decoded every tile
of them in both ways, with a program written apart from raw-files:

| File | Tiles | Tiles that use the code | Its uses |
|---|---|---|---|
| 2061 | 192 | 0 | 0 |
| 2599 | 135 | 2 | 2 |
| 3229 | 192 | 18 | 2,096 |

- **The files do as the specification says.** With 16 bits after the code, each
  of the 20 tiles ends in the last byte before its end marker. With none, not
  one does. **[F]**
- **The 16 bits are the difference**, written as those of every other category
  are. In file 3229, 2,085 of them give another number than -32768, up to twice
  as far from zero. The specification speaks of -32768 alone. **[F]**

## 5. The linearization table

LinearizationTable (0xC618) maps each stored number to a linear one. A
number past its end takes the last entry. [1] (pp. 27 and 99) **[P]**

18 files have one. **[F]**

| Entries | Bits stored | Bits of the largest entry | Files |
|---|---|---|---|
| 256 | 8 | 12 | 2 |
| 256 | 8 | 14 | 2 |
| 683 | 16 | 12 | 1 |
| 4,096 | 12 | 16 | 11 |
| 4,096 | 14 | 14 | 1 |
| 65,536 | 16 | 16 | 1 |

Every table rises, or stays level, from entry to entry. The last one leaves
each number as it is (3876). The black and white levels are on the scale of
the table's output, since the table comes first. [1] (p. 99) **[P]**

raw-files gives the table's output as the samples. Their depth is that of the
largest entry that a stored number can reach.

## 6. The pattern

- **CFARepeatPatternDim and CFAPattern** give a tile of colors. DNG takes
  both from TIFF/EP. [1] (p. 22) **[P]**
- **The tile is 2 by 2** on 236 mosaics, and 6 by 6 on one, a Fujifilm
  X100S's converted file (2644). **[F]**
- **The colors are red, green and blue** on every file. CFAPlaneColor
  (0xC616), where a file has it, is 0, 1, 2. **[F]**
- **The tile starts at the corner of the active area**, not of the stored
  image. [1] (p. 22) **[P]** See [the areas](#8-the-areas).
  raw-files gives a pattern that starts at the image's corner. Where the active
  area cannot be used, nothing says where the pattern starts, and the raw data is
  refused as malformed.
- **CFALayout** (0xC617) is 1, a rectangular grid, or absent, which means the
  same. [1] (p. 26) **[P][F]** 2 to 9 are staggered grids, in which every second
  row or column is shifted by half a place. The specification numbers rows and
  columns from one, and does not say from which corner. **[P]** raw-files takes
  the corner of the active area, where the pattern and the black level start.
  **[I]** It gives the layout as counted from the image's corner. So where the
  area starts at an odd row or column, two layouts change places: a column that
  is shifted down leaves its neighbors up. No file shows any of this. Raw data
  whose CFALayout is no such number is refused as of an unknown layout.

**The colors of linear raw** are those of its planes, which CFAPlaneColor names.
Without the tag they are red, green and blue. [1] (p. 26) **[P]** No file of
linear raw has it. **[F]** raw-files gives the colors in the tag's order. The raw
data is refused when the tag does not name three colors.

## 7. The levels

- **BlackLevel** (0xC61A) is the number for no light. It is a tile, whose
  rows and columns BlackLevelRepeatDim gives, with one number for each
  sample of a pixel. Without the tag it is 0. The tile starts at the corner
  of the active area. [1] (pp. 27 and 28) **[P]** Without
  BlackLevelRepeatDim the tile is 1 by 1, as on 51 files. [1] (p. 27)
  **[P][F]**
- **WhiteLevel** (0xC61D) is the number at which a sample is saturated, one
  for each sample of a pixel. Without the tag it is the largest number the
  bits can hold, and 1.0 for floating-point numbers. [1] (p. 29) **[P]** The
  six files of floating-point numbers record 15488. **[F]**
- **BlackLevelDeltaH and BlackLevelDeltaV** (0xC61B, 0xC61C) are differences
  from that black level, one for each column and each row of the active area.
  [1] (pp. 28 and 29) **[P]** No file has them. **[F]**

| What the files record | Files |
|---|---|
| BlackLevel | 254 |
| BlackLevel, all of it zero | 77 |
| BlackLevel, with different numbers in its tile | 28 |
| BlackLevel, with a number that is not whole | 11 |
| WhiteLevel | 257 |
| WhiteLevel at the largest number of its depth, or of the depth of the table's output | 108 |

- **The black level's tile** is 1 by 1 or 2 by 2. Eight Samsung files of
  linear raw have 2 by 2 with three numbers a place, 12 in all, and so has
  the one in JPEG XL. **[F]** The numbers of a place lie together. [1] (p. 27)
  **[P]** No file shows it, since all 12 are zero on the eight. **[F]**
- **BlackLevelRepeatDim can be cut short.** File 7081 has one number where
  two are due. It is 1, and there is one black level. **[F]**
- **The white level can be above every number the table gives.** It is on
  eight files (753, 2988, 4354, 4437, 4438, 4439, 4440 and 5415). Their
  clipped samples lie at the table's last entry, below the white level. Five
  files show it (753, 2988, 4354, 4437 and 4438). In file 4438,
  1,198 samples lie at that entry, of every color. File 5415 has no clipped
  samples: its largest is 10576. The samples of 4439 and 4440 were not read, as
  they are JPEG with loss. **[F]**
- **The white level is what the file says, and not always where its samples
  clip.** I looked at the 228 mosaics that raw-files decodes. **[F]**
  - 30 have samples above the white level. In file 8172, those are 1,237,936.
  - Those of some files clip below it. File 7316 has 17,183 samples at 50076,
    and none above. Its white level is 51080.
- **The white level is one number** for all three samples of a pixel, on
  every file of linear raw. **[F]**

**From stored numbers to light.** The specification's steps are the table,
then the black level, then a scale that takes the white level to 1.0, then
clipping. The scale is one over a difference: the white level less the
largest black level of that sample's plane. Numbers above 1.0 become 1.0.
Numbers below 0.0 may become 0.0, but the specification recommends keeping
them. [1] (p. 99) **[P]**

**What raw-files gives.** The recorded levels are the file's. These are the
levels to develop with:

| The file records | Black level | White level |
|---|---|---|
| The tag | The recorded one | The recorded one. With a table, its largest entry at or below that |
| No tag | 0, plus the differences | The largest number of BitsPerSample bits. With a table, none |
| What cannot be used | None | None |

- **A tag that cannot be used never gets the default.** Its value may lie past
  the end of the file, or have a wrong type or count. The black level is one
  thing made of its four tags. So one bad tag costs all of it.
- **Linear raw has a level for each sample of a pixel**, of each kind. A tag that
  holds another count of numbers cannot be used. The differences by column and row
  are the same for the three samples.
- **BlackLevelRepeatDim of one number** counts as 1 by 1 when it is 1 and there
  is one black level, as in file 7081.
- **A tile of more than 6 rows or columns is not read.** The specification sets
  no such bound, and no file has one. **[P][F]**
- **The tile and the differences count from the image's corner**, where the file
  counts them from the active area's.
- **The border gets the smallest difference of each list.** The file says nothing
  of it. With that number, the largest black level of the image is the active
  area's, from which the specification scales. This holds when the area is as
  large as the tile. Zeros could make the scale smaller or larger.
- **The default white level goes by BitsPerSample**, also where a JPEG codes fewer
  bits. Three files leave WhiteLevel out, all film scans of 16 bits (3215, 3721
  and 4272). **[F]**

## 8. The areas

- **ActiveArea** (0xC68D) is the part of the sensor that light reaches: its
  top, left, bottom and right. Without the tag it is the whole image.
  [1] (p. 44) **[P]** 176 files have it, and on 90 it leaves a border.
  **[F]**
- **raw-files gives it as the image's `active_area`**, and `None` where a file does
  not record one. In linear raw, one that cannot be used costs itself and the
  black level, whose tile starts at its corner.
- **Its top and left are even on every file.** So a tile of 2 by 2 falls the
  same from the image's corner as from the area's. The 6 by 6 file's area
  starts at the image's corner. **[F]**
- **MaskedAreas** (0xC68E) are places that light does not reach, for
  measuring the black level. A reader need not support them. [1] (p. 44)
  **[P]** One file has the tag (5098). **[F]**
- **DefaultCropOrigin and DefaultCropSize** (0xC61F, 0xC620) are the final
  picture, counted from the corner of the active area. Their numbers may be
  fractions. Without the tags, the origin is 0, 0 and the size is the whole
  stored image. [1] (p. 31) **[P]**

| DefaultCrop | Files |
|---|---|
| Inside the active area, or all of it | 236 |
| An origin with a denominator of zero (2061, 2599 and 3229) | 3 |
| Absent | 21 |

- **No file gives a part of a sample.** Two write whole numbers over a
  denominator other than 1 (1383 and 1421). **[F]**
- **The size for a file without the tags can be too large.** File 1372 has
  none, and its image is 4,212 columns wide, but its active area 4,208.
  **[F]**

- **DefaultScale** (0xC61E) says how far a sample is from square. It is 1,
  or absent, on every file. **[F]**
- **DefaultUserCrop** (0xC7B5) is a further crop that a user can undo. 26
  files have it. **[F]**

raw-files takes the crop as the image size when it lies inside the active
area, and its numbers are whole. A file with an active area that cannot be
used has no crop, since nothing says where one starts. Without a crop, the
image size is the size of the stored image.

## 9. The white as shot

- **AsShotNeutral** (0xC628) is the color of a neutral gray in the camera's
  own colors, after the levels are applied. [1] (p. 36) **[P]** 252 files
  have it, with three fractions. **[F]** The gain of a color is one over its
  number. **[I]** raw-files gives the gains with green's at 1.0. On 56 files, the
  number of green is not 1. **[F]**
- **Its numbers are in the order of the planes of color**, which CFAPlaneColor
  names: red, green and blue where the tag is absent. [1] (pp. 26 and 36) **[P]**
  raw-files reads any order. It gives no gains without a number for green, or
  where a color of the pattern has none.
- **The first directory holds it on every file that has it.** So it is one for
  all the raw images of a file. **[F]**
- **AsShotWhiteXY** (0xC629) gives the same as a chromaticity. A file has
  one of the two, not both. [1] (p. 36) **[P]** Three files have it (3721,
  5098 and 7751). Turning it into gains takes the color matrices. **[F]**
- **Five files have neither.** They are those with no color filter. **[F]**

## 10. Opcode lists

An opcode is a step of processing the file asks a reader to do. There are
three lists: for the stored numbers, before the linearization table; for the
samples after the levels; and for the picture after demosaicing. The lists are big-endian in every file.
Each opcode has a number, a version, flags and its parameters. The lowest
flag marks one that a reader may leave out. [1] (pp. 58, 59 and 105) **[P]**

138 files hold at least one opcode, and 46 hold one a reader may not leave
out. **[F]**

| Opcode | What it does | Files | In list |
|---|---|---|---|
| GainMap | Brightens by a grid of gains, against shading | 80 | 2 on 69, 3 on 11 |
| FixBadPixelsConstant | Fills in samples that hold a given number | 41 | 1 |
| WarpRectilinear | Straightens the lens's distortion | 32 | 3 |
| FixVignetteRadial | Brightens towards the corners | 12 | 3 on 10, 1 and 2 on one each |
| FixBadPixelsList | Fills in samples at given places | 3 | 1 |
| MapPolynomial | Maps numbers through a polynomial | 2 | 2 |
| MapTable | Maps numbers through a table | 1 | 1 |

- **A gain map of list 2** is four maps, one for each place of a 2 by 2
  tile, on 67 files. Two files of the Sigma fp and fp L have one map for all
  places (7273 and 6949). **[F]**
- **A list fills its tag.** 195 of the 196 lists end with their last opcode. 39
  of them hold none. The other is a tag of no bytes, so it does not hold even the
  count (2155). **[F]**
- **One file has a first list and a table** (3876), whose table gives every
  number back as it is. **[F]**

raw-files gives the lists with each opcode's number, version, flags and bytes,
and does none of the steps. Where a list ends inside an opcode, it says how many
are missing. No file has such a list.

### Where an opcode's places count from

The specification does not say whether they count from the corner of the stored
grid or from that of the active area.

- **In lists 2 and 3, from the active area's corner.** **[F]** Six files have an
  area in these lists and an active area smaller than the grid (1110, 1265, 1372,
  2206, 3009 and 5140). On each, the area has the size of the active area, to
  within one row and one column, and not that of the grid. The active area starts
  away from the grid's corner on four of them.
- **The samples agree**, on files 1265 and 3009. **[F]** An area that counted
  from the grid's corner would end inside the picture, about 74 and 96 columns
  before its right edge. The gain there is about 3 and 1.8, so the picture would
  step down at that column. The samples themselves have no step there that would
  make up for it.
- **In list 1, no file shows it.** The files whose list has an area or a place
  have no border. File 1955 has a vignette there and a wide border, and nothing
  says of which of the two its optical center is the middle.

### What the parameters hold

I read the parameters of every opcode of the public files, by a script written
apart from raw-files. Each opcode's parameters fill its bytes exactly, and every
floating-point number is finite. **[F]**

- **Gain maps** have 1 × 1 to 100 × 60 points, and 1 × 1 on 20 files. Those of
  list 3 have a gain for each of three planes.
- **The end of a map's area.** The specification does not say whether Bottom and
  Right are the last row and column, or the first past them. In its example of
  ActiveArea they are the first past them. [1] (p. 72) **[P]** Of the 80 files with
  a map:
  - 18 record the size of the image, which is that reading;
  - 35 record one less, so the last row and column get no gain by it;
  - 8, of Sigma bodies, leave out a margin;
  - 16 reach past the image, and 3 end thousands of rows before its end. All 19
    are of phones.
- **The place of a sample in the map** is its center, half a pixel from its corner.
  The specification says so of ProfileGainTableMap, whose fields it calls
  consistent with a gain map's. [1] (pp. 72 and 73) **[P]**
- **Bad pixels** are marked by the number 0 on all 41 files with a constant. The
  three lists have 878, 2,169 and 5,182 points, and no rectangle.
- **BayerPhase**, the color of the top-left sample, is another than CFAPattern
  gives on 9 of the 44 files that have it. Every active area of theirs starts at an
  even row and column, so the border does not explain it.
- **Warps** have one set of coefficients on 7 files and three on 25. The
  tangential ones are zero on all.
- **The table** of file 612 is four, of 1,024 entries each, one for each place of
  a 2 by 2 tile.

raw-files reads the parameters of the six kinds that files with lossless raw data
hold. MapPolynomial, the seventh in the table of this section, is only on the two
lossy files.

## 11. Color

ColorMatrix1 (0xC621) turns a standard color into the camera's, under the
light CalibrationIlluminant1 names. A second and a third matrix are for
other lights. [1] (pp. 33 and 100) **[P]** 255 files have the first, 209 the second
and one the third (7751). The five without are those with no color filter.
**[F]**

## 12. Other compressions

| Compression | What the files hold | Files |
|---|---|---|
| 7 | JPEG with loss: SOF1, 12 bits, with a table to 16 bits, from Blackmagic cameras (4439, 4440 and 7317) | 3 |
| 34892 | JPEG with loss: SOF0, 8 bits, from Adobe's converter (1023 and 1033) | 2 |
| 8 | Deflate, with the floating-point predictor 34894 [1] (p. 22) [7], from HDRMerge (883, 884 and 885) | 3 |
| 52546 | JPEG XL (7783) | 1 |

The specification allows no JPEG with loss under Compression 7 for raw data.
[1] (p. 21) **[P]** So only the stream's own header tells the first row from
lossless JPEG. **[F]**

HDRMerge also wrote the three uncompressed files of floating-point numbers
(4178, 4181 and 4183). The six hold 16, 24 or 32 bits a number. **[F]**

### VC-5, in GoPro's GPR files

The 17 public [GPR files](container-and-metadata.md#gopros-gpr-files) store
their raw data under Compression 9. The DNG specification has no such code. [1]
(pp. 20 and 21) **[P]** No other DNG file of the same copy has it. **[F]**

- **The data is VC-5**, a wavelet codec that is a SMPTE standard, by GoPro's own
  page [9]. **[P]** On every file it starts with the four bytes `VC-5`. **[F]**
- **It is one tile, as large as the image.** **[F]**
- **The tags do not say whether the coding lost anything.** So raw-files gives no
  raw compression for these files.

| Width and height | Files |
|---|---|
| 4000 × 3000 | 11 |
| 5568 × 4176 | 3 |
| 3104 × 3000 | 2 |
| 5568 × 4872 | 1 |

raw-files does not decode it. It refuses the data as "VC-5, the compression of
GoPro's GPR files", by the Compression alone.

## 13. What the specification has and no file shows

None of the 260 public files, nor of my 973, holds these in a sound
directory. **[F]** File 3974's chain leads to bytes that are none
([container-and-metadata.md, section 2](container-and-metadata.md#2-the-directories)).

| What | Tag or value | Specification [1] |
|---|---|---|
| Rows stored in interleaved fields | RowInterleaveFactor (0xC71F) | p. 56 |
| Columns stored in interleaved fields | ColumnInterleaveFactor (0xCD43) | p. 97 |
| The samples of a tile grouped in blocks | SubTileBlockSize (0xC71E) | p. 56 |
| Rows or columns offset by half a sample | CFALayout 2 to 9 | p. 26 |
| A black level for each column or row | BlackLevelDeltaH, BlackLevelDeltaV | pp. 28 and 29 |
| Each sample of a pixel in a plane of its own | PlanarConfiguration 2 | – |
| The 64-bit form of the file | 43 in the header | pp. 18 and 19 |

raw-files reads all of them. What follows is how it reads the first three and the
planes. [The notes on the container](container-and-metadata.md#the-64-bit-form) tell
of the last. Each is checked on built files alone.

### The order of the samples

**RowInterleaveFactor and ColumnInterleaveFactor** give a number of fields. [1]
(pp. 56 and 97) **[P]** With two fields of rows, the file stores the rows 0, 2, 4
and so on, and then the rows 1, 3, 5. Columns go the same way. raw-files reads
these points into the text: **[I]**

- **The fields are of the whole image**, not of each strip or tile. The
  specification speaks of the rows of the image. Its example stores a Bayer
  mosaic as four smaller images, each compressed on its own.
- **The first fields are one row longer** where the number of fields does not
  divide the number of rows. Five rows in two fields are 0, 2, 4 and then 1, 3.
  The text does not mention the case. A writer could also fill the shorter fields
  up to the edge of a tile, and such a file would come out wrong.
- **Columns are of pixels.** The three samples of a pixel of linear raw stay
  together.
- **Everything else counts in the image put back in order**: the pattern, the
  areas, the levels and the places of the opcodes. The example says so of the
  pattern.

**SubTileBlockSize** gives the rows and the columns of a block of pixels. A tile
then holds block after block, in rows of blocks, and each block holds its pixels
in rows. [1] (p. 56) **[P]** The text does not settle three cases, and raw-files
refuses them by name:

| Case | What the text does not say |
|---|---|
| A block whose sides do not divide the tile's | Whether the block at the edge is cut, or stored whole |
| Raw data in strips | Whether a strip has blocks. The text speaks of tiles alone here, and of strips and tiles elsewhere (p. 21) |
| Packed samples, where a row of the block does not fill whole bytes | Whether each row of a block starts at a whole byte, or each row of the tile. So blocks of 2 by 2 are read at 12 bits, and not at 10 or 14 |

In a lossless JPEG, the samples of the stream follow the same order. Only their
number must agree with the tile's ([section 4](#4-lossless-jpeg)).

### A plane for each color

The DNG specification does not mention PlanarConfiguration. TIFF 6.0 defines it,
and DNG builds on TIFF. [2] (pp. 38 and 68) **[P]** With the value 2, the strips
or tiles of the first color come first in the lists of offsets and lengths, then
those of the second, then those of the third. Each holds one sample a pixel, and
its rows start at a whole byte. The colors are in the order of
[the planes](#6-the-pattern). A block then groups the pixels of one plane, and
the fields are those of each. **[I]** raw-files gives the image with the three
samples of a pixel together, as for any other linear raw.

## 14. What LibRaw gives

LibRaw 0.22.3 was run on each public file, to compare with it later. All of
this section is what it reported. [6] **[S]**

- **`unprocessed_raw` gives all 239 files of one sample a pixel**, at the
  size the directory says. That takes in the floating-point files, as 16-bit
  numbers.
- **It applies the linearization table.** On seven uncompressed files with a
  table, its samples are the stored ones taken through the table (753, 2988,
  4354, 4437, 5415, 7280 and 7283).
- **It gives each of the four raw images of file 1753**, by its switch `-s`.
- **It gives the samples raw-files gives of every mosaic in lossless JPEG**: each
  of them, in all 84 raw images of the 69 public files. The five files with four
  raw images are among them. The same holds for 30 of my own files, picked at
  random. The other 943 decode without damage.
- **It gives the samples raw-files gives of every uncompressed mosaic of whole
  numbers**: each of them, in all 159 public files. File 5140, whose strip states
  too few bytes, is among them.
- **It gives the samples raw-files gives of the five files of one sample a pixel
  and no filter**, each of them.
- **It gives none of the 18 files of three samples a pixel.** `dcraw_emu`
  gives the 15 that are uncompressed or lossless JPEG, with its processing
  switched off. File 6757 comes cut to its active area, 5,448 by 3,616, the others
  at the size their directory says.
- **`dcraw_emu` gives the samples raw-files gives of those 15**, each of them, but
  for the samples above the precision of files 6697, 6734 and 7150
  ([section 4](#4-lossless-jpeg)). It gives those as coded, where raw-files limits
  them. File 1032 is the picture of 1031 as lossless JPEG, and gives the same
  samples.
- **`dcraw_emu` calls those three files corrupted**, and no other. The place it
  names is that of the first such sample.
