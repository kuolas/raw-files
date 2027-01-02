# CR3: the metadata

Where a CR3 file keeps its metadata, what its sizes mean, and what Canon's
MakerNote records. Sections 6 to 14 are about the MakerNote of every Canon file
measured, CR2 and DNG files among them. Back to
[the CR3 overview](README.md), which says what the confidence tags mean and how
files are cited. Numbers in brackets point to the
[Sources](licenses-and-references.md#sources).

In sections 1 to 5, every count is over the 110 public CR3 files, unless a sentence
says otherwise. [Section 6](#6-canons-makernote-the-files-measured) says what the
counts of the later sections are over.

## Contents

1. [The four TIFF blocks](#1-the-four-tiff-blocks)
2. [What the blocks hold](#2-what-the-blocks-hold)
3. [The XMP packet](#3-the-xmp-packet)
4. [The timed metadata](#4-the-timed-metadata)
5. [The picture's size and the aspect ratio](#5-the-pictures-size-and-the-aspect-ratio)
6. [Canon's MakerNote: the files measured](#6-canons-makernote-the-files-measured)
7. [Where the MakerNote lies](#7-where-the-makernote-lies)
8. [The records](#8-the-records)
9. [The camera and the lens](#9-the-camera-and-the-lens)
10. [The settings](#10-the-settings)
11. [The picture style and the processing](#11-the-picture-style-and-the-processing)
12. [The camera's state](#12-the-cameras-state)
13. [The focus](#13-the-focus)
14. [What is left out](#14-what-is-left-out)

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

ExifTool's documentation names three more codes. 8 is 4:5, 12 is the crop to APS-H, and
258 is a crop to 4:3. [3] **[S]** No file has them. **[F]**

- **On 25 files the crop is smaller than the picture.** Every picture in the file,
  and Exif's size, are still the whole frame. The crop stands in AspectInfo alone.
  **[F]**
- **It is always centered**, and always inside the picture. **[F]**
- **The ratio's code does not tell whether there is a crop.** The PowerShot SX70
  HS has a 4:3 sensor. So its 4:3 files have none, and its 3:2 files (3277 and
  3281) have one. **[F]**
- **A CR2 can state a size that is no crop.** Three files of the EOS 5D Mark
  II and 50D have a reduced raw size. Their rectangle is smaller than the picture and
  lies at 0,0. Two other CR2 files have a real crop, and it is centered. **[F]** So a
  reader has to check that the rectangle is centered. **[I]**
- **The crop to APS-C is another matter.** The camera then records a smaller raw
  image, and all sizes are the smaller ones. **[F]**
- **A JPEG has no crop of its own.** The rectangle is the whole picture on all of my
  JPEGs that have AspectInfo but six, which a program made smaller. **[F]** The camera
  has cut a JPEG to the ratio already. **[I]**
- **Five model names have such files**: the EOS 250D, M6 Mark II and M50, and the
  PowerShot G5 X Mark II and SX70 HS. No full-frame body has one. **[F]**

## 6. Canon's MakerNote: the files measured

Canon's cameras have written one kind of MakerNote since long before CR3. A reader of
it can serve a CR3, a JPEG, a CR2 and a DNG alike. So I measured every public file
that has one, of three formats:

| Format | Files | Model names | Where from |
|---|---|---|---|
| CR3 | 110 | 29 | raw.pixls.us |
| CR2 | 138 | 102 | raw.pixls.us, read as the TIFF files they are |
| DNG | 13 | 2 | raw.pixls.us: converted from CR2 files, or merged from them |

**A pair such as "110 + 138" counts CR3 files, then CR2 files.** The DNG files are
named only where they differ. **[F]**

A few questions needed JPEGs too. I read 19 public ones, of eight Canon models, that
[the JPEG notes](../jpeg/test-data.md#7-canon-files-checked-by-hand) list. A sentence
that rests on them says so.

I have no CR3 and no CR2 file of my own. My files are 5,986 JPEGs of nine Canon
models, and 5,984 of them have the MakerNote. **[F]**

**The names and the codes are ExifTool's**, from its documentation. [3] **[S]** Canon
publishes none. The names of the settings follow Canon's manuals where those have
one. [7] [9] [10] [11] [12] **[P]** ExifTool was also run on the 261 files. It gives
the same number wherever it and my script read the same place. **[S]**

Each code is marked by how well it is known:

- **checked**: something else in the file says the same, such as an Exif tag, a
  second record or the picture;
- **seen**: a file holds the code, and nothing contradicts its documented name;
- **documented only**: no file measured holds it.

## 7. Where the MakerNote lies

The MakerNote is one TIFF directory, with no header of its own before it. **[F]**
There are three shapes:

| Shape | Files | An offset counts from |
|---|---|---|
| A TIFF block of its own | The 110 CR3 files, in the box `CMT3` ([section 1](#1-the-four-tiff-blocks)) | The first byte of the block |
| The value of Exif's MakerNote tag (0x927C) | The 138 CR2 files, six DNG files, and a JPEG | The first byte of the file's TIFF structure |
| Inside DNGPrivateData, as Adobe's converter keeps it | Seven DNG files | The first byte of the original file |

How a converter keeps a MakerNote is in the [DNG notes](../dng/README.md).

- **It is little-endian** on every file. **[F]**
- **Every value lies inside the MakerNote**, on all 261 files. **[F]**
- **The entries are not always in the order of their tags.** They are not on 32 + 30
  files, nor on three of the DNG files. **[F]**
- **The offset of a next directory is 0 on 257 files.** On four CR2 files it is a
  number that leads nowhere. They are of the EOS 20D and of the EOS 350D under three
  names. **[F]**

**Outside a CR3, most end with the MakerNote's own offset.** The last eight bytes are
`II`, the number 42, and a 32-bit offset. It is where the MakerNote began in the file
the camera wrote. **[F]**

- 135 of the 138 CR2 files have it, and so have the seven DNG files of Adobe's
  programs. The offset is right on all of them. **[F]**
- The three CR2 files without it are one of the EOS 20D and two of the EOS 40D.
  **[F]**
- **In a CR3 the offset is 0.** The eight bytes follow the last value, on 104 files
  at once and on six after ten more bytes. On most files more bytes follow them.
  **[F]** So they say nothing there, since the directory is at byte 8. **[I]**
- Outside a CR3, they can show that a program moved the MakerNote and left its
  offsets as they were. **[I]** None of the 261 files was moved in this way. **[F]**

**Five of my JPEGs hold a MakerNote that a program moved.** Its offsets are still those
of the camera's file. **[F]**

- Four are in an Exif segment that a program wrote anew in big-endian order. The
  MakerNote is little-endian still. A reader that takes the segment's order finds no
  directory. The last eight bytes have the old offset, and it leads to the values.
  **[F]**
- One, of an EOS 300D, does not end with those eight bytes. Its CameraSettings leads to zeros, and
  its owner's name to bytes that are no text. **[F]**
- So a reader has to check a record by its length
  ([section 8](#8-the-records)) before it takes any value at an offset. **[I]**

**The six DNG files with the MakerNote under Exif's tag** were merged from CR2 files
by one program, HDRMerge. Their offsets are right for the DNG file. **[F]** Three of
them have the MakerNote as the camera wrote it. The other three have been written
anew. They hold 15 more tags, 0x2600 to 0x260E, and these are the numbers of the
focus record 0x0026 taken apart. **[F]** A Canon camera writes no such tag. **[I]**

## 8. The records

The CR3 and CR2 files hold 119 different tags in all, of which ExifTool's
documentation names 71. **[F]** **[S]**

- The CR3 files hold 78: the 73 of `CMT3`, and five that are in the timed metadata
  alone. **[F]**
- The CR2 files hold 95, and 50 of them are in `CMT3` too. **[F]**

Many tags are **records**: a run of numbers of one type, where the place of a number
says what it is. On this page, *number 7 of CameraSettings* is the eighth, since
number 0 comes first.

**Number 0 is the length of the record in bytes**, counted with itself, on all files
of all records in this table but one. **[F]** CameraSettings starts so on every one of
my JPEGs too that a program did not move. **[F]**

| Tag | Record | Type | CR3 + CR2 files | How many numbers |
|---|---|---|---|---|
| 0x0001 | CameraSettings | SHORT | 110 + 138 | 46 to 73 |
| 0x0004 | ShotInfo | SHORT | 110 + 138 | 34 |
| 0x0012 | AFInfo | SHORT | 0 + 11 | 24 to 119. It has no length in front |
| 0x0026 | AFInfo2 | SHORT | 110 + 113 | 40 to 4,419 |
| 0x003C | AFInfo3 | SHORT | 0 + 14 | 49, 159 or 218 |
| 0x0035 | TimeInfo | LONG | 110 + 85 | 4 |
| 0x0093 | FileInfo | SHORT | 110 + 117 | 14 to 91 |
| 0x00A0 | ProcessingInfo | SHORT | 110 + 117 | 14 to 19 |
| 0x4013 | AFMicroAdj | LONG | 110 + 69 | 5 or 11 |
| 0x4016 | VignettingCorr2 | LONG | 110 + 97 | 6 to 11 |
| 0x4018 | LightingOpt | LONG | 110 + 87 | 3 to 16 |
| 0x4021 | MultiExp | LONG | 57 + 34 | 5 |
| 0x4025 | HDRInfo | LONG | 100 + 49 | 9 to 12 |
| 0x4028 | AFConfig | LONG | 57 + 21 | 19 to 37 |
| 0x403F | RawBurstInfo | LONG | 57 + 0 | 3 |
| 0x4053 | FocusBracketingInfo | LONG | 34 + 0 | 9 |
| 0x4059 | LevelInfo | LONG | 9 + 0 | 10 |

- **A record grows at its end.** A newer body writes more numbers, and the earlier
  ones keep their places. So a reader has to check that the record is long enough for
  the number it wants. **[F]** **[I]**
- **A SHORT here can be negative.** The type says unsigned, and the documentation
  says signed for most of these numbers. The exposure compensation shows it. **[F]**
  **[S]**
- **AspectInfo (0x009A) has five LONG numbers and no length.** It is on 110 + 111
  files. [Section 5](#5-the-pictures-size-and-the-aspect-ratio) describes it. Its
  first number is 256 on the four files of the EOS 7D, a code with no name. **[F]**

ExifTool counts these numbers the same way, but shows CameraInfo and ColorData by
bytes or by its own tables. [3] **[S]**

## 9. The camera and the lens

**The kind of camera** is number 26 of ShotInfo. [3] **[S]** Compacts write some
records in another way than all other cameras, and this number tells them apart:
**[F]**

| Code | Documented as | Which files have it |
|---|---|---|
| 248 | EOS high-end | All 110 CR3 files, the PowerShots among them, and 102 CR2 files |
| 252 | EOS mid-range | 7 CR2 files, of the EOS 20D, 30D, 350D and 400D |
| 250 | Compact | 29 CR2 files: all 24 PowerShots, and the EOS M3, M5, M6, M10 and M100 |

On this page, *a compact* is a camera with code 250. ExifTool's documentation names
two more, 0 for none and 255 for a DV camera. **[S]**

**The serial number.** Exif's BodySerialNumber (0xA431) is the first place to look.
It is on all 110 CR3 files, and on 81 of the 138 CR2 files. **[F]**

- Canon's 0x000C has the number as one LONG on 43 CR2 files. On 36 of them Exif has
  none. **[F]**
- On the other seven, 0x000C is the same number as the Exif text. The text has zeros
  in front on three of them. **[F]**
- 0x0015 says how to print it. All 39 files that have it say 0xA0000000, which is the
  decimal form. The other form is 0x90000000. No raw file has it, and a JPEG of the
  EOS 300D does, one that a program has changed. **[F]** **[S]**
- 21 CR2 files have no serial number in either place, and all are PowerShots. **[F]**

**The owner's name** is a text of 32 bytes in 0x0009, on 110 + 114 files. It equals Exif's
CameraOwnerName wherever both are. Exif has none on 41 of those CR2 files, and 18 of
these have a name in 0x0009. **[F]** On five of the 18, the name is `unknown`. They are
of the EOS 350D and 400D under five names, and a JPEG of the 350D has it too. **[F]** So
the camera writes it where no name is set. **[I]**

**The lens** is recorded in four places:

| Place | What it holds | Files |
|---|---|---|
| Exif's LensModel (0xA434) | The name | 110 + 78. Empty on 25 + 4 |
| 0x0095, LensModel | The name | 91 + 103. Empty on 6 + 4 |
| Number 22 of CameraSettings | A number for the lens | All |
| Number 61 of FileInfo | A number for an RF lens | The CR3 files |

- **The two names are equal** on every file that has both tags. **[F]** 30 CR2 files
  have 0x0095 alone, and five of EOS M bodies have the Exif tag alone. One of each is
  empty. **[F]**
- **A name can be short.** Some lenses of other makers give `24-70mm` and nothing
  more. **[F]**
- **An RF lens has 61182 as its first number**, whatever the lens is. Its own number
  is then in FileInfo. Both are so on the same 28 files, and on no other. **[F]**
- **65535 stands for no number.** It is on every PowerShot, whose lens is fixed, and
  on four CR2 files of the EOS 20D and 350D. **[F]**
- **0 is on seven CR2 files**. Four have no range of focal lengths either. The other
  three are of the oldest EOS-1D bodies. **[F]**
- Which lens a number means is not on this page. ExifTool's lists of lenses were not
  read.

**The focal lengths** are numbers 23, the longest, and 24, the shortest, of
CameraSettings. Number 25 says how many units make a millimeter: 1, 100 or 1,000. The
result equals Exif's LensSpecification within half a millimeter on every file that
has a range in both, 110 + 74. Four more CR2 files have no range in either. **[F]**

**One CR2 file has a range that is none**: 6457 of the EOS Kiss F, taken at 50 mm. **[F]** Its
longest focal length is 65535 and its shortest 1, and its name in 0x0095 is `1-65535mm`.
**[F]** So the camera did not know the lens. **[I]** Its number for the lens is 27.

**What raw-files reads of these.** It reads the settings, the processing, the camera's
state and the focus of sections [10](#10-the-settings),
[11](#11-the-picture-style-and-the-processing), [12](#12-the-cameras-state) and
[13](#13-the-focus) too. Each of them says what.

- **No value** where CameraSettings does not start with its length.
- **The serial number** is 0x000C's where Exif has none, in decimal, with no zeros in
  front. It is given only where 0x0015 is 0xA0000000, as on all 36 CR2 files that have
  their number there alone.
- **The owner's name and the lens's name** are the MakerNote's where Exif has none. An
  owner of `unknown` is none, and so is a lens of `1-65535mm`.
- **The focal lengths** are the MakerNote's where Exif gives no value of the range. The
  f-numbers are not read. A longest one of 65535 stands for no range.
- **The lens's number** is `LensIdentifier::CanonRf` from FileInfo for an RF lens, and
  `LensIdentifier::CanonEf` from CameraSettings for every other.

## 10. The settings

**A code with no documented name has to be read as not known.** **[I]** In many of
these numbers −1 stands for a setting that the body does not have or did not record.
**[F]**

### Where each lies

| Setting | Record and number | Files | How well known |
|---|---|---|---|
| Focus mode | CameraSettings 7 | 110 + 138 | seen |
| AF area mode | AFInfo2 1, AFInfo3 1 | 110 + 127 | seen |
| Drive mode | CameraSettings 5 | 110 + 138 | seen |
| Self-timer, in tenths of a second | CameraSettings 2 | 110 + 138 | seen: 0, 20 and 100 |
| Exposure mode | CameraSettings 20 | 110 + 138 | checked by Exif |
| Scene mode | CameraSettings 11 | 110 + 138 | seen |
| Metering | CameraSettings 17 | 110 + 138 | checked by Exif on 245 files |
| White balance | ShotInfo 7 | 110 + 138 | checked by Exif |
| White balance correction | ProcessingInfo 12 and 13 | 110 + 117 | checked by the levels |
| Color temperature | ProcessingInfo 9 | 110 + 117 | seen |
| Exposure compensation | ShotInfo 6 | 110 + 138 | checked by Exif |
| Flash exposure compensation | ShotInfo 15 | 110 + 138 | seen on two files |
| Flash bits | CameraSettings 29 | 110 + 138 | checked by Exif |
| White balance bracketing, 0 off | FileInfo 9 | 110 + 117 | seen: 0 |
| Focus bracketing, 0 off and 1 on | FocusBracketingInfo 1 | 34 + 0 | seen: 0 |
| Exposure bracketing | ShotInfo 16 | 110 + 138 | checked by Exif, on two files |
| Shutter mode | FileInfo 23 | 110 + 105 | seen |
| Anti-flicker shooting, 0 off and 1 on | FileInfo 32 | 110 + 42 | seen |
| Image stabilization | CameraSettings 34 | 110 + 138 | seen |
| Neutral density filter, 0 off and 1 on | ShotInfo 28 | 110 + 138 | seen |
| RAW or C-RAW | CameraSettings 3 | 110 + 138 | checked by the raw data |
| [JPEG quality](#the-jpeg-quality), in a JPEG | CameraSettings 3 | JPEGs alone | checked by Exif |
| JPEG quality, of the JPEG beside a raw file | FileInfo 6 | 110 + 117 | seen on two files |
| [Raw size](#the-raw-size) | CameraSettings 46 | 110 + 127 | checked by the raw data |
| [ISO setting](#auto-iso) | CameraSettings 16 | 110 + 138 | checked by Exif, where it is a number |
| Color space | 0x00B4, one SHORT | 110 + 103 | checked by Exif |
| HDR shooting (PQ), 0 off and 1 on | CameraSettings 52 | 76 + 0 | checked by the pictures |
| AF Microadjustment | AFMicroAdj 1, and 2 with 3 | 110 + 69 | seen |
| Time zone, in minutes | TimeInfo 1 | 110 + 85 | checked by Exif |
| Daylight saving time | TimeInfo 3 | 110 + 85 | seen |

### The codes

The two numbers after a code are its files, CR3 + CR2.

| Setting | Seen or checked | Documented only | A file has it, with no name |
|---|---|---|---|
| Focus mode | 0 One-Shot AF (52 + 74), 1 AI Servo AF (10 + 8), 2 AI Focus AF (2 + 19), 3 manual focus (8 + 13), 4 single (0 + 18). In live view: 256 One-Shot AF (24 + 5), 257 AI Servo AF (12 + 1), 258 AI Focus AF (2 + 0) | 5 continuous, 6 manual focus, 16 pan focus, 512 and 519 of movies | none |
| AF area mode | 0 off, for manual focus (8 + 11), 2 one point (7 + 75), 4 automatic (1 + 18), 6 face and tracking (33 + 6), 7 zone (1 + 0), 8 expanded, 4 points (1 + 0), 9 spot (15 + 6), 10 expanded, 8 points (8 + 0), 11 multi, 49 points (0 + 1), 13 single in live view (7 + 8), 14 large zone (0 + 1), 22 whole area (21 + 0) | 1, 5, 12, 16, 17, 19, 20, 21 | 15 (0 + 1), 18 (8 + 0) |
| Drive mode | 0 single (93 + 94), 1 continuous (3 + 23), 4 low speed (8 + 10), 5 high speed (5 + 7), 8 high speed + (1 + 0), 10 silent continuous (0 + 4) | 2 movie, 3 speed priority, 6 silent single, 9 single, silent | none |
| Exposure mode | 0 a scene mode (1 + 11), 1 P (23 + 19), 2 Tv (13 + 4), 3 Av (44 + 60), 4 M (25 + 44), 8 Fv (4 + 0) | 5 and 6, depth of field, 7 bulb | none |
| Scene mode | [The scene modes](#the-scene-modes), a table of its own | | none |
| Metering | 1 spot (4 + 6), 3 evaluative (92 + 105), 4 partial (8 + 8), 5 center-weighted (6 + 19) | 0 default, 2 average | none |
| White balance | 0 auto (86 + 101), 1 daylight (9 + 18), 2 cloudy (1 + 1), 4 fluorescent (0 + 1), 5 flash (0 + 1), 6 custom (4 + 1), 9 a color temperature (1 + 5), 15 and 16 custom 1 and 2 (0 + 1 each), 23 auto, ambience priority (9 + 8) | 3 tungsten, 7, 8 shade, 10, 11, 12, 14, 17 to 21 | none |
| Shutter mode | 0 mechanical (34 + 83), 1 electronic first curtain (54 + 18), 2 electronic (3 + 0) | none | 3 (19 + 0), 22 (0 + 4) |
| Image stabilization | 1 on (0 + 4), 2 shoot only (0 + 3), 256 off (16 + 5), 257 on (90 + 14), 258 shoot only (0 + 2) | 0 off, 3, 4, 259 and 260 | −1 (4 + 110), as if not recorded |
| AF Microadjustment | 0 off (108 + 55), 2 by lens (2 + 10) | 1, all lenses by one amount | 3 (0 + 4) |
| Exposure bracketing | 0 off (110 + 136), −1 on (0 + 2) | 1, 2 and 3, on, by the shot | none |

What the counts rest on:

- **Exposure mode.** Exif's ExposureProgram says the same on every file whose code is
  1, 2, 3 or 4 and that has the tag. Under code 8, Exif says 0, not defined. **[F]**
- **Scene mode.** Number 11 is other than 1 exactly where the exposure mode is 0.
  **[F]**
- **Metering.** On three CR2 files with code 5, Exif says average or unknown. **[F]**
- **White balance.** Exif's WhiteBalance says auto on every file with code 0 or 23,
  and manual on every other. **[F]** 55 of my JPEGs are otherwise. They are of three
  compacts, in the scene modes beach, sunset and color accent. Code 0 is there, and Exif
  says manual. **[F]** So code 0 does not always mean auto. **[I]** Eight of my JPEGs
  have code 3, tungsten. **[F]** ProcessingInfo 8 is documented as the white
  balance too. It is −1 on 110 + 110 files, so it is no source. **[F]** **[S]**
- **RAW or C-RAW.** Number 3 is 7 on the 51 CR3 files whose raw data is C-RAW, and 4
  on the other 59. **[F]**
- **Color space.** 1 is sRGB, 2 is Adobe RGB, and 65535 is neither. The last is on
  the six files with HDR shooting on. **[F]** Code 2 is on 11 + 15 files, where Exif
  says 65535, uncalibrated. **[F]**
- **No other place in a raw file names Adobe RGB.** Exif's index for it is `R03`. All
  138 CR2 files have `R98`, the index of sRGB, whatever the color space. A CR3 has no
  index. **[F]**
- **HDR shooting.** Number 52 is 1 on the six files whose pictures are HEVC, and on
  no other. **[F]**
- **Shutter mode.** All 19 files with code 3 are PowerShots, and they are all the
  PowerShots among the CR3 files. The manual of one of them, the PowerShot V1, offers
  a mechanical and an electronic shutter. [11] **[F]** **[P]** The four files with
  code 22 are of the EOS 7D. **[F]**
- **AF area.** Code 0 is on 19 files, and all have the focus mode set to manual.
  **[F]** Code 18 is on the eight files of the PowerShot SX70 HS. Code 15 is on the
  one of the PowerShot G1 X Mark III. **[F]** Code 5, face detection, is on 126 of my
  JPEGs of compacts. **[F]**
- **What the area modes do.** With face and tracking, the camera chooses in the whole
  area where it finds no face. The expanded areas are one point and those around it. A
  zone is an area in which the camera chooses. [10] (pp. 265 to 267) **[P]** A DSLR's
  live view has a mode of many points, in which the camera chooses among all of them or
  in one of 9 zones. [14] **[P]**
- **Self-timer.** The drive mode is 0 on every file with a time in number 2, 16 + 14
  files. **[F]** The number can have 16,384 added, for a time that the photographer set.
  It is so on 20 of my JPEGs. **[F]** **[S]**
- **Drive mode.** 1,110 JPEGs of my PowerShot ELPH 110 HS, and two public ones of the
  PowerShot SX260 HS, have code 11. No documentation names it. **[F]** **[S]** A public
  JPEG of the PowerShot G7 X has code 3. **[F]**

**The flash bits** say what the flash did. **[S]** Each bit that is set means: [3]

| Bit | Meaning | Files |
|---|---|---|
| 0, 1, 2 | Manual, TTL, A-TTL | none |
| 3 | E-TTL | 110 + 6 |
| 4, 7, 11 | High-speed sync enabled, second curtain used, high-speed sync used | none |
| 13 | The built-in flash | 0 + 6 |
| 14 | An external flash | 1 + 0 |

- **Bit 13 or 14 is set on the seven files where Exif says that the flash fired**, and
  on no other. **[F]**
- **Bit 3 says nothing alone.** On 109 CR3 files it is set, and no flash fired. **[F]**
- CameraSettings 4 is the flash mode, which Exif has too. On one CR2 file, and on 13 of
  my JPEGs, it says red-eye reduction where Exif does not. **[F]** So it is no source.
  **[I]**

### The JPEG quality

Number 3 of CameraSettings is the quality in a JPEG. In a raw file it says RAW or C-RAW.
The names are the documentation's. [3] **[S]**

| Code | Documented as | Public JPEGs | My JPEGs | Exif's bits for each pixel |
|---|---|---|---|---|
| 1 | Economy | 0 | 0 | |
| 2 | Normal | 1 | 0 | 2 |
| 3 | Fine | 6 | 2,772 | 3 |
| 5 | Superfine | 1 | 3,206 | 5 |

- **Exif checks it.** CompressedBitsPerPixel is there on five of the eight public JPEGs, and
  on 5,841 of the 5,978 of mine that were read for this. It is the number in the table on
  all of them. **[F]** The others are of EOS DSLRs and the EOS R6, and lack the tag. **[F]**
- **The other codes name no step of a JPEG.** 4 is RAW and 7 is C-RAW. 130 and 131 are
  documented as light and standard, each of a raw file. −1 is documented as not available.
  **[S]** No JPEG holds one of them. **[F]**
- **FileInfo 6 is documented as the quality beside a raw file**, by the same codes. [3]
  **[S]** It is 3, fine, on two CR2 files, of the EOS 350D and the EOS DIGITAL REBEL XTi.
  Number 9 of CameraSettings says on both that the camera wrote a JPEG too. **[F]**
- **On most files it says nothing.** It is 0, which has no name, on 110 + 102 files. 51 and
  24 of them were shot with a JPEG beside them. It is 4 on eight CR2 files and −1 on five.
  **[F]**

### The raw size

Number 46 of CameraSettings says whether the camera wrote a small raw. The names are the
documentation's. [3] **[S]**

| Code | Documented as | CR3 + CR2 files | The raw data |
|---|---|---|---|
| 0 | n/a | 110 + 96 | A mosaic, on all 96 CR2 files |
| 1 | sRAW1 (mRAW) | 0 + 15 | A small raw with its color at half the width and height, 0.67 to 0.74 as wide as the mosaic of the same body |
| 2 | sRAW2 (sRAW) | 0 + 16 | A small raw with its color at half the width, 0.48 to 0.49 as wide |

- **The code agrees with the raw data on every CR2 file.** The
  [31 small raws](../cr2/raw-data.md#8-small-raws) have 1 or 2, and no mosaic has. **[F]**
- **Eleven CR2 files end before number 46.** They are mosaics of bodies such as the EOS 20D,
  30D, 400D and 5D. **[F]**
- **The EOS 40D has one small size**, and its file has code 2. **[F]**
- **A CR3 has no small raw.** Its code is 0. **[F]**
- **A DNG keeps the code.** It is 1 on three of the 13. Their raw data, 3960 × 2640, has the
  size of the mRAW of their body, the EOS 5D Mark III. **[F]**
- In a JPEG it is −1, or not there. **[F]**

### Auto ISO

Number 16 of CameraSettings is the ISO that the camera was set to. [3] **[S]** The
documentation lists no codes for it. ExifTool, run as a reader, shows words for two: **[S]**

| Number 16 | Meaning | CR3 + CR2 files | JPEGs, public + mine |
|---|---|---|---|
| 15 | Auto | 41 + 44 | 6 + 5,016 |
| 14 | Auto High | 0 + 1 | 0 + 296 |
| 16,384 and an ISO added | That ISO, set by hand | 0 + 19 | 0 + 660 |
| 32767 | Not known | 69 + 74 | 2 + 6 |

- **A set ISO equals Exif's** on all 679 files that have one. They are of compacts and of
  the EOS M5, M6 and M100. Three of the compacts have files with 15 too. **[F]**
- **ShotInfo 1 agrees.** It is documented as a factor by which auto ISO raised or lowered
  the ISO. [3] **[S]** It is other than 0 only under 14 and 15. But it is 0 on most raw files
  with 15, so it is no source. **[F]**
- **32767 may mean an ISO set by hand.** Only EOS bodies write it. No file with it was shot
  in an automatic scene mode. 17 of the 56 bodies with it have files with 15 too, counted
  by the model number (0x0010), since one camera is sold under several names. **[F]** The
  other 39 have 32767 alone, such as the EOS R5 and R6. No file shows what they write under
  auto ISO. **[F]** So it is read as not known. **[I]**

### The scene modes

Number 11 of CameraSettings names the scene, the effect or the auto mode that the camera
was set to. The names are the documentation's. [3] **[S]** A code with no count is
documented only.

| Code | Documented as | CR3 + CR2 files | My JPEGs |
|---|---|---|---|
| 0 | Full auto | 0 + 3 | 1,697 |
| 1 | Manual | 109 + 127 | 3,395 |
| 2 | Landscape | 0 + 4 | 0 |
| 3 | Fast shutter | | |
| 4 | Slow shutter | | |
| 5 | Night | | |
| 6 | Gray Scale | | |
| 7 | Sepia | | |
| 8 | Portrait | 0 + 2 | 0 |
| 9 | Sports | | |
| 10 | Macro | | |
| 11 | Black & White | | |
| 12 | Pan focus | | |
| 13 | Vivid | | |
| 14 | Neutral | | |
| 15 | Flash Off | 0 + 0 | 90 |
| 16 | Long Shutter | 0 + 0 | 33 |
| 17 | Super Macro | | |
| 18 | Foliage | | |
| 19 | Indoor | | |
| 20 | Fireworks | | |
| 21 | Beach | 0 + 0 | 26 |
| 22 | Underwater | | |
| 23 | Snow | | |
| 24 | Kids & Pets | | |
| 25 | Night Snapshot | 0 + 0 | 9 |
| 26 | Digital Macro | | |
| 27 | My Colors | | |
| 28 | Movie Snap | 0 + 0 | 303 |
| 29 | Super Macro 2 | | |
| 30 | Color Accent | 0 + 0 | 5 |
| 31 | Color Swap | 0 + 0 | 6 |
| 32 | Aquarium | | |
| 33 | ISO 3200 | | |
| 34 | ISO 6400 | | |
| 35 | Creative Light Effect | | |
| 36 | Easy | | |
| 37 | Quick Shot | | |
| 38 | Creative Auto | 0 + 1 | 0 |
| 39 | Zoom Blur | | |
| 40 | Low Light | 0 + 0 | 291 |
| 41 | Nostalgic | | |
| 42 | Super Vivid | | |
| 43 | Poster Effect | | |
| 44 | Face Self-timer | | |
| 45 | Smile | | |
| 46 | Wink Self-timer | | |
| 47 | Fisheye Effect | 0 + 0 | 1 |
| 48 | Miniature Effect | | |
| 49 | High-speed Burst | | |
| 50 | Best Image Selection | | |
| 51 | High Dynamic Range | | |
| 52 | Handheld Night Scene | 0 + 0 | 83 |
| 53 | Movie Digest | | |
| 54 | Live View Control | | |
| 55 | Discreet | | |
| 56 | Blur Reduction | | |
| 57 | Monochrome | | |
| 58 | Toy Camera Effect | | |
| 59 | Scene Intelligent Auto | 0 + 1 | 14 |
| 60 | High-speed Burst HQ | | |
| 61 | Smooth Skin | 0 + 0 | 1 |
| 62 | Soft Focus | | |
| 68 | Food | 1 + 0 | 0 |
| 84 | HDR Art Standard | | |
| 85 | HDR Art Vivid | | |
| 93 | HDR Art Bold | | |
| 257 | Spotlight | | |
| 258 | Night 2 | | |
| 259 | Night+ | | |
| 260 | Super Night | | |
| 261 | Sunset | 0 + 0 | 24 |
| 263 | Night Scene | | |
| 264 | Surface | | |
| 265 | Low Light 2 | | |

- **1 is no scene.** The public files hold it under the program, priority and manual
  modes, and under no other. 14 of my JPEGs hold it where the exposure mode is that of a
  scene, so it does not say which. **[F]**
- **The list holds on my JPEGs.** No Exif value contradicts it. Those with code 52 and 25
  have Exif's scene type of a night scene, 261 a landscape and 61 a portrait. **[F]**
- **Three modes have two codes**, such as Night and Night 2. What sets the two apart is
  not documented. **[S]**
- Canon's manuals write Fish-eye effect where the documentation has Fisheye Effect. [9]
  **[P]**

### How some numbers count

- **Exposure compensation** is in steps of 1/32 EV, with thirds rounded: 12 is 1/3
  and 20 is 2/3. **[F]** **[S]**
- **Exif's value is the sum of two numbers.** ExposureBiasValue equals ShotInfo 6 and
  ShotInfo 17 added, on all 248 files. **[F]** Number 17 is documented as the step of
  the bracketing. [3] **[S]** It is other than 0 on two files, and only one of them
  has bracketing on. The other is a PowerShot G11 in manual exposure. **[F]** So it
  is a step only where number 16 says that bracketing is on. **[I]**
- **The color temperature is a setting only under white balance 9.** 1 + 5 files have
  that code. The number is there on the others too, mostly 5200, and it does not say
  what the light was. **[F]** **[I]**
- **White balance correction.** Positive is toward amber in number 12, and toward
  green in number 13. [3] **[S]** Number 12 is −9 on two CR3 files and 2 on one CR2
  file. Number 13 is −6 on four CR2 files. **[F]**
- **The levels agree with both signs.** ColorData has the levels of the picture, and
  those of the chosen color temperature without a correction. [3] **[S]** Where number
  13 is −6, the first have less green. Two files of the EOS R5 Mark II have −9 in number 12, and two
  have 0. The levels of the first two are bluer. **[F]**
- **AF Microadjustment** is two LONG numbers, a fraction. The files have 10/10, 20/10
  and −150/10. [3] **[F]** The four files with code 3 have 0/0, so a reader has to
  check the divisor. **[F]** Canon's manual gives a range of 20 steps either way. [9]
  **[P]**
- **The time zone has daylight saving time in it already.** Number 2 is a code for a
  city. On 49 + 27 files number 3 is 60 and the city is set. Number 1 is then the
  city's standard time and 60 minutes more. Number 1 equals Exif's OffsetTime on all
  110 CR3 files. No CR2 file has that tag. **[F]** So a reader must not add the hour
  again. **[I]**
- **The time zone is that of the camera's clock with no city too.** 19 CR2 files name no
  city: 14 of PowerShots and five of EOS M bodies. Number 2 is 32766 on them, and 0 on
  JPEG files of other PowerShots. None of these has Exif's offset to compare with. **[F]**
  So I compared six JPEG files that have a GPS time,
  [from Wikimedia Commons](licenses-and-references.md#the-files-with-a-gps-time). On each,
  the camera's time less the GPS time is number 1, to within two minutes:

  | Body | City | Daylight saving time | Time zone | Camera's time less GPS time |
  |---|---|---|---|---|
  | PowerShot D20 | 0 | 0 | 480 | 480.0 |
  | PowerShot D30 | 0 | 60 | −300 | −300.0 |
  | PowerShot S110 | 32766 | 60 | 120 | 120.3 |
  | PowerShot SX260 HS | 0 | 0 | 600 | 600.2 |
  | PowerShot SX280 HS | 32766 | 60 | 540 | 540.0 |
  | PowerShot SX710 HS | 32766 | 0 | 540 | 541.4 |

  **[F]** Two of these clocks, the SX260 HS's and the SX280 HS's, were an hour off the time
  of the place where the picture was taken. Number 1 goes with the clock there too. **[F]**
- **A time zone of 0 with no city** is on one CR2 file, a PowerShot G15's. Nothing in
  the file says whether the clock was set to it or never set. **[F]**
- **Exposure bracketing** is on in two CR2 files, an EOS 400D and a PowerShot G1 X
  Mark III. Exif's ExposureMode says so on the same two, and ShotInfo 16 is −1, on.
  **[F]** FileInfo 3 is documented for it too, and is 0 on the first. So it is no
  source. **[F]** **[S]**
- **Off is not known on every file.** The 21 CR2 files with no FileInfo have no place
  for white balance bracketing. **[F]**

### What raw-files reads of the settings

- **The codes** of the table above, by these rules:
  - the white balance and the shutter by the codes that a file holds, and the other
    lists whole;
  - white balance 0 gives no mode, so Exif's stands;
  - AF area 5 gives none, since no word of raw-files fits it.
- **Adobe RGB** in a raw file and in a DNG made from one.
- **The flash's source, control and sync** from its bits, the last two only with bit 13
  or 14.
- **Bracketing as off** only where ShotInfo 16, FileInfo 3 and 9, and
  FocusBracketingInfo 1 where it is there, are all 0.
- **The crop of the aspect ratio** ([section 5](#5-the-pictures-size-and-the-aspect-ratio))
  in a CR2 and a CR3.
- **The image area**, by the code of AspectInfo and the format of the body's sensor
  ([camera names](../camera-names.md#5-canon-bodies)):

  | Code | In a CR2 or a CR3 | In a JPEG | In a DNG |
  |---|---|---|---|
  | 0, or no AspectInfo | the sensor's format | the sensor's format | the sensor's format |
  | 1 and 7 | the sensor's format | 1:1 and 16:9, of that format | none |
  | 2 and 8 | the sensor's format | none | none |
  | 13 | APS-C | APS-C | APS-C |
  | any other | none | none | none |

  91 of the 110 CR3 files have one. The other 19 are of PowerShots, whose sensors no
  image area names. So do 103 of the 138 CR2 files. Of the other 35:
  - 23 are of PowerShots, and six of EOS-1D bodies with an APS-H sensor;
  - four are of the EOS 7D, whose code is 256;
  - two are of bodies that raw-files has no name for, the EOS 4000D and the EOS Rebel T100
    ([camera names](../camera-names.md)). **[F]**

  Two JPEGs of EOS bodies show code 7, an EOS M10 and an EOS REBEL T5i. Both
  are cut to 5184 × 2912. **[F]** No JPEG of an EOS body has code 1, and no DNG has a
  code but 0.

- **The scene modes**, all but 1. Super Macro 2, Night 2 and Low Light 2 give the mode
  without the number.
- **Anti-flicker shooting**, on or off.
- **The JPEG quality** in a JPEG alone, by the codes 1, 2, 3 and 5. FileInfo 6 is not read:
  two files name a step there, and neither has its JPEG beside it to compare with.
- **The raw size** in a CR2, a CR3 and a DNG made from one: 0 is large, 1 medium and 2
  small. 16 bodies have a mosaic with 0 and a small raw with 1 or 2, so 0 is their large
  size. **[F]** A file without the number gives none.
- **Auto ISO**, on for 14 and 15, and off for a set ISO. 32767 and any other code give none.
- **The offset from UTC** of the capture time and of the digitized time, where Exif has none:
  the time zone as recorded, with or without a city, and with no hour added. 85 CR2 files
  have it from here. All 110 CR3 files have Exif's. Three DNG files that a program wrote
  anew have TimeInfo in another type, SLONG, and give none.

**21 CR2 files give no exposure program.** They are of PowerShots that do not write
Exif's ExposureProgram. Number 20 of CameraSettings has their mode: 1 on seven files, 3 on
ten and 4 on four. **[F]** raw-files does not read it there yet
([#486](https://github.com/kuolas/raw-files/issues/486)).

HDR shooting is read with
[the processing](#what-raw-files-reads-of-the-processing). Exif gives the exposure mode,
the metering and the exposure compensation. The neutral density filter is
not read. RAW or C-RAW comes from the raw data.

## 11. The picture style and the processing

**The codes of the picture styles** are in number 10 of ProcessingInfo, on 110 + 117
files. **[F]** Canon's manuals give the eight styles and the three of the user the same
names. [9] [10] **[P]**

| Code | Picture style | CR3 + CR2 files |
|---|---|---|
| 129 | Standard | 26 + 36 |
| 130 | Portrait | 0 + 2 |
| 131 | Landscape | 28 + 4 |
| 132 | Neutral | 14 + 11 |
| 133 | Faithful | 0 + 2 |
| 134 | Monochrome | 0 + 1 |
| 135 | Auto | 31 + 36 |
| 136 | Fine Detail | 2 + 3 |
| 33 | User Def. 1 | 1 + 6 |
| 34 | User Def. 2 | 0 + 2 |
| 35 | User Def. 3 | 0 + 8 |
| 65 | PC 1 | documented only, but as a base |
| 66 | PC 2 | documented only, but as a base |
| 67 | PC 3 | documented only, but as a base |

Other codes name no picture style:

- **0 to 7 are of an older setting.** Bodies from before Picture Styles write them. The
  documentation names them None, Standard, Portrait, High Saturation, Adobe RGB, Low
  Saturation, and CM Set 1 and 2. [3] **[S]** Files hold 0 (0 + 4), 3 (0 + 1) and 4
  (0 + 1). **[F]**
- **65535 is not recorded.** It is on the eight files of the PowerShot SX70 HS. **[F]**
  255 is documented as the same. **[S]**

**What a user-defined style is based on** is in 0x4008, three SHORT numbers for the
three styles. They are codes of the same table, with 65 to 67 among them on 4 + 13
files. The tag is on 102 + 111 files. **[F]**

**The style's own settings** lie in three records:

| Setting | Place | Canon's range [9] |
|---|---|---|
| Sharpness: strength | ProcessingInfo 2 | 0 to 7 |
| Sharpness: fineness | ProcessingInfo 14 | 1 to 5 |
| Sharpness: threshold | ProcessingInfo 15 | 1 to 5 |
| Contrast | CameraSettings 13 | −4 to 4 |
| Saturation | CameraSettings 14 | −4 to 4 |
| Color tone | CameraSettings 42 | −4 to 4 |
| Filter effect, of Monochrome | FileInfo 14 | none, yellow, orange, red, green |
| Toning effect, of Monochrome | FileInfo 15 | none, sepia, blue, purple, green |

- **They are the settings of the style in use.** Many DSLRs keep the settings of
  every style in CameraInfo (0x000D). Those of the style in use equal these numbers
  on 46 of 53 files. **[F]** The other seven are of the EOS 7D and the 5D Mark III,
  whose CameraInfo has moved with the firmware. **[F]** **[S]**
- **Every value lies in Canon's range.** **[F]**
- **32767 stands for no value.** Color tone has it on 24 CR2 files. They are 21
  compacts with no picture style, the one Monochrome file and two of old EOS-1D
  bodies. The last three have it in the saturation too. **[F]**
- **Fineness and threshold** are on 110 + 40 files. They are −1 on seven of the CR2
  files, which stands for no value. **[F]**
- **−1 stands for no value in the two effects.** It is on 110 + 107 files, and 0,
  none, on eight. No file has another code. **[F]**

**The other processing settings:**

| Setting | Place | Codes, with CR3 + CR2 files |
|---|---|---|
| Auto Lighting Optimizer | LightingOpt 2 | 0 Standard (65 + 38), 1 Low (3 + 4), 2 High (12 + 1), 3 off (30 + 44) |
| Highlight tone priority | LightingOpt 3 | 0 off (102 + 61), 1 on (8 + 4). 2, Enhanced, is documented only |
| Long exposure noise reduction | LightingOpt 4 | 0 off (98 + 50), 1 auto (10 + 12), 2 on (2 + 3) |
| The same, on older bodies | FileInfo 8 | 0 off (0 + 42), 3 on (0 + 6), 4 auto (0 + 4). −1 on every file that has LightingOpt 4 |
| High ISO speed noise reduction | LightingOpt 5 | 0 Standard (49 + 37), 1 Low (8 + 2), 2 High (26 + 1), 3 off (27 + 25) |
| Digital Lens Optimizer | LightingOpt 10 | 0 off (37 + 33), 1 Standard (73 + 3). 2, High, is documented only |
| Dual Pixel RAW | LightingOpt 11 | 0 off (94 + 35), 1 on (16 + 1) |
| Peripheral illumination correction | VignettingCorr2 5 | 0 off (13 + 47), 1 on (97 + 50) |
| Chromatic aberration correction | VignettingCorr2 6 | 0 off (12 + 35), 1 on (98 + 30) |
| Distortion correction | VignettingCorr2 7 | 0 off (48 + 33), 1 on (62 + 9) |
| Clarity | CameraSettings 51 | 0 (49 + 0), 1 (10 + 0), 32767 for no value (17 + 0) |
| HDR Mode | HDRInfo 1 | 0 off (100 + 49). 1, auto, and 2, on, are documented only |
| Multiple exposure | MultiExp 1 | 0 off (57 + 32), 1 on (0 + 2). 2, on for RAW, is documented only |

MultiExp 2 says how the exposures were combined, and MultiExp 3 how many there were:
2 and 9 on the two files. [3] **[S]** **[F]**

**FileInfo 8 cannot say that the setting was off.** ExifTool's documentation says that
the number is on some bodies how the camera was set, and on others what it did. [3]
**[S]** All ten CR2 files with 3 or 4 were exposed for 1/50 s or less. **[F]** Canon's
manual says that the camera reduces the noise of exposures of 1 s or longer. [9]
**[P]** So the number is the setting on those eight bodies. No file tells which kind the
other bodies are, and a 0 may say only that this picture was not reduced. **[I]**

ExifTool's documentation says *Strong* for the code that Canon's menus call High. [3]
**[S]**

**LightingOpt starts with the EOS 7D.** [3] **[S]** In 22 of its CR2 files it has
three numbers, and so ends after the Auto Lighting Optimizer. **[F]** 21 of the 24
PowerShots among the CR2 files have no such record, though many are newer than the EOS
7D. **[F]** Older bodies
have some of these settings among the custom functions, which are
[left out](#14-what-is-left-out). **[S]**

**Dual Pixel RAW agrees with the raw data.** It is on in the 16 CR3 files that have a
second image. **[F]** The count is that of
[raw-data.md, section 4](raw-data.md#4-dual-pixel-raw).

**Clarity is 0 on all files of 13 models**: **[F]**

- the EOS-1D X Mark III;
- the EOS R3, R5, R5 Mark II, R6, R6 Mark II, R6 Mark III, R7, R8, R10, R50 and R50 V;
- the PowerShot V1.

Canon's online manuals of all 13 have a page on the setting. The files of six models have
32767: the EOS 850D, 90D, M200, M50 Mark II, M6 Mark II and R100. **[F]** The manuals of
the EOS 850D, M50 Mark II and R100 have no such page, and those of the other three were
not looked at. [13] **[P]** The ten files with 1 are all the files of the PowerShot G5 X Mark II and G7 X
Mark III. The guide of the first has no such setting. [12] **[F]** **[P]** So the
number is something else there. **[I]**

### The lens corrections are recorded twice

LightingOpt seems to hold what was set, and VignettingCorr2 what the camera did.
**[I]** The table counts the CR3 and CR2 files that have both numbers: **[F]**

| Correction | Numbers in LightingOpt and in VignettingCorr2 | Both on | LightingOpt alone | VignettingCorr2 alone |
|---|---|---|---|---|
| Digital Lens Optimizer | 10 and 9 | 50 | 26 | 0 |
| Chromatic aberration | 6, which has no documented name, and 6 | 128 | 19 | 0 |
| Distortion | 7, which has no documented name, and 7 | 71 | 9 | 0 |

- **VignettingCorr2 is never on alone.** **[F]** Canon's guide of the EOS R says that
  the camera corrects when it has the lens's data. [10] (p. 114) **[P]** Four EOS R
  files show a set correction that was not made. Their lens has no name in the file,
  and all four corrections are 0 in VignettingCorr2. **[F]**
- **The peripheral correction in LightingOpt seems to be the other way around.**
  Number 1 is documented as 0 off and 1 on. [3] **[S]** Yet it is 0 on all 146 files
  where VignettingCorr2 has the correction on. It is 1 only on files where it is off,
  25 of 51. **[F]** The guide gives on as the default. [10] (p. 110) **[P]** So 0 may
  stand for on there. **[I]**
- **A third record agrees with VignettingCorr2.** VignettingCorr (0x4015) has the
  peripheral, distortion and chromatic aberration corrections. In a CR3 it is in the
  timed metadata. It equals VignettingCorr2 on 100 + 94 files. The other 10 + 3 have
  a version with another layout. **[F]**

So a reader can take the three corrections from VignettingCorr2: on means that the
picture was corrected, and off that it was not. It can take the optimizer from
LightingOpt, the only place with its steps. Number 1 of LightingOpt has to be left
alone. **[I]**

### What raw-files reads of the processing

- **The Picture Style** of the codes 129 to 136, 33 to 35 and 65 to 67, with its own
  settings and, for a style of the user, its base.
  - The older bodies' codes give none, and their contrast and saturation are lost with
    them.
  - PictureStylePC (0x4009) and CustomPictureStyleFileName (0x4010) are not read.
- **The Auto Lighting Optimizer, Highlight tone priority, HDR Mode and HDR shooting**,
  each by its codes. Code 1 of HDRInfo, auto, is read as on: the menu's Auto is a dynamic
  range that the camera chooses under HDR Mode. [9] **[P]** **[I]**
- **The three lens corrections** from VignettingCorr2, and the **Digital Lens Optimizer**
  from LightingOpt.
- **Clarity** on the 13 models whose manual has it. Another model gives none until its
  manual has been read.
- **Dual Pixel RAW**, on or off.
- **The multiple exposure**, with how the exposures were merged and how many there were
  where it is on. Code 2, on for RAW, is read as on.
- **The noise reductions** from LightingOpt. Where a body has no such record, or one that
  ends before the number, the long exposure noise reduction is FileInfo 8, whose 0 gives
  none.

## 12. The camera's state

**The camera's temperature** is number 12 of ShotInfo, less 128, in degrees Celsius.
The documentation names the number, and ExifTool, run as a reader, gives these degrees.
[3] **[S]**

- It is on 110 + 102 files, from 7 to 45 degrees. **[F]**
- It equals the temperature in CameraInfo on every CR2 file where the documentation
  gives a place for it there. **[F]**
- 0 is on 36 CR2 files: all 29 of compacts, and seven of the oldest DSLRs. **[F]** It
  would be −128 degrees, so it stands for not recorded. **[I]**
- On 137 JPEGs of my EOS REBEL T5i, it is from 14 to 53. Two of them taken within a minute
  differ by 0 or 1 on 123 of 125 steps, and by 2 and 5 on the others. **[F]**
- **It is not in a record of 27 numbers.** The two public TIFF pictures of the EOS-1D and
  the EOS-1Ds have such a ShotInfo, and hold −5,563 and −1,281 there. Every other file
  measured has 34 numbers. **[F]**

**The shutter count** has a documented place in CameraInfo (0x000D) for some bodies.
In a CR3 that record is in the timed metadata. The place is a byte offset, and the
count a LONG. [3] **[S]** I compared every place in the record over the files of one
camera, in the order of their capture times. The last column counts the other places
whose number rises too. It takes numbers from 1 to 2,000,000 that rise by less than
2,000 in all, since the files of each camera were taken within days:

| Bodies | Byte | Files of one camera | Rises with time | Other places that do |
|---|---|---|---|---|
| EOS R6 Mark II | 3369 | 8 | yes | none |
| EOS R8 | 3369 | 4 | yes | 33 |
| EOS R50 | 3369 | 4 | yes | 1 |
| EOS R5 | 2801 | 8 | yes | 2 |
| EOS R6 | 2801 | 4 | yes | 1 |
| EOS R7 | 3219 | 4 | yes | 2 |
| EOS R10 | 3219 | 3 | yes | 3 |
| EOS RP | 2400 | 4 | yes | none |
| PowerShot G5 X Mark II | 2709 | 8 | yes | none |
| EOS R100 | 2767 | 2 | yes | 80 |
| EOS R3 | 4009 | 1 | cannot be told | |

- *Rises* means that a later picture has a higher number, on every step. **[F]**
- **The files check the place on the first nine rows.** Three or more files of one
  camera rise there. Two files or one, as on the last two rows, are too few. **[I]**
- **The length of the record tells no two layouts apart.** It is 2,560 bytes on the EOS RP,
  and 4,608 on the others, whose counts are at six places. **[F]**

**CameraInfo has a copy of the temperature**, in one byte, as ShotInfo stores it. On each
of the nine bodies, one byte alone equals ShotInfo's number 12 on every file: **[F]**

| Bodies | Byte of the temperature | Byte of the count | Files | Temperatures |
|---|---|---|---|---|
| EOS R5, R6 | 2522 | 2801 | 12 | 7 |
| EOS R6 Mark II, R8, R50 | 3058 | 3369 | 16 | 7 |
| EOS R7, R10 | 2912 | 3219 | 8 | 5 |
| EOS RP | 83 | 2400 | 4 | 4 |
| PowerShot G5 X Mark II | 2438 | 2709 | 8 | 4 |

- The documentation has the first place. [3] **[S]** I measured the others.
- Bodies that share the place of the count share this one too. **[F]**
- So a file can check that its record is laid out as the measured ones. The check is weaker
  on the EOS RP, where the two bytes are far apart. **[I]**
- The files of each body are of one firmware version, but for the EOS R10. Its files are of
  versions 1.0.1 and 1.3.0, and hold both bytes at the same places. **[F]**

More on the places:

- The count has the electronic shutter's releases in it too, by the documentation. The EOS
  R8 and R50 have no fully mechanical shutter. [3] **[S]**
- The documentation gives a second place for the EOS RP (2396) and for the PowerShot
  (659). Both hold 0 on every file. **[F]**
- For the EOS R5 Mark II, R6 Mark III and R50 V it gives no place. **[S]**
- It says that pictures merged from several, such as panorama JPEGs, hold 0 or 65,535 on
  bodies like the EOS R7. [3] **[S]** No CR3 file holds either. **[F]**
- In a CR2, a count is documented for bodies of the EOS-1D line. There is one public
  file of each, so nothing can be compared. **[F]** **[S]**

**The roll and the pitch** are numbers 4 and 5 of LevelInfo (0x4059). Nine files have
it, of the EOS R5 Mark II, R6 Mark III and R50 V. **[F]**

- They are in tenths of a degree, from 0 up to a full turn. The files hold 1 to 3,594.
  Number 3,390 in the pitch is −21 degrees. The documentation names the two numbers, and
  ExifTool, run as a reader, gives the scale. **[F]** [3] **[S]**
- **The roll counts counterclockwise**, so that turning the picture counterclockwise by it
  sets the picture upright. The documentation has ExifTool give the angle clockwise, and
  ExifTool turns the stored number's sign around to do so. [3] **[S]** Four pictures of the EOS
  R6 Mark III check it. They record 3,565 and 3,566, or 3.5 degrees clockwise, with a pitch of
  0.1 or 0.2. The strongest upright edges in them lean by as much as those of a test picture turned by 3.5 degrees, and to the
  same side. **[F]**
- **Up is positive in the pitch.** [3] **[S]** Two pictures of the EOS R5 Mark II with a
  pitch of −37 degrees look down on a table. **[F]**
- The other rolls cannot be checked. That of the EOS R50 V is 0.6 degrees. The EOS R5 Mark
  II was tilted, and then what is upright leans to both sides. **[I]**
- Every one of the nine files is upright. **[F]**

**The place in a burst** is number 9 of ShotInfo, on some models. [3] **[S]**

- It is 1 on five CR2 files of compacts, all in continuous drive, and 0 on every other
  raw file. So it is 0 on every EOS body, in continuous drive too. **[F]**
- It is 2 on a public JPEG of the PowerShot G7 X, in continuous drive. **[F]**
- **Under drive mode 11 a 1 says nothing.** Of the 1,110 JPEGs of my PowerShot ELPH 110 HS
  in that mode, 1,108 hold 1, and no two were taken in one second. One holds 2 and
  one 3. The 4,065 others hold 0. **[F]**
- **RawBurstInfo** is documented for the RAW burst mode. Its numbers 1 and 2 are 0
  on all 57 files that have it. **[F]** **[S]**
- **CameraInfo has a burst number on the EOS R5 Mark II**, BurstShotNumber. It is 1 for a
  picture taken alone too. [3] **[S]** ExifTool gives 1 on all four files, so nothing
  shows that its place is right. **[I]**

### What raw-files reads of the state

- **The roll and the pitch** from LevelInfo, on every body that writes it, where both are
  below 3,600.
- **The shutter count** in a CR3, on the nine bodies, where the temperature in CameraInfo
  equals ShotInfo's. 0 and 65,535 give none.
- **The temperature** from ShotInfo, where it has 34 numbers and number 12 is from 1 to
  255.
- **The place in a burst** from ShotInfo, where it is above 0 and the drive mode is one of
  the continuous ones, 1, 3, 4, 5, 8 or 10, with no self-timer. BurstShotNumber is not read.

## 13. The focus

Three records say where the camera focused. Each CR3 and CR2 file has one of them:
**[F]**

| Record | Files | Bodies |
|---|---|---|
| 0x0012, AFInfo | 0 + 11 | DSLRs from the EOS 20D to the EOS 400D |
| 0x0026, AFInfo2 | 110 + 113 | Later DSLRs, EOS R bodies, some EOS M bodies, and many PowerShots |
| 0x003C, AFInfo3 | 0 + 14 | The PowerShots and EOS M bodies of type 250 from about 2014 to 2017 |

### The layout

All numbers are SHORT. `n` is how many areas the record has room for. `w` is `n`
divided by 16, rounded up. The layout is the documentation's, and it fills the record
on every file. [3] **[S]** **[F]**

| 0x0026 and 0x003C | 0x0012 | What it holds |
|---|---|---|
| 0 | | The length in bytes |
| 1 | | The AF area mode ([section 10](#the-codes)) |
| 2 | 0 | `n` |
| 3 | 1 | How many areas are valid |
| 4 and 5 | 2 and 3 | The width and the height of a picture |
| 6 and 7 | 4 and 5 | The width and the height of the frame that positions count in |
| 8, `n` numbers | 6, one number | The width of each area, or of all |
| then `n` | 7, one number | The height of each area, or of all |
| then `n` | 8, `n` numbers | X of each area's center, signed |
| then `n` | then `n` | Y of each area's center, signed |
| then `w` | then `w` | One bit an area: in focus |
| then `w` | | One bit an area: selected. It is all 0 on every compact |

Bit 0 of the first number is area 0. A few more numbers follow, the primary area
among them ([which areas count](#which-areas-count)). **[F]** **[S]**

**On two bodies the record does not fit this layout**: the EOS-1D Mark II and the
EOS-1Ds Mark II, with one file each. Their 0x0012 has room for 53 areas and says that
45 are valid. Places without an area lie between the others, and X is one place ahead
of Y. **[F]** They are the only DSLRs with 0x0012 whose two numbers differ. So a
reader can leave out a DSLR's record of 0x0012 unless all its areas are valid.
**[I]**

### The frame

**X and Y count from the middle of the frame.** The frame is numbers 6 and 7, or 4
and 5. It is not always as large as the picture: **[F]**

| The frame | Files |
|---|---|
| The picture's size | 110 + 90 |
| The picture's shape, at another scale | 0 + 37 |
| 100 × 100, 100 × 1,000 or 100 × 1,125 | 0 + 11 |

- **The second kind** is mostly a CR2 whose raw data was reduced: the frame is the
  full size. Some bodies also write the frame of an older one. **[F]**
- **The third kind** is of compacts. Each axis has its own unit there. An area of 12
  by 18 is square on a 3:2 picture. **[F]** **[I]**
- **More such frames exist.** JPEGs of the PowerShot A620 have 1,536 × 230. The
  PowerShot SX260 HS has the picture's size on some JPEGs and 100 × 100 on others.
  **[F]**
- **A frame can be 0 × 0**, as on one JPEG of the A620. It then holds no place.
  **[F]**
- **So a reader has to divide X by the frame's width and Y by its height.** That
  works for all these kinds, and the pictures bear it out. **[F]** **[I]**
- **The size in numbers 4 and 5 is no substitute.** On many files it is that of a
  smaller picture. **[F]**

**The frame is that of the picture as stored**, before it is turned upright. On file
5907, shot upright, the area lies on the subject's head in the picture as stored.
**[F]**

### Which way Y points

**Y points down on a compact, and up on every other camera.** The camera type of
[section 9](#9-the-camera-and-the-lens) says which one it is. **[F]** One case rests
on the documentation alone: no file of type 248 with 0x0012 has an area in focus off
the middle. **[S]**

The documentation says that Y points up on EOS bodies, and apparently down on
PowerShots. [3] **[S]** The PowerShots of CR3 are not so. I tested it on the
pictures. A focus area is where a picture is sharp. So I compared the sharpness at
each area in focus with that at its mirror image across the middle: **[F]**

| Camera type | Record | Bodies | Sharper with Y up | Sharper with Y down |
|---|---|---|---|---|
| 252 | 0x0012 | EOS | 2 | 0 |
| 248 | 0x0026 | EOS | 47 | 20 |
| 248 | 0x0026 | EOS M | 12 | 2 |
| 248 | 0x0026 | PowerShot | 10 | 1 |
| 250 | 0x003C | EOS M | 0 | 3 |
| 250 | 0x003C | PowerShot | 0 | 2 |

- The table has the raw files with an area in focus that does not touch the middle
  line. An area whose mirror image is in focus too is left out, and so are the six
  files with no JPEG. **[F]**
- One picture proves little. In many, both places are sharp. **[F]**
- I also looked at the clearest pictures with the areas drawn on them. Files 4391,
  8469 and 6645 have areas on sky and clouds if Y points down, and on houses and
  plants if it points up. File 1758, of a compact, is the other way around. **[F]**
- **For the DSLRs with 0x0012**, one picture is clear. If Y pointed down, an area in
  focus of file 1764 would lie on bare snow. JPEGs of the EOS 20D do not decide it.
  **[F]**
- **The compacts with 0x0012 and 0x0026** have no area off the middle in any raw
  file. Their JPEGs do. On two of the PowerShot A620, the area lies on clouds if Y
  points up. If it points down, it lies on a rock and on a bridge. On one of the
  PowerShot SX260 HS it frames a car's tail lamp only if Y points down. **[F]**
- **The face autofocus of compacts settles it.** The area then lies on a face. I cut out
  both places from 50 JPEGs of my PowerShot A490 and ELPH 110 HS, those whose area lies
  farthest off the middle for its size. With Y down, 34 show a face there and none at the
  other place. With Y up, one does. On 15, neither place shows one, or both do. All have
  0x0026. **[F]**
- **Sharpness does not settle it on a compact**, whose small sensor has nearly everything
  in focus. **[I]**
- The 20 against are not 20 cases. Eight are one scene of an EOS R5, and three are
  one of an EOS-1D Mark IV. In both the picture has fine detail at both places.
  **[F]**

### Which areas count

- **The number of valid areas can be 0, with areas there.** It is so on all 19 CR3
  files of PowerShots. They hold from 1 to 28 areas with a size, and some are marked
  as in focus. The areas marked as selected are exactly those with a size. **[F]**
- **On the EOS R6 it is 0, and no area has a size.** The lens was set to manual
  focus. **[F]**
- **Where it is not 0, the places past it can hold leftovers.** On ten CR2 files, all
  of compacts, there are sizes past it. **[F]**
- On every other file with 0x0026 or 0x003C, the areas with a size are the valid
  ones, no more and no fewer. **[F]**

So a reader takes the first areas up to the number of valid ones. If that is 0, it
takes those with a size, which come first in the list on all 19 files. **[F]**
**[I]**

**A compact is not so.** One JPEG of the PowerShot A620 marks an area as in focus and has
no valid area, in a frame of 0 × 0. On a compact 0 then means none. **[F]** **[I]**

| Areas in focus | CR3 files | CR2 files |
|---|---|---|
| None | 17 | 28 |
| One | 44 | 83 |
| Several | 49 | 27 |

**Manual focus has no area in focus.** The focus mode is 3 on 8 + 13 files, and no
area is marked on any of them. **[F]**

**In autofocus an empty list is no sure sign of a miss.** On 9 CR3 and 15 CR2 files no
area is in focus, and the focus mode is not manual. A camera of type 248 with 0x0026 then
marks one area as selected. No documentation says what that means. **[F]** **[S]**

**Two files have areas off the frame**: 6053 and 6054, of the PowerShot G7 X Mark III.
Three of the areas in focus on each have their center past the right edge. **[F]**

**Only a compact names a primary area.** The number follows Y after 3 × `w` numbers
in 0x0026 and 0x003C, and after `w` numbers in 0x0012. [3] **[S]** On every other
camera the record ends with 65535, for none. **[F]** **[S]** On the compacts, the
area it names is in focus wherever any is: on 24 CR2 files and on 14 JPEGs. **[F]**

**On the other cameras, the selected areas do not tell it.** When several areas are
in focus, more than one is selected, on all 68 such files. **[F]**

**The bodies differ in how many areas they have.** The CR3 files have room for 9, 31,
143, 525, 651 or 1,053 areas, and the CR2 files for 7 to 65. **[F]**

### What raw-files reads of the focus

- **The areas in focus**, among the first ones up to the number of valid areas. Where that
  is 0, among all with a size, but on a compact none. A file with none in focus gives no
  focus point.
- **Their place** in the record's frame where it has the picture's shape. Else they are
  scaled onto the size in numbers 4 and 5, where that has it. Else the file gives none. So
  the six merged DNG files of [section 7](#7-where-the-makernote-lies) give none: their
  picture is 5,796 by 3,870, and the frame 5,760 by 3,840.
- **The primary**: the only area in focus, or the one that a compact names.
- **Nothing where the camera type is not 248, 250 or 252**, since nothing else tells which
  way Y points. No file has another.
- **0x0012 of a DSLR** only where all its areas are valid.
- **Not an area off the frame.** The others of the file are given.

## 14. What is left out

- **The custom functions** (0x0099, and 0x000F on older bodies). They are on every
  CR3 file. Before LightingOpt, the settings of
  [section 11](#11-the-picture-style-and-the-processing) are among them: the Auto
  Lighting Optimizer, the highlight tone priority and the noise reduction. **[S]**
- **The 48 tags that the documentation does not name**: 28 of the CR3 files' 78, and
  29 of the CR2 files' 95. Nine are in both. **[F]** **[S]**
- **Diffraction correction.** Canon's menus have it. [10] (p. 113) **[P]** No
  documented tag records it. **[S]** The Digital Lens Optimizer includes it. [10] (p.
  112) **[P]**
- **The deeper parts of CameraInfo.** Its layout differs by body, and on some by
  firmware version. [3] **[S]** The EOS 7D and 5D Mark III show it
  ([section 11](#11-the-picture-style-and-the-processing)). **[F]**
- **The temperature of compacts**, which CameraInfo has as the third LONG from its
  end. [3] **[S]** It is a likely number on 27 of the 29 CR2 files. On the EOS M5 and
  M6 it is 212. **[F]**
- **AFConfig**, which holds the settings of the focus system.
- **ColorData** (0x4001), which holds the camera's white balance and color
  measurements. It belongs with the raw data.
