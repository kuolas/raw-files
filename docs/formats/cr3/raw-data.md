# CR3: the raw data

What the raw tracks of a CR3 file store, by what they say of themselves. Back to
[the CR3 overview](README.md), which says what the confidence tags mean and how
files are cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources).

Every count is over the 110 public CR3 files. **No raw sample was decoded for this
page**, and nothing was read about how the compression works.

## 1. The compression

The raw data has a compression of Canon's own. The published description calls it
CRX. [2] **[S]** No standard describes it.

raw-files does not decode it. Reading the raw data gives an `Unsupported` error
that names the compression, and says whether it is lossless or lossy. The previews
and the metadata do not depend on it.
**[I]**

Canon has two kinds of it: **[F]**

| | RAW | C-RAW |
|---|---|---|
| Files | 59 | 51 |
| Quality, in the CameraSettings of `CMT3` | 4 | 7 |
| Wavelet levels, in `CMP1` | 0 | 3 |
| What is lost [2] **[S]** | Nothing | Some detail |

The names of the two codes and of the levels are ExifTool's. [3] **[S]** Quality
and levels agree on every file. The copy of CameraSettings in the timed metadata
[does not always](makernote-and-metadata.md#the-tiff-blocks-inside). They also agree with the catalog of raw.pixls.us on
the 53 files whose mode it names. **[F]**

## 2. The sizes

**A raw track gives its size in several places, and they do not all agree.**
**[F]**

| Where the full-size raw image's size stands | What it gives |
|---|---|
| `CMP1` | The raw size |
| `IAD1` | The same, on all 110 |
| SensorInfo (0x00E0) in the MakerNote | The same, on all 110 |
| The `CRAW` description's width and height | The raw size on 63 files, the picture's size on 47 |

- **A reader has to take the size from `CMP1`.** **[I]**
- **The full-size image is in the third track on every file**, and its `CMP1` size
  holds the whole picture. The small image of the second track is always smaller
  than the picture. **[F]**
- **The raw size is larger than the picture's** on every file. A border of the
  sensor is part of it. **[F]**
- **There are 21 raw sizes**, from 3584x2386 to 8480x5650. **[F]**

The small raw image is 1624x1080 on 87 files. The others have 1444x1080, 1620x1080,
2004x1336, 2008x1336 or 2304x1536. All its sizes agree. **[F]**

### `CMP1`

The fields that ExifTool's documentation names, by their place in the box's
content. [3] **[S]** The last column is what the full-size image has: **[F]**

| Byte | Field | Values |
|---|---|---|
| 4 to 5 | Version | 0x0100 on 88 files, 0x0200 on 22 |
| 8 to 15 | Width and height, 32 bits each | The raw size |
| 16 to 23 | Width and height of a tile | The whole image on 51 files, and half its width on 59 |
| 24 | Bits of a sample | 14 |
| 25, high half | Planes | 4 |
| 25, low half | The color filter's layout | 0, which is RGGB |
| 26, high half | Encoding | 0 |
| 26, low half | Wavelet levels | 0 on 59 files, 3 on 51 |

ExifTool warns that the bits of a sample can be more than the camera measured. [3]
**[S]** All 22 files of version 0x0200 are C-RAW. The tiles do not follow the kind:
31 RAW and 28 C-RAW files have two, and 28 RAW and 23 C-RAW files have one. **[F]**

## 3. The rectangles

`IAD1`, inside `CDI1`, is a row of 16-bit numbers. The third and the fourth are the
image's size. In the full-size image, four rectangles start at the ninth. Each is
left, top, right and bottom, with the last column and row counted in. **[F]** The
description gives their meaning. [2] **[S]**

| Rectangle | What it is |
|---|---|
| First | The picture |
| Second | The masked columns at the left |
| Third | The masked rows at the top |
| Fourth | The part of the sensor that sees light |

- **The first has the picture's size on every file**, and equals the borders in
  SensorInfo. **[F]**
- **The second and the fourth pass the raw image on four files.** They are the four
  of an EOS R5 in its APS-C crop (4691, 4692, 4695 and 4696). The raw image has 3510
  rows, so its last is row 3509. Both rectangles end at row 3513. **[F]**
- **A reader has to check all four rectangles.** **[I]**

## 4. Dual Pixel RAW

16 files have a second full-size raw image, in a fifth track. It has the size, the
depth, the levels and the rectangles of the first. **[F]** The description asks
whether it is a difference from the first image. [2] **[S]** Canon's manual says only
that the file holds dual pixel information from the sensor. [8] **[P]**

The bodies are the EOS R, R5, R6 Mark II, R7 and R8. **[F]**
