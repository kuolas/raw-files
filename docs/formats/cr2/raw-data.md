# CR2: the raw data

How a CR2 stores the samples of its sensor, and what its numbers mean. Back to
[the CR2 overview](README.md), which says what the confidence tags mean and how files
are cited. Numbers in brackets point to the [Sources](licenses-and-references.md#sources).

I wrote a decoder for these notes, apart from raw-files, from the JPEG standard and the
files. It decodes all 138 files and the second raw image of file 980. Each statement with
[F] was checked with it, unless the sentence names another way.

## Contents

1. [The stream](#1-the-stream)
2. [From the stream to the image](#2-from-the-stream-to-the-image)
3. [Mosaics](#3-mosaics)
4. [The sensor's borders](#4-the-sensors-borders)
5. [ColorData](#5-colordata)
6. [The levels](#6-the-levels)
7. [The white balance](#7-the-white-balance)
8. [Small raws](#8-small-raws)
9. [The second raw image](#9-the-second-raw-image)

## 1. The stream

The strip of the [raw directory](container-and-previews.md#the-fourth-directory) is one
JPEG stream of the lossless process with Huffman codes, whose frame header is `SOF3`.
[6] (Annex H) **[P]** **[F]** On every file: **[F]**

- It has one scan, two tables of codes, predictor 1, and no point transform.
- It has no restart interval, and no other segment than `DHT`, `SOF3` and `SOS`.
- It starts with the strip and ends with it. The last sample ends in the last byte before
  the end marker, and the bits left over are ones.

There are five shapes: **[F]**

| Components | Sampling of the first | Bits | Files | What it is |
|---|---|---|---|---|
| 2 | 1x1 | 12 | 30 | A mosaic |
| 2 | 1x1 | 14 | 45 | A mosaic |
| 4 | 1x1 | 14 | 32 | A mosaic |
| 3 | 2x1 | 15 | 16 | A small raw |
| 3 | 2x2 | 15 | 15 | A small raw |

- **The first table codes components 1 and 3 of a mosaic**, and the second codes 2 and 4.
  On a small raw the first codes the luma, and the second the other two. **[F]**
- **Five pairs of tables** serve all the files. **[F]**
- **No sample passes the stream's precision.** **[F]** The mosaics use all of it. Of the 30
  files of 12 bits, 21 have a sample of 4095. Of the 77 of 14 bits, 38 have one of 16383.
  The luma of the small raws stays far below 32767, and ends at 14708. **[F]**

## 2. From the stream to the image

A decoder adds each difference to its prediction, modulo 65,536. Then it lays the samples by the slices. On a
small raw it last takes [the units](#the-planes) apart.

### How a sample is predicted

Predictor 1 takes the sample to the left, of the same component. The first sample of a
line takes the first of the line above. In the first line, the first sample of each component
takes half the range: 2048, 8192 or 16384. [6] (H.1.2.1) **[P]**

- **The stream is a row of units.** A unit has one sample of each component of a mosaic, and
  four or six samples of a small raw. [6] (A.2.3) **[P]**
- **A line has as many units as the frame header has columns.** On a small raw it has half as
  many, since a unit is two pixels wide. With 2x2 sampling one line of units stands for two lines
  of the frame header. **[F]**
- **A line is the frame header's, and not the image's.** The two differ on
  [six mosaics](#the-frame-header-is-not-always-the-image) and
  [nine small raws](#the-frame-header-of-a-small-raw). **[F]**
- **With 2x2 sampling, Canon departs from the standard.** Each unit has four luma samples,
  in two rows. In the standard, a sample of the second row is predicted from its left
  neighbor in that row. [6] (A.2.3, H.1.2.1) **[P]** Canon predicts each from the one
  before it in the stream. So the third comes from the second, and the first of the next unit
  from the fourth. Only the first luma sample of a line is predicted from above, from the first
  one of the line before. **[F]**

The files leave no choice. I decoded the small raws in four ways. A line was the frame's
or the image's, and the prediction was Canon's or the standard's: **[F]**

| Files | The way above | Canon's prediction, lines of the image | The standard's prediction |
|---|---|---|---|
| The 9 of 2x2 whose frame is not the image's | No sample past 15 bits | 606,358 to 24,587,099 past them | 712,433 to 24,247,247 |
| The other 6 of 2x2 | No sample past 15 bits | The same way | 2,049,016 to 4,448,498 |
| The 16 of 2x1 | No sample past 15 bits | The same way | The same way |

### How the samples fill the image

**The samples fill vertical slices**, one after the other, from left to right. Each is
filled row by row, from top to bottom. [1] (3.1) **[S]** **[F]** The tag 0xC640 has
[three numbers](container-and-previews.md#the-fourth-directory): the count of slices less
one, the width of each but the last, and the last one's width.

| The count in 0xC640 | Mosaics | Small raws |
|---|---|---|
| No such tag | 2 | |
| 0 | 26 | |
| 1 | 49 | |
| 2 | 30 | |
| 3 to 10 | | 31 |

- **Without the tag, and with a count of 0, there is one slice** of the whole width. **[F]**
- **With a count of 0 the last width can be wrong.** On the PowerShot G16 (1114) and the
  S120 (1694) it is 4176, and the sensor is 4192 wide. The samples fill 4192 columns. **[F]**
- **The widths count samples, and not pixels.** On a mosaic the two are the same. On a
  small raw the widths add up to twice the image's width with 2x1, and to three times with
  2x2. Each width holds whole units of 4 or 6 samples. **[F]**
- **The height of a slice** is the image's. With 2x2 it is half of it, since a row of units
  has two rows of pixels. **[F]**

### The frame header is not always the image

Only the count of samples is the image's, on all 138 files. **[F]** So a reader takes the
samples in their order, and lays them by the slices and the
[sensor's size](#4-the-sensors-borders). **[I]**

On a mosaic, the columns times the components are the sensor's width on 101 files. On
six they are twice the width, and the lines are half the rows. **[F]** These are 980, 983 and
986 (EOS 5D Mark IV), 1625 (6D Mark II), 2083 (5DS) and 2974 (5DS R). The published
description has the first rule for every file. [1] (3.3) **[S]**

## 3. Mosaics

107 files. **[F]**

- **raw-files gives the samples of all 107** as that decoder does, bit for bit, and damage
  on none. It was written from these notes. **[F]**
- **LibRaw gives the same samples**, run as a program, over the whole grid. They are equal
  on 106 files, on both images of file 980, and on the two
  [files of RawDB](test-data.md#two-files-of-rawdb). **[F]**
- **On the EOS-1D Mark III (2037) LibRaw moves the image.** Its samples are those of the
  file, each two columns further left. The first two of a row go to the end of the row
  above. LibRaw leaves out the first two of the file, and its last two are 0. **[F]**
  - That is where their light comes from. The first two columns are bright, with means of 2159
    and 1941 beside dark columns of 1025. They follow the end of the row above, with a
    correlation of 0.99. **[F]**
  - But the borders that the file records fit the file's own placement. I compared the JPEG
    picture with the samples at 12 places. It lies 0.06 pixels from those borders. In
    LibRaw's image it would be 1.94 pixels off. **[F]**
  - So raw-files keeps the samples where the file has them. Nobody should take these two
    columns for dark ones. **[I]**

**The pattern** is the tag 0xC5E0. It names the four colors from the first stored column and
row: 1 is red, green, green, blue, and 3 is green, blue, red, green. I checked it against
the colors of the JPEG picture, in cells of 64 pixels. Of the four possible patterns, the
one that the tag names follows the picture best, on every mosaic. 80 files have 1, and 27
have 3. **[F]**

## 4. The sensor's borders

The MakerNote's [SensorInfo](makernote-and-metadata.md#5-the-sensors-size-and-the-pictures-place)
gives the size of the stored image, on all 138 files. **[F]**

**Its borders are the rectangle that the JPEG picture shows.** I compared the two at up
to nine places of each file: **[F]**

| Files | What the comparison showed |
|---|---|
| The 74 mosaics whose places agree within one pixel | The middle of the offsets is at most 0.71 pixels, but for 1.62 on the EOS-1Ds Mark II (135) |
| The 33 other mosaics | The places do not agree, since the two differ in scale or in shape. Many of these cameras correct the lens in the JPEG |
| The 31 small raws | The middle of the offsets is at most 1.02 pixels |

**The masked border bounds pixels without light.** 19 files set it. Their samples there have
a mean of 127.0 to 129.7 on the 17 files of 12 bits. Where these record a black level, it is
128. On the two of 14 bits the mean is 507.2 and 509.6, and the black level is 512. **[F]**

- It is a narrow part of what is dark: four columns on seven files, 42 columns on two, and
  2 to 16 rows on ten. **[F]**
- **It is not the area that saw light.** No number of a CR2 gives that area. **[F]** So a
  reader has only the picture's rectangle. **[I]**
- **The columns left of the picture are not all dark.** On many files light reaches the
  last of them, 10 to 20 columns before the border. **[F]**

## 5. ColorData

The record ColorData (0x4001) of Canon's MakerNote holds the levels and the white balances.
137 files have it, and the PowerShot G9 (760) has none. It is a list of 16-bit numbers, and
its first is a version. ExifTool's documentation gives the place of each level. [4] **[S]**

I took the places from it, and ran ExifTool on the 138 files to see which it uses. It finds
them in the places of this table on every file. **[F]** The index counts 16-bit numbers from
0. The black level is the record's average where it has one, as
[section 6](#the-black-level) explains. The last two columns say on how many mosaics the
samples agree, of those that could show it. A black level agrees within 2.5, and a balance
within 10%. **[F]**

| Version | Numbers | Files | As shot | Average black | Four blacks | Normal white | Specular white | Black agrees | Balance agrees |
|---|---|---|---|---|---|---|---|---|---|
| None | 582 | 4 | 25 | | | | | | 2 of 2 |
| None | 653 | 2 | 34 | | | | | | 1 of 1 |
| 1 | 796 | 5 | 63 | | 196 | | | 5 of 5 | 5 of 5 |
| 2 | 674 | 1 | 63 | 231 | | | | 1 of 1 | |
| 3 | 692 | 2 | 63 | 231 | | | | 1 of 1 | |
| 4 | 702 | 1 | 63 | 231 | 692 | 696 | 697 | 1 of 1 | 1 of 1 |
| 5 | 1227 | 5 | 63 | 231 | 692 | 696 | 697 | 5 of 5 | 4 of 4 |
| 6 | 1250 | 7 | 63 | 231 | 715 | 719 | 720 | 3 of 3 | 2 of 2 |
| 7 | 1251 | 3 | 63 | 231 | 715 | 719 | 720 | 3 of 3 | 3 of 3 |
| 7 | 1337 | 7 | 63 | 231 | 715 | 719 | 720 | 3 of 3 | 2 of 2 |
| 7 | 1338 | 3 | 63 | 231 | 715 | 719 | 720 | 3 of 3 | 2 of 2 |
| 9 | 1346 | 5 | 63 | 231 | 719 | 723 | 724 | 3 of 3 | 2 of 2 |
| 10 | 1273 | 2 | 63 | 251 | 479 | 483 | 484 | 2 of 2 | 2 of 2 |
| 10 | 1275 | 2 | 63 | 251 | 479 | 483 | 484 | 2 of 2 | 2 of 2 |
| 10 | 1312 | 8 | 63 | 276 | 504 | 508 | 509 | 6 of 6 | 4 of 4 |
| 10 | 1313 | 10 | 63 | 276 | 504 | 508 | 509 | 6 of 6 | 3 of 3 |
| 10 | 1316 | 1 | 63 | 276 | 504 | 508 | 509 | 1 of 1 | |
| 11 | 1506 | 7 | 63 | 276 | 728 | 732 | 733 | 5 of 5 | 3 of 3 |
| 12 | 1560 | 6 | 63 | 326 | 778 | 782 | 783 | 2 of 2 | 1 of 1 |
| 13 | 1592 | 11 | 63 | 326 | 778 | 782 | 783 | 5 of 5 | 4 of 4 |
| 14 | 1353 | 7 | 63 | 326 | 556 | 560 | 561 | 7 of 7 | 5 of 5 |
| 15 | 1602 | 10 | 63 | 326 | 778 | 782 | 783 | 8 of 8 | 7 of 7 |
| -3 | 2560 | 22 | 71 | | 264 | | 662 | 21 of 22 | 17 of 17 |
| -4 | 2560 | 6 | 71 | | 333 | 1385 | 1386 | 6 of 6 | 6 of 6 |

- **The length tells the layout, or the version does.** The records of 582 and 653 numbers
  have no version: their first number differs from file to file. Version 10 has two
  layouts, which the length tells apart. **[F]**
- **Versions -3 and -4 are stored as 5,120 bytes**, of type UNDEFINED. They are those of the
  PowerShots and of five EOS M bodies. **[F]**
- **The one that does not agree** is close. On a PowerShot G1 X Mark II (2186) the masked
  border is 4.8 below the level. **[F]**
- **The two multiple exposures are left out** of the balances, which
  [do not apply to them](#multiple-exposures).

**raw-files reads the 24 layouts of the first table**, each by its version, its count of
numbers and its type. A record of another layout gives no level and no white balance. I ran
ExifTool on all 138 files to compare. On the 107 mosaics the levels are the same, and so is
the white balance, but for the two multiple exposures, where raw-files gives none. **[F]**

These versions are documented, and no CR2 of the 138 has them. So raw-files does not read
them. ExifTool's documentation names
bodies that write CR3 for all of them. [4] **[S]**

| Version | As shot | Four blacks | Normal white | Specular white |
|---|---|---|---|---|
| 16 to 19 | 71 | 329 | 796 | 797 |
| 32, 33 | 85 | 343 | 810 | 811 |
| 34, 48 | 105 | 363 | 640 | 641 |
| 64 to 67 | 105 | 383 | 660 | 661 |

## 6. The levels

### The black level

ColorData records it in up to two ways. ExifTool calls them AverageBlackLevel and
PerChannelBlackLevel. [4] **[S]**

- **The average is where the dark columns sit**, at all four places of the pattern. **[F]**
  It is one number four times, on every file that has it. **[F]**
- **The four are one for each color**: red, the green of red's rows, the green of blue's
  rows, and blue. They are not in the order of the places when the pattern is 3. **[F]**
- **The samples no longer have the differences between the four.** I measured the dark columns
  of 88 mosaics. Half of them are within 0.63 of the mean of the four, at every place. Against
  each color's own number it is 0.89. **[F]**

So the camera seems to measure the four, and to even them out before it writes the samples.
**[I]** The highest samples show it best. 17 files have blacks that differ, and two
places or more that clip below the end of the scale. Add the value at which a color clips and its
black level. On each of the 17 the sum is the same for every color that clips: **[F]**

| File | The four blacks | Where red, green, green and blue clip | The sums |
|---|---|---|---|
| 1227, EOS Rebel T2i | 2046, 2046, 2050, 2050 | 15305, 15305, 15301, 15301 | 17351 |
| 1202, EOS Digital Rebel XSi | 1023, 1022, 1025, 1024 | 16088, 16089, 16086, 16087 | 17111 |

On the eight of the 17 that have the pattern 3, the order of the places breaks the sum.
**[F]**

**What to subtract** is therefore one number for every place: the average, and the mean of the
four where a record has no average. **[I]** The four differ by 5 at most, and by none on
55 of the 98 mosaics that record them. **[F]**

- **The level changes with the ISO setting** on newer bodies. On those of versions 13 and 15
  it is about 512 at ISO 100 and 2048 at ISO 400 and above. **[F]** So it is the file's, and
  not the body's.
- **Version 5 counts on a scale of 14 bits.** The EOS 1000D and its two other names store
  12 bits. Their dark columns are at 255.9, 255.7 and 255.5, and the record says 1023, 1023
  and 1022. Its levels have to be divided by 4. **[F]** The EOS 450D has the same version and
  14 bits, and its levels are on the samples' scale. **[F]**
- **Nine mosaics record no four blacks.** Two of them, of versions 2 and 3, record the average.
  The other seven have no black level. **[F]** They are the EOS 20D, the 350D under three
  names, the EOS-1D Mark II, the EOS-1Ds Mark II and the PowerShot G9.

### The white level

ColorData records two: NormalWhiteLevel, and a higher one that ExifTool calls
SpecularWhiteLevel. [4] **[S]**

**Neither is where the samples clip.** 57 mosaics record the higher one and have clipped
samples. I looked for the lowest value at which a place clips, much as in the
[procedure for measured levels](../measured-levels.md#1-the-procedure). Against it, the
higher level is: **[F]**

| The higher white level is | Files | Which |
|---|---|---|
| Below, by less than 2% of the scale | 11 | DSLRs from the EOS 550D to the 5DS, and the EOS M2 |
| Below, by 4% to 9% | 15 | DSLRs |
| Below, by 9% to 15% | 6 | The EOS 5D Mark IV, 77D, 200D and 1D X Mark II |
| Below, by 21% to 39% | 8 | The EOS 80D and 800D at ISO 100, PowerShots, EOS M3 and M5 |
| The same | 3 | 165 (EOS-1Ds Mark III), 1208 (1300D) and 6457 (1000D), which clip at the end of the scale |
| Above, by 8.4% | 1 | 1792 (EOS 50D at ISO 100) |
| Above, by 0.3% | 1 | 1427, a multiple exposure |
| On another scale | 12 | PowerShots of 12 bits |

- **So on most files it is a cautious level.** No sample below it is clipped. But the
  samples can still tell light apart above it, on some files over a third of the scale. **[F]**
- **On the EOS 50D it is wrong.** File 1792 clips at 13141, 13191, 13432 and 13433, and
  records 14000 and 14512. A reader that takes the recorded level leaves clipped samples
  unmarked. **[F]**
- **On PowerShots of 12 bits it is no level of the samples.** It is 10121 to 11905, and the
  samples end at 4095. Their black level is on the samples' scale all the same. **[F]**
- **It is no constant.** The 93 mosaics that record it have 46 values. An EOS 7D has 12279 at
  ISO 100, and another has 11222 at ISO 1250. **[F]**
- **NormalWhiteLevel is lower still**, by 512 on 45 files and by 413 to 1353 on 19. On seven
  the two are equal. **[F]**

These are single files, and a level that holds for a body needs more of them. **[I]**

## 7. The white balance

**The balance that the photo was taken with** is the set that ExifTool calls
WB_RGGBLevelsAsShot. [4] **[S]** Its four numbers are for red, the two greens and blue, in
that order with both patterns. **[F]**

I checked it where the JPEG picture is neutral. There, the samples less the black level have
to come out neutral once they are multiplied. 80 files with a
ColorData have enough such places. The recorded gains fit within 5% on 75 of them, and within 10% on 78. **[F]** The other two are the
multiple exposures.

### Multiple exposures

986 (EOS 5D Mark IV) and 1427 (EOS 6D) are the only two. The MakerNote's
[MultiExp](../cr3/makernote-and-metadata.md#11-the-picture-style-and-the-processing) says so.
**[F]**

**The samples of file 986 are balanced already.** There, neutral places need
gains of 1.00 and 0.99. ColorData still records 2.03 and 1.34. **[F]** The source of dnglab's
decoder says the same of them in general. [7] **[S]** The JPEG picture of file 1427 is black
and white, so it cannot show it. **[F]** So all multiple exposures seem to be balanced. **[I]**

So a reader that multiplies by the recorded gains balances the photo twice. **[I]**

### The PowerShot G9

File 760 has no ColorData. Its balance is in the record WBInfo (0x0029), which holds a set for
each setting, in the order green, red, blue, green. [4] **[S]** The setting is the eighth
number of the record ShotInfo (0x0004). Here it is 15.

The set that starts 264 bytes into WBInfo gives 2.06 and 1.98. Its four numbers are of 32 bits.
Neutral places need 2.05 and 1.98. **[F]** That 15 leads to this set is what the source of
dnglab's decoder says. [7] **[S]** One file shows it.

The record has two sets for each of ten settings, and the documentation names the first of
each. [4] **[S]** raw-files reads that one where ShotInfo has the code of the same name:

| The code in ShotInfo | The name | Where its set starts, in bytes |
|---|---|---|
| 0 | Auto | 8 |
| 1 | Daylight | 40 |
| 2 | Cloudy | 72 |
| 3 | Tungsten | 104 |
| 4 | Fluorescent | 136 |
| 5 | Flash | 200 |
| 15 | Custom 1 | 264 |
| 16 | Custom 2 | 296 |
| 17 | Underwater | 232 |

Only the row of 15 is confirmed by a file. The others are documented only. **[S]** The set at
168 is for a fluorescent lamp of high color temperature, and no code has that name. **[S]**

### The balance that the camera applied

ColorData has one more set, whose two greens are 1170. ExifTool lists it as unknown. Every
file of versions 6 to 15 has it, and so has the small raw of version 3. No other does. **[F]**

| Versions | Index |
|---|---|
| 3, on the small raw alone, and 6, 7 and 9 | 78 |
| 10, of 1273 and 1275 numbers | 98 |
| 10, of 1312, 1313 and 1316 numbers, and 11 | 123 |
| 12 to 15 | 128 |

**1024 divided by each number is a gain that the camera applied** to the signal above black:
**[F]**

- **In the [small picture](container-and-previews.md#7-the-small-picture)** of a mosaic. It
  gives the three gains of all 57 pictures that have any, within 0.6%. That is why their green has
  0.875, which is 1024 / 1170.
- **In a [small raw](#the-balance-in-the-numbers).**

Of the 50 mosaics whose small picture has no gains, 48 do not have the set. The other two are
the multiple exposures. **[F]**

## 8. Small raws

31 files, of 16 bodies. Canon calls them sRAW and mRAW. LibRaw's `unprocessed_raw` does not
give their samples. **[F]**

### The planes

Each unit of the stream has the luma samples of two or four pixels, and then one sample of
each of two color differences. [1] (3.2) **[S]** **[F]**

| Sampling | A unit, in the order of the stream | Pixels |
|---|---|---|
| 2x1 | Luma left and right, blue, red | 2 wide, 1 high |
| 2x2 | Luma of the upper row, left and right. Then of the lower row. Blue, red | 2 wide, 2 high |

So the luma has the image's size. The two differences have half its width, and with 2x2 half
its height too. The first follows the blue of the JPEG picture, and the second the red, on
every file. **[F]**

### The frame header of a small raw

On nine files of 2x2, the frame header's size is not the image's: **[F]**

| Files | The frame header | The image |
|---|---|---|
| 785, 800, 1059 and 1065 (EOS 70D, 6D, 1D X Mark II and 7D Mark II) | 2736x4104 | 4104x2736 |
| 982 (EOS 5D Mark IV) | 2520x6720 | 5040x3360 |
| 2084 and 2975 (EOS 5DS and 5DS R) | 3888x7200 | 6480x4320 |
| 1295 (EOS 80D) | 4032x3402 | 4536x3024 |
| 1624 (EOS 6D Mark II) | 3888x3770 | 4680x3132 |

Both have the same number of pixels. The frame header's columns say
[where a line of the stream starts](#how-a-sample-is-predicted), and nothing of the image. On
all nine the raw directory has a size of its own, which is the image's. **[F]**

### What the numbers are

**They are linear.** I compared them with the small picture of the same file, which is
linear on a mosaic. One straight rule turns the planes into its red, green and blue, on
28 of the 31 files, with a correlation above 0.997. An exponent fitted to it is 0.997 to 1.002.
**[F]** On the other three, of the EOS 80D and 50D, the two pictures do not lie alike on the
photo. **[F]**

The measured factors are close to those of the luma in JPEG files. **[F]** So, with R, G and B
linear and balanced: **[I]**

- luma = 0.299 R + 0.587 G + 0.114 B, and on the EOS 40D 512 more;
- the blue sample = 16384 + (B - luma) / b;
- the red sample = 16384 + (R - luma) / r.

| Bodies | b | r |
|---|---|---|
| EOS 50D, 5D Mark II, 7D, 60D and 1D Mark IV | 7.09 | 5.61 |
| The other 11 | 1 | 1 |

- **7.09 and 5.61 are four times the factors of JPEG's Cb and Cr**, which are 1.772 and 1.40.
  [1] (3.2.1) **[S]** The measured factors are 7.12 to 7.47 and 5.59 to 6.30 on the five bodies.
  On the others they are 0.98 to 1.13 and 0.99 to 1.10. **[F]** The published description quotes 7.090 and 5.598 for the first kind, from the source
  of dcraw. [1] (3.2.2) **[S]**
- **The zero of both differences is 16384**, half the range. The same rule puts no color at
  8 below it to 2 above, and at 1 to 4 below on half of the files. **[F]** The differences seem
  to be rounded down. **[I]**
- **The black level is gone from the luma**, but for the EOS 40D. On that body (2102) the
  lowest luma is 534, and the line through a mosaic of the same scene meets zero at 512. On
  the other 30 the lowest is 0 to 36. **[F]** ColorData still records the sensor's black
  level. **[F]**
- **The luma has no recorded white level.** On seven files it stops at one value: 12932, 13450, 13920
  or 14708. **[F]**

### The balance in the numbers

**A white balance is in them, and it need not be the one as shot.** **[F]** It is the one of
[the set with greens of 1170](#the-balance-that-the-camera-applied).

Eight bodies have a mosaic of the same scene, for 12 of the small raws. Between the two,
green has 0.82 to 0.92. The gains of red and blue over green are: **[F]**

| Small raw | Measured | By the set of 1170 | As shot |
|---|---|---|---|
| 2102, EOS 40D | 1.39, 2.33 | 1.40, 2.32 | 1.64, 1.91 |
| 1594, EOS 5D Mark II | 1.53, 2.99 | 1.55, 2.97 | 1.97, 2.28 |
| 1595, EOS 5D Mark II | 1.52, 2.99 | 1.54, 2.96 | 1.97, 2.28 |
| 1794, EOS 50D | 1.94, 1.53 | 1.95, 1.55 | 1.96, 1.54 |
| 800, EOS 6D | 2.18, 1.39 | 2.17, 1.40 | 1.92, 1.69 |
| 801, EOS 6D | 2.18, 1.39 | 2.17, 1.40 | 1.92, 1.69 |
| 1065, EOS 7D Mark II | 2.11, 1.57 | 2.12, 1.57 | 2.12, 1.57 |
| 1066, EOS 7D Mark II | 2.11, 1.57 | 2.11, 1.57 | 2.11, 1.57 |
| 1623, EOS 6D Mark II | 1.93, 1.87 | 1.93, 1.88 | 2.03, 1.77 |
| 1624, EOS 6D Mark II | 1.94, 1.88 | 1.94, 1.87 | 2.04, 1.77 |
| 2085, EOS 5DS | 1.87, 2.31 | 2.02, 2.23 | 2.02, 2.22 |
| 2975, EOS 5DS R | 1.54, 2.94 | 1.58, 2.89 | 1.68, 2.66 |

- **The set of 1170 fits within 1.5% on ten of the 12**, and the balance as shot on
  three. **[F]** On file 2975 the set is 2.7% off.
- **On file 2085 neither fits**, by 7%. Its neutral places do fit both, within 1.3%. So the scene
  next to it seems to differ. **[F]** **[I]**
- **Neutral places of the JPEG picture** tell it on 20 files. The set fits within 2% on 17, and
  within 6% on all. **[F]**
- **24 of the 31 files were tested** in one way or both. The other seven have the set too, and
  nothing showed whether it fits. They are 129, 130, 772, 773, 994, 995 and 2976. **[F]**

To get the photo as it was taken, a reader divides by the applied gains, and multiplies by those
as shot. **[I]**

### How sure this is

No other program gives these samples as they are stored. So the decoding rests on three
checks, which all 31 files pass: **[F]**

1. The stream is used up exactly at its end marker.
2. Every sample fits 15 bits.
3. The luma agrees with the JPEG picture. Over cells of 32 pixels, the order from dark to
   bright has a correlation of 0.959 to 0.9996.

## 9. The second raw image

File 980 (EOS 5D Mark IV) has one, for Dual Pixel RAW. It is a mosaic like the first: the same
size, slices, pattern and shape of stream, in
[a directory of its own](container-and-previews.md#which-directory-has-raw-data). The decoder
and LibRaw give the same samples of it. **[F]**

- **It has the same black level**: its dark columns are at 511.8, and the first image's at
  511.9. **[F]**
- **Its signal above black is 0.50 of the first's**, in the mean. **[F]** So it seems to have the light of one
  half of each pixel, and the first that of both. **[I]** The published description has the
  first image as the sum of the two halves. [1] (3.4) **[S]**
- **The colors have that half alike**: 0.50 for red and both greens, and 0.51 for blue, added
  up over the parts of the photo that are neither near black nor clipped. **[F]** So the
  white balance of the first image is that of the second too. **[I]** ColorData records it
  once, with one set of levels, and raw-files gives them for both images.
- **Its samples go up to 16382**, and the first's to 16383. The recorded higher white level is
  14008, below where both clip. **[F]**
- **The picture lies at the same place in both**, since SensorInfo gives one place, for an
  image of the size that both have. **[I]**
