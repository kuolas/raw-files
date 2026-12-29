# DNG: test data

Which public DNG files show each layout, and which can be sample files. Back
to [the DNG overview](README.md).

## The files' terms

raw.pixls.us lists 257 of its 262 `.dng` files as CC0, and five as CC
BY-NC-SA 4.0 (612, 646, 657, 661 and 667). A file can also carry a notice of
its own. Among the CC0 ones:

| The file's own notice | Files |
|---|---|
| None, or an empty one | 235 |
| A copyright notice | 3 |
| Another Creative Commons license | 1 |
| Some other text | 18 |

raw.pixls.us lists its 17 GPR files as CC0 too, and none carries a notice of its
own.

The tables below name only CC0 files with no notice of their own. How a
sample comes in is in [sample-files.md](../sample-files.md).

## The sample files

The tests read sixteen of the public files, all CC0 with no notice of their
own. One of them is a GPR file. `scripts/fetch-samples.sh dng` downloads them,
and the rows of what they must give are in
[`tests/dng/`](../../../tests/dng/).

| File | What it shows | MiB |
|---|---|---|
| 2671 | One directory: a mosaic as lossless JPEG, and no preview | 0.4 |
| 2649 | A preview in pixels and one as JPEG; the raw data in tiles | 1.7 |
| 2908 | A GPR file, of a GoPro HERO7 Black: raw data in VC-5, and no preview | 2.9 |
| 7317 | Compression 7 as JPEG with loss | 1.2 |
| 7316 | Compression 7 as lossless JPEG, from the same camera, with a table | 2.2 |
| 7280 | 8-bit samples with a table, and no preview | 2.1 |
| 1988 | Converted from a NEF of a D80: a big-endian MakerNote in the private data of a little-endian file | 7.9 |
| 6584 | Linear raw of three samples, with a preview in pixels | 2.6 |
| 3215 | A big-endian file: linear raw of one sample, beside a 16-bit grayscale thumbnail | 9.2 |
| 2988 | The date in the first directory, beside an Exif directory; 8-bit samples with a table | 10.1 |
| 3974 | A first directory that leads to bytes that are none | 15.7 |
| 3229 | DNG 1.0: lossless JPEG that departs from the standard | 15.7 |
| 4169 | No Exif directory: the exposure is in the first one. The raw data in tiles, 12 bits packed | 17.6 |
| 2685 | A preview in pixels whose BitsPerSample is 8, 0, 8 | 17.8 |
| 6734 | Linear raw of three samples as one lossless JPEG with restart markers, and samples above its precision | 24.2 |
| 4264 | Linear raw of three samples in tiles of lossless JPEG, with predictor 7 and a table. A mask beside it | 27.8 |

The metadata in the rows was read with ExifTool 13.68 and exiv2 0.28.9, run on
each file. The previews and the directories come from a walk of the files
written apart from raw-files. A small file built in code,
[`tests/support/dng.rs`](../../../tests/support/dng.rs), has the layout of a
converted one. [`tests/support/raw_dng.rs`](../../../tests/support/raw_dng.rs)
builds files whose raw data is lossless JPEG of any shape or uncompressed samples
of any depth, in strips or tiles, as a mosaic or as linear raw. It can store the
samples in every order that the specification has. Both can have the 64-bit form.

One file of my own is committed: a DNG that Adobe's software made from an ARW of my
ILCE-7M2, stripped of its pixels
([the fixtures' page](../../../tests/fixtures/README.md#the-converted-ilce-7m2-file)).
No public file was converted from a Sony one.

The hashes of the samples in the rows are of what LibRaw 0.22.3 gives, run on
each file by hand. That of 6734 is of the same samples, with those above 12 bits
limited to 4095. No file shows what follows, which is checked on built files
alone:

- predictors 2 to 5, or bits left out of the samples;
- an active area with an odd corner;
- a black level that differs by row or column;
- levels that differ from one sample of a pixel to the next, or colors of linear
  raw in another order than red, green and blue;
- a staggered layout;
- an opcode list that ends inside an opcode;
- rows or columns in interleaved fields, the pixels of a tile in blocks, or a plane
  for each color;
- the 64-bit form of TIFF;
- uncompressed samples of 9, 11, 13 or 15 bits, or rows whose bits do not fill
  whole bytes.

## The smallest files of each layout

The table has the layouts of whole numbers stored without loss, 248 files.
The other twelve files are in
[raw-data.md, section 1](raw-data.md#1-the-layouts).

| Raw data | Files | Can be a sample | Smallest, with its size in MiB |
|---|---|---|---|
| Mosaic, 8 bits packed, with a table | 4 | 4 | 7280 (2.1) |
| Mosaic, 10 bits packed | 23 | 21 | 7279 (2.6), 1327 (4.0) |
| Mosaic, 12 bits packed | 50 | 46 | 7278 (3.1), 4354 (12.9, with a table) |
| Mosaic, 14 bits packed | 6 | 6 | 1589 (25.3) |
| Mosaic, 16-bit words, little-endian | 75 | 75 | 5098 (11.9) |
| Mosaic, 16-bit words, big-endian | 1 | 1 | 2318 (46.3) |
| Mosaic, lossless JPEG, two components | 55 | 39 | 2649 (1.7), 2599 (7.7, version 1.0) |
| Mosaic, lossless JPEG, one component of double rows | 8 | 8 | 2671 (0.4), 7316 (2.2, with a table) |
| Mosaic, lossless JPEG, in the piece's shape, 6 by 6 pattern | 1 | 1 | 2644 (19.8) |
| Four mosaics, lossless JPEG | 5 | 2 | 1753 (111.5) |
| Linear raw, three samples, 16-bit words | 4 | 3 | 6584 (2.6) |
| Linear raw, three samples, 12 bits packed | 1 | 0 | none |
| Linear raw, three samples, lossless JPEG | 2 | 2 | 1032 (23.0) |
| Linear raw, three samples, lossless JPEG with restart markers | 8 | 8 | 6734 (24.2) |
| Linear raw, one sample, 16-bit words | 3 | 3 | 3215 (9.2, big-endian) |
| Linear raw, one sample, lossless JPEG | 2 | 2 | 1087 (20.7) |

File 6757, of a Sigma sd Quattro, is the only one of its layout, and it
carries a notice of its own.
