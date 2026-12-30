# CR3: test data

Which public CR3 files there are, on what terms, and which can be sample files.
Back to [the CR3 overview](README.md).

The files of [the two tables below](#which-files-are-samples) are sample files,
which the tests read. None is committed. How a sample comes in is in
[sample-files.md](../sample-files.md).

## The files

The copy of raw.pixls.us has 110 CR3 files, from 5.03 to 70.08 MiB. Half of them
have 24.2 MiB or less. The names are the Model texts, as the files write them:

| Files each | Models |
|---|---|
| 8 | EOS 250D, EOS M6 Mark II, EOS R, EOS R5, EOS R6m2, PowerShot G5 X Mark II, PowerShot SX70 HS |
| 4 | EOS R10, EOS R50, EOS R5m2, EOS R6, EOS R6 Mark III, EOS R7, EOS R8, EOS RP |
| 3 | EOS M50 |
| 2 | EOS 850D, EOS 90D, EOS M200, EOS R100, EOS-1D X Mark III, PowerShot G7 X Mark III |
| 1 | EOS 200D II, EOS KISS M, EOS M50m2, EOS R3, EOS R50 V, EOS Rebel SL3, PowerShot V1 |

Some of the 29 names are one camera sold under several, such as the EOS 250D and
the EOS Rebel SL3.

## The files' terms

raw.pixls.us lists all 110 files as CC0. A file can also carry a notice of its own,
in its Copyright tag:

| The file's own notice | Files |
|---|---|
| Empty | 63 |
| CC0, written in several ways, such as `CC-0` | 37 |
| `CCO`, with the letter O | 4 |
| `CC BY-ND` | 2 |
| `COPYRIGHT 2022` | 2 |
| Two names | 2 |

The last three kinds are six files. None of them is a sample. `CCO` is likely
CC0 mistyped, which agrees with the mark that the site gives those files.

## Which files are samples

Small files that together show what a reader has to get right:

| File | Model | MiB | What it shows |
|---|---|---|---|
| 4659 | EOS R6 | 5.03 | C-RAW, the crop to APS-C, manual focus. Its notice is `CCO` |
| 4696 | EOS R5 | 6.65 | C-RAW, the crop to APS-C, one area in focus, a rectangle past the raw image |
| 8964 | EOS R6 Mark III | 6.74 | GPS tags beside the version, a record of type 14, no area in focus |
| 6408 | EOS R6m2 | 7.55 | Seven areas in focus |
| 4664 | EOS R | 7.63 | GPS tags beside the version, and an empty lens name |
| 4654 | EOS-1D X Mark III | 9.70 | A DSLR, with 525 focus areas |
| 8500 | PowerShot V1 | 10.89 | A PowerShot, and the one file of its version text |
| 4695 | EOS R5 | 10.89 | Dual Pixel RAW, with five tracks |
| 3382 | EOS 250D | 13.42 | The aspect ratio 1:1 |
| 3385 | EOS 250D | 13.78 | The aspect ratio 16:9 |
| 6587 | EOS R8 | 13.93 | HEVC pictures and no JPEG |
| 3384 | EOS 250D | 14.24 | The aspect ratio 4:3, cropped from 3:2 |

Four more things are shown by larger files:

| File | Model | MiB | What it shows |
|---|---|---|---|
| 4661 | EOS R6 | 9.36 | The smallest RAW, in the crop to APS-C. Its notice is `CCO` |
| 6645 | EOS R50 | 20.81 | The electronic shutter |
| 3332 | EOS KISS M | 26.30 | A picture style that the user defined |
| 5907 | EOS R10 | 28.76 | An orientation other than 1 |

The focus, the shutter and the picture style were read from each file's MakerNote.
The places and codes are those of ExifTool's documentation.

## What no public file shows

- a burst of pictures in one file;
- a box with size 0, or with a 64-bit size beside `mdat`;
- more than one sample in a track;
- a next directory after any of the TIFF blocks;
- XMP with a rating or any other property;
- a GPS position.
