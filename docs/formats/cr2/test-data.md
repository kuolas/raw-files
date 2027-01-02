# CR2: test data

Which public CR2 files there are, on what terms, and which can be sample files.
Back to [the CR2 overview](README.md).

The files of [the table below](#which-files-are-samples) are sample files. The tests check
what raw-files reads of them, the samples of the mosaics included. Those of the small raws
are not decoded yet. How a sample comes in is in
[sample-files.md](../sample-files.md).

## The files

The copy of raw.pixls.us has 138 CR2 files, from 5.54 to 59.07 MiB. Half of them
have 21.3 MiB or less. They are of 102 models, by the Model texts:

| Files each | Models |
|---|---|
| 5 | EOS 5D Mark IV |
| 4 | EOS 5D Mark II, EOS 6D, EOS 7D |
| 3 | EOS 50D, EOS 5D Mark III, EOS 5DS, EOS 5DS R, EOS 60D, EOS 6D Mark II, EOS 70D, EOS 7D Mark II, EOS 80D, EOS-1D Mark IV, EOS-1D X Mark II |
| 2 | EOS 40D |
| 1 | The other 86 |

Some of the 102 names are one camera sold under several, such as the EOS 600D and the EOS
REBEL T3i.

31 files are small raws. They are of the 16 models in the first four rows, each of which
has a mosaic too.

## The files' terms

raw.pixls.us lists 130 files as CC0, and 8 as CC BY-NC-SA 4.0. A file can also carry a
notice of its own, in its Copyright tag:

| The file's own notice | Listed as CC0 | Listed as CC BY-NC-SA 4.0 |
|---|---|---|
| None, or an empty one | 99 | 8 |
| `CC0` | 1 | |
| `All Rights Reserved`, in two spellings: 1280, 1586 and 2140 | 3 | |
| `All rights reserved. No replication without permission.`: 1294, 1295 and 1296 | 3 | |
| A name, a number or a web address | 24 | |

**Only a file that the site lists as CC0, and whose own notice is empty or `CC0`, can be a
sample.** The six that reserve all rights contradict the site's mark. They were measured
like the others, and no test reads them.

## Which files are samples

Small files that together show what a reader has to get right. Each row names what no
smaller file of the table shows:

| File | Model | MiB | What it shows |
|---|---|---|---|
| 2102 | EOS 40D | 5.54 | A small raw with its color at half the width. Its JPEG picture has the photo's size |
| 1230 | EOS DIGITAL REBEL XT | 7.11 | Orientation 8. A small picture of 8 bits |
| 1018 | EOS 20D | 7.14 | No 0xC640, and 0xC5D8 of 0. 160 bytes after the raw data |
| 6457 | EOS Kiss F | 9.00 | A DSLR of 12 bits whose small picture has 16 |
| 1794 | EOS 50D | 9.26 | The pattern 3 in 0xC5E0. A JPEG picture larger than the photo |
| 1767 | PowerShot G12 | 10.17 | A compact, with a masked border and an XMP packet |
| 2101 | EOS 40D | 10.43 | A mosaic of 14 bits. A small picture as stored. One byte after the raw data |
| 760 | PowerShot G9 | 12.00 | A compact without 0xC6C5 and without the MakerNote's ColorData |
| 1793 | EOS 50D | 12.52 | A small raw with its color at half the width and height |
| 1357 | PowerShot S100 | 12.85 | A GPS position. The pattern 3 on a mosaic |
| 1065 | EOS 7D Mark II | 14.09 | A raw directory with a size of its own |
| 1744 | EOS 1100D | 14.99 | A thumbnail with 14 bytes after it. A small picture with gains |
| 1277 | PowerShot G7 X | 17.22 | A second JPEG in two places. A count of 0 in 0xC640 |
| 1758 | EOS M10 | 21.83 | An EOS M body. A second JPEG beside a first of full size |
| 983 | EOS 5D Mark IV | 32.33 | A small picture of the whole sensor, with gains |
| 980 | EOS 5D Mark IV | 59.07 | Dual Pixel RAW, with five directories |

### What their raw data decodes to

My own [decoder](raw-data.md) gives these images. LibRaw's `unprocessed_raw`, run as a program,
gives the same samples for each that is no small raw. **[F]**

| File | Size | Components | Slices | Hash of the samples |
|---|---|---|---|---|
| 2102 | 1944x1296 | 3 of 15 bits, 2x1 | 4 | `a1ed0c39cd0356da` |
| 1230 | 3516x2328 | 2 of 12 bits | 2 | `5f55c21f1b9469ad` |
| 1018 | 3596x2360 | 2 of 12 bits | 1 | `20bfcfd03ec37915` |
| 6457 | 3948x2622 | 2 of 12 bits | 2 | `7b75cc388ef09535` |
| 1794 | 2376x1584 | 3 of 15 bits, 2x1 | 4 | `e5760653673ca70a` |
| 1767 | 3744x2784 | 2 of 12 bits | 2 | `d5e2266bd0665db0` |
| 2101 | 3944x2622 | 2 of 14 bits | 2 | `d5467de0da70ff47` |
| 760 | 4104x3048 | 2 of 12 bits | 2 | `ee20d24464ec8952` |
| 1793 | 3344x2178 | 3 of 15 bits, 2x2 | 8 | `875b7a2fe23ad8f8` |
| 1357 | 4160x3124 | 2 of 12 bits | 2 | `0f169e9592e64275` |
| 1065 | 4104x2736 | 3 of 15 bits, 2x2 | 6 | `5d9398fc3024c313` |
| 1744 | 4352x2874 | 4 of 14 bits | 3 | `fcd2debbd036fdd6` |
| 1277 | 5632x3710 | 2 of 12 bits | 1 | `e47b2d8a25669a60` |
| 1758 | 5280x3528 | 2 of 14 bits | 1 | `312a47092c94f887` |
| 983 | 6880x4544 | 4 of 14 bits | 2 | `a2e7761fff0d4b9a` |
| 980 | 6880x4544 | 4 of 14 bits | 2 | `f62ee9b96976b2cf` |
| 980, the second image | 6880x4544 | 4 of 14 bits | 2 | `01cd172c138c0a11` |

The hash is the 64-bit FNV-1a of the samples, each as two bytes with the low one first. A
mosaic's are in the order of the image. A small raw's are the luma, then the blue and then the
red differences, each plane in rows. The tests compute the same one from what
raw-files gives.

**File 980 is large, and is a sample like the others.** It is the one public file with a
second raw image, and the samples of other formats have larger files. A built file is to
stand beside it, for what 980 cannot show, such as a fifth directory without the two
tags.

## Two files of RawDB

[RawDB](https://rawdb.dnglab.org/) lists 138 files called `.CR2`. 135 are files of
raw.pixls.us, byte for byte, and one is the file 747, which has no TIFF header. The other
two are not on raw.pixls.us:

| File | MiB | Its own notice |
|---|---|---|
| `Canon_EOS_350D_alternate_model.CR2` | 7.53 | None |
| `RAW_CANON_POWERSHOT_SX60-HS.CR2` | 20.46 | `All rights reserved.` |

Both have the header, the four directories and the tags these notes describe. Each differs
from the 138 in other things: **[F]**

- **The EOS 350D's file has another order.** Its thumbnail comes first, then the raw data, the
  small picture and the JPEG picture. Its Model text is `Canon EOS 350D`, without DIGITAL.
- **A program rewrote the PowerShot's file.** Its XMP packet names Exiv2 as its writer, and
  has 2,378 bytes in place of 8,192. Its MakerNote no longer ends with its own offset.

They are in no count of these pages, and neither is a sample.

## What no public file shows

- a big-endian CR2, or another version than 2.0;
- a rating other than 0 in the XMP packet;
- a fifth directory in any other file than 980.
