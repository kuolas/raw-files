# NEF raw sensor data

How a Nikon NEF stores its sensor data: where the strip is, the compressed
(Huffman plus curve) scheme used by most bodies, the packed and unpacked
layouts, the small and reduced-size raws, and the HE/HE\* codec that raw-files
cannot decode. It ends with the checks a decoder of untrusted input needs and
a recommendation for decoding the raw sensor data.

Back to [the NEF overview](README.md).

## How to read this page

Nikon publishes no NEF specification. Everything below comes from the
source code of existing decoders, from ExifTool's tag documentation, from
community write-ups, and from Nikon's camera manuals.

Claims carry the confidence tags of the NEF notes
([README](README.md#confidence-tags)). Files are cited as "file 5146",
the id of the file in the public raw.pixls.us collection. The URLs and
SHA-256 hashes of the files of the CI set are in
[test-data.md](test-data.md#21-the-ci-set); any other id is in the
collection's own catalog.

Numbers in square brackets such as [3] refer to [Sources](#sources).

**Offsets, formulas and constants taken from implementation source code must
be checked against that source and against sample files before they are
hard-coded.** Only the facts tagged **[F]** have been checked against real
files.

**What was counted.** On 22 December 2026 I read the 277 NEF and 12 NRW
files of the raw.pixls.us collection. The script is my own, kept outside
the repository. It read each file's raw IFD, the first four bytes
of its raw data, and the MakerNote's compression, size and black level
tags. "The 289 files" below are these. A count of my own files says so.

**What was decoded.** Six kinds of layout were, of 259 of the 289 files:

- the [14-bit samples in 16-bit words](#14-bit-samples-in-16-bit-words)
  of 16 files;
- the [packed samples](#packed-samples) of 12 and 14 bits of 33;
- the [Huffman scheme](#the-huffman-scheme) of 192;
- the [compact cameras' layouts](#the-compact-cameras-layouts) of 12;
- the [two fields](#two-fields) of the first compact cameras' four;
- the [small raw](#small-nef-snef) of two.

I compared every sample of all but the last with what LibRaw 0.22.3's
`unprocessed_raw` writes for the same file, run by hand as a program. LibRaw does
not write YCbCr as stored, so I compared the small raws with a script of my own,
written from this page apart from raw-files. All are equal. The compact cameras'
files were read by such a script too. For every other layout, a fact about the
samples themselves still rests on the sources.

**License hygiene.** The decoders read for this page are under dcraw's own
license, LGPL-2.1 or CDDL-1.0 (LibRaw), and LGPL-2.1 (rawspeed, rawler,
rawloader) [43]; see [licenses-and-references.md](licenses-and-references.md).
None of their code may be copied or transliterated into raw-files. This page
states what the files hold and what each value means, in prose, tables and
formulas. It gives no pseudocode and does not describe how a program is
written; a program's behavior appears only where readers are compared. It
reproduces no curve data. What each code of the six Huffman tables means is a
fact of the format
([ADR027](../../architecture-decisions/adr027-nef-huffman-lists-as-format-facts.md)).
I read dcraw 9.28's source code for it, wrote it down in a form of these
notes' own, and checked it on files. None of dcraw's code is here or in
raw-files.

## Where the raw data lives

- **The raw IFD.** A NEF is a TIFF file
  ([container-and-previews.md](container-and-previews.md)). The raw image is
  in the IFD whose PhotometricInterpretation is 32803 (CFA) or that carries
  a CFAPattern tag; it is usually a SubIFD of IFD0. [11][14] **[S]** rawspeed
  and rawler look for the CFAPattern tag, and rawler also accepts the
  full-resolution subfile when none carries it. [11][14] **[S]** On the Z 9
  it is SubIFD1, the second of six SubIFDs: NewSubfileType 0,
  Compression 34713, PhotometricInterpretation 32803, 8280 × 5520,
  BitsPerSample 14, SamplesPerPixel 1 (files 5146 to 5148). **[F]**
  - The raw IFD is SubIFD1 on 280 of the 289 files. It is SubIFD0 on
    seven, of the D1, D1H, D1X, D2H and D100. **[F]**
  - Some files have two CFA IFDs, so the tags above do not single one out
    (see [Files with two CFA IFDs](#files-with-two-cfa-ifds)). **[F]**
  - The other two are [scanner files](#scanner-files), which have no CFA
    IFD. **[F]**
- **The strip.** StripOffsets and StripByteCounts of that IFD give the data.
  - 262 of the 289 files hold one strip, every Huffman and HE file among
    them. **[F]**
  - rawler notes that the D500 writes several [14] **[S]**, but each of
    its eight files holds one. **[F]**
  - The other 27 are uncompressed files of 19 big-endian DSLRs, and hold
    67 to 1,231 strips (see [Many strips](#many-strips)). **[F]**
  - The Z 9 writes one strip, of
    49,679,511 bytes for lossless (file 5146), 28,565,504 for HE\*
    (file 5147) and 17,139,200 for HE (file 5148). **[F]**
- **TIFF Compression (0x0103)** of the raw IFD takes three values. The 289
  files hold two: 34713 on 243 and 1 on 46. **[F]** [1][14][17]
  - **34713**, Nikon compressed: the Huffman scheme below, although some
    packed layouts carry this value too (see
    [Telling the layouts apart](#telling-the-layouts-apart)). **[S]** The
    Z 9 writes it for lossless, HE and HE\* alike (files 5146 to 5148), so
    the value does not tell HE from lossless. **[F]**
  - **1**, uncompressed. **[S]**
  - **32769**, a packed layout with one pad byte after every ten pixels:
    dcraw handles the value that way, generically and without naming a
    camera. [1] **[S]** None of the 289 files holds it. **[F]**
- **The compression parameters** are in MakerNote tag **0x0096**
  (NEFLinearizationTable in ExifTool) [15]. In one public file, the
  compressed D1X's 1785, they are in **0x008C**, and there is no 0x0096.
  **[F]**
  When a file has both, dcraw and LibRaw use the one that comes later in
  the MakerNote, and rawspeed and rawler use 0x0096. [1][6][11][14]
  **[S]** The two rules pick the same tag on every file: 191 hold both,
  and 0x0096 comes later in each. **[F]** Which files hold which is under
  [The 0x008C block](#the-0x008c-block). Offsets inside the MakerNote are
  relative to its embedded TIFF header, not to the file
  ([makernote-and-metadata.md](makernote-and-metadata.md)). On the Z 9,
  0x0096 is present in the lossless file 5146 only; the HE and HE\* files
  5147 and 5148 carry 0x008C and not 0x0096, and all three carry 0x0051,
  whose byte 10 reads 3, 14 and 13 on them, lossless, HE\* and HE
  ([makernote-and-metadata.md](makernote-and-metadata.md#2-key-tags)).
  **[F]**
- **Byte order.** The 16-bit values in 0x0096 are in the MakerNote's byte
  order, which can differ from the file's. [2][10] **[S]** The two are
  the same in each of the 289 files, and in each of 3,344 NEF files of
  mine. **[F]** Older NEFs are
  big-endian; Nikon began writing little-endian MakerNotes with the D7100
  and D5200 (2013), and files re-saved by Nikon's software can keep some
  big-endian structures. [30] **[S]** The Z 9 is little-endian (`II`) in
  the file and in the MakerNote (files 5146 to 5148). So is every other Z
  body, the Z 6 and Z 7 among them. **[F]** rawler
  rejects a file whose TIFF and MakerNote byte orders differ [14] **[S]**;
  LibRaw has a fix for NEFs damaged by Nikon Transfer [9] **[P]**.

### Files with two CFA IFDs

19 of the 289 files have a second IFD of PhotometricInterpretation 32803
with a CFAPattern: **[F]**

| Body | The raw image | The other CFA IFD |
|---|---|---|
| Coolpix E5700 (4456) | SubIFD1, 2576 × 1924 | SubIFD0, 656 × 484 |
| Z 6, eight files | SubIFD1, NewSubfileType 0 | SubIFD4, 1520 × 1010; 0 × 0 on the medium and small raws |
| Z 7, eight files | SubIFD1, NewSubfileType 0 | SubIFD4, 2072 × 1380; 0 × 0 on the medium and small raws |
| Z 50 (3647, 3648) | SubIFD1, NewSubfileType 0 | SubIFD4, 1400 × 932 |

- **On the Z bodies** the other IFD says NewSubfileType 1, so that tag
  tells the two apart. **[F]**
- **On the E5700** both say NewSubfileType 0. Their sizes and their places
  tell them apart. **[F]** The small one is a copy of the same scene. **[F]**
- On all 287 files with a CFA IFD, the raw image is the largest of those
  that say NewSubfileType 0. **[F]**
- raw-files passes over an IFD that says 1, so that the small copy never
  stands in for raw data whose own IFD is damaged. In an E5700's file it takes
  raw data from SubIFD1 alone, for the same reason.

## NEFCompression

MakerNote tag 0x0093 (NEFCompression) names the encoding. On some Z bodies
0x0093 is absent and the same value is an int16u at byte 10 of tag 0x0051;
ExifTool, LibRaw and rawler all read it there. [6][14][15][16] **[S]** No
file holds both tags, and the Z bodies are split between them. So the
compression of a Z body has to be looked for in both: **[F]**

- **0x0051**: the Z 6, Z 7, Z 8, Z 9, Z 50, Z f, Z50II, Z5II and Z6III.
- **0x0093**: the Z 5, Z 6II, Z 7II, Z 30 and Z fc.

Byte 10 of 0x0051 reads 3 on the lossless file 5146, 14 on the HE\* file
5147 and 13 on the HE file 5148, as a u16 in the MakerNote's order
**[F]**. The sources disagree on the byte order: LibRaw reads the field in
the MakerNote's byte order, and only rawler forces little-endian. **[S]**
All 59 files that hold 0x0051 are little-endian, so they do not tell the
two apart. **[F]**

The bodies in the table are those of the 289 files. How many files hold
each value, and in which tag, is in
[makernote-and-metadata.md](makernote-and-metadata.md#87-camera-settings).

| Value | Name (ExifTool) | Layout | Bodies seen | Conf. |
|---|---|---|---|---|
| 1 | Lossy (type 1) | Huffman, full stored curve | D1X, D2H, D2X, D2Xs, D40, D40X, D50, D60, D70, D70s, D80, D200, D3000; also D100 [22] **[S]** | **[S]** layout, **[F]** bodies |
| 2 | Uncompressed | 12-bit packed with pad bytes | D100, whose Compression says 34713 | **[F]** |
| 3 | Lossless | Huffman, lossless tables, identity curve | 38 bodies, the D3, the D300 and all 14 Z bodies among them | **[S]** layout, **[F]** bodies |
| 4 | Lossy (type 2) | Huffman, sparse curve, optional split | 51 bodies: DSLRs from the D3 and D300 on, the Coolpix A, the Nikon 1 bodies, and the Z 5, Z 6, Z 6II, Z 7 and Z 7II | **[S]** layout, **[F]** bodies |
| 5 | Striped packed 12 bits | not known | none | **[S]** label |
| 6 | Uncompressed (reduced to 12 bit) | 12-bit packed in one strip | D4S, D6, D500, D810, D850, Z 6, Z 6II, Z 7, Z 7II, Z fc | **[F]** |
| 7 | Unpacked 12 bits (padded to 16) | 16-bit words | Coolpix P330, P7700, P7800 | **[F]** size and bodies |
| 8 | Small | sNEF YCbCr, 3 bytes per pixel | D4S, D810 | **[F]** size and bodies |
| 9 | Packed 12 bits (2 pixels in 3 bytes) | 12-bit packed | Coolpix P340 | **[F]** size and body |
| 10 | Packed 14 bits (4 pixels in 7 bytes) | 14-bit packed, rows padded | D6, Z 6, Z 6II, Z 7, Z 7II, Z fc | **[F]** |
| 13 | High Efficiency | JPEG XS based | Z 8, Z 9, Z f, Z50II, Z5II, Z6III | **[S]** codec, **[F]** bodies |
| 14 | High Efficiency\* | JPEG XS based | the same six | **[S]** codec, **[F]** bodies |

- **No value at all.** 46 files hold neither tag, exactly the 46 of TIFF
  Compression 1. They are: **[F]**
  - 27 files of big-endian DSLRs, in many strips;
  - five of little-endian DSLRs, in 16-bit words;
  - 12 of Coolpix bodies;
  - the two scanner files.
- **Undefined values.** 0, 11 and 12 are not defined [15] **[S]**, and no
  file holds one **[F]**.
- **Values 5 to 9.** ExifTool credits them to Iliah Borg and names no
  camera for 5 or 6. [16] **[S]** LibRaw treats 7 and 9 as a sign of a
  fixed-lens body [6] **[S]**, and only Coolpix files hold them **[F]**.

The ExifTool names are also listed in
[makernote-and-metadata.md](makernote-and-metadata.md#3-nefcompression-and-bit-depth).

**No surveyed reader chooses the layout by NEFCompression**, except that
rawler refuses the HE values 13 and 14. They go by TIFF Compression, the
strip's size and the 0x0096 header (see
[Telling the layouts apart](#telling-the-layouts-apart)). [4][11][14]
**[S]** rawler's source says that firmware bugs make the compression flags
of some files unreliable. [14] **[S]** Use the value as a cross-check.

## Telling the layouts apart

Let W and H be the raw IFD's width and height, and B the strip's byte
count. No tag names the layout: TIFF Compression 34713 covers the
Huffman data and some packed layouts, and NEFCompression is only a
cross-check (see [NEFCompression](#nefcompression)). The strip's first
bytes and its size tell the layouts apart: [1][3][4][5][11] **[S]**

| Strip | Layout | Files **[F]** |
|---|---|---|
| starts with `FF 10 FF 50` | HE/HE\* (JPEG XS); see [HE and HE\*](#he-and-he) | 28, of six bodies |
| B = ⌈W/10⌉ · 16 · H | 12-bit packed with a pad byte after every 10 pixels | 1: D100 (2996) |
| 2B = 3 · W · H | 12-bit data at 1.5 bytes per pixel, of more than one layout (below) | 32: 16 in one strip, 16 in many |
| B = ceil16(⌈3W/2⌉) · H, where ⌈3W/2⌉ is not a multiple of 16 | 12-bit packed, rows padded to 16 bytes | 3: D6 (4724), Z 6 (3583), Z 6II (4165) |
| B = 3 · W · H | sNEF, 3 bytes per pixel | 2: D4S (2227), D810 (2036); also a [scanner file](#scanner-files) |
| B = 2 · W · H | one sample per 16-bit word | 20: 9 in one strip, 11 in many |
| B = ceil16(⌈14W/8⌉) · H | 14-bit packed, rows padded to 16 bytes | 6: D6 (4717), Z 6 (3580), Z 6II (4162), Z 7 (2788), Z 7II (4217), Z fc (8566) |
| B = 3 · ceil16(⌈14W/8⌉) · H | three 14-bit packed frames of a pixel-shift merge (Z bodies and the D6) | none |
| none of these sizes, Compression 34713 | Huffman | 192, of 75 bodies |

where ceil16(x) rounds x up to a multiple of 16. For a file in many
strips, B is the sum of their byte counts.

Four files of Compression 1 fit no row: **[F]**

- **Coolpix P6000, P7000 and P7100** (files 651, 598 and 585): 2,544,
  3,248 and 448 bytes more than 1.5 · W · H. That is 1.5 · W · H rounded up to
  a multiple of 4,096 ([below](#the-compact-cameras-layouts)).
- **One scanner file**, of 6 bytes per pixel (file 4269).

Notes on the rows:

- **1.5 bytes per pixel is not one layout.** Packed data in two orders,
  32-bit words and interlaced fields all have that size (see
  [Uncompressed and packed layouts](#uncompressed-and-packed-layouts)).
  Eight little-endian Coolpix files of Compression 1 have it, with no
  NEFCompression to help: **[F]**
  - the E5400 (212), E5700 (4456), E8400 (2082) and E8800 (2769) have
    [two fields](#two-fields);
  - the B700 (1621), P950 (3806), P1000 (3381) and P1100 (7689) have 32-bit
    words.
- **The D100's padded layout is tagged as compressed**: TIFF Compression
  34713 over packed data. [1][11] **[S]** See
  [Per-body quirks](#per-body-quirks).
- **Uncompressed rows may carry padding** of up to 15 bytes, so that a
  row's bytes exceed W · BitsPerSample / 8 by less than 16. [11] **[S]**
- **The order of the bits in packed data** follows from no tag alone. It is
  little-endian on the 16 files of DSLRs and Z bodies that are
  little-endian and say Compression 34713. It is big-endian on the 16 that
  are big-endian and say 1, and on the D100's, which is big-endian and says
  34713. **[F]** The files do not show which of the two it follows, so
  raw-files asks for both.
- **The Model tells the P340 apart.** Its file (619) has the byte order,
  the Compression, the BitsPerSample and the size rule of the D850's, and
  packs its samples big-endian. **[F]** So raw-files reads packed samples as a
  DSLR's only where the Model starts with "NIKON ", in capitals and with its
  blank. Those of all 270 files of DSLRs, Z bodies and Nikon 1 bodies do. The
  Model of the 12 NRW files starts with "COOLPIX ".
  **[F]** NEFCompression tells them apart too, 9 against 6. But it is in
  the MakerNote, and a damaged MakerNote would then cost the samples.
- **A small raw is asked for the same facts**: little-endian, Compression
  34713, and such a Model. Both files have them. **[F]**
- **One sample per 16-bit word**, under Compression 34713, is read
  big-endian by dcraw. [1] **[S]** The three files that have it are so. **[F]**
- **The pixel-shift row** is LibRaw's reading alone: it reads a strip
  three times the 14-bit packed size as three frames of a pixel-shift
  merge. [5] **[S]**

**What the files confirm.** The first row holds on all 28 files whose
NEFCompression is 13 or 14, and on no other. All 28 carry TIFF
Compression 34713, as the Huffman files do. The sizes of the other rows
are the files' own, where the table names files. **[F]** How the samples
lie inside a layout is confirmed for 16-bit words, for the packed samples
of DSLRs and Z bodies, for Huffman data, for the small raw and for the 16
files of compact cameras.
For the others it comes from other programs' source, and waits for a
decoded sample before it is coded (see
[open-questions.md](open-questions.md#2-facts-to-establish-from-sample-files)).

### Disagreements

- **Sizes that fit two layouts.** The formulas can coincide for some W
  and H. **[I]** On such a file dcraw and LibRaw read the D100 pad
  layout, and rawspeed reads uncompressed data. [1][4][11] **[S]** No file
  fits two rows of the table. **[F]**
- **HE files.** LibRaw looks for the JPEG XS markers only on four models
  and only in a raw IFD of one strip, and reads other HE files as Huffman
  data. [4][31] **[S]** See [HE and HE\*](#he-and-he).
- **Several strips.** rawler reads them as one block, LibRaw reads each
  from its own offset, and rawspeed accepts only one for Huffman data.
  [3][11][14] **[S]**

Recommendation: compute every candidate with checked arithmetic. If more
than one matches, prefer the one consistent with NEFCompression and record
the ambiguity. Look for the HE markers on every file, before anything
else. **[I]**

## The Huffman scheme

### Overview

Compressed NEF is a per-pixel DPCM over the CFA: each sample is predicted
from an earlier sample of the same color, the difference is coded with a
fixed Huffman alphabet of JPEG-style magnitude categories, and the decoded
value goes through a one-dimensional lookup, the curve. [1][2][10] **[F]**

"Lossy" Nikon compression *is* the curve: the camera first quantizes the
ADC values to fewer levels, then codes the quantized indices losslessly.
[19] **[S]** "Lossless" uses an identity curve. **[F]**

**The Huffman tables are not stored in the file.** Every decoder hard-codes
the same six tables; only the predictor seeds and the curve come from
0x0096. [1][2][10] **[S]** Some community descriptions say otherwise; they
are wrong on this point.

### How it was checked

All 192 public Huffman files decode by the rules of this section. Four
checks say so. The last two rest on no reader's tables: **[F]**

- **Against LibRaw's output.** Every sample is equal on 177 files. The
  other 15 differ where [LibRaw's output](#where-libraws-output-differs)
  is not the file's.
- **The end of the data.** The codes of 168 files end in the last byte of
  the strip. Those of 21 end before it. Those of
  [three](#strips-cut-short) would end two or three bytes after it.
- **A changed meaning.** I gave each code in use the category or the shift
  next to its own, 310 changes in all. Then I decoded a file that uses the
  code much. Each change put samples out of range, or made the rows less
  like the rows two above them.
- **The same scene, not compressed.** Four bodies have a lossless, a lossy
  and an uncompressed file of one scene, at 12 and at 14 bits: the D300 (924
  to 929), D700 (2249 to 2256), D800 (750 to 759) and D810 (2029 to 2035).
  The means of blocks of 64 × 64 pixels agree, with a correlation of 0.984
  or more.

### The six tables

Codes are canonical, assigned in JPEG DHT order from the number of codes of
each length. [10] **[F]** The counts below are for code lengths 1 to 16.
They were checked against dcraw 9.28 and match in LibRaw and rawspeed.
[1][2][10] **[S]**

| Table | Use | Codes of length 1–16 | Codes | Longest |
|---|---|---|---|---|
| 0 | 12-bit lossy | 0,1,5,1,1,1,1,1,1,2,0,0,0,0,0,0 | 14 | 10 |
| 1 | 12-bit lossy, after split | 0,1,5,1,1,1,1,1,1,2,0,0,0,0,0,0 | 14 | 10 |
| 2 | 12-bit lossless | 0,1,4,2,3,1,2,0,0,0,0,0,0,0,0,0 | 13 | 7 |
| 3 | 14-bit lossy | 0,1,4,3,1,1,1,1,1,2,0,0,0,0,0,0 | 15 | 10 |
| 4 | 14-bit lossy, after split | 0,1,5,1,1,1,1,1,1,1,2,0,0,0,0,0 | 15 | 11 |
| 5 | 14-bit lossless | 0,1,4,2,2,3,1,2,0,0,0,0,0,0,0,0 | 15 | 8 |

The last two columns follow from the counts. **[I]** No code is longer than
11 bits. Tables 0 and 1 share their counts, and not what their codes mean.

### What each code means

A code gives a category, and in tables 1 and 4 a shift, both explained under
[The difference after each code](#the-difference-after-each-code). The
tables below give the code of each category, and the shift where it is not
zero. I read these facts in dcraw's source code. [1] Beside each code is
the number of public files that use it. Those codes are confirmed. **[F]**

At 12 bits, of 67 lossy files, 41 lossless ones and five with a split row:

| Category | Table 0, lossy | Files | Table 2, lossless | Files | Table 1, after split | Files |
|---|---|---|---|---|---|---|
| 0 | `11110` | 67 | `11110` | 41 | `11111110` | 5 |
| 1 | `1110` | 67 | `11100` | 41 | `1111110` | 5 |
| 2 | `101` | 67 | `1100` | 41 | `111110` | 5 |
| 3 | `011` | 67 | `100` | 41 | `11110` | 5 |
| 4 | `010` | 67 | `010` | 41 | `1110` | 5 |
| 5 | `00` | 67 | `00` | 41 | `110` | 5 |
| 6 | `100` | 67 | `011` | 41 | `101`, shift 1 | 5 |
| 7 | `110` | 67 | `101` | 41 | `100`, shift 2 | 5 |
| 8 | `111110` | 65 | `1101` | 41 | `011`, shift 3 | 5 |
| 9 | `1111110` | 53 | `11101` | 39 | `00`, shift 3 | 5 |
| 10 | `111111110` | 20 | `111110` | 32 | `010`, shift 5 | 2 |
| 11 | not confirmed | 0 | `1111110` | 28 | not confirmed | 0 |
| 12 | not confirmed | 0 | `1111111` | 24 | not confirmed | 0 |

At 14 bits, of 37 lossy files, 47 lossless ones and six with a split row:

| Category | Table 3, lossy | Files | Table 5, lossless | Files | Table 4, after split | Files |
|---|---|---|---|---|---|---|
| 0 | `111110` | 37 | `111110` | 47 | `1111111110` | 6 |
| 1 | `11110` | 37 | `1111110` | 47 | `111111110` | 6 |
| 2 | `1110` | 37 | `111101` | 47 | `11111110` | 6 |
| 3 | `1100` | 37 | `11100` | 47 | `1111110` | 6 |
| 4 | `011` | 37 | `1100` | 47 | `111110` | 6 |
| 5 | `00` | 37 | `100` | 47 | `11110` | 6 |
| 6 | `010` | 37 | `010` | 47 | `1110` | 6 |
| 7 | `100` | 37 | `00` | 47 | `110` | 6 |
| 8 | `101` | 37 | `011` | 47 | `00` | 6 |
| 9 | `1101` | 37 | `101` | 47 | `101`, shift 2 | 6 |
| 10 | `1111110` | 37 | `1101` | 47 | `100`, shift 3 | 6 |
| 11 | `11111110` | 33 | `11101` | 46 | `011`, shift 4 | 6 |
| 12 | `111111110` | 18 | `111100` | 44 | `010`, shift 5 | 5 |
| 13 | not confirmed | 0 | `11111110` | 42 | not confirmed | 0 |
| 14 | not confirmed | 0 | `11111111` | 37 | not confirmed | 0 |

**Ten codes are not confirmed.** No public file uses them, and none of 63
files of mine. **[F]** They are what dcraw's list says of them alone: **[S]**

| Table | Code | Category |
|---|---|---|
| 0 | `11111110` | 11 |
| 0 | `1111111110` | 12 |
| 0 | `1111111111` | none is given |
| 1 | `111111110` | 11 |
| 1 | `1111111110`, `1111111111` | 12 for both |
| 3 | `1111111110` | 13 |
| 3 | `1111111111` | 14 |
| 4 | `11111111110` | 13 |
| 4 | `11111111111` | 14 |

These categories stand for a difference of 1,024 or more at 12 bits, and of
4,096 or more at 14. In a lossy file with no split row, every value is below
1,024 or 4,096, so no difference is that large. **[F]** raw-files does not
code the ten
([ADR027](../../architecture-decisions/adr027-nef-huffman-lists-as-format-facts.md)).

### Table selection

The table follows from the version bytes of 0x0096 and the raw IFD's
BitsPerSample, as the "Use" column says: tables 0 and 3 for lossy files
at 12 and 14 bits, tables 2 and 5 for lossless ones (first version byte
0x46). A lossy file whose split row is set (see [Split files](#split-files))
changes to table 1 or 4 from that row on. Only files of version bytes 0x44
0x20 and 0x44 0x40 have a split row, so the lossless tables have no
after-split partner. [1][2][10] **[F]** The medium and small raws of
[later bodies](#reduced-size-raws-on-later-bodies) take table 2, the 12-bit
lossless one. **[F]**

### The difference after each code

Each code gives a category c, the number of significant bits of the
difference, and a shift q, which is not zero only in the after-split
tables. [2] **[F]** The published lists hold both in one byte, the shift in
its high four bits. rawspeed once rejected the bytes above 16, which broke
D5500 and D500 14-bit lossy files. [20] **[S]**

- **Category 0** is a difference of 0, with no bits after the code.
- **Otherwise c − q bits follow** the code, read as an unsigned number v
  (none when q = c, so that v = 0). The magnitude m is v when q = 0, and
  v · 2^q + 2^(q−1) when q > 0: the middle of a bucket 2^q values wide.
  [2] **[F]**
- **The sign** follows the JPEG convention. When m < 2^(c−1) the
  difference is negative: m − (2^c − 1) when q = 0, and m − 2^c when
  q > 0. Otherwise it is m. [2] **[F]**
- **The tables bound both.** The highest category is 14, and no shift is
  above its category. JPEG lossless gives a category 16 a special meaning,
  and Nikon's tables have none.

### Bitstream

The bitstream starts at the strip offset, is read MSB-first, has no JPEG
`FF 00` byte stuffing, and runs continuously across rows with no per-row
byte alignment. [1][10][14] **[F]** The data carry no end marker.

**After the last code.** 21 files have bytes left over. They are of the D1X,
D2H, D3300, D5200, D5300, D7100 and the Nikon 1 bodies. Five files have 1 to
5 such bytes, and 16 have 4,938 to 15,090. The picture's samples all come
before them. **[F]**

#### Strips cut short

On three Nikon 1 files the file ends two or three bytes before the last
codes do: the J1's 2956 and 2177 and the V1's 2210. The bits of their last
two or three samples, the end of the last row, are not in the file. Read as
zeros, as LibRaw's output has them, they give values below zero. raw-files
counts these samples as missing. **[F]**

### Where LibRaw's output differs

- **The bottom rows** of 13 files are zero in LibRaw's output, and hold
  samples in the file. They are the last two rows of nine Nikon 1 files.
  They are the last three of the D40X (804), D60 (3698), D80 (2104) and
  D3000 (2161). **[F]**
- **The Z 6II's two files with a split row** (4161 and 4164). LibRaw gives a
  clipped highlight a dark value of about L / 4, where a value after the
  split lies past the curve's last anchor (see
  [Prediction](#prediction)). **[F]**

## The 0x0096 block

### Layout

All 16-bit values are in the MakerNote's byte order. [2][10][14] **[F]**

| Offset | Size | Field |
|---|---|---|
| 0 | u8 | first version byte |
| 1 | u8 | second version byte |
| 2 | 2110 bytes | present only when the first version byte is 0x49 **or** the second is 0x58; the fields below then start 2110 bytes later |
| 2 | 4 × u16 | predictor seeds; the order is disputed, see [Disagreements](#disagreements-1) |
| 10 | u16 | N, the number of curve values; on a lossless file it counts none (below) |
| 12 | N × u16 | curve values; a lossless file has none, and its curve is the identity (see [The curve](#the-curve)) |
| 562 | u16 | the split row, on files of version bytes 0x44 0x20 and 0x44 0x40 only (below); offset from the start of the block, **not** moved by the 2110 bytes |

Notes: [1][2][10][14][18]

- **Either version byte brings the 2110 bytes.** dcraw, rawspeed and
  rawler agree that a first byte of 0x49 or a second byte of 0x58 is
  enough. The combination looks odd but is universal; keep it. **[S]**
  - One file shows them: the compressed D1X file 1785, version bytes
    0x44 0x58. Its block is 3,290 bytes long. Read 2110 bytes further on,
    it holds four equal seeds, N = 567 and a curve that rises from 0 to
    4095. **[F]**
  - No 0x0096 starts with 0x49. Many 0x008C blocks do, and there the rule
    does not fit (see [The 0x008C block](#the-0x008c-block)). **[F]**
  - No source says what the 2110 bytes hold; one write-up says its author
    does not know why they are there. [18] **[S]**
- **A lossless block is 46 bytes long**, 34 of them after N, on all 88
  public lossless files and on 1,345 of mine. N is 32 on the 12-bit files
  and 34 on the 14-bit ones. That many values would need 64 or 68 bytes,
  so N counts no curve values there. **[F]**
- **Which files have a split row.** Files of version bytes 0x44 0x20
  have one in every reader, dcraw adding the condition that the anchor
  spacing of [The curve](#the-curve) is above 0. [1] **[S]** rawspeed,
  rawler and LibRaw also read one for 0x44 0x40. [2][10][14] **[S]** The
  files that have one are under [Split files](#split-files).
- **Offset 562 is a split row only past the curve's end.** With N = 257
  the curve ends at offset 526. With N = 683 it runs to offset 1378, past
  offset 562. The two bytes there are a curve value, 289 on all twelve
  files. In the D1X's block the offset lies inside the 2110
  bytes. **[F]**

### Disagreements

- **Order of the four predictor seeds.** dcraw and LibRaw read them row
  by row: even row column 0, even row column 1, odd row column 0, odd row
  column 1. rawspeed and rawler read them column by column: even row
  column 0, odd row column 0, even row column 1, odd row column 1.
  [1][2][10][14] **[S]** The order changes nothing: the four seeds are
  equal in each of the 192 public Huffman files and in 1,345 of mine.
  **[F]**

### Version bytes by generation

The 192 Huffman files hold the following. The block is 0x0096 on all of
them but the D1X's, which has 0x008C alone. **[F]**

| Version bytes | NEFCompression | N | Block's length | Files, 12 / 14 bits | Bodies |
|---|---|---|---|---|---|
| 0x44 0x10 | 1 | 683 | 1412 | 12 / 0 | D2H, D2X, D2Xs, D40, D40X, D50, D60, D70, D70s, D80, D200, D3000 |
| 0x44 0x58 | 1 | 567 | 3290 | 1 / 0 | D1X (1785) |
| 0x44 0x20 | 4 | 257 | 624 | 47 / 30 | 44, listed by curve under [The curve](#the-curve) |
| 0x44 0x40 | 4 | 257 | 624 | 7 / 7 | D6, D780, Z 5, Z 6, Z 6II, Z 7, Z 7II |
| 0x46 0x30 | 3 | 32 or 34 | 46 | 41 / 47 | the 38 bodies of NEFCompression 3 |

What each means: [1][14][19][22] **[S]**

- **0x44 0x10**: lossy type 1, with the full curve stored. Clévy read it on
  the D100 too, with N = 567. [22]
- **0x44 0x20**: lossy type 2, with a sparse curve and an optional split.
- **0x44 0x40**: lossy, the "2nd version". rawspeed and rawler take 2 bits
  less per sample for its curve, 12 of 14 and 10 of 12.
- **0x46 0x30**: lossless, with an identity curve.

The collection has no compressed file of the D1H, and its D100 file is
packed. **[F]** Read as ASCII, 0x44, 0x46, 0x49 and 0x58 are D, F, I and X. That
may be coincidence. **[I]**

### The 0x008C block

0x008C is on 270 of the 289 files, all but those of the D1, the scanners
and the Coolpix bodies other than the Coolpix A. **[F]** A Huffman file
that has 0x0096 has this second block beside it. Only the D1X's file 1785
keeps its raw data's parameters in it.

| Version bytes | Length | Files **[F]** |
|---|---|---|
| 0x49 0x30 | 578 | 248: 178 beside a 0x0096, 70 without one |
| 0x49 0x10 | 4160 | 13, of the D2H, D2Hs, D2X, D2Xs, D50, D70, D70s, D100 and D200 |
| 0x49 0x20 | 8256 | 4: D40 (3618), D40X (804), D60 (3698), D80 (2104) |
| 0x00 0x00 | 4 or 2112 | 4: D3000 (2161), D3100 (4229), D1H (5364), D1X (1786) |
| 0x44 0x58 | 3290 | 1: D1X (1785) |

The layout above, 2110 bytes and then the seeds, fits no block that starts
with 0x49: **[F]**

- one of 578 bytes ends before the seeds would start;
- one of 4160 bytes has 53,456 where N would be, more values than it has
  room for;
- one of 8256 bytes has four consecutive numbers where the seeds would be,
  such as 2739 to 2742.

What these blocks hold is not known. Every Huffman file that has one keeps
its raw data's parameters in 0x0096. **[F]**

## The curve

The curve maps each decoded value to the output value. [1][2] **[S]** Let
b be the raw IFD's BitsPerSample (12 or 14) and L = 2^b. When N > 1, the
anchor spacing is s = ⌊L / (N − 1)⌋. The version bytes say what the curve
is: [1][2] **[F]**

| Version bytes | Curve |
|---|---|
| 0x44 0x20 (lossy type 2) | sparse: the N stored values are anchors at the values 0, s, 2s, …, and a value between two anchors takes the value on the straight line between them |
| 0x44 0x40 ("2nd version") | sparse over L / 4 values: read the rest of this section with L / 4 in place of L |
| 0x44 0x10 and other lossy files | stored in full: the N values are the curve for the values 0 to N − 1 |
| first byte 0x46 (lossless) | identity |

- **Between two anchors** A_k at ks and A_(k+1) at (k + 1)s, a value x
  maps to (A_k · ((k + 1)s − x) + A_(k+1) · (x − ks)) / s, in integer
  division. [2] **[F]**
- **The last anchor** stands at the value L, one past the highest value of
  a file with no split row. After one, values reach it and pass it (see
  [Split files](#split-files)). **[F]**
- **A full curve** covers the values below N. **[F]** dcraw and LibRaw read
  a full curve only when N ≤ 0x4001. [1][2] **[S]**
- **No spacing.** When N − 1 > L the spacing is 0 and no sparse curve
  fits; dcraw then reads the values as a full curve. [1] **[S]** No file
  has such a curve. **[F]**
- **A flat tail.** A curve can end in a run of equal values; LibRaw's
  range limit leaves that run out. [2] **[S]**

**Every sparse curve tiles its range.** N is 257 on each of the 91 public
files of lossy type 2. So s is 16 at 12 bits and 64 at 14 bits, and
(N − 1) · s = L. Every stored curve, sparse or full, starts at 0 and never
falls. **[F]**

**The flat end of a sparse curve.** On all 77 files of 0x44 0x20 the curve
goes flat well before its last anchor. On 73 it stays flat to the end. On
the other four the last anchor stands above. **[F]**

**Encoding-table sizes** on Claff's site are 567, 683, 689, 769, 1025, 2753,
3073 and 4097. The first quantized level, where values start to be
skipped, lies between 107 and 1601, depending on the body. [19] **[S]**

- For a curve stored in full, the size is N: 567 or 683.
- For a sparse one it is k · s + 1, where k is the anchor at which the
  flat end starts. **[I]**, from the files' curves and his table
- The files give the size his table lists for every body that both have,
  but the D300S. **[F]**

| Flat end from anchor | Size at 12 / 14 bits | Files, 12 / 14 bits | Bodies **[F]** |
|---|---|---|---|
| 43 | 689 / 2753 | 3 / 3 | D3, D300, D700 |
| 48 | 769 / 3073 | 32 / 19 | D3S, D4, D5, D90, D300S, D500, D600, D610, D800, D850, D3100, D3200, D3300, D5000, D5100, D5200, D5300, D7000, D7100, D7500, Df, Coolpix A, and the Nikon 1 bodies but the J5 |
| 64 | 1025 / 4097 | 12 / 8 | D4S, D750, D810, D3400, D3500, D5500, D5600, D7200, Nikon 1 J5 |
| none (0x44 0x40) | 1025 / 4097, with the spacing s / 4 | 7 / 7 | D6, D780, Z 5, Z 6, Z 6II, Z 7, Z 7II |

- **The last anchor can stand above the flat end.** It does on the 14-bit
  files of the D5, D500, D7500 and D850 (2218, 2510, 1533, 1841). Their
  curves are flat at 16380, and the last anchor is 16383. **[F]** A reader
  that looks for the flat end from the curve's end does not find it there.
- **The D300S** has the sizes of the D3 in Claff's table [19] **[S]**. Its
  files 3055 and 3052 have the flat end at anchor 48. **[F]**
- **The 0x44 0x40 curves have no flat end.** **[F]** They give Claff's
  size only when their anchors stand s / 4 apart: 4 at 12 bits and 16 at
  14. All 14 files decode so. **[F]**

### Disagreements

- **The 0x44 0x40 curve.** The files settle it: the anchors stand a quarter as
  far apart. Read so, the values of the 12 files with no split row stay on the
  curve, and a clipped highlight comes near its last anchor. The samples equal
  LibRaw's. Read as a full curve, nearly every sample of the Z 6II's two files
  is out of range. **[F]** The readers differ in how they come to it. dcraw
  reads a full curve. [1] **[S]**, consequence **[I]** LibRaw reads it as
  sparse over L / 4 when s > 3, with s and L divided by 4. [2] **[S]** Yet
  LibRaw also limits the decoded values to L / 4 on every 0x44 0x40 file,
  whatever s. [2] **[S]** rawspeed and rawler instead read it with L =
  2^(b−2); rawspeed names the Z 7, rawler the D780 and Z 7. [10][14] **[S]**
  LibRaw and rawspeed agree when N − 1 divides L / 4. **[I]**
- **Anchor coverage.** rawspeed requires (N − 1) · s = L and rejects the
  file otherwise; LibRaw interpolates past the anchors without checking.
  [2][10] **[S]** The last segment needs the last anchor, which is in
  bounds only if (N − 1) · s ≥ L − 1. **[I]**
- **Full-curve bounds.** rawspeed rejects N = 0 and N > 0x4001. [10]
  **[S]** Neither dcraw nor LibRaw checks that the block actually holds
  2N bytes of curve **[I]**; raw-files must, on a lossy file. A lossless
  block never holds them. **[F]**

raw-files is as strict as rawspeed: the anchors must tile L, as those of all
91 files do.

## Prediction

Each sample is the sum of its prediction and the decoded difference, and
the readers wrap the sum modulo 2^16. [1][2] **[S]** No file's sum leaves
the range below, but the ends of the
[three strips cut short](#strips-cut-short). **[F]**

- **Columns 2 onward** are predicted from the sample two columns to the
  left in the same row, which has the same CFA color. [2] **[F]**
- **Columns 0 and 1** are predicted from the same column two rows up, the
  last row of the same parity. In the first two rows they start from the
  seeds: the seed of the row's parity and the column. [2] **[F]** It is not
  a general "row above" predictor.
- **Every column and row is coded**, including those a crop removes later.
  [1][2][10] **[F]**
- **The output** is the curve's value for the sample, a negative sample
  taken as 0 and a large one limited to the curve's range (the readers
  disagree on the limit, below). [2] **[F]**
- **The valid range.** On every file with no split row, a value lies in 0 to L
  − 1, or to N − 1 with a full curve. After a split row, the lowest value of
  the eleven files is −8. On the Z 6II's two, whose curves end at 1,024 and
  4,096, the highest are 1,039 and 4,108. **[F]** dcraw and LibRaw count a
  sample below −16 or above L + 15 as a data error after the split, and go on.
  [1][2] **[S]**
- **What raw-files gives.** A value on the curve gives its sample: 0 to L
  on a sparse curve, 0 to N − 1 on a full one, and 0 to L − 1 on a lossless
  file. After the split, 16 more either way are sound too, and take the
  curve's nearer end. Any other value takes that end as well, and is counted
  as out of range.

- **The limit on the curve's index differs.** LibRaw limits it to 0x3fff
  at both bit depths, rawspeed to 15 bits, rawler to the effective bit
  depth. [2][10][14] **[S]** All stay in bounds, but they give different
  pixels on corrupt data, and after a split row on sound data too (see
  [Where LibRaw's output differs](#where-libraws-output-differs)).
- **Dithering.** rawspeed and rawler can add a pseudo-random fraction of
  the step to the next curve value; LibRaw and dcraw do not. [12][14]
  **[S]** A library that returns sensor data should return the plain
  lookup.
- **Size limits.** rawspeed requires an even width, W ≤ 8288, H ≤ 5520
  and 12 or 14 bits. [10] **[S]** These caps are rawspeed policy (the
  D850's 8288 × 5520 sits exactly on them); raw-files should bound sizes
  by the bytes present instead. **[I]**

## Split files

Some lossy type 2 files switch to the after-split tables part-way down the
image: [2][20]

- The row is the u16 at offset 562 of 0x0096. **[F]** It is signaled
  nowhere else, not in Exif. **[S]**
- After the split, the codes of the larger differences carry a shift, so
  those are coarser. [2] **[F]** Such a difference is the middle of 2^q
  values, so it is up to half of that away from the true one. The largest
  shift is 5, so a value can come out 16 past the end of the curve. A
  clipped highlight comes out up to 15 past it on the Z 6II's files. **[F]**
- Reported bodies: the Nikon 1 J5 and D3400 at 12 bits, the D5500 and D500
  at 14 bits, in high-ISO lossy files. [20] **[S]** The trigger is unknown;
  a slow card was suspected and then contradicted. [20] **[S]**
- A sweep of raw.pixls.us samples had reported the row on a Z 6II file.
  [41] **[S]**
- Eleven of the 91 public files of lossy type 2 have a row inside the
  picture there. The other 80 hold 0. **[F]**

  | After-split table | Files, with the row and the picture's rows |
  |---|---|
  | 1 (12 bits), 0x44 0x20 | Nikon 1 J5 (1342), 1555 of 3726; D3400 (1876), 3832 of 4016; D5000 (2825), 1037 of 2868; D5600 (2261), 345 of 4016 |
  | 1 (12 bits), 0x44 0x40 | Z 6II (4164), 172 of 4040 |
  | 4 (14 bits), 0x44 0x20 | D5 (2218), 133 of 3728; D5200 (2540), 925 of 4020; D5500 (2127), 3337 of 4016; D5600 (2260), 170 of 4016; D7000 (2578), 1268 of 3280 |
  | 4 (14 bits), 0x44 0x40 | Z 6II (4161), 142 of 4040 |
- rawspeed treats a split row of H or more as no split. [10] **[S]**
  Switch tables at most once.

## Uncompressed and packed layouts

Bit formulas below use bytes `b0, b1, …` in file order. Two orders of
12-bit samples exist; never assume one without evidence. **[F]**

| Layout | Pixel formula | Row stride | Bodies | Conf. |
|---|---|---|---|---|
| 12-bit packed, big-endian | `p0 = b0<<4 \| b1>>4`, `p1 = (b1&15)<<8 \| b2` | 1.5 W | the 16 big-endian DSLRs of [Many strips](#many-strips); Coolpix P340 (619) | **[F]** |
| 12-bit packed, little-endian | `p0 = b0 \| (b1&15)<<8`, `p1 = b1>>4 \| b2<<4` | 1.5 W on the D4S, D500, D810, D850, Z 7, Z 7II and Z fc; ceil16(1.5 W) on the D6, Z 6 and Z 6II | the ten bodies of NEFCompression 6 | **[F]** |
| 12-bit with pad byte | big-endian as above; a zero pad byte after every 15 data bytes (10 pixels) | 16 per 10 pixels | D100 (2996) **[F]**; TIFF Compression 32769 (generic in dcraw) **[S]** | **[F]** for the D100 |
| 14-bit in 16-bit words | one u16 per pixel in the TIFF byte order | 2 W | big-endian, in many strips: D3, D3S, D3X, D4, D300, D300S, D700, D800, D800E, D5100, Df; little-endian, in one: D4S, D5, D500, D810, D850 | **[F]** |
| 14-bit packed | 7 bytes as a 56-bit little-endian integer G; pixel n = `(G >> 14n) & 0x3FFF`, n = 0..3 | ceil16(⌈14W/8⌉) | D6, Z 6, Z 6II, Z 7, Z 7II, Z fc (NEFCompression 10) | **[F]** |
| 12-bit in 32-bit words | 32-bit little-endian words, 12-bit fields taken from the most significant end | 1.5 W | Coolpix NRW: P6000, P7000, P7100, B700, P950, P1000, P1100 | **[F]** |
| 12-bit in 16-bit words | one u16 per pixel: big-endian, in the upper 12 bits, on the first three bodies; little-endian, in the lower 12, on the A1000 | 2 W | Coolpix P330, P7700, P7800; A1000 | **[F]** |
| interlaced fields | 12-bit big-endian packed; all even rows, then all odd rows | 1.5 W | Coolpix E5400, E5700, E8400, E8800 **[F]**; E5000 **[S]** | **[F]** but on the E5000 |
| sNEF | see [Small NEF](#small-nef-snef) | 3 W | D4S, D810 RAW S | **[F]** |

Notes:

- **Big-endian 12-bit.** rawspeed and rawler read 12-bit packed data as
  big-endian in a big-endian file, rawspeed with exceptions per camera.
  [11][14] **[S]**
- **Little-endian 12-bit.** LibRaw reads rows padded to a multiple of 16
  bytes, ceil16(⌈3W/2⌉), and refuses rows under 2000 or over 64000 bytes.
  [3] **[S]** rawler reads this layout in a little-endian file with under
  16 bytes of padding per row. [14] **[S]** LibRaw's out-of-bounds read
  CVE-2026-5342 was in its reading of this layout, fixed in 0.22.1. [32]
  **[P]**
- **Pad byte.** dcraw reports an error when one is not zero. [1] **[S]**
- **14-bit in 16-bit words.** See
  [below](#14-bit-samples-in-16-bit-words). A Z 7II uncompressed file is about 84 MB against 97 MB for
  a D850, because the D850 does not pack. [29] **[S]**
- **14-bit packed stride.** LibRaw's row length can fall short of
  ceil16(⌈14W/8⌉) when W is not a multiple of 4. [3] **[S]** RawTherapee
  first used fixed per-body paddings
  (8 bytes for the Z 7, 12 for the Z 6); they were wrong, and the fix
  derives the stride from the width. [28] **[S]** Use `⌈14W/8⌉` rounded up
  to 16, and cross-check it against B / H. **[I]**
- **Z 9 and later.** rawspeed lists only 14-bit compressed modes for the
  Z 9, Z 8, Z f and Z 6III; they have no uncompressed layout. [13] **[S]**
- **The Z 6 and Z 7 TIFF byte order** is little-endian, on all eight files
  of each body, and so is their packed data. **[F]**
- **P7800.** rawler notes the file is little-endian while the data is
  big-endian. [14] **[S]** So it is. **[F]**

### Packed samples

33 NEF files of DSLRs and Z bodies hold packed samples of 12 or 14 bits.
I read each on 23 December 2026 with a script of my own, once in each
order the sources name: **[F]**

| Files | Bodies | Bits, first | Rows |
|---|---|---|---|
| 16 | the 12-bit ones of [Many strips](#many-strips) | 12, the most significant | 1.5 W |
| 1 | D100 (2996) | 12, the most significant | 16 bytes for 10 samples |
| 7 | D4S (2222), D500 (2508), D810 (2035), D850 (1838), Z 7 (2791), Z 7II (4218), Z fc (8563) | 12, the least significant | 1.5 W |
| 3 | D6 (4724), Z 6 (3583), Z 6II (4165) | 12, the least significant | 1.5 W, padded to 16 bytes |
| 6 | D6 (4717), Z 6 (3580), Z 6II (4162), Z 7 (2788), Z 7II (4217), Z fc (8566) | 14, the least significant | 1.75 W, padded to 16 bytes |

- **The order is certain.** Read so, every sample of the 33 files equals
  LibRaw's. In any other order, over 96% of the samples differ from it. Two
  neighbors of one color then differ by 2.7 to 343 times as much on average.
  raw-files decodes them all, with the same result. **[F]**
- **The padding is zero.** It is 8 bytes a row on the three padded files of
  12 bits, and 4, 8 or 12 on the six of 14. So are the 615,296 pad bytes of
  the D100's file. **[F]** raw-files does not look at them, since they hold
  no sample.
- **Every width is even**, and a multiple of 4 on the files of 14 bits.
  **[F]** So no file shows how a row with no padding would end at an odd
  width.

### 14-bit samples in 16-bit words

The 16 files are those of BitsPerSample 14 under Compression 1 whose
data takes 2 · W · H bytes. **[F]**

- **The words** are in the byte order of the file, big-endian on the 11
  files in many strips and little-endian on the five in one. Read so,
  every word is below 2^14 but those of one damaged file, below. Read in
  the other order, more than half of each file's words are above. **[F]**
- **The rows** run from the top, with no padding, through the strips in
  the order of their list. Samples read so equal LibRaw's, all of them,
  on 15 files. On the 16th they differ only in the words out of range.
  **[F]**
- **BitsPerSample tells the compact cameras apart.** The Coolpix A1000's
  file (4337) has the same Compression and the same size, and says 12.
  Its values go up to 4095. **[F]**
- **A file whose data was never finished.** The D5100's file 1598 ends in
  1,248 words above 2^14, the last of its last row. 1,234 of them are
  `FF FF`, as erased flash memory reads. raw-files gives each the value
  16383, and the image reports them as out of range. LibRaw gives the
  words as they are, which is the one difference between the two. **[F]**

### Many strips

27 uncompressed files of 19 big-endian DSLRs hold their data in many
strips, each under TIFF Compression 1 and with no NEFCompression. Every
strip but the last holds RowsPerStrip rows, 4 to 20, with no padding. The
last holds the rows that are left. The strips follow one another in the
file with no gap. **[F]** They need not in a hostile file, so honor each
strip's offset. **[I]**

| Strips | 12-bit packed, 1.5 bytes per pixel | 14 bits in 16-bit words |
|---|---|---|
| 67 to 133 | D1 (201), D1H (5364), D2H (5632), D2Hs (2852), D1X (1786) | none |
| 238 to 287 | D200 (824), D3 (3517), D3S (5208), D700 (2256), D2X (9064), D2Xs (2871), D300 (929), D300S (3056) | none |
| 407 to 412 | D4 (1977), Df (1385) | D3 (3521), D3S (5205), D700 (2251), D300 (926), D300S (3053) |
| 547 to 549 | none | D5100 (1598), D4 (1974), Df (1389) |
| 809 to 1,231 | D800 (759) | D3X (3708), D800 (755), D800E (1303) |

### The compact cameras' layouts

All 12 NRW files are little-endian, hold one strip and say 12 bits. I read each
on 23 December 2026 with a script of my own, once in each order the sources name:
**[F]**

| Files | Compression | Bytes | Samples |
|---|---|---|---|
| B700 (1621), P950 (3806), P1000 (3381), P1100 (7689) | 1 | 1.5 · W · H | 32-bit little-endian words, from the most significant bit of each; 8 samples in 3 words |
| P6000 (651), P7000 (598), P7100 (585) | 1 | 1.5 · W · H, rounded up to a multiple of 4,096 | the same |
| P340 (619) | 34713 | 1.5 · W · H | packed, the most significant bit first, as a big-endian DSLR's |
| P330 (912), P7700 (5495), P7800 (1425) | 34713 | 2 · W · H | 16-bit big-endian words, the sample in the upper 12 bits |
| A1000 (4337) | 1 | 2 · W · H | 16-bit little-endian words, the sample in the lower 12 bits |

- **The order is certain.** Read so, every sample of 11 files equals LibRaw's. In
  any other order of the bits or the bytes two neighbors of one color differ by 6 to 222 times as much on
  average. On the P330 LibRaw gives the word without its lower four bits, and all
  equal it so. **[F]**
- **The rows** have no padding. Every width is a multiple of 8, so each row is
  whole groups of 3 words. **[F]**
- **The A1000 writes its Compression as a LONG.** TIFF 6.0 makes the tag a
  SHORT, as every other public Nikon file has it, so a reader of its raw data
  takes both. **[F]**
- **The tail** of the P6000's, the P7000's and the P7100's data comes after the
  last row. It is not zero, and holds no sample. raw-files does not look at it.
  Its offset in the file is a multiple of 4,096 too. **[F]**
- **The lower four bits** of the P330's, P7700's and P7800's words are zero, but
  on 536, 1,131 and 1,242 samples. There they are 8, a half of the 12-bit unit.
  All but four of these samples equal the mean of the two nearest samples of
  their color in the row. **[F]** So the camera filled them in, as for a
  defective pixel. **[I]** raw-files gives the words as they are, with a depth of
  16 bits, so that the half is kept. A program that wants the 12-bit unit divides
  by 16.
- **The Model** tells these files from a DSLR's with the same tags
  ([above](#telling-the-layouts-apart)). A file unlike all of these stays refused.

### Two fields

The NEF files of the Coolpix E5400 (212), E5700 (4456), E8400 (2082) and E8800
(2769) are little-endian, say Compression 1 and 12 bits, and hold 1.5 · W · H
bytes in one strip. **[F]** I read them as the NRW files above: **[F]**

- **The samples** are packed, the most significant bit first.
- **The rows** are in two fields: rows 0, 2, 4 and so on, and then rows 1, 3, 5
  and so on. Read so, every sample equals LibRaw's.
- **The first field is on top.** Put so, each row of the second lies between its
  two neighbors in brightness. Put the other way, the difference is 1.3 to 2.3
  times as much.
- **Every height is even**, so no file shows how an odd one would divide.
- **No tag says any of this.** A file of an NRW body has the same tags over 32-bit
  words. So raw-files goes by the four Models. The E5000, which the sources name,
  stays refused until a file shows it.
- **The E5700's small copy**, 656 × 484, is stored in the same way.

### Striped 12-bit packed

No file shows this layout. The sources describe 12-bit data in several
strips as 32-bit little-endian words, read from their most significant
bit. [3][4] **[S]** The 16 12-bit files above have its size, and read so
they are noise. **[F]** LibRaw gives their samples as packed, too. **[F]**
NEFCompression 5 may name the layout **[I]**, and no file holds that
value. **[F]**

## Per-body quirks

- **D100.** Data tagged as compressed (TIFF 34713 or NEFCompression 2) is
  often 12-bit packed with pad bytes. Every sixteenth byte of the padded
  layout (offsets 15, 31, 47, …) is a zero pad byte, so a non-zero byte at
  one of them shows Huffman data. [11] **[S]** The stored width is
  unreliable: rawspeed reads the packed data from the second IFD that has
  StripOffsets, at 3040 × 2024 [11] **[S]**; rawler takes a width of 3040
  for every D100 [14] **[S]**; dcraw widens the packed files by 3 columns
  [1] **[S]**. libopenraw reports
  that most D100 files are packed because compression froze the camera.
  [17] **[S]** The one public file, 2996, is packed: Compression 34713,
  NEFCompression 2, 3034 × 2024 and rows of 4,864 bytes, room for 3,040
  pixels. **[F]**
  - **The six columns past the width.** 3034 to 3036 hold picture. The
    samples of one color correlate at 0.79 to 0.91 with those two columns to
    the left, as they do on 3030 to 3033. From 3037 on it is 0.2 at the most.
    3037 is near zero, and 3038 and 3039 near 190. **[F]** So 3,037 columns are picture,
    as dcraw's 3 more give.
  - **raw-files gives the 3,034 of the tag.** They equal the first 3,034 of
    the 3,040 that LibRaw's `unprocessed_raw` writes. **[F]**
  - **The size tells it from a compressed one.** The packed data takes 1.60
    bytes per pixel. The largest of the 108 Huffman files of 12 bits takes
    1.08, and the largest of the 13 of the D100's kind, lossy type 1, 0.88.
    **[F]** So raw-files does not look at the pad bytes. No public file is a
    compressed D100 one.
- **D1.** Uncompressed. dcraw scales the red and blue white balance
  multipliers (red by 256/527, blue by 256/317); rawspeed carries a
  matching setting, and LibRaw moves them to its analog balance instead.
  [1][7][13] **[S]** The one file agrees that 0x000C does not hold the gains
  to apply: its own picture was made with gains near 1
  ([the measure](makernote-and-metadata.md#the-gains-the-cameras-applied)).
  **[F]** raw-files gives no gains for it. The constants above are quoted,
  not used.
- **D1X.** 4028 × 1324 stored (files 1785 and 1786) **[F]**, with a pixel
  aspect ratio of 0.5 in dcraw and
  LibRaw: each stored row covers two output rows. Double the height (or
  halve the width) to get square pixels and a roughly 3:2 image. dcraw trims
  the width by 4, to 4024. [1][13] **[S]**
- **Coolpix E-series diagnostic raws.** Headerless dumps from the E900 to
  the E5700 era, identified by file size alone, some with four-color CMYG
  filters, and told apart from other brands' files by byte histograms.
  [1][7] **[S]** They are not NEF; out of scope.
- **Coolpix E5000, E5400, E5700, E8400, E8800 NEF.** Their samples are in
  [two fields](#two-fields). The E5000 and E5700 use a CMYG CFA. [1][13] **[S]**
  The E5700 does. **[F]**
- **Coolpix NRW.** The layouts are [above](#the-compact-cameras-layouts).
  - dcraw and LibRaw set black to 255 on P7000-class bodies at ISO 400 and
    above. [7][13] **[S]** The P7000's file, of ISO 800, does not agree: its
    samples start at 0 and clip at 3840, which is 4095 less 255. The camera
    has taken the 255 off. **[F]**, reading **[I]**
  - LibRaw sets the maximum to 65504 for the P7700 and P7800. [7][13] **[S]**
    The P330's and the P7700's files clip there, at 16 times 4094. **[F]**
- **Nikon 1.** Standard Huffman NEF; LibRaw trims 2 rows. [7] **[S]** All
  15 files are 12-bit files of version bytes 0x44 0x20. **[F]**

### Scanner files

The two files of Nikon's film scanners hold RGB pixels, not sensor data
behind a color filter: **[F]**

| Scanner | File | Size | Samples | Bytes per pixel |
|---|---|---|---|---|
| Coolscan IV ED | 4282 | 869 × 593 | three of 8 bits | 3 |
| Coolscan V ED | 4269 | 818 × 546 | three of 16 bits | 6 |

Each has TIFF Compression 1, PhotometricInterpretation 2 (RGB), one strip
and no CFAPattern. The Coolscan IV ED's file has the size of an sNEF, 3
bytes per pixel. Only its PhotometricInterpretation tells the two apart,
since an sNEF says 32803. **[F]**

## Small NEF (sNEF)

The D4S and D810 "RAW S" files store YCbCr, not CFA data. [21] **[S]**

- **Detection.** B = 3 · W · H: three bytes per pixel. [1][11] **[S]** The
  two public files, of the D4S (2227) and the D810 (2036), have that size.
  Both say Compression 34713, BitsPerSample 12, NEFCompression 8 and
  ImageSizeRAW 3. **[F]**
- **The CFA tags are there all the same.** Both files say
  PhotometricInterpretation 32803 and carry an RGGB CFAPattern, although
  the data are not CFA data. **[F]**
- **Packing.** Every 6 bytes, read as a 48-bit little-endian integer, hold
  four 12-bit samples: sample k is bits 12k to 12k + 11, in the order Y0,
  Y1, Cb, Cr. [2] **[S]**, [21] **[S]** Both files confirm it. **[F]** I read
  them on 23 December 2026 with a script written from this page:
  - each plane follows the same plane of the file's own JPEG of that size,
    with a correlation of 0.97 or more, taken over blocks of 16 × 16 places;
  - neighbors in the luma differ by 7 and 10 on average, and by 10 and 17
    with the two of each group swapped;
  - the last group of a row is like the others.
- **Format.** 4:2:2: one chroma pair per two horizontal pixels. [21] **[S]**,
  **[F]** The D4S file is 2464 × 1640 and the D810 file 3680 × 2456. **[F]**
- **Range.** Luma uses about 11 bits, with a maximum of roughly 2392 to 2549
  that depends on the white balance. [21] **[S]** The two files are darker than
  that: the largest luma is 873 on the D4S's and 1004 on the D810's. **[F]**
- **The chroma of a place without color is 2048**, the middle of 12 bits. [21]
  **[S]** Where the D4S file's own JPEG is gray, the medians of its Cb and Cr
  are between 2046 and 2050. The D810's has too little gray to tell. No tag that I
  know of records the value. **[F]**
- **Not scene-linear.** The camera has already applied white balance and a
  gamma-like tone curve. [21] **[S]**

### Conversion: the implementations disagree

| Implementation | Chroma for the odd pixel | YCbCr to RGB | Linearization | White balance |
|---|---|---|---|---|
| dcraw | the same pair as the even pixel | coefficients close to BT.601 (1.3707 for Cr to R) | sRGB-like gamma | divides by the camera multipliers to undo it [2] **[S]** |
| rawspeed | average of this pair and the next | as dcraw | the same gamma, scaled | multiplies R and B by the inverse of 0x000C; rejects implausible values [11] **[S]** |
| rawler | one pair per two pixels | not read in detail | gamma-like curve | inverse white balance [14] **[S]** |
| LibRaw | averaged with the next pair; can be disabled | BT.601 (1.402 for Cr to R); luma normalized by 2549; chroma forced neutral near the top of the range | an empirical curve | marked as already applied [3][5] **[S]** |
| RawDigger analysis | shared per pair | sYCC (BT.601), 2048 midpoint | about gamma 2; suggests deriving a curve from paired captures | applied in-camera in the linear domain [21] **[S]** |

No implementation has ground truth. Expose sNEF as a non-CFA, already
white-balanced, non-linear image: three planes of YCbCr samples as stored,
with no RGB conversion
([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
W must be even (rawspeed also requires W ≥ 6), and the last pair needs an
edge rule because averaging looks one pair ahead. [11] **[S]**, policy
**[I]**

## Reduced-size raws on later bodies

- **D850 RAW M and S.** Nikon's manual says medium and small NEFs are always
  recorded as 12-bit lossless compressed, whatever the compression and
  bit-depth settings; the menu sizes are 8256 × 5504 (L), 6192 × 4128 (M)
  and 4128 × 2752 (S). [23] **[P]** ExifTool reports stored sizes of
  8288 × 5520, 7104 × 4728 and 6216 × 4136; converters then scale to the
  menu size. [24] **[S]**
  - They are a smaller Bayer CFA, not YCbCr: Iliah Borg (LibRaw,
    RawDigger) said so in 2017, and a review using RawDigger reports the
    camera resampling the raw data to the stored sizes. [25] **[S]** The
    files agree (below).
  - Neither rawspeed nor LibRaw treats the D850's small raws apart: both
    read sNEF only when B = 3 · W · H, so they read these files as Huffman
    data. [4][13] **[S]**, consequence **[I]**
- **What the files hold.** Ten public files of five bodies are medium or
  small raws. Each is a normal Huffman file: Compression 34713,
  NEFCompression 3, BitsPerSample 12, one strip, an RGGB CFAPattern, and
  the 46-byte lossless block of version bytes 0x46 0x30. They take the
  12-bit lossless table. **[F]** Their stored sizes, as
  the raw IFD gives them: **[F]**

  | Body | Medium | File | Small | File |
  |---|---|---|---|---|
  | D500 | 4800 × 3192 | 2516 | 4200 × 2792 | 2518 |
  | D6 | 4786 × 3194 | 4722 | 4188 × 2796 | 4723 |
  | D850 | 7104 × 4728 | 1836 | 6216 × 4136 | 1835 |
  | Z 6 | 5196 × 3462 | 3586 | 4548 × 3030 | 3587 |
  | Z 7 | 7104 × 4730 | 2794 | 6216 × 4140 | 2795 |

- **Z 7II and Z 6II** offer M and S NEF, recorded at 12 bits with lossless
  compression. [26] **[P]**
- **Z 8, Z 6III and Z f** record NEF at Large size only. [27] **[P]** So
  does the Z 9, whose specification lists M and S only for JPEG and HEIF. [44]
  **[S]** The menu of mine, on firmware 5.30, offers them for the JPEG only
  ([makernote-and-metadata.md](makernote-and-metadata.md#87-camera-settings)).
- **Detecting the size.** ExifTool documents MakerNote 0x003E ImageSizeRAW:
  1 Large, 2 Medium, 3 Small. [15] **[S]** It is 2 on the five medium files
  above and 3 on the five small ones. It is 3 on the two
  [sNEF files](#small-nef-snef) too, so it does not tell a small Bayer raw
  from an sNEF. **[F]**

## HE and HE\*

- **What it is.** Nikon announced intoPIX TicoRAW for the Z 9 in December
  2021, delivered by firmware in 2022. intoPIX calls it patented and gives
  no algorithm detail. [33] **[P]** It is a modified JPEG XS (ISO/IEC 21122)
  with a Bayer decorrelation step. [34][35] **[S]** The JPEG XS second
  edition (2022) added Bayer support, and an amendment defines a CMainBayer
  profile. [36] **[S]**
- **Bodies.** The Z 8, Z 9 (from firmware 2.00 [4] **[S]**), Z f, Z50II,
  Z5II and Z6III: 28 public files, half HE and half HE\*. NEFCompression
  is 13 (HE) or 14 (HE\*), in tag 0x0051. **[F]**
- **Sniff.** The strip starts with the JPEG XS SOC and CAP markers,
  `FF 10 FF 50`. [4] **[S]** It does so on all 28 files, and on no other
  public file. **[F]**
- **Reverse-engineered details**, from two unmerged pull requests [34][35]
  **[S]**: a 5/3 wavelet; four components from a Star-Tetrix-style
  decorrelation of the Bayer planes, which the header does not signal; the
  long packet header always; extra sign bits past a short final group;
  chroma scaling with square-root companding; output is 14-bit RGGB. HE and
  HE\* reportedly differ in precinct parameter ranges. Some constants were
  fitted empirically from one scene.

### LibRaw's model list

This is LibRaw as read in October 2026, before its 202611 snapshot. It
recognized HE strips only on the Z 9, Z 8, Z f and Z 6III, and only in a
raw IFD of one strip. It refused those files as unsupported. [4][8] **[S]**
It did not recognize them on the Z5 II, the Z50 II or the ZR. [4] **[S]**
On such a body LibRaw returned noise and a "data corrupted" warning, not an
error. [31] **[S]**

The snapshot decodes HE files of the same four bodies (below). How it
treats the others was not read.

The lesson: look for `FF 10 FF 50` at the strip start of every NEF,
whatever the model and the strip count, before choosing any other path.
**[I]**

### Open-source status (December 2026)

The rows on LibRaw and on the two pull requests were checked on 22 December
2026, the others in October 2026.

| Project | HE/HE\* status | Conf. |
|---|---|---|
| LibRaw, snapshot 202611 | decodes HE and HE\* files of the Z 8, Z 9, Z f and Z 6III; its Changelog is dated 2026-11-04 [9] | **[P]** |
| LibRaw, releases | none decodes HE. 0.21 reads the NEFCompression tag for it; 0.22 (Changelog dated 2025-12-25) supports recent Z bodies with "standard compression only"; 0.22.3 (2026-10-26), the latest, is "bugfix-only" [9] | **[P]** |
| LibRaw PR #826 | closed on 2026-11-06 without being merged, since the snapshot has a decoder; it added one for the Z 9, Z 8, Z f and Z 6III [35] | **[P]** |
| dnglab (rawler) | returns an error [14] | **[S]** |
| dnglab PR #835 | experimental decoder, opened 2026-08-30, still open; tested on one body (Z 6III); describes itself as largely AI-written; compared against a C reference decoder; the maintainer wants output to match LibRaw's decoder [34] | **[P]** |
| rawspeed, darktable | not supported [38] | **[S]** |
| RawTherapee | not supported; Adobe DNG Converter suggested as a workaround [39] | **[S]** |
| Adobe | Camera Raw and DNG Converter decode HE, but not on some ARM platforms, which fits a licensed binary SDK [40] | **[S]** |

LibRaw's snapshots are "published every 9-18 months", with an API that "is
not frozen, and may change". LibRaw says they should not be used in public
services that process files of unknown provenance. [46] **[P]**

None of this changes what raw-files does: it refuses HE and HE\* files
([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).

### Patents: a legal question

JPEG XS has a royalty-bearing patent pool (Fraunhofer IIS and intoPIX,
administered by Vectis, announced 1 March 2022); rates are not public.
[37] **[S]** intoPIX describes TicoRAW as patented. [33] **[P]** An MIT or
Apache-2.0 crate with a JPEG XS decoder might still need a patent license
in some jurisdictions; copyright is a separate matter. **[I]** Whether
raw-files may ever decode HE is a legal question, not an engineering one; see
[open-questions.md](open-questions.md) and
[licenses-and-references.md](licenses-and-references.md).

## Levels, CFA, crop and white balance

### Black level

- **MakerNote 0x003D BlackLevel**, int16u[4], one value per CFA channel, in
  14-bit units: shift right by 14 − b, b being BitsPerSample, for 12-bit
  files. [1][11][15] **[S]** LibRaw divides by 4 for 12-bit files of
  bodies other than Coolpix. [5][6] **[S]** The value does not follow the
  bit depth: the 20 bodies with files of both depths write the same one at
  12 and at 14 bits. **[F]**
- **The unit is confirmed on the samples.** I decoded the 113 files of
  16-bit words and of Huffman data that hold the tag, 56 of 12 bits and 57
  of 14.
  In each picture I took the level that one sample in a thousand lies at or
  below, for the darkest place of the 2 × 2 tile. **[F]**
  - It lies within 10% below and 25% above the scaled level on 53 of the
    56 files of 12 bits, and on 53 of the 57 of 14.
  - On five others it is lower, by 12 to 69%. They were shot at ISO 6400
    and 12800, where noise reaches further down. On two files of the D500
    at 14 bits (2510, 2512) it is a third higher.
  - Read unscaled, the value would lie above it on all 56, by more than
    three times.
  - 22 pairs of a body and an ISO have files at both depths. The 14-bit
    level is 3.9 to 4.1 times the 12-bit one on 21, and 4.2 to 4.7 times
    on the D500's. Four of the pairs:

  | Body, ISO | Recorded | At 12 bits | At 14 bits |
  |---|---|---|---|
  | D850, 64 | 400 | 104 | 417 to 418 |
  | D750, 100 | 600 | 151 | 605 |
  | D4S, 280 | 768 | 195 | 782 |
  | Z 30, 100 | 1008 | 253 | 1013 |

  - The medium and small raws of the D500, D6, D850, Z 6 and Z 7 are 12-bit
    files like the others: their level is scaled too.
- **What raw-files gives.** The recorded numbers as they are, and the level
  on the samples' scale: the same at 14 bits, and a quarter at 12.
- **Which bodies write it.** 159 of the 289 files hold the tag, of 34
  bodies. The four values are equal in each. **[F]**

  | Value | Bodies |
  |---|---|
  | 400 | D5, D500, D850, D7500 |
  | 600 | D750, D810, D3300, D3400, D3500, D5300, D5500, D5600, D7200 |
  | 768 | D4S |
  | 800 | Nikon 1 J4, J5, S2 and V3 |
  | 1008 | D6, D780 and the 14 Z bodies |

  No other body of the 289 files writes it, the D600, D610, D3200, D5200,
  D7100, Df and Coolpix A among them. **[F]**
- **Channel order: the implementations disagree.** LibRaw reads the four
  values as fixed colors R, G1, G2, B, whatever the CFA layout. [6] **[S]**
  rawspeed stores them by position after setting an RGGB pattern [11]
  **[S]**, and rawler also stores them by position [14] **[S]**. The two
  readings agree on RGGB bodies. **[I]** So the difference matters only on a
  non-RGGB body that writes 0x003D. None does: all 159
  files that hold it are RGGB files with four equal values, so the order
  changes nothing. **[F]**
- **Bodies without 0x003D.** (Per-body values on this page are quoted from
  rawspeed's `cameras.xml` for cross-checking against samples, not for
  transcription into code.) rawspeed lists a black level of 0 for the D1
  to D3, D300, D700 and D7000 (the camera clipped or subtracted it). For
  bodies that do write the tag it lists 400 (14-bit) and 100 (12-bit) for
  the D850, and 1008 and 251–252 for Z bodies. [13] **[S]**
- **What raw-files gives for them.** For the D300S, D3200, D600 and D7100 it
  gives the 0 it measured on their files
  ([measured-levels.md](../measured-levels.md)), and for the others none.
- **Masked pixels.** NEFs are not known to carry usable optical-black
  margins; the per-body width trims in dcraw cut unusable columns, not
  calibrated black. **[I]**
- **Compact cameras.** None writes 0x003D. Seven files record one number in tag 0x0014
  ([its places](makernote-and-metadata.md#the-compact-cameras-0x0014)): **[F]**

  | Body | Recorded | Lowest sample in a thousand, darkest and brightest place |
  |---|---|---|
  | B700 (1621) | 200 | 198, 200 |
  | P950 (3806) | 200 | 213, 225 |
  | P1000 (3381) | 200 | 214, 225 |
  | P1100 (7689) | 200 | 248, 289 |
  | P7000 (598) | 0 | 0, 0 |
  | P7100 (585) | 0 | 1, 5 |
  | A1000 (4337) | 0 | 1, 1 |

  - **Its unit is that of the 12-bit samples**, where 0x003D's is that of 14 bits.
    A quarter of 200 would lie far below every sample of the first four. **[F]**
  - The P330's, P340's, P7700's and P7800's samples start near 200 too, at 214,
    206, 217 and 201 of 12 bits. I found no tag that records a level. The
    E-series and the P6000 record none that is known. raw-files gives none for
    these bodies.

### White level

- **Nominal**: 2^b − 1, so 4095 or 16383.
- **Practical saturation is lower and per body.** rawspeed lists, at 14 and
  12 bits: D3 and D700 15892 / 3972; D300 15236 / 3808; D850 15520 / 3880;
  Z 6 and Z 7 15520 / 3880; Z 8, Z 9, Z f and Z 6III 15892. [13] **[S]**
  These are quoted from rawspeed's `cameras.xml` for cross-checking against
  samples, not for transcription into code.
- LibRaw uses its maximum divided by 1.07 as a linear limit when it knows
  nothing better. [5] **[S]**
- In lossy files the curve's last value bounds the output.
  **[I]**
- **What raw-files gives.** No tag of a NEF file that it knows of records a
  white level. So it gives the level it measured, for the bodies it measured
  ([measured-levels.md](../measured-levels.md)).

### CFA pattern

- **Sources.** The raw IFD carries TIFF/EP CFARepeatPatternDim (0x828D)
  and CFAPattern (0x828E). dcraw and LibRaw read them; rawspeed ignores the
  tag and uses its camera list; rawler uses the tag only to find the IFD.
  [1][11][14] **[S]** Every public file has both but the two
  [scanner files](#scanner-files). CFAPattern is of type BYTE, but on
  the NRW files of the Coolpix P330, P340, P6000, P7000, P7100, P7700 and
  P7800, where it is UNDEFINED. **[F]**
- **What the tag says**, on the other 287 files: **[F]**

  | CFAPattern | Pattern | Files | Bodies |
  |---|---|---|---|
  | 0, 1, 1, 2 | RGGB | 260 | 72 bodies, the D2X and every Z body among them |
  | 1, 2, 0, 1 | GBRG | 12 | D2H, D2Hs, D40X, D60, D80, D90, D3000, D3100, D5000, Coolpix P6000 |
  | 2, 1, 1, 0 | BGGR | 11 | D1, D1H, D1X, D40, D50, D70, D70s, Coolpix E5400, E8400, E8800 |
  | 1, 0, 2, 1 | GRBG | 3 | D100 (2996), D200 (824, 8079) |
  | 5, 3, 1, 4 | yellow, cyan / green, magenta | 1 | Coolpix E5700 (4456) |

  Exif gives the codes for its own CFAPattern tag: 0 red, 1 green, 2 blue,
  3 cyan, 4 magenta, 5 yellow, 6 white. [45] (Table 13, p. 68) **[P]** That
  TIFF/EP's tag takes the same ones is **[I]**. No file holds 6. **[F]**
- **The tag is one row off on two bodies**, the P6000 and the E5700, each with
  one file: **[F]**

  | Body | The tag says | The samples have |
  |---|---|---|
  | Coolpix P6000 (651) | GBRG | RGGB |
  | Coolpix E5700 (4456) | yellow, cyan / green, magenta | green, magenta / yellow, cyan |

  - On the P6000 the two places the tag calls red and blue are alike, as two
    greens are. Over blocks of the picture their ratio spreads by 1%, and that
    of the other two by 24%.
  - On both, how each place's share of the light goes with the red, green and
    blue of the file's own JPEG gives the colors above.
  - LibRaw reports the same two patterns, and the tag's for each of the other
    283 mosaics. I ran it as a program.
  - raw-files gives the samples' pattern for these two, by the Model and the
    tag's value together.
- **rawspeed's camera list agrees** on every body that is not RGGB in the
  table, apart from the P6000, for which it was not read. It adds the
  Coolpix E5000, four colors like the E5700. [13] **[S]**
- **The pattern depends on the origin.** dcraw sets an RGGB pattern for the
  D200 together with a left margin of one column, which is GRBG at the
  visible origin and agrees with rawspeed's GRBG. [1][13] **[S]**,
  reconciliation **[I]** Any CFA statement must say whether it is relative
  to the raw origin or to the cropped one, and the pattern must be
  re-phased when a crop starts on an odd row or column.
- Read 0x828E when present, check it against the color count, and allow
  per-body overrides. **[I]**

### Crop

- **MakerNote 0x0045 CropArea**: int16u[4] = left, top, width, height.
  [15] **[S]** rawler uses it as the crop; LibRaw stores it as an inset
  crop. [14] **[S]**, [6] **[S]**
- **MakerNote 0x001B CropHiSpeed**: int16u[7], the crop mode (off, 1.3x,
  DX, FX uncropped and so on) plus sizes and offsets; the field order is in
  [makernote-and-metadata.md](makernote-and-metadata.md#84-image-dimensions).
  [15] **[S]**
- **Per-body trims.** dcraw and LibRaw trim the width per body (for
  example D3 and D700 by 4 with a left margin of 2, D600 and D800 by 46, D4
  and Df by 52) [1][7] **[S]**; rawspeed has similar crops, and none for
  most Z bodies (Z 9: 12 columns) [13] **[S]**.
- NEF has no equivalent of DNG's DefaultCrop: the crop comes from 0x0045.
  A body that writes none gives no crop
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
  Trims for such a body would be derived from its sample files, never from
  another decoder's table
  ([open-questions.md](open-questions.md#5-questions-settled-by-a-decision-or-by-the-code)).

### White balance

White balance is in MakerNote 0x000C, in the encrypted 0x0097 and, on
the compact cameras, in 0x0014; see
[makernote-and-metadata.md](makernote-and-metadata.md#6-white-balance). In
sNEF it is already applied to the data. [21] **[S]** The D1 needs the
scaling described under [Per-body quirks](#per-body-quirks).

## Decoder robustness checklist

Derived from the decoders' own guards and from past vulnerabilities; the
full history is in [security.md](security.md).

1. **Gate HE first.** Sniff `FF 10 FF 50` at every strip start and return a
   typed unsupported error. Never fall through to the Huffman decoder.
2. **Checked size arithmetic.** Compute W · H · b, ⌈W/10⌉ · 16 · H,
   ceil16(⌈14W/8⌉) · H and the other candidates with checked operations.
   Reject zero or absurd dimensions before allocating, and bound every
   allocation by the bytes present, never by W · H alone.
3. **Strips.** Honor each strip's own offset; check that every strip lies
   inside the file and that `rows · stride ≤ strip bytes`. LibRaw's
   reading of padded 12-bit rows had an out-of-bounds read here
   (CVE-2026-5342).
   [32] **[P]**
4. **The 0x0096 block**, or the D1X's 0x008C, **field by field.**
   Bounds-check the two version bytes, the 2110 bytes, the eight seed bytes
   and N. On a lossy file, check the 2N curve bytes too, and the two bytes
   at offset 562 where a split row is read. A lossless block is 46 bytes
   long and holds neither.
5. **The curve**, on a lossy file. Reject N = 0; require the block to hold
   all N values; require the anchors to tile L for a sparse one; reject a
   zero spacing, and a sample above the bit depth.
6. **Huffman.** Build the six fixed tables once. A code no file confirms
   ends the samples: nothing after it can be found. Two
   Huffman-style
   bugs in the LibRaw family, both in Foveon/X3F code and not NEF, show the
   class: CVE-2017-6890 (`foveon_load_camf()` in the separate
   LibRaw-demosaic-pack-GPL2 add-on, before 0.18.2) and CVE-2020-35531
   (`get_huffman_diff()` in `x3f_utils_patched.cpp`, Sigma X3F). [42] **[S]**
7. **End of data.** A bitstream that ends mid-image keeps the samples
   decoded so far. The rest are zero, and the image reports them as missing
   ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
   Never panic.
8. **Predictor and lookup.** Wrapping or checked arithmetic; count range
   violations instead of failing; clamp the curve index to the curve's
   length.
9. **Split.** Ignore a split row of H or more; switch tables at most once.
10. **sNEF.** Require an even W. No edge rule is needed for the samples as
    stored: the last pair has its own chroma.
11. **Byte order.** Read the TIFF structures and the MakerNote each with
    its own byte order.
12. **Test and fuzz.** No lint enforces "never panic" (see
    [ADR008](../../architecture-decisions/adr008-lints-and-panics.md)), so
    truncated and corrupted strips in the tests, and fuzzing of the decoder
    from tiny hand-built strips, carry that guarantee.

## Recommendation for raw-files

For the raw sensor data capability: **[I]**

- **Scope.** Decode the Huffman path (lossless, lossy type 1 and type 2,
  including split files), the uncompressed and packed layouts of DSLRs and
  Z bodies, and the compact cameras' layouts. Return sNEF as YCbCr
  with a documented flag. Refuse HE/HE\* with a typed error. Leave Coolpix
  diagnostic raws out.
- **Output.** The undemosaiced samples at raw dimensions, plus the crop,
  the CFA pattern stated relative to a named origin, and black and white
  levels. No dithering. Development to a linear image builds on this
  output ([ADR010](../../architecture-decisions/adr010-decoding-ends-at-a-linear-image.md)).
- **Dispatch.** Look for the HE markers first; then compute every size
  candidate; resolve ties with NEFCompression; use the Huffman path only
  for Compression 34713 when no size candidate matches. At 1.5 bytes per
  pixel under Compression 1, only the body tells the layouts apart.
- **Corrupt data.** Decode what can be decoded and report a count of range
  violations, as LibRaw does with its data-error flag, rather than
  returning different pixels silently.
- **Per-body values.** Derive black and white levels and CFA phases from
  sample files. A body that records no crop gives none.
- **Tests.** One sample per layout row above, plus truncated and corrupted
  variants; see [test-data.md](test-data.md).

## Open questions

These are also tracked in [open-questions.md](open-questions.md).

- **The levels of the sNEF's luma**, which no tag that I know of records.
- **Ten Huffman codes** that no file uses
  ([above](#what-each-code-means)).
- **The D1H's version bytes**, and what the 2110 bytes of the D1X's block
  and the 0x008C blocks that start with 0x49 hold.
- **NEFCompression 5**: which bodies write it, and how their samples lie.
- **The byte order of 0x0051** on a big-endian MakerNote, which no file has.
- **Lossless debut**: whether lossless compression first appeared on the
  D3 and D300.
- **An implementation conflict** to settle with samples: the sNEF
  conversion.
- **HE/HE\***: whether any work on it is ever in scope (a legal question).

## Sources

All retrieved October 2026, and [9], [19], [34] and [35] again in
December 2026.
Implementation sources are read only; see
[licenses-and-references.md](licenses-and-references.md). Entries marked
"search extract" were read only through search-result snippets.

[1] dcraw 9.28 (rev 1.478), dcraw.c — https://dechifro.org/dcraw/dcraw.c (`parse_makernote`, `nikon_load_raw`, `apply_tiff` case 34713, `packed_load_raw`, `identify`)
[2] LibRaw, decoders_dcraw.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/decoders_dcraw.cpp (`nikon_read_curve`, `nikon_load_raw`, `nikon_yuv_load_raw`)
[3] LibRaw, decoders_libraw.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/decoders_libraw.cpp (`nikon_load_padded_packed_raw`, `nikon_load_striped_packed_raw`, `nikon_14bit_load_raw`, `nikon_load_sraw`)
[4] LibRaw, tiff.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/metadata/tiff.cpp (`apply_tiff` case 34713, JPEG XS sniff)
[5] LibRaw, open.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/utils/open.cpp (`open_datastream`)
[6] LibRaw, nikon.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/metadata/nikon.cpp (`parseNikonMakernote`: 0x0051, 0x0093, 0x0096/0x008C, 0x003D, 0x0045)
[7] LibRaw, identify.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/metadata/identify.cpp (Nikon body rules, Coolpix flags)
[8] LibRaw, decoders_libraw_dcrdefs.cpp — https://raw.githubusercontent.com/LibRaw/LibRaw/master/src/decoders/decoders_libraw_dcrdefs.cpp (`nikon_he_load_raw`)
[9] LibRaw, Changelog — https://raw.githubusercontent.com/LibRaw/LibRaw/master/Changelog.txt ; tags 0.22.2 and 0.22.3: https://raw.githubusercontent.com/LibRaw/LibRaw/0.22.2/Changelog.txt , https://raw.githubusercontent.com/LibRaw/LibRaw/0.22.3/Changelog.txt ; releases: https://api.github.com/repos/LibRaw/LibRaw/releases
[10] rawspeed, NikonDecompressor.cpp — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/src/librawspeed/decompressors/NikonDecompressor.cpp
[11] rawspeed, NefDecoder.cpp — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/src/librawspeed/decoders/NefDecoder.cpp (`decodeRawInternal`, `D100IsCompressed`, `NEFIsUncompressed`, `NEFIsUncompressedRGB`, `DecodeNikonSNef`, `decodeMetaDataInternal`)
[12] rawspeed, RawImageDataU16.cpp — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/src/librawspeed/common/RawImageDataU16.cpp (dithered lookup)
[13] rawspeed, cameras.xml — https://raw.githubusercontent.com/darktable-org/rawspeed/develop/data/cameras.xml (Nikon modes, hints, CFA, crops, black and white levels)
[14] rawler (dnglab), nef.rs — https://raw.githubusercontent.com/dnglab/dnglab/main/rawler/src/decoders/nef.rs
[15] ExifTool, Nikon tags — https://exiftool.org/TagNames/Nikon.html
[16] ExifTool, Nikon.pm — https://raw.githubusercontent.com/exiftool/exiftool/master/lib/Image/ExifTool/Nikon.pm (`%nefCompression`)
[17] libopenraw, NEF format page — https://libopenraw.pages.freedesktop.org/formats/nef
[18] Leon Plickat, "Decoding Nikon NEF Files" — https://leon_plickat.srht.site/nikon-nef.html
[19] Bill Claff, "NEF Compression" — https://www.photonstophotos.net/NikonInfo/NEF_Compression.htm
[20] discuss.pixls.us, "Nikon: a specific raw sample wanted" — https://discuss.pixls.us/t/nikon-a-specific-raw-sample-wanted/5483
[21] RawDigger, "Nikon small raw internals" — https://www.rawdigger.com/howtouse/nikon-small-raw-internals ; summary: https://nikonrumors.com/2014/05/21/what-exactly-is-the-new-nikon-sraw-file-format.aspx/amp/
[22] Laurent Clévy, NEF notes v0.31 (2009) — http://lclevy.free.fr/nef/
[23] Nikon, D850 online manual, recording options — https://onlinemanual.nikonimglib.com/d850/en/07_recording_options_03.html
[24] DxO forum, "Nikon D850 RAW M size resolution is not recognized correctly" — https://forum.dxo.com/t/nikon-d850-raw-m-size-resolution-is-not-recognized-correctly/24178
[25] DPReview forum, "D850 M sRAW" — https://www.dpreview.com/forums/threads/d850-m-sraw.4204326/ ; Photography Life, Nikon D850 review p. 4 — https://photographylife.com/reviews/nikon-d850/4 (both search extracts only)
[26] Nikon, Z 7II/Z 6II online manual, technical notes — https://onlinemanual.nikonimglib.com/z7II_z6II/en/15_technical_notes_08.html
[27] Nikon online manuals, image size: Z 8 — https://onlinemanual.nikonimglib.com/z8/en/image_area_quality_and_size_30.html ; Z 6III — https://onlinemanual.nikonimglib.com/z6III/en/image_area_quality_and_size_34.html ; Z f — https://onlinemanual.nikonimglib.com/zf/en/image_area_quality_and_size_31.html
[28] RawTherapee issue #4801, "Support for Nikon Z7 uncompressed NEF files" (closed) — https://github.com/RawTherapee/RawTherapee/issues/4801
[29] RawDigger forum, Z 7II and D850 uncompressed packing — https://www.rawdigger.com/node/2454
[30] ExifTool forum, "Nikon now using little endian for maker note" — https://exiftool.org/forum/index.php?msg=23787
[31] rawmakase PR #412 (HE refused; LibRaw output on an ungated Z5 II) — https://github.com/pch/rawmakase/pull/412
[32] NVD, CVE-2026-5342 — https://nvd.nist.gov/vuln/detail/CVE-2026-5342 ; Debian tracker: https://security-tracker.debian.org/tracker/CVE-2026-5342
[33] intoPIX, TicoRAW in the Nikon Z 9 (press release, 2021-12-07) — https://www.intopix.com/blogs/post/TicoRAW-technology-added-with-High-Efficiency-RAW-recording-of-Nikon-Z-9-flagship-mirrorless-camera
[34] dnglab PR #835, "Add (experimental) Nikon HE compression Support" — https://github.com/dnglab/dnglab/pull/835
[35] LibRaw PR #826, "Add Nikon Z9 High-Efficiency (HE) RAW format support" — https://github.com/LibRaw/LibRaw/pull/826 ; LibRaw forum: https://libraw.org/node/2766
[36] JPEG XS, Bayer support — https://en.wikipedia.org/wiki/JPEG_XS ; Fraunhofer: https://www.digitalmedia.fraunhofer.de/en/mediainformation/trendbrochures/trendbrochure-2022/jpeg-xs-new-features.html ; CMainBayer amendment: https://knowledge.bsigroup.com/products/bs-iso-iec-21122-2-2024-amd-2-information-technology-jpeg-xs-low-latency-lightweight-image-coding-system-part-2-profiles-and-buffer-models-amendment-2-cmainbayer-profile
[37] JPEG XS patent pool — https://www.intopix.com/blogs/post/intoPIX-and-Fraunhofer-IIS-team-with-Vectis-to-offer-JPEG-XS-patent-pool-license ; https://jpegxspool.com/
[38] darktable, camera support — https://www.darktable.org/resources/camera-support/
[39] discuss.pixls.us, "Nikon Z series high efficiency support" — https://discuss.pixls.us/t/nikon-z-series-high-efficiency-support/50427
[40] HE decoding in Adobe software: bcgforums — https://bcgforums.com/threads/converting-nef-to-dng.29623/page-2 ; Capture One community — https://support.captureone.com/hc/es/community/posts/4415914839441-Nikon-Z9-RAW-NEF-High-Efficiency?page=4
[41] Third-party sample sweeps: storytold/photocraft #1310 (2026) — https://github.com/storytold/photocraft ; radialmonster/lightcraft #16 (2026-10-08) — https://github.com/radialmonster/lightcraft (search extracts only)
[42] NVD, Foveon/X3F Huffman-style vulnerabilities in the LibRaw family — https://nvd.nist.gov/vuln/detail/CVE-2017-6890 ; https://nvd.nist.gov/vuln/detail/CVE-2020-35531
[43] Licenses: LibRaw README — https://raw.githubusercontent.com/LibRaw/LibRaw/master/README.md ; dcraw COPYING (Debian) — https://sources.debian.org/src/dcraw/9.28-8/COPYING ; dnglab — https://github.com/dnglab/dnglab ; rawspeed — https://github.com/darktable-org/rawspeed ; rawloader — https://github.com/pedrocr/rawloader
[44] Nikon, Z 9 online manual, specifications — https://onlinemanual.nikonimglib.com/z9/en/specifications_348.html
[45] CIPA DC-008-Translation-2026, "Exchangeable image file format for digital still cameras: Exif Version 3.1" (January 2026), read December 2026 — https://www.cipa.jp/std/documents/download_e.html?CIPA_DC-008-2026-E
[46] LibRaw, README, "Public snapshots", read December 2026 — https://raw.githubusercontent.com/LibRaw/LibRaw/master/README.md

### Sample files

Files 5146, 5147 and 5148: the three CC0 Nikon Z 9 files of raw.pixls.us,
one per compression mode (lossless, High Efficiency\* and High Efficiency).
Their SHA-256 hashes and URLs are in
[test-data.md](test-data.md#21-the-ci-set). They were checked on 13 October
2026 by a structural walk of the IFD0 chain, the SubIFDs, the Exif IFD and
the MakerNote's PreviewIFD, reading each JPEG's marker segments to its frame
header and its last two bytes.
