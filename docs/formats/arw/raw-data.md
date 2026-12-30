# Sony ARW raw sensor data

How Sony's ARW files, and their relatives SR2, SRF and ARQ, store the
sensor data: where the raw image is, the four TIFF Compression values and
how the layouts are told apart, the lossless ARW1 and the lossy cRAW, the
packed and uncompressed layouts, the lossless tiles and their YCbCr M/S
variant, the ARW 6.0 codec that raw-files refuses, the encrypted SRF
data and the four-sample ARQ. It ends with the levels, the checks a decoder
of untrusted input needs and a recommendation for raw sensor data.

Back to [the ARW overview](README.md).

## How to read this page

Sony publishes no specification for any of these formats. Everything below
comes from the source code of existing decoders, ExifTool's tag
documentation, community write-ups, Sony's camera help guides, and checks
on sample files.

Claims carry the confidence tags of the ARW notes
([README](README.md#confidence-tags)). Files are cited by their
raw.pixls.us id ("file 4466"). The files checked in October are listed with
their URLs and SHA-256 hashes in source [40] under [Sources](#sources), and
also in [test-data.md](test-data.md#files-checked). Any other id is in the
collection's own catalog.

Numbers in square brackets such as [3] refer to [Sources](#sources).

**Status.** This is desk research plus structural checks on 36 CC0 sample
files, done in October 2026. Where a sample contradicted the desk research,
the page follows the sample and says so. Several algorithms were *checked*
on samples with throwaway scripts written from the prose descriptions: the
cRAW block layout, ARW1 decoding, the lossless tile headers, the
SR2SubIFD keystream and the SRF key chain. The check scripts are not in the
repository. Such a check
means "the data decode consistently with the description" (all bytes
consumed, values in range, neighboring same-color pixels close), not
"bit-exact".

**What was decoded.** raw-files decodes six layouts:

- the [uncompressed data](#uncompressed-data) in 16-bit words of 39 files,
  the SR2 among them;
- the [cRAW](#craw-compression-32767-one-byte-per-pixel) of 115;
- the [12-bit packed](#12-bit-packed) samples of two;
- the [lossless Bayer tiles](#bayer-tiles) of 19;
- [ARW1](#arw1-dslr-a100-and-dslr-a200-to-a390), of nine;
- the [YCbCr tiles](#m-and-s-sizes-ycbcr-tiles) of 19.

I compared every sample of the first five with what LibRaw 0.22.3's
`unprocessed_raw` writes for the same file, run by hand as a program, on 22 and
23 December 2026. All are equal. LibRaw's output for the Bayer tiles is larger
than the image ([Real image size](#real-image-size)). In two files of ARW1, it
has five rows of zeros. Those rows of raw-files, and all the rest of the nine
files, equal the output of a decoder of my own
([Compared with LibRaw](#compared-with-libraw)). LibRaw does not write
YCbCr as stored. So I compared the sixth layout with the output of another
decoder of my own, described below. All its samples are equal too. No other layout's output
was compared with another decoder's.

**What was counted.** On 22 December 2026 I read every file of the
raw.pixls.us collection in Sony's formats: 206 ARW files, one SR2, one SRF
and one ARQ. The script is my own, kept outside the repository. It read
each raw IFD's tags, the size and the first four bytes of the raw data, and
the SR2SubIFD's key and levels. On the lossless files it also read the frame
header of every tile. "The 209 files" below are
these. On the same day I read every sample of the 39 files of 16-bit words
and of the two 12-bit packed ones, to see where they clip. On 23 December I
read every block of the 115 cRAW files, 179 million of them, with a script
written from this page and kept outside the repository. On the same day I read
the headers of every tile of the 38 lossless files, and decoded the 19 Bayer
ones with a program of my own, written from T.81 apart from raw-files. Two
more programs of mine, also apart from it, decoded the 19 YCbCr files: one read
the codes, and the other predicted the samples.

**Offsets, formulas and constants taken from implementation source code must
be checked against that source and against sample files before they are
hard-coded.**

**License hygiene.** The decoders read for this page are under dcraw's own
license, LGPL-2.1 or CDDL-1.0 (LibRaw), LGPL-2.1-or-later (rawspeed) and
LGPL-2.1 (rawler, rawloader); ExifTool is under the Perl terms and Laurent
Clévy's notes under GPL-3.0. See
[licenses-and-references.md](licenses-and-references.md). None of their
code may be copied or transliterated into raw-files. This page states what
the files hold and what each value means, in prose, tables and formulas.
It gives no pseudocode and does not describe how a program is written; a
program's behavior appears only where readers are compared. It gives the
ARW1 prefix code as a rule, not a table, and reproduces no tone curve or
delinearization table.

## Where the raw data lives

- **The raw IFD.** An ARW is a little-endian TIFF file (every sample
  starts `49 49 2A 00` with IFD0 at offset 8) **[F]**; see
  [container-and-previews.md](container-and-previews.md). In SR2 and from ARW
  2.0 on, IFD0 has exactly one SubIFD (tag 0x014A), and that SubIFD is the raw
  IFD: NewSubfileType 0, PhotometricInterpretation 32803 (CFA) for Bayer data.
  [22] **[S]**, every ARW, SR2 and ARQ sample except the A100 **[F]**
- **Exceptions.**
  - **DSLR-A100 (ARW 1.0).** IFD0 tag 0x014A is not a SubIFD pointer but the
    absolute offset of the raw data; ExifTool calls it A100DataOffset. It
    becomes a real SubIFD only after Sony's Image Data Converter rewrites
    the file. [22] **[S]** In file 2346 it is 98304, and the bytes there do
    not parse as an IFD **[F]**.
  - **SRF (DSC-F828).** IFD0 itself describes the raw image (3360×2460,
    14-bit, StripByteCounts 16,531,200) but has **no StripOffsets**; the
    offset is inside the encrypted MakerNote (see [SRF](#srf-dsc-f828-dsc-v3)).
    File 1351 **[F]**
  - **Previews that look like raw IFDs.** From FileFormat 4.0 on, IFD2 of
    the IFD0 chain holds a full-size JPEG under Compression 7, Photometric 6,
    8-bit, 3 samples, NewSubfileType 1. **[F]** LibRaw never takes an IFD
    of that profile for the raw image. [3] **[S]** Raw tiles, conversely,
    begin with an SOI and an SOF3 marker, so a preview finder must reject
    them (see [container-and-previews.md](container-and-previews.md)).
- **Readers differ in how they find it.** dcraw and LibRaw take the IFD
  with the largest W·H·BitsPerSample; rawspeed, rawler and rawloader take
  the first IFD with a StripOffsets tag. [1][3][12][18][19] **[S]**
  rawspeed, rawler and rawloader read a file with no StripOffsets in any
  IFD as an A100 or an SRF file, by its model; rawspeed refuses other
  models. [12][18][19] **[S]**
- **Strips.** Uncompressed, cRAW, ARW1, 12-bit packed and ARW 6.0 data are
  one strip; rawspeed rejects more than one strip under Compression 32767.
  [12] **[S]** Every strip and tile in the samples lies inside its file,
  with 0 to 25,088 bytes after the end of the data. **[F]**
- **Tiles.** Lossless files (Compression 7) use 512×512 TIFF tiles, on all
  38 files. Their
  raw IFD *also* carries StripOffsets (equal to the first tile's offset)
  and StripByteCounts (equal to the sum of the TileByteCounts), which is why
  the "first IFD with StripOffsets" rule still finds it. Files 4466, 6929,
  6930, 6931, 6736, 7364, 8848 **[F]**
- **TileOffsets is not in ascending order.** The tiles are listed row by
  row, as TIFF requires, but stored in the file *column by column*: in the
  A1 file (17 tiles across) tile 0 is followed by tiles 17, 34, … and only
  then by tile 1. The tiles are contiguous, and each is padded after its
  EOI with 0 to 15 bytes of `FF`, inside its TileByteCount, so that every
  tile starts and ends on a 16-byte boundary (1 to 15 bytes in file 7364).
  Files 4466, 6929, 6930, 6931, 6736, 7364, 8848 **[F]** The order is column
  by column, with no overlap, on all 38 lossless files. **[F]** A
  decoder must use each tile's own offset and never assume that tile i+1
  follows tile i.
- **Tag order.** The raw SubIFD has its tags out of ascending order
  (0x011A, 0x7000, 0x0111, then 0x7316 and 0x74C7 on newer files; ARW 4.0
  adds 0x0102, 0x0142 and 0x7038 out of order). Files 1541, 1542, 3012,
  3251 **[F]** Every lossless sample lists StripOffsets (0x0111) before
  BitsPerSample (0x0102). Files 4466, 6929, 6930, 6736, 7364, 8848 **[F]**
  A parser that rejects unsorted IFDs rejects every ARW.

## Compression and the layouts

### TIFF Compression values

TIFF Compression (0x0103) of the raw IFD takes four values across ARW,
SR2 and ARQ files: [3][12][18][21] **[S]**

| Value | ExifTool name | Content | Bodies | Conf. |
|---|---|---|---|---|
| 1 | Uncompressed | one sample per 16-bit word; big-endian words in SR2; four samples per pixel in ARQ | R1 (SR2); A7R II (2015) and later; ARQ | **[S]**, **[F]** |
| 7 | JPEG | lossless JPEG (ITU-T T.81, SOF3) in 512×512 tiles; Bayer, or YCbCr for the M and S sizes | ILCE-1 (2021) and later | **[P]**, **[F]** |
| 32766 | Sony ARW Compressed 2 (the value is shared with a NeXT scheme) | ARW 6.0 wavelet codec | ILCE-7M5 (A7 V), ILCE-7RM6 (A7R VI) | **[S]**, **[F]** for the A7 V |
| 32767 | Sony ARW Compressed | three different layouts, told apart by SonyRawFileType and by size: cRAW, 12-bit packed, ARW1 | DSLR-A700 (2007) and later, still on the ILCE-1M2, DSC-RX1RM3, ILME-FX2 and ZV-E10M2 | **[S]**, **[F]** |

The A100 carries no raw IFD at all; dcraw and LibRaw recognize it by its
model and its IFD0 width, 3872. [1][3] **[S]**

### BitsPerSample is not reliable

BitsPerSample (0x0102) of the raw IFD often does not describe the data.
Counted by layout on the 209 files: **[F]**

| Layout | BitsPerSample | Files |
|---|---|---|
| cRAW, one byte per pixel | 8 | 1: DSLR-A700 (2521) |
| cRAW | 12 | 72, of 69 bodies |
| cRAW | 14 | 42, of 34 bodies |
| 12-bit packed | 12 | 2: DSLR-A850 (356), DSLR-A900 (5858) |
| ARW1 | 12 | 8, of eight bodies |
| 16-bit words | 12 | 4: ILCE-7RM2 (1311), ILCE-7RM3 (2044), ILCE-7RM4 (3478), ILCE-7RM4A (4830) |
| 16-bit words | 14 | 35, the SR2 among them |
| lossless Bayer tiles | 12 | 1: ZV-E10M2 (8021) |
| lossless Bayer tiles | 14 | 18 |
| lossless YCbCr tiles | 15, 15, 15 | 19 |
| ARW 6.0 | 14 | 4 |
| ARQ | 14 | 1 (3255) |

The SRF says 14, 14, 14, and the A100's ARW does not record the tag. **[F]**

- **cRAW at both depths.** Ten bodies have cRAW files that say 12 and
  others that say 14. They are the ILCE-7M2, 7M3, 7RM2, 7RM3, 7RM4, 7RM4A,
  9M2, 6300, 6400 and 6500. The strip, the tone curve's knots and the
  SR2SubIFD's black level are alike in both. **[F]**
- **The A7R II's 12-bit uncompressed file** (1311) has values at 14-bit
  scale all the same (see [Uncompressed data](#uncompressed-data)). **[F]**
- **The lossless file that says 12** declares a precision of 14 in the
  frame of each of its 117 tiles. The other 18 Bayer files do too. **[F]**
- **The YCbCr tiles** declare a precision of 16. **[F]**
- **The DNG WhiteLevel follows the tag.** 108 files have 0xC61D. It is
  16380 on the 26 that say 12, and 16383 on the 82 that say 14. **[F]**
  16380 is 4 · 4095, the top of a 12-bit scale at 14 bits. **[I]**

How readers differ: [1][3][12][18][20] **[S]**

- dcraw and LibRaw ignore the tag under 32767 and go by the strip's size.
- rawspeed takes 8 bits for files whose Make is "SONY". The A200, A700
  and A900 samples write "SONY " with a trailing space, so its correction
  does not reach them. Files 2271, 2521, 5858 **[F]**
- rawler takes 8 bits for almost every Sony, except the A300, A700, A850,
  A900 and ZV-E1, whose 12-bit packed data it can then read.
- LibRaw repairs an implausible BitsPerSample from the DNG WhiteLevel
  (0xC61D); its changelog mentions ILCE-1 files damaged by ExifTool. The
  link between the two is **[I]**.
- rawkit requires 12 for cRAW, so it would fail on an A700 file. [20]
  **[S]**, consequence **[I]**

### SonyRawFileType and RAWFileType

Two tags name the mode. raw-files reads the first for one layout, ARW1, to
decode it and to name its compression.

- **SonyRawFileType (raw IFD 0x7000).** ExifTool lists 0 uncompressed
  14-bit, 1 uncompressed 12-bit, 2 compressed, 3 lossless, 4 lossless
  compressed RAW 2, 6 compressed RAW 2. [21] **[S]** The samples disagree
  with those meanings. The tag follows the layout, not the bit depth: **[F]**

  | 0x7000 | Layout of the files that hold it |
  |---|---|
  | 0 | 16-bit words, the four files that say 12 bits and the R1's SR2 among them; the ARQ |
  | 1 | 12-bit packed (A850, A900) |
  | 2 | cRAW |
  | 3 | ARW1, on the eight files that have a raw directory |
  | 4 | lossless tiles, L, M and S alike |
  | 6 | ARW 6.0 |

  The R1 already writes the tag (file 3221) **[F]**, as Clévy's notes say.
  [23] **[S]**
- **RAWFileType (MakerNote 0x2029).** 0 compressed, 1 uncompressed, 2
  lossless, 3 "Compressed RAW 2". [22] **[S]** It matches the layout on
  every file that has it, 143 of the 209. No file below FileFormat 3.3.1.0
  has it. The A7 V
  writes 3 for both "Compressed" and "Compressed (HQ)"; MakerNote 0x202E
  Quality (4 and 5) tells them apart. **[F]**
- **No surveyed decoder dispatches on either tag.** LibRaw stores 0x7000
  and ignores it. [3][12][18] **[S]** The size of the data tells every other
  layout, so only ARW1, which can have any size, needs the first.

### Telling the layouts apart

Let W and H be the raw IFD's width and height and B the strip byte count
(for tiles, the sum of the tile byte counts). Compression, Photometric,
SamplesPerPixel and the strip's size tell the layouts apart,
[1][3][12][18] **[S]** and SonyRawFileType tells ARW1:

| Tags and strip | Layout | Files, of the 209 **[F]** |
|---|---|---|
| no raw IFD; Model DSLR-A100 | ARW1 from the IFD0 0x014A offset, 3881×2608 stored | 1 (2346) |
| no StripOffsets in IFD0; SRF file | SRF, encrypted (see [SRF](#srf-dsc-f828-dsc-v3)) | 1 (1351) |
| Compression 32766 | ARW 6.0: refuse | 4, of the ILCE-7M5 (8846, 8847, 8849, 8850) |
| Compression 7, tiled, Photometric 32803, 1 sample | lossless Bayer tiles | 19, of 13 bodies |
| Compression 7, tiled, Photometric 6, 3 samples | lossless YCbCr M/S tiles | 19, of seven bodies |
| Compression 1, 4 samples, B = 8·W·H, Photometric 32892 | ARQ | 1 (3255) |
| Compression 1, B = 2·W·H | 16-bit words: little-endian, or big-endian on the R1 (SR2) | 39: 38 ARW of 21 bodies, and the SR2 (3221) |
| Compression 32767, B = W·H | cRAW | 115, of 94 bodies |
| Compression 32767, 2B = 3·W·H | 12-bit packed | 2: A850 (356), A900 (5858) |
| Compression 32767, B = 2·W·H | 16-bit words (LibRaw only; no body known) | none |
| Compression 32767, SonyRawFileType 3, any size | ARW1 with H + 8 rows | 8, of eight bodies |

Every file fits one row. The bytes per pixel are 2.0000 for Compression 1
(8.0000 for the ARQ), 1.0000 for cRAW and 1.5000 for the 12-bit packed
files. They are 0.88 to 1.32 for the eight files of the last row, and 0.56
to 0.62 for ARW 6.0. **[F]**

### Disagreements

- **Trusting BitsPerSample.** dcraw and LibRaw go by the strip's size;
  rawspeed and rawler correct BitsPerSample and then go by it; rawkit
  requires a value. The samples show that the size test is the only safe
  one. **[F]**
- **16-bit words under 32767.** Only LibRaw accepts B = 2·W·H with
  Compression 32767; rawspeed and rawler would read such a strip as ARW1.
  No sample or source names a body that writes it. [3][12][18] **[S]**
- **Sizes.** With checked arithmetic, W·H, 1.5·W·H and 2·W·H cannot
  coincide for W·H > 0, so only ARW1, which has no fixed size, can be
  taken for another layout. **[I]** So raw-files asks for its
  SonyRawFileType, 3, before it looks at the size. A file of another layout
  whose length is damaged is then refused, not read as ARW1.
- **Coverage.** rawspeed refuses the YCbCr M/S tiles and ARW 6.0.
  [12] **[S]** rawloader reads Compression 1 and 32767 only: no lossless
  tiles, ARW 6.0 or ARQ. [19] **[S]** Graphite's rawkit reads only the
  A100's ARW1 (without its color pattern), Compression 1, and cRAW with
  BitsPerSample 12, and panics on other input, the A200's ARW1 stream
  among it. [20] **[S]** See also
  [Data a decoder must bring itself](#data-a-decoder-must-bring-itself).

Recommendation: decide by Compression first, then by exact byte count,
never by BitsPerSample, and take 32767 for ARW1 only where
SonyRawFileType is 3. **[I]**

## ARW1 (DSLR-A100 and DSLR-A200 to A390)

Nine bodies write it. I decoded one public file of each on 23 December 2026,
with a decoder written from this section, apart from raw-files: **[F]**

| Body | File | Raw directory | Stored, columns × rows | Data, bytes | A pixel |
|---|---|---|---|---|---|
| DSLR-A100 | 2346 | none | 3881 × 2608 | 10,039,268 | 0.9919 |
| DSLR-A200 | 2271 | 3880 × 2600 | 3880 × 2608 | 10,697,704 | 1.0572 |
| DSLR-A230 | 2448 | 3880 × 2600 | 3880 × 2608 | 12,428,376 | 1.2282 |
| DSLR-A290 | 2730 | 4600 × 3064 | 4600 × 3072 | 13,663,448 | 0.9669 |
| DSLR-A300 | 339 | 3880 × 2600 | 3880 × 2608 | 9,929,328 | 0.9813 |
| DSLR-A330 | 355 | 3880 × 2600 | 3880 × 2608 | 8,883,620 | 0.8779 |
| DSLR-A350 | 2053 | 4600 × 3064 | 4600 × 3072 | 14,666,352 | 1.0379 |
| DSLR-A380 | 5346 | 4600 × 3064 | 4600 × 3072 | 18,626,540 | 1.3181 |
| DSLR-A390 | 2497 | 4600 × 3064 | 4600 × 3072 | 13,087,392 | 0.9261 |

No file has a category above 12 or a sum outside its range.

### Layout and predictor

- **One bitstream**, read most-significant bit first from the data offset,
  with no byte stuffing. [1][13] **[S]**, all nine files **[F]**
- **Visiting order.** Column by column from the rightmost column to the
  leftmost; within a column, rows 0, 2, 4, … first, then rows 1, 3, 5, ….
  [1][13][18] **[S]**, all nine files **[F]**
- **Predictor.** One running sum for the whole image, never reset: each
  decoded difference is added to the sum and the sum is the sample. So a
  sample is predicted from the same-color sample two rows above it, or, at
  the start of a column or of the odd-row pass, from the last sample
  visited. [1][13] **[S]**, all nine files **[F]**
- **The first sample visited**, at the top right, is 0 on every file, though
  its neighbors are up to 4095. So it is no measured light. **[F]**
- **Range.** The sum must stay within 0 to 4095. dcraw and LibRaw flag a
  data error and continue; rawspeed refuses the file (and since 2018 also
  checks for negative sums); rawler does not check, and the sum wraps
  modulo 2^16. [1][2][13][18] **[S]**
- **The end.** After the last sample come 23 zero bits, a one, and zeros up
  to a whole number of 4 bytes. All nine files end so, which leaves 3 to 6
  bytes unread. **[F]** So the mark shows how many samples a file holds. It
  stands at that place only when the columns and rows are counted as in the
  table.

### The category code

Each difference starts with a prefix code for its magnitude category c
(0 to 17). The code is not stored in the file, but its codewords follow
a simple rule: [13][18] **[S]**

| Codeword | Category |
|---|---|
| `11` | 1 |
| `10` | 2 |
| `011` | 0 |
| `010` | 3 |
| `00`, then z zeros and a `1` (z = 0 to 12) | 4 + z |
| `00`, then 13 zeros | 17 |

That gives 18 codes of 2 to 15 bits whose code lengths fill the code space
exactly. [1] **[S]**, arithmetic **[I]** The rule is a restatement of the
code's structure; **ARW1 needs no copied table.** The files confirm the codes
of categories 0 to 12. **[F]**

### Difference decoding

After the category come c raw bits, read as an unsigned value v, and
then the JPEG sign convention: if c > 0 and the top bit of v is 0, the
difference is v − (2^c − 1), otherwise it is v. A category of 0 means a
difference of 0 with no extra bits. [1][13] **[S]**, all nine files **[F]**

- Categories 13 to 17 cannot occur in valid data, since a difference
  between two 12-bit values needs at most 12 bits. **[I]** The nine files use
  categories 0 to 12 only. **[F]**
- dcraw reads category 16 as −32768 with no extra bits, which then fails
  the range check. [1] **[S]** rawkit gives a negative difference as
  v − (2^c + 1), and category 0 as −2 instead of 0. [20] **[S]** Its
  effect on real data was not tested. **[I]**
- Handle category 0 without computing a shift by −1.

### The eight rows more

The eight files under Compression 32767 store 8 rows more than their raw
directory says. **[F]** Every surveyed reader has the rule. [1][3][12][18]
**[S]**

- **The camera records the larger height too.** Tag 0x7250 of SR2Private
  holds a Minolta MRW block, whose PRD record gives the height and the width of
  the sensor: 2608 and 3880, or 3072 and 4600. It gives 2592 and 3872, or 3056
  and 4592, for the image. The names are ExifTool's. [22] **[S]**, all eight
  files **[F]** On the A700, the A850 and the A900, which write other layouts,
  the sensor's size there is the raw directory's. Files 2521, 356 and 5858
  **[F]**
- **The rows are ordinary light.** They go on from those above them, with steps
  of the same size. **[F]**
- **They lie below the picture.** I matched the JPEG in each file with its raw
  data. It covers rows 20 to 2580 and columns 24 to 3856 of the smaller
  sensor, and rows 23 to 3042 and columns 40 to 4558 of the larger, to within
  2. So it lies in the middle of the 2600 or 3064 rows that the directory
  says. **[F]**
- **Exif** gives the directory's size as that of the image, on all eight. **[F]**

### The DSLR-A100

It has one public file, 2346, and no raw directory. What describes its data is
in two other places: **[F]**

- IFD0's tag 0x014A is the offset of the data, and IFD0's ImageWidth and
  ImageLength, 3872 × 2592, are the size of the picture.
- IFD0's tag 0xC634 is the offset of a Minolta MRW block of 152 bytes. Its PRD
  record is the A200's, byte for byte: a sensor of 3880 × 2608, 12 bits, and an
  image of 3872 × 2592. Its WBG record holds the gains, and the last number of
  its RIF record is the length of the data in bytes. ExifTool names that one
  RawDataLength. [22] **[S]** The data ends with the file.

What its samples show: **[F]**

- **3881 columns, one more than the sensor's width.** With 3880, 2485 bytes are
  left unread, and there is no mark where the data would end.
- **The pattern is RGGB in the 3880 columns on the right.** The greens lie on
  one diagonal of each square, which the steps between neighbors tell from the
  other (39 against 768). The JPEG in the file tells red from blue: where it is
  redder, one of the two other places is brighter, and where it is bluer, the
  other is (correlations of 0.71 and 0.89, and −0.65 and −0.62 the other way
  round).
- **So the readers do not disagree on the pattern.** dcraw, LibRaw and rawspeed
  give GRBG for 3881 columns, and rawler RGGB for 3880. [1][4][12][16][18]
  **[S]** Both are the same colors at the same samples. **[I]**
- **The column more is the leftmost one**, the last that is stored. Without it
  the pattern is the A200's, whose PRD record is the same. The JPEG ends 24
  columns from the right edge, as the A200's does. **[I]**
- **Half of the last row is out of place.** In row 2607, the greens, every second
  sample, do not follow those of row 2605. They are close to the top of the
  column stored next: 17 apart on average from row 0 there, and 749 from row
  2605. The blues of the row do follow, and so does every other row.
- **The picture.** The JPEG, 640 × 432 without its black bars, covers rows 11
  to 2583.

- **Crops.** rawspeed crops 1 column and 2 rows; rawler crops 4 rows
  from the top and 4 from the bottom, and no columns. [16][18] **[S]**
- **IDC-edited files.** dcraw and LibRaw read an A100 file whose width is
  not 3880 as big-endian 12-bit packed data holding all even rows first,
  then all odd rows, and trim 4 rows and 4 columns. [1][4] **[S]** Such
  files are probably the ones Sony's Image Data Converter rewrote, which
  turns 0x014A into a SubIFD. [22] **[S]**, link **[I]**

### What raw-files gives

- **All the rows, at the size of the sensor.** For a file with a raw directory,
  the raw size is the one the MRW block gives, when that is the directory's
  with 8 rows more. A file without it is not decoded.
- **3880 × 2608 for the DSLR-A100**, the first 3880 columns that are stored,
  with the pattern RGGB. The last row is given as it is stored. The file is
  decoded only when its block says what that of file 2346 does, but for the
  gains and the length.
- **No rectangle of the picture.** The MRW block gives its size, and no file
  records its place.

### Compared with LibRaw

I ran LibRaw 0.22.3's `unprocessed_raw` on the nine files, as a reader. Every
sample it gives is equal. **[F]** It leaves two places at zero, which is its own
cropping: the A100's last row, and the last 4 rows of the A350's file.

## cRAW (Compression 32767, one byte per pixel)

Sony's lossy "compressed RAW", called ARW2 by decoders: 16 same-color
pixels in 16 bytes, followed by a tone curve. It has been written since the
A700 (FileFormat 3.0.0.0, BitsPerSample 8, file 2521 **[F]**), although
Clévy's prose dates it to ARW 2.1 [23] **[S]**, and it is still the
"Compressed" mode of recent bodies, such as the A1 II (file 7835) and the
ZV-E10M2 (file 8022) **[F]**. On the
A7 V, "Compressed" is the ARW 6.0 codec instead. [28] **[S]**, files
8846–8850 **[F]**

### Block format

[1][14][18][24][25] **[S]**, and confirmed on all 115 files, whose every
sample equals LibRaw's **[F]**

- **Rows.** A row of W pixels is exactly W bytes; rows are not padded, and
  each row decodes independently.
- **Spans.** Each 32-pixel span of a row is two 16-byte blocks. The first
  codes the 16 even columns of the span (s, s+2, …, s+30), the second the
  16 odd ones, so the pixel at position i (0 to 15) of a block is column
  s + 2i or s + 1 + 2i. In a Bayer row each block therefore holds a single
  color.
- **Block fields.** Read the 16 bytes as one 128-bit little-endian integer
  and take fields from the least significant end:

  | Bits | Field |
  |---|---|
  | 0–10 | the block's maximum, 11 bits |
  | 11–21 | the block's minimum, 11 bits |
  | 22–25 | the position (0–15) of the pixel that holds the maximum |
  | 26–29 | the position (0–15) of the pixel that holds the minimum |
  | 30–127 | 14 deltas of 7 bits, for the other 14 pixels in order of position |

- **Step.** The step is 2^k, where k is the smallest of 0 to 3 for which
  maximum − minimum < 128 · 2^k, and 4 if there is none; the step is
  therefore 1, 2, 4, 8 or 16. RawDigger describes the step as a power of
  two rounded from span/128 [24] **[S]**; the decoders all use the rule
  above. [1][14] **[S]**
- **Value.** Each of the 14 other pixels is minimum + delta · 2^k, limited
  to 2047. The result is an 11-bit code; the pixel's value is the tone
  curve's entry 2 · code (see
  [The 0x7010 tone curve](#the-0x7010-tone-curve)).

### The 0x7010 tone curve

- **The tag.** SonyToneCurve (0x7010) in the raw IFD holds four int16u
  values. Each is shifted right by 2 and masked to 12 bits to give the
  knots k1 to k4; k0 = 0 and k5 = 4095 are implied. ExifTool notes that
  only the middle four points are stored. [1][21] **[S]**
- **The curve** has 4096 entries, starting from curve(0) = 0. Between
  knots k_i and k_(i+1), for i = 0 to 4, it rises by 2^i per entry: for
  k_i < j ≤ k_(i+1), curve(j) = curve(k_i) + 2^i · (j − k_i). The slopes
  are therefore 1, 2, 4, 8 and 16. [1][12][18] **[S]** Dietz describes the
  same map from the encoder side: a five-segment linear map from 14 bits
  to 11, whose step doubles in each segment. [25] **[S]**
- **Lookup at index 2·code.** The 11-bit code is doubled before the
  lookup, so only even entries are used and the largest index is 4094.
  [1][14][18] **[S]**
- **Measured knots**, on the 206 files that hold the tag: **[F]**

  | Knots | Files |
  |---|---|
  | 8000, 10400, 12900, 14100 | 113 of the 115 cRAW files, whatever their FileFormat; every file below FileFormat 4.0 with other data |
  | 0, 9824, 11512, 16362 | the other two cRAW files: NEX-3 (348), NEX-5 (1457) |
  | 0, 0, 0, 0 | every file of FileFormat 4.0 or later that is not cRAW, where the tag is not used |

  The A100's ARW, the R1's SR2 and the SRF have no 0x7010. **[F]**
- **The curve exceeds 14 bits.** With the common knots (2000, 2600, 3225,
  3525 after the shift), the top code maps to
  curve[4094] = 2000 + 2·600 + 4·625 + 8·300 + 16·569 = 17204, above 16383.
  With the NEX-3 and NEX-5 knots the top value is 16360. **[I]** So the
  samples take 15 bits, or 14 on those two bodies. rawspeed's white levels for
  cRAW-era bodies range from 16000 to 16628 (16300 is the most common
  value, 16596 the next); the entries of 16500 and above sit above 14-bit
  full scale too.
  [16] **[S]** No sample reaches code 2047: the codes of the 115 files go
  from 0 to 2029, whose sample is 16628. **[F]**
- **Worst case.** With all four knots 0 the top entry is 16 · 4095 =
  65520, which still fits in 16 bits. The last entry a code reaches is
  65504. **[I]**
- **Non-monotonic knots.** No surveyed reader checks that the knots
  increase. A decreasing knot leaves the entries of a segment undefined;
  dcraw gives them the identity. [1][12] **[S]**, consequence **[I]**
  raw-files calls such a file malformed, and one with a knot past entry
  4095 too. No file has either. **[F]**
- **Tag absent.** dcraw and LibRaw use the identity; rawspeed and rawler
  refuse the file, because they require the tag. There is no documented
  Sony default. [1][2][12][18] **[S]** Every cRAW file has the tag. **[F]**
  raw-files refuses one without it.

### Output scale and dithering

| Decoder | Value written |
|---|---|
| dcraw | `curve[2·code] >> 2`, a 12-bit scale with maximum 4095 |
| rawkit | `(curve[2·code] >> 2) << 2`: dcraw's value shifted back to 14-bit scale with the low two bits cleared, declared maximum 16383 |
| LibRaw | `curve[2·code]` |
| rawspeed | `curve[2·code]`, optionally dithered |
| rawler | `curve[2·code]`, always dithered |

[1][2][14][18][20] **[S]** raw-files gives `curve[2·code]`, with no dither,
as LibRaw does. The black level in the file is on that scale (see
[Black level](#black-level)). **[F]** The white level needs the curve (see
[White level](#white-level)).

### Checks on the samples

Every block of the 115 files was read, 179,210,976 in all. **[F]**

- No block has its maximum below its minimum, and no block gives the
  same position for both. The positions differ also in the 818,332 blocks
  whose maximum and minimum are equal.
- No code had to be limited to 2047.
- The step is 1 in 68 % of the blocks, 2 in 14 %, 4 in 11 %, 8 in 7 % and 16
  in 1 %.
- 114 of the files have pixels above their block's maximum, 2.2 million in
  all. So the limit is 2047 only; limiting a pixel to the block's
  maximum would change real data.
- Each file holds its data in one strip.
- Same-color jumps across block boundaries average 8 to 57 code units,
  which is what a correct field layout gives (measured in October on 13
  files).
- Every cRAW width is a multiple of 32, on all 115 public files: 2816, 3968,
  4288, 4608, 4736, 4832, 4928, 5504, 5664, 6048, 6272, 6304, 7040, 7392,
  8000, 8672 and 9600.

### Disagreements

- **Both positions equal.** rawspeed rejects the block, since 14 deltas
  cannot cover 15 pixels. dcraw and LibRaw give that pixel the maximum and
  read a 15th delta at bit 128, past the block; on the row's last block
  that reads past the row's data. [1][14] **[S]**, overrun **[I]** No
  block has it. **[F]** raw-files leaves the block's 16 samples zero, counts
  them as missing and goes on with the next block.
- **Maximum below minimum.** dcraw reads such a block with a step of 1.
  [1] **[S]** No block has it. **[F]** raw-files treats it as the block
  above.
- **Widths not a multiple of 32.** dcraw and LibRaw leave the last
  columns undecoded; rawspeed rejects the file; rawler ignores the
  remainder. [1][14][18] **[S]** raw-files refuses the file.
- **Output scale and dithering**, as in the table above.
- **Step rule.** Decoders use "smallest power with span < 128·2^k";
  RawDigger's description rounds. [1][14][24] **[S]**

### Patent

The cRAW block is the first embodiment of Sony patent US 8,023,748 B2
(application US 2007/0223824 A1, priority JP 2006-050170, 2006): 16
same-color pixels, the maximum and minimum with their positions, and 14
differences quantized to 7 bits, 256 bits down to 128. Google Patents lists
it as "Expired – Fee Related"; a related patent, US 8,013,910 B2, is listed
the same way. [32] **[S]** A patent on an encoder may not read on a decoder,
and an expired patent cannot be enforced, so a cRAW decoder looks
unencumbered. **[I]** This identifies a question; it is not legal advice.

### Known artifacts

These are facts about the data, not decoder bugs: errors concentrate where
a high-contrast edge shares a 16-pixel block with a flat area, because the
large span forces a coarse step on all 14 deltas; RawDigger and Lloyd
Chambers showed posterization and 32-pixel line artifacts around star
trails in 2014. [24][25] **[S]** Dietz's KARWY tool models each pixel's
error range to repair them. [25] **[S]** A library that returns sensor
data should return the plain lookup.

## 12-bit packed

- **Layout.** ARW 2.0 and 2.1 bodies offered an uncompressed "RAW" mode in
  the same Compression 32767 container: B = 1.5·W·H, two pixels in three
  bytes, little-endian:
  `p0 = b0 | (b1 & 15) << 8`, `p1 = b1 >> 4 | b2 << 4`. [1][12][18] **[S]**
  Read so, every sample of the two files below equals LibRaw's. **[F]**
- **Bodies.** A700, A850 and A900 per the decoders [12][18] **[S]**; the
  A900 and A850 files are both 6080×4048 at exactly 1.5000 bytes per pixel
  (files 5858 and 356). **[F]** The A700's one file is cRAW (2521). **[F]**
- **Nibble order checked.** With the little-endian formula, same-color
  neighbors in file 5858 differ by 16.7 on average and the values range
  from 123 to 3029; the big-endian alternative gives 167 and 0 to 4095.
  **[F]**
- **Levels.** The data are at 12-bit scale, so the 14-bit-scale black and
  white levels must be divided by 4: file 5858's black 0x7310 is 512, and
  its data minimum is 123, about 512/4. **[F]** raw-files gives 128 to
  develop with, and 512 as recorded. No white level is given, since neither
  file records one in 0xC61D. **[F]** rawspeed and rawler shift
  the levels right by 2 for this mode; LibRaw divides black by 4 when it
  exceeds 256 on packed Sony data. [5][12][18] **[S]**

## Uncompressed data

- **14-bit in 16-bit words.** Compression 1, B = 2·W·H, little-endian
  words, no row padding, values at most 16383. [1][2][12] **[S]** All 38
  ARW files of this size decode so, and equal LibRaw's output in every
  sample. None holds a value above 16383, and nor do 56 files of my
  ILCE-7M2. **[F]** On the ILCE-9, ILCE-7RM3 and ILCE-7M4 (APS-C) files,
  all four values of the low two bits are present. Files 1542, 3251, 6933
  **[F]** Offered since the A7R II (2015). [23] **[S]**
- **12-bit uncompressed is stored at 14-bit scale.** The A7R II's 12-bit
  uncompressed file (BitsPerSample 12, Compression 1, B = 2·W·H) has every
  value a multiple of 4 (the low two bits are zero over 200 rows), a maximum
  of 16376 and a minimum near 540. So its 0x7310 black of 512 applies
  unscaled. File 1311 **[F]** The decoders leave this open; the sample
  agrees with dcraw, which reads every Sony file with B = 2·W·H at 14
  bits. [1] **[S]** Do not divide the levels by 4 for
  Compression 1; divide only for 12-bit packed data and for ARW1.
- **SR2** is the big-endian variant; see [SR2](#sr2-dsc-r1).

## Lossless compressed (Compression 7)

### Bayer tiles

- **Raw IFD.** Photometric 32803, SamplesPerPixel 1, BitsPerSample 14,
  TileWidth and TileLength 512. [3][12][18] **[S]**, **[F]**
- **Each tile is a complete lossless JPEG** (SOI, SOF3, DHT, SOS, …, EOI,
  in that order in every tile of the 38 lossless files **[F]**)
  whose frame is **256 wide by 256 high with 4 components**, precision 14,
  predictor (Ss) 1 and point transform 0. Every tile of the 19 files says
  so, the file whose BitsPerSample is 12 included. **[F]** Every sampling
  factor is 1, and there is no restart interval. **[F]** rawspeed's tiled
  decoder accepts only predictor 1 [15] **[S]**.
- **Component mapping.** One JPEG sample position is one 2×2 CFA quad:
  component 0 goes to (2y, 2x), 1 to (2y, 2x+1), 2 to (2y+1, 2x) and 3 to
  (2y+1, 2x+1). LibRaw, rawspeed and rawler agree. [8][12][18] **[S]** With
  predictor 1 each component predicts from the same component one quad to
  the left, so from the same-color pixel two columns left. The first quad of
  a tile is told from 8192, half the range, and the first of each later row
  from the one above it, as T.81 has it (H.1.2.1). Read so, every tile of the
  19 files ends in fewer than eight 1-bits right before its EOI, and no sample
  is above 14 bits. **[F]**
- **The Huffman tables are in each tile** (DHT), so nothing has to be
  brought from outside. [8][12] **[S]** The 19 Bayer files have one table for
  the four components, in destination 0, with codes of up to 10 bits for the
  categories 0 to 14. **[F]**
- **Tile count.** ⌈W/512⌉ · ⌈H/512⌉ in each of the 38 lossless files, from
  24 tiles to 247. **[F]** rawspeed and
  rawler check it; LibRaw does not. [12][18] **[S]**
- **Storage order and padding**: column-major, with `FF` padding after
  each EOI; see [Where the raw data lives](#where-the-raw-data-lives).
  File 4466 **[F]**
- **Bodies.** ILCE-1, ILCE-1M2, ILCE-6700, ILCE-7CM2, ILCE-7CR, ILCE-7M4,
  ILCE-7M5, ILCE-7RM5, ILCE-9M3, DSC-RX1RM3, ILME-FX2, ZV-E1 and ZV-E10M2.
  **[F]**
- **First appearance.** The ILCE-1 wrote lossless Bayer files from
  firmware 1.00 (file 4466, Software "ILCE-1 v1.00") **[F]**; LibRaw added
  support in February 2021 [11] **[P]**. Sony's announcement that firmware
  1.3 "adds" lossless S, M and L [27] **[S]** therefore concerns at least
  the M and S sizes. **[I]**

### Real image size

ImageWidth and ImageLength are rounded up to whole tiles; the usable size
is in raw IFD tag 0x7038 SonyRawImageSize, and the visible area in
DefaultCropOrigin/Size. [21] **[S]** The tag is two LONGs, the width and then
the height. On each of the 38 lossless files the raw IFD's size is 0x7038's,
each side rounded up to a multiple of 512. No other file has 0x7038. **[F]**
Two examples:

| Body | Raw IFD | 0x7038 | DefaultCrop | File |
|---|---|---|---|---|
| ILCE-1 | 8704×6144 | 8664×5784 | (12, 12) 8640×5760 | 4466 **[F]** |
| ILCE-7M4 | 7168×5120 | 7032×4688 | (12, 8) 7008×4672 | 6929 **[F]** |

**What the tiles hold past 0x7038**, on the 19 Bayer files: **[F]**

- **Below its height**, zeros.
- **Right of its width**, 8 to 40 columns that are not zero, and then zeros.
  The columns are close to copies of the last two before them. Each differs
  from the one of its color before it by 0.3 to 9 on average, where columns of
  the picture differ by 22 to 326.
- **The camera's rows are that wide whatever the compression.** The columns
  end where the uncompressed files of the same body and size do: at 7040 on
  the ILCE-7M4, where 0x7038 says 7032. I checked 14 such files of nine
  bodies. The same columns of theirs are such copies too, and no tag of
  theirs says so.

So the raw size raw-files gives is 0x7038's, and the image leaves out what
lies past it. It is 4 to 22 of every 100 samples that the tiles hold
([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).

LibRaw's per-body table gives 8660×5784 for the A1 and 7028×4688 for the
A7 IV, a few columns narrower than 0x7038. [4] **[S]** rawspeed crops to
0x7038 after decoding, rawler uses it as the active area, and LibRaw
ignores it in favor of its table. [4][12][18] **[S]** LibRaw's
`unprocessed_raw` writes the whole size of the tiles. **[F]**

### M and S sizes: YCbCr tiles

- **What they are.** Sony's help guides offer "Lossless Comp (L)", "(M)"
  and "(S)" and say M and S reduce the image size. [27] **[P]** The data
  are not Bayer but YCbCr, already demosaiced and white-balanced:
  Photometric 6, SamplesPerPixel 3, lossless JPEG tiles. [9][18] **[S]**
- **Each tile is a complete lossless JPEG** of 512×512 places, laid out as
  the [Bayer tiles](#bayer-tiles) are, with predictor 1 and no restart
  interval. It has 3 components, the luma, Cb and Cr, and **precision 16**,
  although BitsPerSample says 15,15,15. **[F]**
- **The Huffman tables are in each tile**, both in one DHT segment: table 0
  for the luma and table 1 for both chromas, with codes of up to 12 bits for
  the categories 0 to 16. **[F]**

  The subsampling follows the size on all 19 files: **[F]**

  | Size | YCbCrSubSampling | SOF3 sampling | Quality (0x202E) | Files |
  |---|---|---|---|---|
  | M | 2, 2 (4:2:0) | 2×2, 1×1, 1×1 | 3 | 7 |
  | S | 2, 1 (4:2:2) | 2×1, 1×1, 1×1 | 2 | 12 |

  The files by body, with the usable size in 0x7038: **[F]**

  | Body | M | S |
  |---|---|---|
  | DSC-RX1RM3 | 6684×4460 (8546) | 4784×3188 (8547) |
  | ILCE-1M2 | 5628×3756 (7829) | 4332×2892 (7830), 4336×2896 (7834) |
  | ILCE-7CR | 6280×4184 (7033) | 4784×3188 (7034), 4776×3180 (7037) |
  | ILCE-7M4 | 4624×3080 (6930) | 3516×2344 (6931), 3568×2380 (6935) |
  | ILCE-7RM5 | 6280×4184 (6233) | 4784×3188 (6234), 4776×3180 (6238) |
  | ILCE-9M3 | 3944×2644 (7363) | 3016×2008 (7364), 3020×2012 (7369) |
  | ILME-FX2 | 4624×3080 (8810) | 3516×2344 (8811) |

- **The order of the samples** is T.81's (A.2.3): the luma of a unit in rows,
  then its Cb and its Cr. Read so, every tile of the 19 files ends in fewer
  than eight 1-bits right before its EOI. **[F]**
- **The prediction is T.81's at 4:2:2, and not quite at 4:2:0.** T.81 tells the
  first sample of a line from the line above it (H.1.2.1). A unit of 4:2:0 has
  two lines of luma. The first sample of its lower line is told from its
  upper line, as in T.81. The first sample of its upper line is told from the
  **upper** line of the unit above, two lines up, and not from the line right
  above. **[F]** How the seven 4:2:0 files show it:
  - read as T.81 has it, the luma of each wraps around the 16-bit range;
  - read as here, the luma of all seven stays between 1024 and 19523, and
    differs across the edge of a tile by as much as inside one.
- **What the tiles hold past 0x7038** is zeros, in all three planes. **[F]**
- **The range of the samples**, over the 19 files: **[F]**

  | Plane | Smallest | Largest |
  |---|---|---|
  | Luma | 1024 (7363, 8810) | 20254 (6238) |
  | Cb | 12517 (6233) | 19551 (6931) |
  | Cr | 13343 (7364) | 19641 (7363) |

  So 15 bits hold every sample, as BitsPerSample says.
- **The chroma of a place without color is 16384**, the middle of 15 bits.
  - The raw IFD's ReferenceBlackWhite (0x0214) says so: it is 0, 16383, 16384,
    16384, 16384, 16384 on all 19 files. **[F]** The last four are the
    references of Cb and Cr (TIFF 6.0, Section 20). **[P]**
  - The samples agree. Where the file's own JPEG is gray and dark, the medians
    of Cb and Cr are between 16374 and 16393 on every file. **[F]**
- **The luma's levels are not known.** ReferenceBlackWhite says 0 for black and
  16383 for white, and the samples contradict both: **[F]**
  - No sample is below 1024, twice the 512 of the black level 0x7310. That
    1024 is black is a guess. **[I]**
  - Samples lie above 16383 on 13 of the 19 files, and do not clip at one
    value. Of the 7,120 brightest samples of file 6930, 3,138 are 18878. Of as
    many of file 8810, no more than 103 share a value, near 17480.
- **Other tags.** The M/S raw IFDs carry a CFAPattern of 255, 255, 255,
  255, so a decoder that finds the raw IFD by the presence of CFAPattern
  must still check Photometric. They have no DNG WhiteLevel (0xC61D), but
  0x7310 (512) and the SR2SubIFD's 0x787F are present. **[F]** MakerNote
  0x202E Quality says 3 on the M files but also on five APS-C lossless
  Bayer files, so it does not identify YCbCr data. **[F]**
- **Decoders.**
  - rawspeed rejects them (Photometric must be 32803). [12] **[S]**
  - rawler converts them to linear RGB, doubles the black level for YCbCr
    data and treats white balance as applied. Its issue tracker reports
    that the 4:2:0 tiles use a prediction order that a generic lossless
    JPEG decoder does not assume. [18] **[S]** The files showed which, as
    above. **[F]**
  - LibRaw's reading of them credits dnglab; it marks the result as
    white-balanced, sets black 0 and an *estimated* maximum (17536, or
    18091 without RGB conversion), and converts with BT.601-style
    coefficients around a chroma midpoint of 16383. [5][9] **[S]**
- **No ground truth.** Treat M/S like Nikon's sNEF
  ([../nef/raw-data.md](../nef/raw-data.md)): a non-CFA, already
  white-balanced image, given as three planes of YCbCr samples as stored,
  with no RGB conversion
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).

## ARW 6.0 (Compression 32766)

**raw-files will detect and refuse these files** with a typed unsupported
error for raw decoding, until two questions are decided: the provenance of
the 4096-entry curve that the file does not store, and the patent position.
This is the same posture as Nikon's HE/HE\* (see
[../nef/raw-data.md](../nef/raw-data.md)). Previews from ARW 6.0 files are
unaffected.

### What is known

- **Bodies and modes.** The A7 V (ILCE-7M5) and A7R VI (ILCE-7RM6) use it
  for "Compressed" and "Compressed (HQ)"; their lossless mode stays
  Compression 7. [10][17][18] **[S]** The A7 V's help guide offers
  no uncompressed mode. [27] **[P]** On the A7 V samples, both compressed
  modes have Compression 32766, SonyRawFileType 6 and RAWFileType 3, and
  differ only in MakerNote Quality (4 standard, 5 HQ); the HQ files are
  the smaller ones in both pairs. Files 8846–8850 **[F]** The A7R VI
  records the same values, and its HQ files are the smaller ones in all four
  pairs. [41] **[F]**
- **Raw IFD.** One strip, BitsPerSample 14, 0.56 to 0.62 bytes per pixel on
  the A7 V and 0.69 to 0.77 on the A7R VI. Widths are multiples of 16.
  Heights need not be: the A7R VI's APS-C files have 4372 rows. 0x7010 is
  0, 0, 0, 0; 0x7310 is 512; 0xC61D is 16383. Files 8846–8850, [41] **[F]**
  A guess of 19501 (half of 39002) for 0xC61D does not hold.
- **Strip header** (little-endian). A u32 tile count, then from byte 8 one
  24-byte record per tile: an offset (LibRaw reads a u32 with 4 bytes
  following; the reverse-engineering write-up reads a u64), then x, y,
  width and height. [10][30] **[S]** On every file the four bytes after the
  offset are 0, so both readings give the same place. Files 8846, 8847, 8849,
  8850, [41] **[F]**
- **Tiles.** Together they cover the raw image once. Files 8846, 8847, 8849,
  8850, [41] **[F]**

  | Body and mode | Raw image | Tiles, in the order of their records |
  |---|---|---|
  | A7 V, full frame | 7040×4688 | one |
  | A7 V, APS-C | 4640×3088 | one |
  | A7R VI, APS-C | 6592×4372 | one |
  | A7R VI, full frame, Compressed | 10016×6672 | 2×2: two of 5024×3336 at x 0, then two of 4992×3336 at x 5024 |
  | A7R VI, full frame, Compressed (HQ) | 10016×6672 | 2×2: two of 5008×3336 at x 0, then two of 5008×3336 at x 5008 |

  - The four tiles go **column by column**: top left, bottom left, top right,
    bottom right.
  - The two modes split the width differently, so take each tile's place
    from its record.
  - The first tile starts at byte 512 of the strip, and each one's length is
    a multiple of 512.
- **Tile stream.** Starts at the record's offset with a 128-byte big-endian
  header. Read on the 24 tiles of the twelve compressed files, 8846, 8847,
  8849, 8850 and [41] **[F]**, but for what LibRaw accepts:

  | Bytes | What they hold |
  |---|---|
  | 0 to 3 | A four-character tag: `A000` on the A7 V, `0000` on the A7R VI. LibRaw accepts both [10] **[S]** |
  | 4 to 7 | A number whose meaning is open: 2 on every A7 V file. On the A7R VI it goes up by one from tile to tile, from 1 to 4 on three full-frame files and from 5 to 8 on the fourth, and is 1 on the APS-C files |
  | 8 and 9 | The tile's width |
  | 10 and 11 | Half the tile's height |
  | 12 to 15 | `3D 00 6E 00` on every tile; meaning open |
  | 16 to 30 | The sizes of the stream's five sections, 24 bits each, in units of 16 bytes |
  | 48 to 127 | One 16-byte record per section: how many parts it has (3, 3, 3, 3 and 1), then each part's size, 24 bits, in the same unit. The rest is 0 |

  The parts of a section add up to its size on every tile. The header and the
  five sections end less than 512 bytes before the tile does. What each
  section holds was not measured.
- **Transform and coding**, as described by LibRaw's decoder and an
  independent write-up [10][30] **[S]**: each CFA quad is split
  into a green low-pass and a green high-pass band and two color residuals
  against the greens; green low-pass and the residuals go through a
  three-level reversible 5/3 lifting wavelet; coefficients are entropy
  coded in groups with an adaptive Golomb–Rice-like width; each 16-row
  chunk carries 4-bit quantizer shifts, and quantization is the only lossy
  step.
- **Output.** Signed 12-bit codes, offset by 2048 and clipped to 0 to 4095,
  go through a fixed **4096-entry delinearization curve that is not in the
  file**. [10] **[S]** LibRaw embeds it as a table; the write-up ships one
  extracted by running files through an official decoder. [10][30]
  **[S]** The curve is the identity up to code 1427, then
  steepens, ending at 39002 (shape read from LibRaw's table, not copied)
  **[I]**; how it was constructed is unknown [30] **[S]**.
- **Levels.** LibRaw hard-codes black 1024, maximum 39002 and linear
  maximum 32800 [5] **[S]**; rawspeed's closed pull request used 1024 and
  32800 [17] **[S]**. The file's 512 and 16383 doubled are 1024 and 32766,
  close to those, which fits the write-up's remark that the stored levels
  are "halved". [30] **[S]**, files 8846–8850 **[F]**, reconciliation
  **[I]**

### Open-source status (December 2026)

| Project | ARW 6.0 status | Conf. |
|---|---|---|
| LibRaw | decoder since PR #824 (merged 2026-07-18): in the public snapshot 202611 (2026-11-05), not in the latest release, 0.22.3. The snapshot's Changelog lists the ILCE-7M5 and ILCE-7RM6 as supported, and does not say whether that covers their compressed files. The file header says the code was generated with AI assistance [10][11] | **[P]**/**[S]** |
| rawspeed | PR #972 closed unmerged 2026-09-13; it claimed a byte-exact match with Adobe's output; refuses Compression 32766 [12][17] | **[P]**/**[S]** |
| rawler (dnglab) | an AI-assisted port, PR #825, merged 2026-10-26; the latest release, 0.8.0 (2026-08-30), is older [18] | **[P]**/**[S]** |
| arw6_decode | independent Python decoder and format write-up, AI-assisted, **no license file** [30] | **[P]** |
| Adobe | Camera Raw and Lightroom reportedly decode A7 V files from about April 2026 [35] | **[S]** |

### Patents: a legal question

LibRaw's decoder and the write-up both call the format LLVC version 3.
[10][30] **[S]** LLVC is the name of a Sony line-based wavelet video
codec published as SMPTE RDD 34:2015, which uses a 5/3 lifting filter,
16-line units and 128-bit words, and which directs intellectual-property
inquiries to Sony. [31] **[P]** That ARW 6.0 descends from LLVC is a strong
naming and structural match but is not confirmed **[I]**. If the codec also
uses JPEG XS techniques, the JPEG XS patent pool may be relevant, as it is
for Nikon HE. [33] **[S]**, relevance **[I]** No patent on ARW 6.0 itself
was identified. Whether raw-files may ever decode it is a legal question;
see [open-questions.md](open-questions.md). This is not legal advice.

## SR2 (DSC-R1)

- **Container.** FileFormat 1.0.0.0, SonyModelID 2. The raw IFD is the
  SubIFD of IFD0: Compression 1, BitsPerSample 14, 3984×2608, one strip of
  2·W·H bytes that ends at the end of the file. File 3221 **[F]**
- **The data are not encrypted.** They are 14-bit values in **big-endian**
  16-bit words inside a little-endian file: read big-endian, every value is
  below 16384 (480 to 16368); read little-endian, only a quarter are.
  File 3221 **[F]** dcraw and LibRaw switch byte order by raw width
  (3984), rawspeed by a setting per camera and rawler by model. [1][4][12][18]
  **[S]** Decide it from FileFormat 1.0.0.0, and cross-check with the
  value range. **[I]** raw-files goes by the Model, `DSC-R1`, the one body
  that wrote SR2 files. It is in IFD0, so a damaged MakerNote, where
  FileFormat is, does not turn the samples around. Read big-endian, every
  sample of file 3221 equals LibRaw's. **[F]**
- **What is encrypted** in SR2, as in every later ARW, is the SR2SubIFD
  holding the levels and white balance; see
  [The SR2SubIFD](#the-sr2subifd-where-the-levels-are).
- **Levels and CFA.** Black comes from SR2SubIFD tag 0x7300 (514, 511, 512,
  513); there is no 0x787F white level; the CFA is GRBG (CFAPattern 1, 0,
  2, 1). File 3221 **[F]** dcraw trims the width to 3925. [1] **[S]**

## SRF (DSC-F828, DSC-V3)

SRF is the 2003–2004 format of the DSC-F828 and DSC-V3. Unlike SR2, **the
image data are encrypted**, with the same keystream as the SR2SubIFD.
[1][22] **[S]**

- **Structure.** The MakerNote is a chain of IFDs, SRF0 to SRF6. SRF0 is
  plain; SRF1 is encrypted and holds tag 0 (SRF2Key) and tag 1 (DataKey);
  SRF2 holds the raw data offset and length (tags 4 and 5); SRF6 holds
  standard Exif. [22] **[S]**
- **The key chain**, checked on the F828 sample: [22] **[S]**, file 1351
  **[F]**
  1. Read the byte b at MakerNote start + 0x8DDC (164,580 + 0x8DDC =
     200,896 in the sample, where b = 109). No source explains the
     constant.
  2. The master key is the big-endian u32 at that position + 4b (201,332,
     value 0xABEF9C88).
  3. Decrypt SRF1 (at 164,600) with the master key: it becomes a two-entry
     IFD.
  4. DataKey is the little-endian u32 at byte 22 of the decrypted SRF1, the
     value field of its second entry (0x6ACE748A).
  5. Decrypt the image with DataKey as one continuous keystream from its
     first byte. The result is big-endian 16-bit words.
- **The image.** At 862,144, exactly the end of the MakerNote, 16,531,200
  bytes long (3360 · 2460 · 2), running to the end of the file. Decrypted,
  every value is below 2^14 (up to 16368); undecrypted, only a quarter
  are. File 1351 **[F]** So the data are 14-bit, as BitsPerSample, dcraw's
  check and rawspeed's white level say, not 12-bit as in Clévy's prose.
  [1][16][23] **[S]**
- **SRF2 to SRF6 were not located.** The bytes at SRF1's next pointer did
  not parse as an IFD, plain or decrypted with any key in the chain, so the
  offset and length above are dcraw's constants confirmed by arithmetic,
  not read from SRF2. File 1351 **[F]** dcraw, LibRaw, rawspeed and rawler
  all hard-code the offsets (the V3 data at 787,392 in dcraw); ExifTool
  walks the structure instead. [1][4][12][18][22] **[S]**
- **CFA.** dcraw and LibRaw describe the F828 as four-color "RGBE"
  (E for emerald), R E / G B; rawspeed lists the fourth color as yellow
  in the pattern Y R / B G, which is dcraw's shifted one column and fits
  rawspeed's crop at x = 5. [1][4][16] **[S]**, reconciliation **[I]** The
  file has no CFA tags, and the samples were not decoded far enough to
  confirm the pattern. **[F]** LibRaw does not apply the camera white
  balance by default, because it is given for RGB while the data are RGBE.
  [5][11] **[S]**
- **Geometry.** dcraw and LibRaw use a width of 3288 with a left margin of
  5; rawspeed crops x = 5 and 67 columns less, and caps SRF at 3360×2460.
  [1][12][16] **[S]**

## ARQ (pixel shift)

- **Origin.** ARQ files are made on a computer by Sony's desktop software
  (Imaging Edge, "Pixel Shift Multi Shooting") from 4 or 16 ARW frames,
  not by the camera; the source frames must be uncompressed or lossless L.
  4-shot since the A7R III, 16-shot from the A7R IV. [34] **[P]**, [23]
  **[S]**
- **Container.** The ARQ is the source ARW's container with the raw
  replaced: the previews, MakerNote and SR2Private keep the same offsets
  and lengths as the pixel-shift frame, and Software still names the
  camera. Files 3255 and 3251 **[F]**
- **Raw IFD.** Compression 1, **SamplesPerPixel 4**, BitsPerSample 14,
  **Photometric 32892**, 8000×5320, B = 340,480,000 = 8·W·H; values at most
  16383. File 3255 **[F]** There is no CFAPattern (only 0x828D and
  CFAPlaneColor 0xC616). **[F]**
- **Channel order** R, G, G2, B: the per-channel means above black are
  706, 1552, 1552 and 795; the two greens differ from each other by 26 on
  average, red and blue by 118. File 3255 **[F]** LibRaw's changelog says
  the same, and LibRaw reorders the last two channels into its own R, G,
  B, G. [7][11] **[S]**
- **PixelShiftInfo** (MakerNote 0x202F) ends in 0, 4 on the composite and
  1, 4 on the source frame. Files 3255, 3251 **[F]**
- **16-shot files** double the width and height; LibRaw crops 32 columns
  from 4-shot files and 64 from 16-shot files (raw width above 12000).
  [5][7] **[S]** A 16-shot file is about 2 GB. [34] **[P]**
- **Decoders.** LibRaw reads ARQ; rawspeed, rawler and rawloader do
  not. [7][12][18][19] **[S]**

## The SR2SubIFD: where the levels are

Black level, white level, white balance and the color matrix of every SR2
and ARW 2.0-and-later file live in an encrypted IFD, the SR2SubIFD. A
decoder needs it even when the image data are plain. The structure is also
described in
[makernote-and-metadata.md](makernote-and-metadata.md); this section gives
what a raw decoder needs.

- **Path.** IFD0 tag 0xC634 (DNGPrivateData, written as 4 bytes) holds a
  little-endian offset to the SR2Private IFD. Its tags give the SR2SubIFD's
  offset (0x7200), length (0x7201) and key (0x7221, 4 bytes, read as a
  little-endian u32). [1][12][18][22] **[S]** On the A100, 0xC634 points to
  a Minolta MRW block instead. [22] **[S]**, file 2346 **[F]**
- **The key is a constant.** 0x7221 is the bytes `11 22 33 44` on all 206
  files that have an SR2SubIFD but the R1's: 205 ARW files and the ARQ. Only
  the R1 has another key. My 56 ILCE-7M2 files hold the same one. **[F]**
- **The keystream.** A 32-bit key seeds a lagged-Fibonacci XOR generator
  through a linear congruential step, on 32-bit words that wrap. Each data
  word, read as a big-endian u32, is XOR-ed with the next keystream word;
  a tail of 1 to 3 bytes is left as it is, and the cipher is its own
  inverse. [1][12][18][22] **[S]** The recurrence is in
  [makernote-and-metadata.md](makernote-and-metadata.md#6-the-sr2-keystream).
- **Checked.** The keystream decrypts the SR2SubIFD of all 207 files that
  have one, every file except the A100's and the SRF. Each result is an IFD
  of 101 to 232 entries with valid types. No tag is there twice, and no
  entry points outside the block. The blocks are 11,932 to 62,112 bytes
  long, well under LibRaw's cap of 10,240,000. **[F]**
- **Offsets inside are absolute.** The decrypted IFD's value offsets are
  file offsets, so rebase them by a checked subtraction of the SR2SubIFD's
  offset, and treat any offset outside the decrypted block as absent.
  [1][12] **[S]**
- **Plain copies.** From ARW 2.3.3 (FileFormat 3.3.3.0, the ILCE-9 of
  2017) the raw IFD also carries 0x7310 BlackLevel and 0x7313
  WB_RGGBLevels in the clear. **[F]**
  - All 127 files of FileFormat 3.3.3.0 or later have both, and none of the
    other 82 has either. **[F]**
  - Both equal the SR2SubIFD's on all 127. **[F]**

  The SR2SubIFD is still written on the A7 V. **[F]**
  rawspeed and rawler read only the SR2SubIFD, and rawler fails when its
  white-balance tags are missing; LibRaw reads 0x7310/0x7313 in any IFD.
  [3][12][18] **[S]**
- **0x787F WhiteLevel exists only in the SR2SubIFD**, so a decoder that
  wants Sony's own white level still has to decrypt it.

## Levels, CFA, crop, white balance and color

### Black level

| Source | Bodies | Values in the samples |
|---|---|---|
| SR2SubIFD 0x7310, int16u[4], R G G B | ARW 2.0 and later | on 206 files, the four values equal in each: 512 on 176, ARW 6.0 included; 800 on 22, of 19 bodies; 4 on the A200 (2271); 0 on the seven other bodies that write ARW1 **[F]** |
| raw IFD 0x7310 (plain copy) | ARW 2.3.3 and later | 512 on 114 files, 800 on 13; identical to the SR2SubIFD on all **[F]** |
| SR2SubIFD 0x7300, int16u[4] | DSC-R1 | 514, 511, 512, 513 (3221) **[F]** |
| none | DSLR-A100 | its MRW block records no level **[F]** |

- **Scale.** The values are at 14-bit scale; ExifTool annotates 0x7310
  with "divide by 4". [22] **[S]** Divide by 4 for 12-bit packed data
  (black 512; data minimum 123 on the A900 and 119 on the A850) and for ARW1
  (A200: 4, about 1 at 12-bit, and its data minimum is 0). Do not divide for 12-bit
  uncompressed data, which are at 14-bit scale, or for cRAW, whose curve
  output is at 14-bit scale. Files 5858, 356, 2271, 1311, 2044, 3478, 4830
  **[F]**
- **cRAW's scale, measured.** I took the mean of the darkest block of 32 × 32
  samples of each color place, on the 115 files. No mean is below the level
  its file records. The lowest is 512.8 where that is 512 (file 4820), and
  805.1 where it is 800 (3013). Both files say 12 bits. The lowest of the
  files that say 14 is 513.6 (4822). So the level is on the samples' scale,
  whatever BitsPerSample says. **[F]**
- **ARW 6.0.** 512 in the file; LibRaw uses 1024. See
  [ARW 6.0](#arw-60-compression-32766).
- **Channel order: the decoders disagree.** LibRaw reads 0x7310 as fixed
  colors R, G1, G2, B and reads 0x7300 without reordering; rawspeed and
  rawler store the four values by CFA position. [3][6][12][18] **[S]** The
  readings agree on RGGB bodies, which is every sampled CFA body except
  the R1 **[F]**, so on
  the samples they diverge only on the R1, where 0x7300's order is
  unknown. **[I]**
- **The R1's masked columns.** Columns 3930 to 3965 of file 3221 were never
  lit. Their means by place are 511.2 and 509.5 on even rows, 512.0 and 509.5
  on odd ones. **[F]** They are near the recorded 514, 511, 512 and 513, but
  fit no order of them. The R1's other records of four numbers, such as
  0x7303, are in the order of its CFA, G R B G. So 0x7300 is likely in that
  order too. **[I]**
- **Fallbacks.** When the file gives nothing, dcraw falls back to a black
  of 128 at 12 bits (512 at 14) for raw widths above 3888, and 200 (800 at
  14) on the 5504-wide DSC bodies; LibRaw to 512 on cRAW and to 128 at 12
  bits (512 at 14) otherwise. [1][4] **[S]**
  rawspeed lists a black of 0 for the 12-bit A200 to A390 and 495 for the
  F828. [16] **[S]** (quoted for cross-checking, not for transcription)
- **Masked pixels.** rawspeed declares a black area only for the RX1R (14
  columns at x = 6032); dcraw's per-width trims cut unusable columns, not
  calibrated black. [1][16] **[S]**

### White level

- **SR2SubIFD 0x787F** is 15360 on all 206 files that have it, every one but
  the R1's. It is one value on 14 DSLR bodies, the A200 to the A900, and
  three equal ones on the 192 other files. **[F]** rawspeed and rawler use it as the white point (rawspeed takes
  the first value); LibRaw does not use it as the white point. [6][12][18]
  **[S]**
- **DNG WhiteLevel 0xC61D** in the raw IFD, on the files that have the plain
  copies above but the YCbCr M/S ones: 108 files. It is 16383, or 16380
  where BitsPerSample says 12 (see
  [BitsPerSample is not reliable](#bitspersample-is-not-reliable)). **[F]**
  LibRaw uses it to repair a broken BitsPerSample.
  [3] **[S]**
- **The two disagree in every file that has both.** **[F]** A user reports
  practical white points of about 15360 to 16300. [29] **[S]**
- **The samples clip where the DNG tag says, never at 15360.** A clipped
  file has many samples at one highest value, and none above it. Of the 39
  files of 16-bit words, 24 have 50 or more there: **[F]**

  | Highest value | Files | BitsPerSample | 0xC61D |
  |---|---|---|---|
  | 16383 | 16, of 10 bodies | 14 | 16383 |
  | 16383 | 4: ILCE-7RM2 (1313, 1314, 1315, 1318) | 14 | none |
  | 16380 | 2: ILCE-7RM4 (3478), ILCE-7RM4A (4830) | 12 | 16380 |
  | 16376 | 1: ILCE-7RM2 (1311) | 12 | none |
  | 16368 | 1: DSC-R1 (3221) | 14 | none |

  Of the 19 files of lossless Bayer tiles, 10 have 50 or more samples there.
  They are at 16383, and at 16380 in the one whose BitsPerSample is 12
  (8021). Both are what 0xC61D says. **[F]**

  Five files of my ILCE-7M2, which writes no 0xC61D, clip too. The three of
  14 bits do at 16383. The two of 12 bits do at 16380 and at 16376. **[F]**
- **Samples above 15360 still measure light.** No file has more samples at
  15360 than near it. Those 24 files hold 6.6 million samples from 15360 up
  to below their highest value. I compared the green of a place with its red
  and its blue on seven of them. Green goes on rising with the other two up
  to 16300. **[F]** So 15360 is a level Sony chose to develop with, below
  where the sensor's numbers end. **[I]**
- **cRAW clips at the curve's step under it**, 16372, which is code 2021. The
  curve has no other value from there to 16383, so both recorded levels,
  16383 and 16380, give it. **[F]**
  - No block of the 113 files with the usual knots stores a maximum above
    code 2021, and 75 files have blocks that store it.
  - On 47 of the 75, of 41 bodies, that is where most of the brightest
    samples are. 22 of those bodies write no 0xC61D.
  - The coding spreads some samples above it, by at most half a step of
    their block. In blocks whose maximum is code 2021, the highest code is
    2021 where the step is 1, and 2029 where it is 16. 63 files hold values
    over 16383, the highest 16628.
  - In those blocks with a step of 16, each of the seven codes under 2021 has
    about as many samples as the code as far above it. So a clipped sample
    can also come out below, down to 16116, 8 codes under. **[I]**
- **12-bit packed** samples reach 4095 in file 356, three of them. Those of
  file 5858 stay below 3030. **[F]**
- **cRAW's curve can exceed both levels**: it reaches 17204 with the common knots
  (see [The 0x7010 tone curve](#the-0x7010-tone-curve)), and rawspeed lists
  16000 to 16628 for cRAW-era bodies, 15000 for the A850, 4095 for the
  12-bit A100 to A390, and 33192 at ISO 50 for the RX1R (unexplained).
  [16] **[S]**, quoted for cross-checking only
- **ARW 6.0 and M/S** have their own scales: LibRaw's 39002 and 32800 for
  ARW 6.0, and an estimated 17536 or 18091 for YCbCr. [5][9] **[S]**
- raw-files gives 0xC61D as the white level, on 14-bit samples, and 16372 for
  it on those of cRAW. It does not give 0x787F
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
  A body whose files have no 0xC61D has none until its own is measured. The
  level depends on the bit depth too, as the ILCE-7RM2's and my ILCE-7M2's
  files show. The ILCE-7M2's is measured, for its uncompressed files of 14
  bits ([measured-levels.md](../measured-levels.md)).

### CFA pattern

- The raw IFD carries CFARepeatPatternDim (0x828D) and CFAPattern
  (0x828E). Measured: 1, 0, 2, 1 (GRBG) on the R1 (3221) and 0, 1, 1, 2
  (RGGB) on the 186 other files that hold CFA data under the tag. **[F]**
- **No CFA tags**: the A100 (no raw IFD), the SRF and the ARQ (four
  samples per pixel). The M/S YCbCr IFDs carry 255, 255, 255, 255. **[F]**
- rawspeed ignores the tag and uses its camera list: RGGB for every Sony
  except the A100 and R1 (GRBG) and the F828 (four colors). [12][16]
  **[S]** dcraw and LibRaw also give the A100 GRBG, while rawler's camera
  file says RGGB. [1][4][18] **[S]** Both are right, each for its own first
  column ([The DSLR-A100](#the-dslr-a100)). **[F]**
- As for NEF, state the pattern relative to a named origin and re-phase it
  when a crop starts on an odd row or column. **[I]**

### Crop

- **Tags in the raw IFD** [21] **[S]**:
  - 0x74C7 SonyCropTopLeft and 0x74C8 SonyCropSize (int32u[2] each);
  - DefaultCropOrigin (0xC61F) and DefaultCropSize (0xC620), DNG tags that
    Sony writes;
  - 0x7038 SonyRawImageSize on lossless files.
- **Which files have them.** The two pairs of crop tags are on 127 files,
  those of FileFormat 3.3.3.0 or later. The same files have the plain level
  copies. 0x7038 is on the 38 lossless files alone. **[F]**
- **0x74C7 is (left, top)**, as LibRaw reads it, not (top, left) as
  libopenraw does. The RX100M6 1:1 file gives (924, 12) for a centered
  3648×3648 crop of a 5504-wide raw: 924 = 12 + (5472 − 3648)/2. The 16:9
  file gives (12, 296). Files 3012, 3015 **[F]**
- **The two crop pairs can disagree.** They are equal on the A9, 7S III,
  A1, 7 IV, 6700, 9 III, 1 II and 7 V. On four bodies the left edges
  differ: **[F]**
  - the ILCE-7RM3 and ILCE-7RM3A have 0 in SonyCropTopLeft and 8 in
    DefaultCropOrigin;
  - the ILCE-7RM4 and ILCE-7RM4A have 0 and 32.

  Prefer DefaultCrop for the visible area. **[I]**
- **Aspect-ratio crops live only in SonyCrop.** On the RX100M6 the raw and
  DefaultCrop stay 3:2 (5504×3672 and 5472×3648) while SonyCrop, Exif
  PixelX/YDimension and the preview carry the 1:1 or 16:9 crop. Files
  3012, 3015 **[F]**
- **APS-C crop mode** gives a smaller raw IFD with the same SonyModelID
  (A7 IV 4736×3132, A7S 2816×1872, A1 II 5664×3768). Files 6933, 6936,
  1582, 7835 **[F]** LibRaw also detects crop-mode files by raw width on
  older full-frame bodies and trims 32 columns. [5] **[S]**
- **Older bodies have no crop tags**, and give no crop
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)); dcraw and LibRaw trim by raw width
  (for example 3984 to 3925 for the R1, −32 for 4288, −24 for 6048 with a
  further −6 on the RX1 and A99, −32 for 8000). [1][4] **[S]** LibRaw
  trims 9600-wide files by 36 on the ILCE-7RM5, ILCE-7CR and ILX-LR1 and
  by 32 on the ILCE-7RM4, and keeps a table of crops per mode for newer
  bodies. [4] **[S]**

### White balance

As-shot white balance is SR2SubIFD 0x7313 (R, G, G, B, greens normalized
to 1024, for example 2516, 1024, 1024, 1600 in file 1542) on ARW, 0x7303
(G, R, B, G, normalized to 256) on the R1, and the MRW `WBG` record on the
A100 (401, 256, 256, 574 in file 2346, little-endian). **[F]** A fit over
the least colored blocks of that file gives red 1.50 and blue 2.17, where the
record says 1.57 and 2.24. **[F]** rawspeed and
rawler prefer 0x7303 when both exist; dcraw guesses the 0x7313 order from
the greens. [1][12][18] **[S]** The details are in
[makernote-and-metadata.md](makernote-and-metadata.md).

The camera applied the recorded gains. Where a file's own JPEG is gray, its
raw data shows the gains used, by the method of
[the NEF notes](../nef/makernote-and-metadata.md#the-gains-the-cameras-applied).
I measured 37 files of 16-bit words so. The median difference from 0x7313's
numbers over its green is 0.9% on red and 1.1% on blue. 35 files are within
5%. **[F]**

The R1's JPEG has no gray place. A fit over its least colored blocks gives
red a gain of 1.94, where 500/256 is 1.95. File 3221 **[F]** So red is the
second number, as the name of 0x7303 says. The same fit gives blue 1.72 to
1.90, where 385/256 is 1.50. So this file does not confirm blue's gain. That
the third number is blue rests on the tag's name alone. **[S]**
 In M/S files the
data are already white-balanced. [5][9] **[S]**

### Color matrix

The SR2SubIFD holds a 3×3 ColorMatrix (0x7800), which ExifTool names and
annotates "divide by 1024" [22] **[S]**; the samples store it as nine
signed 16-bit values (SSHORT, count 9; files 1542, 2271, 5811, 8846)
**[F]**. Its rows sum to about 1024: in file 1542, 1243 −205
−15 / −31 1209 −154 / 47 −47 1024. **[F]** LibRaw stores it, row-normalized,
and does not use it; every decoder converts color with its own per-body,
Adobe-derived matrix instead. [1][6][16][18] **[S]** What space the Sony
matrix maps to is not documented. **[I]** raw-files returns sensor data, so
it can expose 0x7800 as metadata without interpreting it.

## 12-bit fallback modes

Sony documents conditions under which bodies that normally record 14 bits
record 12: continuous drive with compressed RAW on many bodies; bulb and
long-exposure noise reduction on the A7 and A7R; the silent shutter on the
A7 II, A7R II and A7S II class, compressed or uncompressed; and bulb and
long-exposure noise reduction on the A7R III, A7 III and A7R IV class,
whose uncompressed silent mode stays at 14 bits. [26] **[S]** (Sony's
support article, read through search extracts only)

- **cRAW**: the stream format, the scale of the samples and the black level
  are the same (see [Black level](#black-level)). **[F]** Only the precision
  behind the curve changes. **[I]**
- **Uncompressed**: the four files that say 12 bits (1311, 2044, 3478, 4830)
  store them at 14-bit scale. Every sample is a multiple of 4, which holds
  on none of the 35 files that say 14. So nothing in the layout or the
  black level changes. **[F]**
- **Tags**: BitsPerSample says 12 on these four files, and SonyRawFileType
  says 0 ("14-bit"). **[F]** So SonyRawFileType does not flag 12-bit data.
  From FileFormat 3.3.3.0 on, the WhiteLevel of 16380 agrees with
  BitsPerSample.
- LibRaw guesses the scale of 12-bit data from the size of the levels.
  [5] **[S]** The low two bits of the data are a direct test.
- **The A6300 and A6500 have a cRAW file at each depth** (783 and 979, 1990
  and 1989). The 12-bit ones differ in no tag of the layout but
  BitsPerSample. **[F]** Which shutter or drive mode they were shot in was
  not read.

## Per-body quirks

- **DSLR-A100.** ARW1 from the IFD0 0x014A offset, 3881 columns stored for
  an image of 3880, MRW metadata, a headered MakerNote (`SONY DSC`).
  [1][12][22] **[S]**, file 2346 **[F]**
- **DSLR-A200, A230, A290, A300, A330, A350, A380 and A390.** ARW1 under
  Compression 32767 with H + 8; black 4 at 14-bit scale on the A200, and 0 on
  the others. Eight files **[F]**
- **DSLR-A700.** cRAW with BitsPerSample 8. File 2521 **[F]**
- **DSLR-A850 and A900.** 12-bit packed uncompressed mode. [12][18]
  **[S]**, file 5858 **[F]**
- **NEX-3 and NEX-5.** Different 0x7010 knots (0, 9824, 11512, 16362).
  Files 348 and 1457 **[F]**
- **DSC-R1 (SR2).** Big-endian 14-bit words; GRBG; black in 0x7300; no
  0x787F; width 3925 of 3984. [1] **[S]**, file 3221 **[F]**
- **DSC-F828 and DSC-V3 (SRF).** Encrypted image at hard-coded offsets;
  RGBE CFA on the F828. [1][4] **[S]**
- **RX100 and RX10 series, RX0, RX0M2, HX95, HX99, ZV-1 and ZV-1M2.** Black
  800, on all 22 files of these 19 bodies. **[F]**
- **DSC-RX100M6.** Aspect-ratio modes keep a 3:2 raw; the crop is only in
  SonyCrop. Files 3012, 3015 **[F]**
- **RX1, RX1R and A99.** An extra 6-column trim in dcraw and LibRaw; the
  RX1R has a declared black area and an ISO 50 white level in rawspeed.
  [1][16] **[S]**
- **ILCE-7RM3, 7RM3A, 7RM4 and 7RM4A.** SonyCropTopLeft and
  DefaultCropOrigin disagree (see [Crop](#crop)). **[F]**
- **ILCE-1.** LibRaw has a workaround for files with a broken
  BitsPerSample. [3][11] **[S]**/**[I]**
- **Hasselblad Lunar** (and the Stellar, Stellar II, HV and Lusso, which are
  rebadged Sony bodies). Make is `HASSELBLAD`, the data are Sony's (cRAW
  with BitsPerSample 12 on the Lunar). File 4051 **[F]** LibRaw relabels a
  Hasselblad make with a Sony MakerNote as Sony [4] **[S]**; rawspeed's ARW
  decoder accepts only make "SONY", so it presumably misses them **[I]**.
- **"Star eater".** On several bodies and firmware versions the camera
  filters long exposures spatially before encoding (reported from firmware
  3.30 on the A7R II, with thresholds of 3.2 or 4 seconds). No decoder can
  undo it. [36] **[S]**

## Data a decoder must bring itself

What is not in the file, and where raw-files would have to get it. This is
an input to the license decision in
[open-questions.md](open-questions.md).

| Item | In the file? | Needed for | Notes |
|---|---|---|---|
| ARW1 prefix code | no | A100, A200 to A390 | Reduces to the rule in [The category code](#the-category-code); no table is needed. **[I]** |
| Keystream constants | no | SR2SubIFD (levels and white balance of every ARW), SRF image | A formula with two constants (5^11 and the lags 127 and 63); fully described in [makernote-and-metadata.md](makernote-and-metadata.md#6-the-sr2-keystream). **[I]** |
| SRF key position 0x8DDC | no | F828, V3 | One constant; the data offset and length should be in SRF2 but were not located. [22] **[S]**, **[F]** |
| MakerNote substitution cipher | no | metadata only (0x2010, 0x9050, 0x94xx), not raw data | The inverse is computable from the formula b³ mod 249; see [makernote-and-metadata.md](makernote-and-metadata.md). |
| cRAW tone curve | yes (0x7010) | cRAW | Five slopes from four knots; no default when the tag is absent. |
| Lossless JPEG Huffman tables | yes (DHT in each tile) | Compression 7 | Standard T.81. |
| ARW 6.0 delinearization curve | **no** | Compression 32766 | 4096 entries, construction unknown; published only as tables extracted from Sony or Adobe output (LibRaw's embedded table, the unlicensed write-up's). **The hard case**; one reason ARW 6.0 is refused. [10][30] |
| ARW 6.0 levels | partly (0x7310, 0xC61D, apparently halved) | Compression 32766 | LibRaw hard-codes 1024 and 39002. [5] |
| Per-body crops | often (SonyCrop, DefaultCrop, 0x7038) | older bodies | A body that records none gives no crop ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)). |
| Per-body black and white levels | usually (SR2SubIFD, raw IFD) | all | Fallbacks and practical white points: derive from samples. |
| Color matrices | Sony's 0x7800 exists, meaning unknown | rendering only | Every decoder uses Adobe-derived per-body matrices. |
| YCbCr→RGB coefficients, chroma midpoint | no | M/S, only if converting | LibRaw uses BT.601 and a midpoint of 16383. [9] |

Graphite's rawkit (MIT OR Apache-2.0) is the only permissively labeled
Rust code with an ARW1 table, a cRAW loop and a 0x7010 curve builder; they
match dcraw element for element **[S]**, and that they were translated
from it is **[I]**. It does not change the list above: the ARW1 code needs
no table, and the curve is a five-segment rule.

## Decoder robustness checklist

Derived from the decoders' own guards, from the sample checks and from past
vulnerabilities; the history is in [security.md](security.md). The NEF
checklist ([../nef/raw-data.md](../nef/raw-data.md)) applies as well.

1. **Gate ARW 6.0 first.** Compression 32766 returns a typed unsupported
   error before any decoding starts, as rawler's camera-mode check does;
   do not rely on reaching a stub, and do not rely on catching panics as
   rawler's `RawLoader::decode` does. [18] **[S]**
2. **Dispatch on several agreeing facts.** Compression, Photometric,
   SamplesPerPixel, tiling and exact byte counts, each validated first;
   never BitsPerSample, SonyRawFileType or the model string alone. LibRaw's
   A100 special case keyed on model and width became CVE-2017-6887 (an
   unbounded IFD index). [37] **[P]**
3. **Checked size arithmetic.** Compute W·H, 1.5·W·H, 2·W·H and 8·W·H
   with checked operations; bound every allocation by the bytes present;
   reject zero dimensions. rawspeed's caps (9600×6376 for cRAW, 10240×7168
   for tiles) are policy, and Sony widths already reach 9728. [12] **[S]**
4. **Strips.** Offset plus count inside the file; report a truncated strip
   rather than silently clamping it as rawspeed does. [12] **[S]**
5. **ARW1.** Stop at a category above 12; hold each sample in 0 to 4095
   and count those outside (rawspeed added the negative check in 2018), while
   the sum itself goes on as it is, so that a sound difference after a wrong one
   stays right; handle category 0 without a shift; count what is missing when
   the bits run out; read the data only where the file gives the number of its
   rows; bound the image by the 3 bits that a sample takes at least.
   [37] **[S]**
6. **cRAW.** Require W ≥ 32 and W a multiple of 32 (or say what happens to
   a partial span); require exactly W·H bytes; reject or flag a block whose
   maximum is below its minimum or whose two positions are equal, and never
   read past the 16-byte block; limit codes to 2047. rawspeed once read
   out of bounds on widths below 32 (an unsigned `w − 30`), and LibRaw
   once overran its row buffer.
   [37] **[S]**
7. **Tone curve.** Mask each knot to 12 bits, build the table in `u32`,
   reject or flag decreasing knots, and index only with values below the
   table length.
8. **Lossless tiles.** Tiles of 512 by 512, the one size files have; offsets
   and counts arrays of equal length; tile count equal to
   ⌈W/512⌉·⌈H/512⌉; every tile inside the file, and all together no longer
   than it, which bounds what tiles that overlap can cost; **no assumption
   that offsets ascend** (they do not, file 4466 **[F]**); each frame's size,
   components, precision and predictor checked against the tile; output
   clipped to the raster; a per-tile size cap; a table of codes built only
   when the scan names it; a bit reader that ends with the tile instead of
   reading ahead. LibRaw overran the raster in 2024
   and its YCC reader over-read in 2026; rawler slices tile buffers
   unchecked. [18][37] **[S]**
9. **YCbCr M/S.** Subsampling 2×2 or 2×1 only; the SOF3 sampling factors
   consistent with YCbCrSubSampling; tile count as above; even widths.
   LibRaw caps tiles at 1024 and the compressed tile size at 1 GB. [9]
   **[S]**
10. **SR2SubIFD.** u32 offset, length and key; `offset + length` within
    the file (checked add); length at least 4 after rounding down to a
    multiple of 4; a cap; decrypt only bytes present; rebase offsets by a
    checked subtraction; ignore entries pointing outside the block; treat
    decrypted values as plausible-or-ignored. LibRaw decrypted short reads
    until 2024, and indexed its type-size table with a file value
    (OSV-2023-1295). [37] **[P]**
11. **Keystream.** `u32` wrapping arithmetic; ring index masked to 0–127.
12. **SRF.** Bounds-check the byte at MakerNote + 0x8DDC, the key word at
    +4b, SRF1 and the DataKey; next-IFD positions must not precede the
    current one; entry counts 1 to 1000. CVE-2020-35535 (LibRaw
    `parseSonySRF`) and an open rawler fuzzing report (a panic indexing
    offset 200,896 of a 44 KB file) show the class. [37] **[P]**
13. **ARQ.** Require 4 samples, Photometric 32892 or equivalent 4-color
    metadata, and B = 8·W·H by checked arithmetic; 16-shot files exceed
    240 megapixels. LibRaw once decoded ARQ without checking it was
    four-color. [37] **[P]**
14. **IFD roles.** Read NewSubfileType as `u32` and never narrow it
    (CVE-2026-88387); never let a SubIFD count or a special case advance an
    index into a fixed table (CVE-2017-6887); check Photometric and
    BitsPerSample before treating a Compression 7 IFD as raw, because
    IFD2 is a JPEG preview with Compression 7. [37] **[P]**, **[F]**
15. **Test and fuzz.** No lint enforces "never panic" (see
    [ADR008](../../architecture-decisions/adr008-lints-and-panics.md)), so
    truncated strips, crafted cRAW blocks, bad tile tables, a tiny SR2
    block and an SRF header belong in the tests and the fuzz corpus. Almost
    every Sony bug above was found by fuzzing. [37] **[P]**

## Recommendation for raw-files

For raw sensor data: **[I]**

- **Scope.** Decode the uncompressed 16-bit words, the 12-bit packed data,
  cRAW through the 0x7010 curve with no dither, ARW1, and the lossless tiles:
  L as a mosaic, M and S as three planes of YCbCr, with no RGB conversion
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
  Decrypt the SR2SubIFD, where the black level and the white balance of
  nearly every ARW are.
- **Refuse** ARW 6.0 (Compression 32766), SRF and ARQ with a typed
  unsupported error. SRF is the encrypted raw of two bodies from 2003 and
  2004. ARQ is a desktop program's product, of hundreds of megabytes.
- **Dispatch** on Compression, then Photometric and SamplesPerPixel, then
  exact byte counts; never on BitsPerSample; record SonyRawFileType,
  RAWFileType and Quality as cross-checks.
- **Output:** samples at raw dimensions, 0x7038's in lossless tiles
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md));
  the CFA pattern relative to a named origin; black
  and white levels from the file with their provenance (raw IFD, SR2SubIFD
  or fallback) and scale; DefaultCrop and SonyCrop as separate metadata. Development to a linear image builds on this output
  ([ADR010](../../architecture-decisions/adr010-decoding-ends-at-a-linear-image.md)).
- **Corrupt data:** decode what can be decoded and count range violations
  and bad blocks, rather than silently returning different pixels.
- **Tests:** one sample per row of the dispatch table, plus truncated and
  corrupted variants; see [test-data.md](test-data.md).

## Open questions

These are also tracked in [open-questions.md](open-questions.md).

- **SRF2 to SRF6.** Where SRF2 starts and how it is keyed (the byte order
  of SRF2Key, whether the keystream starts at SRF1 or SRF2): re-test on
  file 1351, read RawDataOffset and RawDataLength from SRF2 and compare
  with 862,144 and 16,531,200.
- **F828 CFA.** Decrypt and decode file 1351 and check for four distinct
  channel means in the RGBE (or Y R / B G) arrangement; the DSC-V3's
  pattern and data offset (no sample on raw.pixls.us).
- **The A100's last row.** Why half of row 2607 is out of place, and why one
  column more is stored. A second file would show whether they always are.
- **R1 0x7300 channel order** against its GRBG CFA. The masked columns of
  file 3221 do not settle it.
- **M/S YCbCr.** The luma's black and white levels, and whether rawler's
  doubled black is right.
- **ARW 6.0.** The meaning of the tile-stream header bytes 4–7, a number, and
  12–15 (`3D 00 6E 00`); what each of the stream's five sections holds;
  whether Compressed and Compressed (HQ) differ in more than the quantizer
  choice and, on the A7R VI, the tiles' widths.
- **ColorMatrix 0x7800.** What it maps; compare with Adobe's matrix for
  the ILCE-9.
- **ARQ variants.** A 16-shot ARQ and ARQs from the A7R V, A7CR and A1 II:
  dimensions, Photometric and crop.
- **A100 levels.** Its MRW block holds none. The lowest sample of each
  color of file 2346 is 5 to 12, and its highlights clip at 4075. One file is too few to give
  either as a level ([measured levels](../measured-levels.md)).
- **Implementation conflicts** to settle with samples: the black-level
  channel order, and the M/S RGB conversion.
- **ARW 6.0 and decryption** as legal questions (the curve's provenance,
  a possible LLVC or JPEG XS patent link, and decryption under
  anti-circumvention law, which every open decoder has done for about 20
  years with no known action [38] **[S]**).

## Sources

All retrieved October 2026. Implementation sources are read only; see
[licenses-and-references.md](licenses-and-references.md). Entries marked
"search extract" were read only through search-result snippets.

[1] dcraw 9.28 (rev 1.478), dcraw.c — https://www.dechifro.org/dcraw/dcraw.c ; the text was read from a mirror, https://raw.githubusercontent.com/ncruces/dcraw/master/dcraw.c, not verified against the original (`sony_decrypt`, `sony_load_raw`, `sony_arw_load_raw`, `sony_arw2_load_raw`, `parse_tiff_ifd` Sony cases, `apply_tiff` case 32767, `packed_load_raw`, `unpacked_load_raw`, `identify` Sony branches)
[2] LibRaw, decoders_dcraw.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/decoders_dcraw.cpp (`sony_load_raw`, `sony_arw_load_raw`, `sony_arw2_load_raw`)
[3] LibRaw, tiff.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/metadata/tiff.cpp (raw IFD selection, Sony lossless-JPEG probe, BitsPerSample repair, 0x7000, 0x7010, 0x7200–0x7221, 0x7310, 0x7313, 0x74C7, `apply_tiff` cases 1, 7, 32766, 32767)
[4] LibRaw, identify.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/metadata/identify.cpp (Sony black fallbacks, per-body size tables, F828, V3, A100); normalize_model.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/metadata/normalize_model.cpp (Hasselblad rebadges)
[5] LibRaw, open.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/utils/open.cpp (APS-C trims, ARQ crop, ARW 6.0 levels, packed-data black, YCC white balance, F828 white balance)
[6] LibRaw, sony.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/metadata/sony.cpp (`parseSonySR2`, `sony_decrypt`, 0x2029)
[7] LibRaw, decoders_libraw.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/decoders_libraw.cpp (`sony_arq_load_raw`)
[8] LibRaw, decoders_libraw_dcrdefs.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/decoders_libraw_dcrdefs.cpp (`sony_ljpeg_load_raw`)
[9] LibRaw, sonycc.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/sonycc.cpp (`sony_ycbcr_load_raw`)
[10] LibRaw, sony_arw6.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/sony_arw6.cpp ; PR #824 (merged 2026-07-18) — https://github.com/LibRaw/LibRaw/pull/824
[11] LibRaw, Changelog — https://raw.githubusercontent.com/LibRaw/LibRaw/master/Changelog.txt
[12] rawspeed, ArwDecoder.cpp — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/src/librawspeed/decoders/ArwDecoder.cpp
[13] rawspeed, SonyArw1Decompressor.cpp — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/src/librawspeed/decompressors/SonyArw1Decompressor.cpp
[14] rawspeed, SonyArw2Decompressor.cpp — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/src/librawspeed/decompressors/SonyArw2Decompressor.cpp
[15] rawspeed, LJpegDecoder.cpp — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/src/librawspeed/decompressors/LJpegDecoder.cpp
[16] rawspeed, cameras.xml (Sony entries) — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/data/cameras.xml
[17] rawspeed PR #972 (ARW 6.0, closed unmerged 2026-09-13) — https://github.com/darktable-org/rawspeed/pull/972
[18] rawler (dnglab) — https://github.com/dnglab/dnglab/tree/main/rawler (`src/decoders/arw.rs`, `src/decompressors/arw6/mod.rs`, `src/decompressors/ljpeg/`, `data/cameras/sony/`); issue #263 (A7R V M/S) — https://github.com/dnglab/dnglab/issues/263 ; issue #681 (ARW 6.0) — https://github.com/dnglab/dnglab/issues/681 ; PR #825 — https://github.com/dnglab/dnglab/pull/825
[19] rawloader, arw.rs — https://raw.githubusercontent.com/pedrocr/rawloader/master/src/decoders/arw.rs
[20] rawkit (Graphite) — https://github.com/GraphiteEditor/Graphite/tree/master/libraries/rawkit (`src/lib.rs`, `src/decoder/arw1.rs`, `src/decoder/arw2.rs`, `src/decoder/uncompressed.rs`)
[21] ExifTool, Exif.pm (Compression values; tags 0x7000–0x74C8) — https://raw.githubusercontent.com/exiftool/exiftool/master/lib/Image/ExifTool/Exif.pm
[22] ExifTool, Sony.pm (FileFormat, RAWFileType, SR2Private, SR2SubIFD, SRF, `Decrypt`, `ProcessSRF`) — https://raw.githubusercontent.com/exiftool/exiftool/master/lib/Image/ExifTool/Sony.pm ; tag pages — https://exiftool.org/TagNames/Sony.html
[23] Laurent Clévy, "Description of Sony RAW file formats" v0.55 (GPL-3.0) — https://github.com/lclevy/sony_raw
[24] RawDigger, "Detecting posterization in Sony cRAW/ARW2 files" (2014) — https://www.rawdigger.com/howtouse/sony-craw-arw2-posterization-detection ; Lloyd Chambers, star-trail artifacts (2014, search extract) — https://www.diglloyd.com/blog/2014/20140214_1-SonyA7-artifacts-star-trails.html
[25] Henry Dietz, "Sony ARW2 Compression: Artifacts and Credible Repair", IS&T Electronic Imaging 2016 — https://aggregate.org/DIT/EI2016/ei2016ARW.pdf ; https://doi.org/10.2352/ISSN.2470-1173.2016.2.VIPC-227
[26] Sony support article 00229990, "What shooting settings affect RAW image bit sizes (14 bits to 12bits)?" — https://www.sony.co.uk/electronics/support/articles/00229990 (search extracts only)
[27] Sony Help Guides, "RAW File Type": ILX-LR1 — https://helpguide.sony.net/ilc/2390/v1/en/contents/0404I_raw_file_type.html ; ILCE-1M2 — https://helpguide.sony.net/ilc/2440/v1/en/contents/201h_raw_file_type.html ; ILCE-7M5 — https://helpguide.sony.net/ilc/2540/v1/en/contents/251h_raw_file_type.html ; Sony ANZ, Alpha 1 and Alpha 7S III firmware — https://scene.sonyanz.com/articles-and-resources/sony-announces-new-firmware-for-alpha-1-and-alpha-7s-iii-cameras
[28] darktable issue #19917, "Sony ILCE 7m5" — https://github.com/darktable-org/darktable/issues/19917
[29] discuss.pixls.us, "raw black/white point" — https://discuss.pixls.us/t/raw-black-white-point/39426
[30] abbradar, arw6_decode README (no license file) — https://github.com/abbradar/arw6_decode
[31] SMPTE RDD 34:2015, "LLVC – Low Latency Video Codec for Network Transfer" — https://pub.smpte.org/latest/rdd34/rdd34-2015.pdf
[32] Google Patents, US 2007/0223824 A1 (US 8,023,748 B2) — https://patents.google.com/patent/US20070223824A1/en ; US 8,013,910 B2 — https://patents.google.com/patent/US8013910B2/en
[33] JPEG XS patent pool — https://www.intopix.com/blogs/post/intoPIX-and-Fraunhofer-IIS-team-with-Vectis-to-offer-JPEG-XS-patent-pool-license ; https://jpegxspool.com/
[34] Sony Imaging Edge, "Pixel Shift Multi Shooting" — https://support.d-imaging.sony.co.jp/app/imagingedge/en/instruction/1_2_about_psm.php
[35] A7 V support reports: Adobe community — https://community.adobe.com/questions-563/feature-request-support-for-sony-a7-v-compressed-hq-raw-files-in-lightroom-camera-raw-1551146 ; DxO forum — https://forum.dxo.com/t/sony-a7v-compressed-and-hq-raw-not-supported/54584 (search extracts only)
[36] Jim Kasson, The Last Word, A7R II star eating — https://blog.kasson.com/the-last-word/sony-a7rii-fw-4-0-star-eating/ (search extracts only)
[37] Sony-path security history: NVD, CVE-2017-6887 — https://nvd.nist.gov/vuln/detail/CVE-2017-6887 ; CVE-2020-35535 — https://nvd.nist.gov/vuln/detail/CVE-2020-35535 ; CVE-2026-88387 — https://nvd.nist.gov/vuln/detail/CVE-2026-88387 ; LibRaw commits cc54bb6, 17294b5, 62f0423, 9c9c04b, 17f1683, 4e265f1 — https://github.com/LibRaw/LibRaw/commit/<sha> ; LibRaw issue #792 — https://github.com/LibRaw/LibRaw/issues/792 ; rawspeed commits a3a8b581, fa488def, b9f5b8b1, bbd6d363, 0953acf8 — https://github.com/darktable-org/rawspeed/commit/<sha> ; dnglab issues #569–#575 — https://github.com/dnglab/dnglab/issues/574 ; OSV-2023-1295 — https://github.com/google/oss-fuzz-vulns . Details in [security.md](security.md).
[38] Web searches for Sony legal action, DMCA notices or cease-and-desist
    letters against dcraw, LibRaw or other ARW decoders (October 2026): no hits
[39] raw.pixls.us, Sony catalog and the exiv2 metadata dumps it publishes per file — https://raw.pixls.us/
[40] raw.pixls.us sample files (all CC0), checked October 2026. The same list
    is in [test-data.md](test-data.md#files-checked).
[41] The twelve ILCE-7RM6 files of dnglab's RawDB (all CC0), checked 30
    December 2026. Eight are compressed. They are listed in
    [test-data.md](test-data.md#the-ilce-7rm6-files-of-rawdb).

The files of [40]:

| File | Body | Mode (catalog) | SHA-256 | URL |
|---|---|---|---|---|
| 964 | Sony SLT-A55 | 12bit 12bit compressed (3:2) | `f861454a49abe0345ff69887874d00617cdf0b96af96d605051e68deda424a08` | https://raw.pixls.us/getfile.php/964/nice/Sony%20-%20SLT-A55%20-%2012bit%2012bit%20compressed%20(3:2).ARW |
| 1310 | Sony ILCE-7RM2 | 12bit 12bit compressed (3:2) | `a606ebf1dcc6704f03f2966326c60a87dd6bdb3704464b3897c10349a10d3a19` | https://raw.pixls.us/getfile.php/1310/nice/Sony%20-%20ILCE-7RM2%20-%2012bit%2012bit%20compressed%20(3:2).ARW |
| 1311 | Sony ILCE-7RM2 | 12bit 12bit uncompressed (3:2) | `71e0888396ef52c7e6a990b4e72ebb4d8413a1fc1c35bada449870539cef6e39` | https://raw.pixls.us/getfile.php/1311/nice/Sony%20-%20ILCE-7RM2%20-%2012bit%2012bit%20uncompressed%20(3:2).ARW |
| 1351 | Sony DSC-F828 | 4:3 | `07739f94bcab0c7e198d418ac65172d0dce04bb84a7683ecffd0bfe4b32f6d79` | https://raw.pixls.us/getfile.php/1351/nice/Sony%20-%20DSC-F828%20-%204:3.SRF |
| 1457 | Sony NEX-5 | 12bit 12bit compressed (3:2) | `3b085569ac1fec37a1289ed5ea517497692a3ea14cea41953dd6e878abf230a3` | https://raw.pixls.us/getfile.php/1457/nice/Sony%20-%20NEX-5%20-%2012bit%2012bit%20compressed%20(3:2).ARW |
| 1541 | Sony ILCE-9 | 14bit 14bit compressed (3:2) | `598bbc828c279528f504c51a10418521b17a90a25b198368f65e19cfda9e3711` | https://raw.pixls.us/getfile.php/1541/nice/Sony%20-%20ILCE-9%20-%2014bit%2014bit%20compressed%20(3:2).ARW |
| 1542 | Sony ILCE-9 | 14bit 14bit uncompressed (3:2) | `22c2158c9796386dba28d7cf040a1ca70f4ec2c927ec50771b78bfb523e21c29` | https://raw.pixls.us/getfile.php/1542/nice/Sony%20-%20ILCE-9%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW |
| 1582 | Sony ILCE-7S | 14bit 14bit compressed (3:2), APS-C crop | `a35ebb2fbec929daa5beb20d1ce5c15a8aac7b1a7a231455387f3df8a7442e07` | https://raw.pixls.us/getfile.php/1582/nice/Sony%20-%20ILCE-7S%20-%2014bit%2014bit%20compressed%20(3:2).ARW |
| 2271 | Sony DSLR-A200 | 12bit 12bit compressed (3:2) | `04eacd403d92e0c90da9d91b87615af8eda1afc963350d3ab774557c36763eef` | https://raw.pixls.us/getfile.php/2271/nice/Sony%20-%20DSLR-A200%20-%2012bit%2012bit%20compressed%20(3:2).ARW |
| 2346 | Sony DSLR-A100 | compressed (3:2) | `4df7981ac4baec9648b4f106751ea4b09a6e27bc70a15f8ef09bec051fec362d` | https://raw.pixls.us/getfile.php/2346/nice/Sony%20-%20DSLR-A100%20-%20compressed%20(3:2).ARW |
| 2521 | Sony DSLR-A700 | 8bit 8bit compressed (3:2) | `3159e28892bf0771d01525cd4b6190f9c15bbb19fa2fab6d2515ced0594e8f40` | https://raw.pixls.us/getfile.php/2521/nice/Sony%20-%20DSLR-A700%20-%208bit%208bit%20compressed%20(3:2).ARW |
| 3012 | Sony DSC-RX100M6 | 12bit 12bit compressed (1:1) | `53c5abad853f17d2c46d9f96f8ff4e0af0ea095193fecf61222a8bf9d8beb00b` | https://raw.pixls.us/getfile.php/3012/nice/Sony%20-%20DSC-RX100M6%20-%2012bit%2012bit%20compressed%20(1:1).arw |
| 3015 | Sony DSC-RX100M6 | 12bit 12bit compressed (16:9) | `fe9e4df604fefbcc0ed78fb4a1d9a58dbaa1f4011e3d119b3ee32fc583d43907` | https://raw.pixls.us/getfile.php/3015/nice/Sony%20-%20DSC-RX100M6%20-%2012bit%2012bit%20compressed%20(16:9).arw |
| 3221 | Sony DSC-R1 | 14bit 14bit uncompressed (3:2) | `921c5f2513dd1671a9089e73fc778fc3573bc4cb70a3a555d0414661d0e62274` | https://raw.pixls.us/getfile.php/3221/nice/Sony%20-%20DSC-R1%20-%2014bit%2014bit%20uncompressed%20(3:2).SR2 |
| 3251 | Sony ILCE-7RM3 | 14bit 14bit uncompressed (3:2), pixel-shift frame | `eaedff10f11b7bdd7908db40d8e1f541bd29a89369b897f181b87c29d549f0a4` | https://raw.pixls.us/getfile.php/3251/nice/Sony%20-%20ILCE-7RM3%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW |
| 3255 | Sony ILCE-7RM3 | 14bit 14bit uncompressed (3:2), ARQ | `67af1f9f4cff82bd182f3fc48e95d39ae7d8352595e3c72f3386c9dee114f27d` | https://raw.pixls.us/getfile.php/3255/nice/Sony%20-%20ILCE-7RM3%20-%2014bit%2014bit%20uncompressed%20(3:2).ARQ |
| 3751 | Sony SLT-A99 | 12bit 12bit compressed (3:2) | `bc033b8b0df5b1ef603ead4b57f979b8a0a46e7a52d8b46ac6dfa22f86c243f8` | https://raw.pixls.us/getfile.php/3751/nice/Sony%20-%20SLT-A99%20-%2012bit%2012bit%20compressed%20(3:2).ARW |
| 4051 | HASSELBLAD Lunar | 12bit (3:2) | `029b1283a3d1226e08fc1eb3b81874347f5c128e437f78f853436fd6ba15873b` | https://raw.pixls.us/getfile.php/4051/nice/HASSELBLAD%20-%20Lunar%20-%2012bit%20(3:2).ARW |
| 4466 | Sony ILCE-1 | 14bit (4:3), lossless | `4012536ee0f938d8c5c5e932bb7953a03134abbd9f3f4c664cb2526c1903d492` | https://raw.pixls.us/getfile.php/4466/nice/Sony%20-%20ILCE-1%20-%2014bit%20(4:3).ARW |
| 5418 | Sony ILCE-7SM3 | 14bit 14bit compressed (3:2) | `17e35d98d448b44164ecf414f980e9248b5829233e83a1adbee396b6c1a1a0c6` | https://raw.pixls.us/getfile.php/5418/nice/Sony%20-%20ILCE-7SM3%20-%2014bit%2014bit%20compressed%20(3:2).ARW |
| 5811 | Sony DSC-RX100 | 12bit 12bit compressed (3:2) | `579a485b5126a25cbd55cbd5dadfa7d09cf021c99cc7d4869f9e56e3f759390b` | https://raw.pixls.us/getfile.php/5811/nice/Sony%20-%20DSC-RX100%20-%2012bit%2012bit%20compressed%20(3:2).ARW |
| 5858 | Sony DSLR-A900 | 12bit 12bit compressed (3:2) | `ac7c1532df77c321e8010aa1be60c1b9f245b1ac0db6f38fe617a73aae81af50` | https://raw.pixls.us/getfile.php/5858/nice/Sony%20-%20DSLR-A900%20-%2012bit%2012bit%20compressed%20(3:2).ARW |
| 6736 | Sony ILCE-6700 | 14bit (4:3), lossless | `dc3e2ed22f46fcef778553767e0703bc37cfb043f107afe2d7e6e4dbca34200a` | https://raw.pixls.us/getfile.php/6736/nice/Sony%20-%20ILCE-6700%20-%2014bit%20(4:3).ARW |
| 6929 | Sony ILCE-7M4 | 14bit (4:3), lossless L | `851b43c2116c4139104a5036f83ac3b6a148789b2142214dd7192c13972b25b6` | https://raw.pixls.us/getfile.php/6929/nice/Sony%20-%20ILCE-7M4%20-%2014bit%20(4:3).ARW |
| 6930 | Sony ILCE-7M4 | 4:3, lossless M | `d453005714327addd75bcb99c1c6223173dc92f2a59542d82e6761ef0e0e7571` | https://raw.pixls.us/getfile.php/6930/nice/Sony%20-%20ILCE-7M4%20-%204:3.ARW |
| 6931 | Sony ILCE-7M4 | 4:3, lossless S | `cbbd0930c7d8706dff84c68a2004454266e6fd0d8354f5f76a106b5d776e0223` | https://raw.pixls.us/getfile.php/6931/nice/Sony%20-%20ILCE-7M4%20-%204:3.ARW |
| 6933 | Sony ILCE-7M4 | 14bit 14bit uncompressed (3:2), APS-C | `bc0089c821a3711ebbeec3844cde5e5c247ac7cf9ca8ad9ae03a977b232216b2` | https://raw.pixls.us/getfile.php/6933/nice/Sony%20-%20ILCE-7M4%20-%2014bit%2014bit%20uncompressed%20(3:2).ARW |
| 6936 | Sony ILCE-7M4 | 14bit (3:2), APS-C compressed | `639a6d4db881f1359e3ea7e1137b314e59417d24e6d4d862b7202111a2c823b2` | https://raw.pixls.us/getfile.php/6936/nice/Sony%20-%20ILCE-7M4%20-%2014bit%20(3:2).ARW |
| 7361 | Sony ILCE-9M3 | 14bit (3:2), compressed | `81b0b140f34356964fdb4adf5e202eb01d5e5e5a1b61b861954a183fc30d4bf0` | https://raw.pixls.us/getfile.php/7361/nice/Sony%20-%20ILCE-9M3%20-%2014bit%20(3:2).ARW |
| 7364 | Sony ILCE-9M3 | 3:2, lossless S | `3d9da593a027bdbf31589eb950b04be7ce3f3dc6105ca339c5b7702ffa7fefdd` | https://raw.pixls.us/getfile.php/7364/nice/Sony%20-%20ILCE-9M3%20-%203:2.ARW |
| 7835 | Sony ILCE-1M2 | 14bit Lossy (3:2), APS-C | `050c924e5f78afd8479aa442f17b8650e0a5ebfa5757e57368cb0dc865ca2417` | https://raw.pixls.us/getfile.php/7835/nice/Sony%20-%20ILCE-1M2%20-%2014bit%20Lossy%20(3:2).ARW |
| 8846 | Sony ILCE-7M5 | 14bit (3:2), FF compressed HQ | `4e3a99cbcf2a348decaf3ca68c5de22b7a05eaa590f4e9184735c1f9c45213a7` | https://raw.pixls.us/getfile.php/8846/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW |
| 8847 | Sony ILCE-7M5 | 14bit (3:2), FF compressed | `46d73475dfd8f96fd7e2f4d4a721a36cbbaba3d6ea95a4851809cd9d252b2a80` | https://raw.pixls.us/getfile.php/8847/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW |
| 8848 | Sony ILCE-7M5 | 14bit (4:3), APS-C lossless | `51ad709cba01a5f05e3c723b779f6b5fda8fa7b378494dbb40b4d3d3aa5494a4` | https://raw.pixls.us/getfile.php/8848/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(4:3).ARW |
| 8849 | Sony ILCE-7M5 | 14bit (3:2), APS-C compressed HQ | `c16cae99d26a2f8ad183d31a23823310a994aa058d55cfe56e4f82ba56865f57` | https://raw.pixls.us/getfile.php/8849/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW |
| 8850 | Sony ILCE-7M5 | 14bit (3:2), APS-C compressed | `8315af2a9889709f4c836dbaadc23d226847e5a0630fda212a9f896d5fe0569f` | https://raw.pixls.us/getfile.php/8850/nice/Sony%20-%20ILCE-7M5%20-%2014bit%20(3:2).ARW |
