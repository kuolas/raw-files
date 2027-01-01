# Levels measured on sample files

A mosaic is developed between two numbers: its black level, which is no
light, and its white level, from which a sample may be clipped. Many
files record only one of them, or none. raw-files then gives the level it
measured on sample files of the body
([ADR026](../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).

They are for NEF and ARW files alone. A DNG converted from one can have its
samples on another scale, and its specification says what its levels are
([DNG notes](dng/raw-data.md#7-the-levels)).

This page holds the procedure, the levels, and what each body's files
showed. The code's table
([`measured_levels.rs`](../../src/formats/raw_decoder/measured_levels.rs))
is written from section 2, and a test holds the two equal.

Where this page says *I* or *my*, it is me, Alvaro Kuolas, who maintains
raw-files. My own files stay private and are cited by count. A number such
as "file 916" is a file's id on [raw.pixls.us](https://raw.pixls.us/).
Claims carry the [confidence tags](README.md#how-a-facts-source-is-marked)
of the notes.

## Contents

- [1. The procedure](#1-the-procedure)
- [2. The levels](#2-the-levels)
- [3. What the files showed](#3-what-the-files-showed)
- [4. Bodies without a level here](#4-bodies-without-a-level-here)
- [5. What other readers say](#5-what-other-readers-say)

## 1. The procedure

A level is a fact that the files hold in their pixels. It needs no frame
shot for it, and it is never copied from another project's table
([ADR017](../architecture-decisions/adr017-per-body-tables-measured-by-the-project.md)).

1. **Group the files** by body, bit depth and compression, as
   `Camera::recorded_model`, `CameraSettings::raw_bit_depth` and
   `CameraSettings::raw_compression` give them. Lossy files are apart from
   lossless ones, because they clip at a step of their curve
   ([section 4](#4-bodies-without-a-level-here)).
2. **Decode each file** with raw-files. Leave out damaged files, and those
   that record no ISO. Count a shot once, also when two folders hold it.
3. **Leave the border out.** Take the `default_crop`. Without one, leave out
   64 columns and 16 rows on each side. Many bodies store columns of one
   constant number there, which look like a level.
4. **Count the samples of each value**, for each place of the 2 × 2 tile.
5. **Find where each place clips.** It is the lowest value that meets four
   conditions:
   - it is at 85% of the scale or above;
   - at least 50 samples have it;
   - those are at least ten times the median count of the 40 values in use
     below it;
   - of the samples at it or above, 99% are within 4% of the scale above it.

   The last one tells a clipped color from a bright, even subject.
6. **The white level is the lowest such value** of any place of any file of
   the group. So every sample below it measured light, in every file
   measured. A sample at it or above may be clipped.
7. **Look for a black level of zero** in each file's darkest block of 16 × 16
   samples of one place. Pass over a block whose samples are all equal, which
   is no picture. The file shows zero when at least half of them are
   0. The camera has then removed the black level, and cut what fell below.
8. **Record the ISO settings** of the files that clip. A level is given from
   the lowest to the highest of them, and for no other file.

**Why the lowest value.** The colors of one file, and the files of one body,
do not all clip at one value. A level above where some samples clip would
make those pass for measured. RawDigger's makers advise the same: "The
conservative approach is to consider the value that starts the overexposure
'structure' to be the maximum". [1] **[S]** The cost is the light that other
files still measure above it, 8% of the scale at most on these bodies.

**How many files.** Every group here has over 100 files that clip, at 11 ISO
settings or more. That is a judgment, and the D600 shows why it is not
lower. Its lowest value is in 28 of the 648 files that clip. **[F]** Three
files would most likely miss it.

## 2. The levels

On the scale of the samples. "Recorded" says that the body's files record a
black level, which raw-files reads.

| Model text | Bits | Compression | ISO | Black | White |
|---|---|---|---|---|---|
| `NIKON D300S` | 14 | Lossless compressed | 200 to 800 | 0 | 15226 |
| `NIKON D3200` | 12 | Lossy compressed | 100 to 6400 | 0 | 3785 |
| `NIKON D600` | 14 | Lossless compressed | 100 to 6400 | 0 | 15406 |
| `NIKON D7100` | 14 | Lossless compressed | 100 to 3200 | 0 | 16383 |
| `NIKON D7200` | 14 | Lossless compressed | 100 to 3200 | recorded | 16383 |
| `NIKON Z 9` | 14 | Lossless compressed | 64 to 25600 | recorded | 16277 |
| `ILCE-7M2` | 14 | Uncompressed | 64 to 6400 | recorded | 16383 |

## 3. What the files showed

All of it was measured on 22 December 2026. **[F]** The files are those of my
photo folders, my backups left out: every one of the D300S, D3200, D600 and
D7100, and of the Z 9 in this compression. Of the D7200 and the ILCE-7M2 I
took 400 each, spread evenly over theirs.

| Body | My files | That clip | Red clips at | Green | Blue | That show a black of 0 |
|---|---|---|---|---|---|---|
| D300S | 647 | 396 | 16383 | 15226 to 15857 | 16383 | 9 |
| D3200 | 3,351 | 2,177 | 3950 to 4095 | 3785 to 4095 | 3884 to 4095 | 79 |
| D600 | 1,371 | 648 | 15879 to 16383 | 15761 to 16383 | 15406 to 16383 | 54 |
| D7100 | 400 | 290 | 16383 | 16383 | 16383 | 72 |
| D7200 | 393 | 128 | 16383 | 16383 | 16383 | none |
| Z 9 | 1,018 | 280 | 16383 | 16307 to 16383 | 16277 to 16383 | none |
| ILCE-7M2 | 398 | 283 | 16383 | 16383 | 16383 | none |

- **Red and blue often clip above green.** RawDigger's makers explain it by
  "digital multiplication of data in red and blue channels by a number
  slightly higher than 1", which Nikon applies before the file is written.
  [1] **[S]**
- **The D600's values vary by file.** Blue clips at 15406 in 28 files and at
  15511 in 13, all below ISO 200. Nothing I measured says which file
  has which. Red clips at 15879 up to ISO 180, and at 16383 from ISO 200.
  **[F]**
- **The Z 9 clips at 16383, with a tail below it.** In 76 of its 280 files
  that clip, green's tail starts lower, down to 16307. Blue's starts at
  16277 in one file. **[F]**
- **The D3200 stores 12-bit samples behind a lossy curve**, so its values are
  steps of that curve. **[F]**
- **The black level of zero** shows at ISO 100 and at ISO 6400 on the D600,
  the D7100 and the D3200, and at ISO 200 and 250 on the D300S. **[F]**

**The public files agree.** No public file of these bodies that clips does
so below the body's level: **[F]**

- the D7100's file 1855 clips at 16383;
- the Z 9's file 5146 clips at 16383 in green and at 16381 in blue;
- the three 14-bit files of the D300S (3049, 3052 and 3053) clip at 15318 to
  15342 in green. They record no ISO, so raw-files gives them no level.

The public 14-bit files of the D600, the D7200 and the ILCE-7M2 do not clip,
nor does the D3200's one file.

## 4. Bodies without a level here

- **Bodies of which there are only public files.** Of the public files that
  raw-files decodes, there are one to eight of a body, at one to four ISO
  settings. That is too few to show the lowest value at which a body clips.
  None shows a black level of zero by the test of section 1. Such a body gives `None` for
  each level its files do not record.
- **Other depths and compressions of the seven bodies.** The D600's and the
  D7100's 12-bit files are public ones alone. Two of the 400
  files I took of the ILCE-7M2 are of 12 bits, too few for a row. By the test
  of section 1 they clip at 16360 and at 16372. **[F]** The
  [ARW notes](arw/raw-data.md#white-level) look for the highest value that
  many samples have, so they give others, 16376 and 16380. The ILCE-7M2's
  compressed files are two public ones. None of mine is compressed.
- **High Efficiency files**, of the Z 9 too. Their compression loses
  detail, and no file shows that they clip where the lossless ones do. None is
  measured yet
  ([#466](https://github.com/kuolas/raw-files/issues/466)).
- **ISO settings outside the range**, and files that record no ISO, such as
  those Nikon's DSLRs shoot at "Lo 1". The D800's public files at that
  setting clip lower in green, at 15758 to 15779, than in red and blue. **[F]**
- **Lossy files of a body measured on lossless ones.** They clip at the
  nearest step of their curve, which can be lower: **[F]**

  | Body | Lossless | Lossy |
  |---|---|---|
  | D750, 14 bits (898, 896) | 16383 | 16350 |
  | D750, 12 bits (897, 895) | 4095 | 4087 |
  | D7500, green, 14 bits (1534, 1533) | 16182 | 16154 |

A program that knows a level sets it with `Mosaic::set_white_level` or
`Mosaic::set_black_levels`.

## 5. What other readers say

This is a check, and no level above comes from it.

- **LibRaw 0.22.3's `raw-identify`**, run on one public file of each body,
  prints a "linearity limit". Its source sets it to the maximum it knows,
  divided by 1.07 ([NEF notes](nef/raw-data.md#white-level)). **[S]** That
  maximum would be:
  - 16383 for the D300S, the D7100, the D7200 and the Z 9, and 4095 for the
    D3200;
  - 15879 for the D600, where its red clips at ISO 100. Its blue clips lower
    in 96 of my files. **[F]**

  The ILCE-7M2's limit is 15360, the number its file records
  ([ARW notes](arw/raw-data.md#white-level)).
- **It prints no black level** for the D300S, the D3200, the D600 and the
  D7100, and the recorded one for the other three. **[S]**
- **rawspeed lists 15892** for the Z 9
  ([NEF notes](nef/raw-data.md#white-level)). **[S]** Samples above it still
  measured light in every file of mine, by the test of section 1. **[F]**

## Sources

Retrieved December 2026.

[1] RawDigger, "RawDigger Histograms: Overexposure Shapes" (26 February 2014) — https://www.rawdigger.com/howtouse/rawdigger-histograms-overexposure-shapes
