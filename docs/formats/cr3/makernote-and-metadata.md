# CR3: the metadata

Where a CR3 file keeps its metadata, and what its sizes mean. Back to
[the CR3 overview](README.md), which says what the confidence tags mean and how
files are cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources).

Every count is over the 110 public CR3 files, unless a sentence says otherwise.
The values of Canon's MakerNote are not on this page yet. It names only the few
that say where something lies or how large it is.

## Contents

1. [The four TIFF blocks](#1-the-four-tiff-blocks)
2. [What the blocks hold](#2-what-the-blocks-hold)
3. [The XMP packet](#3-the-xmp-packet)
4. [The timed metadata](#4-the-timed-metadata)
5. [The picture's size and the aspect ratio](#5-the-pictures-size-and-the-aspect-ratio)

## 1. The four TIFF blocks

Four boxes inside [Canon's box](container-and-previews.md#3-canons-box) each hold
one TIFF structure with one directory: **[F]**

| Box | Stands for | Entries | Bytes |
|---|---|---|---|
| `CMT1` | IFD0 | 13 | 384 to 512 |
| `CMT2` | The Exif directory | 39 or 40 | 1,056 to 1,536 |
| `CMT3` | Canon's MakerNote | 42 to 64 | 2,928 to 36,352 |
| `CMT4` | The GPS directory | 1 or 5 | 1,808 to 2,048 |

ExifTool's documentation gives the boxes the same roles. [3] **[S]**

- **All are little-endian**, with the number 42 and the directory at byte 8.
  **[F]**
- **An offset counts from the first byte of its TIFF structure**, the `II`. Here
  that is the first byte of the box's content. Every value lies inside its box.
  **[F]**
- **The boxes take the place of pointers.** `CMT1` has no entry that leads to an
  Exif or a GPS directory, and `CMT2` has no MakerNote entry. The offset of a next
  directory is 0 in all four. **[F]**
- **The entries of `CMT3` are not always in order.** They are not on 32 files, of
  7 model names. The other three blocks have theirs in order. **[F]**

## 2. What the blocks hold

**`CMT1`** has the same 13 tags on every file: ImageWidth, ImageLength,
BitsPerSample, Compression, Make, Model, Orientation, XResolution, YResolution,
ResolutionUnit, DateTime, Artist and Copyright. **[F]**

- Make is `Canon` on every file. Model has 29 texts. **[F]**
- Compression is 6. It is not the raw data's. **[F]**
- The block has no Software tag. **[F]**
- Artist and Copyright can be there and be empty. **[F]**

**`CMT2`** has the same 39 tags on every file, and DigitalZoomRatio on 19 more.
Three things matter to a reader: **[F]**

| Tag | What the files write |
|---|---|
| LensModel (0xA434) | A text on 85 files. It is there and empty on 25: 19 of four PowerShot models, whose lens is fixed, and 6 of bodies that change lenses |
| LensSpecification (0xA432) | The focal lengths on every file. Both f-numbers are 0/1 |
| CameraOwnerName, UserComment | There and empty on every file |

Exif writes an f-number that is not known as 0/0. [4] (LensSpecification) **[P]**
Canon's 0/1 is a zero, which no lens has. A reader has to take it as not known.
**[I]**

**`CMT3`** holds 73 different tags over the 110 files. ExifTool's documentation
names most of them. [3] **[S]**

**`CMT4`** has GPSVersionID alone on 95 files. The other 15 also have the
altitude's reference, the satellites, the status and the measure mode, and no
position. **[F]**

## 3. The XMP packet

The `uuid` box of type `be7acfcb-97a9-42e8-9c71-999491e3afac` holds one XMP packet
and nothing else. XMP's specification gives that type for a file of boxes. [5]
**[P]**

- The packet has 65,536 bytes on every file, most of them padding, and says it
  may be written to. **[F]**
- Its one property is `xmp:Rating`, and it is 0 on every file. **[F]**

How raw-files reads a packet is in the [XMP notes](../xmp-and-iptc.md).

## 4. The timed metadata

The fourth track is not a picture. Its description is `CTMD`, which ExifTool's
documentation calls Canon Timed MetaData. [3] **[S]** Its one sample has 40,780 to
122,528 bytes. **[F]**

**Where it is.** On 94 files it is the last sample, so it ends within 6 bytes of
the file's end. On the 16 with a fifth track, that track's sample
follows it. Up to 32,683,890 bytes then lie after the timed metadata. **[F]**

### The records

The sample is a run of records, little-endian. The records fill it. **[F]**

| Bytes | What they hold |
|---|---|
| 0 to 3 | The size of the record, with this header |
| 4 to 5 | Its type |
| 6 to 7 | 1 and 1 for a record of TIFF blocks, and otherwise 0 and 0 |
| 8 to 11 | Not known |
| from 12 | The content |

| Type | Files | What it holds |
|---|---|---|
| 1 | 110 | A date and time [2] [3] |
| 3 | 110 | Not known |
| 4 | 110 | The focal length [2] [3] |
| 5 | 110 | The f-number, the exposure time and the ISO speed [2] [3] |
| 7, 8, 9 | 110 | TIFF blocks |
| 14 | 10 | Lens correction data [3] |

They stand in that order. The track's description lists each record's type and
size, and the list equals the records on every file. The meanings in the table
are the sources'. **[S]** **[F]**

### The TIFF blocks inside

The content of types 7, 8 and 9 is one or two blocks. Each has its size in 32
bits, with these 8 bytes counted. Then come a tag in 32 bits and a TIFF structure.
The tag says what the structure is: 0x8769 for the Exif directory, 0x927C for the
MakerNote. An offset counts from the first byte of the TIFF structure, after those 8
bytes. **[F]**

| Type | Directory | Tags |
|---|---|---|
| 7 | Exif | SceneCaptureType (0xA406) |
| 7 | MakerNote | 0x0001, 0x0004, 0x0026, 0x0093, 0x00A0, 0x4016 |
| 8 | MakerNote | 0x4001, 0x4005, 0x000D, and 0x404B on 47 files |
| 9 | MakerNote | 0x4015, 0x4033, 0x402E, and 0x4045 with 0x4035 on 34 files |

**The entries of types 8 and 9 are never in order of their tags.** A reader has to
look at every entry, and not stop at a higher tag. **[F]**

**A directory here has no offset of a next one.** TIFF puts that offset after the
last entry. [6] (p. 14) **[P]** In all 330 MakerNote directories of the timed
metadata, the first value starts there instead. In the 110 Exif ones, the block
ends there. A reader that followed those four bytes would go to a wrong place.
**[F]**

Some of these tags are in `CMT3` too: **[F]**

| Tags | In `CMT3` too | The two copies |
|---|---|---|
| 0x0004, 0x0026, 0x0093, 0x00A0, 0x4016 | 110 files | Equal |
| 0x0001, CameraSettings | 110 | Differ on 32 |
| 0x404B | 47 | Equal |
| 0x4035 | 34 | Equal |
| 0x4033 | 9 | Equal |
| 0x000D, CameraInfo | 5 | Differ on all 5 |
| 0x4001, 0x4005, 0x4015, 0x402E, 0x4045 | 0 | |

**The two copies of CameraSettings differ in two numbers alone.** **[F]** The places
and codes are ExifTool's. [3] **[S]**

| Number | In the timed metadata | In `CMT3` | Files |
|---|---|---|---|
| 3, Quality | 3, a fine JPEG | 7, C-RAW | 23 |
| 9, RecordMode | 6, a CR2 | 12, a CR3 | 16 |

Seven files have both. `CMT3` is right each time, since these are CR3 files whose
raw data is C-RAW on all 23. **[F]** So a reader has to take the settings from
`CMT3`. **[I]**

Five tags are in the timed metadata alone. 0x4001 is ColorData, which holds
among others what the camera measured of the white balance. [3] **[S]**

## 5. The picture's size and the aspect ratio

- **Exif's size is the picture's.** PixelXDimension and PixelYDimension equal the
  full-size JPEG on all 104 files that have one. They equal the size its track
  states on the six with HEVC. ImageWidth and ImageLength of `CMT1` are the same.
  **[F]**
- **It is not the raw data's size**, which is larger
  ([raw-data.md, section 2](raw-data.md#2-the-sizes)). **[F]**

**The camera's aspect ratio does not cut the pictures.** Canon's manual of the EOS
R6 Mark II says that a raw image is made in 3:2. The set ratio is added to it. [7]
**[P]** The MakerNote's AspectInfo (0x009A) records it, as five numbers:
**[F]**

| Number | What it holds [3] |
|---|---|
| 1 | A code for the ratio |
| 2 and 3 | The width and the height of the cropped picture |
| 4 and 5 | The left and the top of the cropped picture |

| Code | Ratio [3] | Files | Smaller than the picture |
|---|---|---|---|
| 0 | 3:2 | 65 | 2 |
| 1 | 1:1 | 9 | 9 |
| 2 | 4:3 | 8 | 6 |
| 7 | 16:9 | 8 | 8 |
| 13 | 3:2, the crop to APS-C | 20 | 0 |

- **On 25 files the crop is smaller than the picture.** Every picture in the file,
  and Exif's size, are still the whole frame. The crop stands in AspectInfo alone.
  **[F]**
- **It is always centered**, and always inside the picture. **[F]**
- **The ratio's code does not tell whether there is a crop.** The PowerShot SX70
  HS has a 4:3 sensor. So its 4:3 files have none, and its 3:2 files (3277 and
  3281) have one. **[F]**
- **The crop to APS-C is another matter.** The camera then records a smaller raw
  image, and all sizes are the smaller ones. **[F]**
- **Five model names have such files**: the EOS 250D, M6 Mark II and M50, and the
  PowerShot G5 X Mark II and SX70 HS. No full-frame body has one. **[F]**
