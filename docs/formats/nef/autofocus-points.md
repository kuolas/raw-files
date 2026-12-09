# Nikon autofocus points, measured per body

A Nikon DSLR shot through the viewfinder records which autofocus point
the camera used, by its number, and no position
([makernote-and-metadata.md](makernote-and-metadata.md#86-focus-point)).
Where that point lies on the picture depends on the body's layout of
points, which no file carries. This page holds what raw-files knows of
those layouts: the procedure by which a body's points are measured, and
the record of each body measured so far, one section per body. The
tables in the code are written from these records, each from its
body's record alone: the D600's
([`src/formats/makernote/points/nikon_d600.rs`](../../../src/formats/makernote/points/nikon_d600.rs))
from section 2.

Every table is measured by the project, or by a contributor, on frames
shot with the body itself and read in the maker's own software, run as
a reader to compare with; no table is transcribed from another
project on its license alone, and one from another project would
enter only by a decision made together with that project: that is the
decision of
[ADR017](../../architecture-decisions/adr017-per-body-tables-measured-by-the-project.md),
built on the clean room of
[ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md).
The frames are the photographer's own; with the photographer's
agreement they are committed stripped of their pixels and personal
fields, which never enter the repository, and a record cites them by
their number in the session and gives counts and values, never a
personal field. Claims carry the confidence tags of the NEF notes
([README.md](README.md#confidence-tags)), and **[F]** marks what was
measured on the frames named.

## Contents

- [1. The procedure](#1-the-procedure)
- [2. Nikon D600](#2-nikon-d600)
- [3. Bodies without a table](#3-bodies-without-a-table)

## 1. The procedure

A body's table is measured in one session, with the body, a lens and a
static subject. The frames are shot RAW + JPEG so that the JPEG path can
be checked on the same shots. There are two ways to contribute a body:
shoot the frames (steps 1 and 2) and send them to the project, which
measures them, writes the record and the table, and credits the
photographer in both; or do the whole procedure and submit the record,
the table and the fixtures, which the project then checks against the
frames before the table enters. Either way the frames are committed,
stripped, as step 7 says. Shooting the frames needs no code and
no measuring, only the body and an hour; it is the contribution that
matters, since no table exists without it. The contributing guide says
how to get in touch
([CONTRIBUTING.md](../../../CONTRIBUTING.md#adding-a-cameras-focus-points)).

1. **Shoot one frame per selectable point in single-point autofocus**,
   the point moved through every position the body offers, in the
   body's full frame (FX on an FX body) and in landscape orientation.
   Any static subject with enough detail to focus on will do; the
   subject is not measured, the point is.
2. **Shoot the control frames**, which the file itself can check:
   - two repeats of points already shot, to show that a reading repeats;
   - a frame or two in portrait orientation, to show that the point is
     drawn turned with the picture and the file's bytes do not change;
   - two frames in a crop mode (DX on an FX body) with points near
     opposite corners, to measure how a point shifts into the crop,
     and the size of the crop's picture, its window, which their
     full-size previews and JPEGs give;
   - two frames RAW + JPEG at each smaller JPEG size the body offers
     (Medium and Small), uncropped, to measure which part of the frame
     each size's picture shows: a size whose picture is not the whole
     frame scaled is a window of it, as a crop's is;
   - two or three frames in auto-area mode, which record several points
     at once, to check the mask of points used against the display;
   - a frame or two in a dynamic-area mode;
   - a frame in manual focus, to see what the body writes then;
   - where the body has live view, four live-view frames with the focus
     area moved to the four limits of its travel: a live-view frame
     records its area in the file, so these calibrate the reading of
     every other frame.
3. **Open each frame in the maker's own software** (Nikon's NX Studio)
   with its focus-point display on, the picture fitted to the window
   with all four edges in view, the window the same size throughout, and
   save one screenshot per frame.
4. **Measure each screenshot**: the picture's bounds in the window and
   the drawn box's outer bounds, in screen pixels, converted to the
   frame's pixels by the ratio of the picture's size to its size on
   screen. A script does it from the screenshots' pixels; the method,
   the scale and the tolerance go into the record.
5. **Check the controls**: the live-view frames against the area their
   file records, the repeats against their originals, the portrait
   frames against the landscape readings turned, the crop frames against
   the origin of their window centered in the frame, which the crop tag
   must record too, the auto-area frames against their masks. Fit each
   JPEG of a smaller size onto the full-size preview of its own raw
   file, with a scale and an offset on each axis, as section 2.9 does:
   the part of the frame it covers is the size's window, which must lie
   centered and have the JPEG's shape.
6. **Read the files' bytes**: the point number, the layout code, the
   mask and the focus mode of every frame, with a script written from
   the notes. The mask's bit order is read off the single-point frames,
   where exactly one bit is set.
7. **Write the record** in this page, as section 2 is written: the
   session, what the body writes, the bit order, the table with its
   readings, the calibration, the control frames, and the fixtures.
   Write the table file in the code with its provenance and register
   it. Strip every frame of the session of its pixels and personal
   fields and commit it as a fixture
   ([`tests/fixtures/`](../../../tests/fixtures/README.md)), with the
   JPEG of one single-point frame; add the expected values of every
   frame, and the table's tests on that single-point frame, a crop frame
   and an auto-area frame; and run the tests. In the pull request say
   which software and version was run, and cite the frames as your own.
   A record names who shot the frames and who measured them; the frames
   are committed stripped, under the repository's license, with the
   photographer's agreement, and their pixels and personal fields
   never are.

What the record must give a reader: enough to repeat the measurement
and to judge its error. A viewer that draws the point draws a box far
larger than the tolerance of a careful reading, so a reading to a few
pixels is enough; what matters is that the error is known.

## 2. Nikon D600

Measured on 2026-10-26 on 56 frames shot with my own D600, RAW + JPEG
Fine Large, a 35 mm f/1.8 lens, one static scene, and read in Nikon NX
Studio 1.10.0, run as a reader to compare with. The frames are
numbered 1 to 56 in the session's order. Every value below was read
from the files' bytes with a script written from the notes and, for
the box, from the NX Studio screenshots measured as section 1 says.
The 56 NEF files are committed, stripped of their pixels and personal
fields, so that every value read from their bytes can be checked on
them, with the JPEG of frame 4 (section 2.7). **[F]** Section 2.9
records what the D600's smaller JPEG sizes show of the frame, measured
on RAW+JPEG pairs I shot on 2026-11-03, outside the session.

### 2.1 The session

| Frames | Shot | What they show |
|---|---|---|
| 1 to 39 | single point, one frame per point, landscape, FX | the table |
| 40, 41 | repeats of points 1 and 13 | the reading repeats |
| 42 to 44 | auto-area | the mask of points used |
| 45, 46 | manual focus | what a manual-focus shot writes |
| 47, 48 | portrait orientation, points 13 and 38 | the point turns with the picture |
| 49, 50 | DX crop, points 38 and 27 | the shift into the crop |
| 51, 52 | dynamic-area 21-point, AF-C, 51 in DX | a dynamic-area shot |
| 53 to 56 | live view, the area at the four limits of its travel | the calibration |

Of the 56, 45 are single-point frames with a point number: the 39, the
two repeats, the two portrait frames and the two DX frames. **[F]**

### 2.2 What the body writes

Through the viewfinder, focusing with autofocus, the D600 writes
AFInfo2 version `0100`, 30
bytes: detection method 0 at byte 4, the area mode at byte 5, the
layout code (FocusPointSchema) 3, the 39-point layout, at byte 6, the
primary point's number at byte 7, a mask of the points used in the
seven bytes 8 to 14, a zero frame and area in bytes 16 to 27, and 0 in
the in-focus byte 28. FocusMode is `AF-S  ` or `AF-C  `. A
manual-focus shot writes `MANUAL` and names no point; a live-view shot
keeps FocusMode `AF-S  ` and records a position instead of a point
number. Section 2.6 gives what each writes.
CropHiSpeed is
`[0, 6080, 4028, 6080, 4028, 0, 0]` with the crop off and
`[2, 6080, 4028, 3968, 2636, 1040, 696]` in DX. The raw image is
6080x4028 (DX: 3968x2636), with no CropArea; the JPEG is 6016x4016
(DX: 3936x2624). On all 56 frames the JPEG carries the same AFInfo2 and
the same CropHiSpeed as the NEF of the same frame. **[F]**

The area modes seen, with their counts: 0 (single point) on 45 frames
with the 39-point layout and on the 2 manual-focus frames with layout
code 0; 5 (dynamic area, 21 points) on 2; 8 (auto-area) on 3; 4 on the
4 live-view frames, with layout code 0. **[F]** The names are ExifTool's
for these codes, read in its published tag documentation [S][1], and
match the modes the frames were shot in. **[F]**

No frame of the session was shot in 3D-tracking. Eight frames I shot
in 3D-tracking on 2026-11-03, outside the session, through the
viewfinder (frames 7852 to 7859), write area-mode code 9 under
detection method 0, with the 39-point layout: two JPEGs alone, at the
Medium and Small sizes, and six RAW+JPEG pairs, whose NEF and JPEG
carry the same values. **[F]** ExifTool's published documentation
lists 9 under phase detection as 3D-tracking [S][1], which the frames
confirm. **[F]** The six pairs also measure the JPEG sizes (section
2.9).

### 2.3 The mask's bit order

On all 45 single-point frames with a point number exactly one bit of
the seven mask bytes is set: bit number − 1, counting from the least
significant bit of the first byte, so point 1 sets bit 0 of byte 8,
point 13 sets bit 4 of byte 9 and point 38 sets bit 5 of byte 12.
**[F]** ExifTool documents a bit order for the 11-point layout only
[S][1]; the 39-point order is measured here.

### 2.4 The table

The frame is 6016x4016, the body's full-size output and the frame its
live-view shots record. Every point's box reads 164x164 (readings 162.8
to 165.7). The centers are read from NX Studio's box and rounded to the
pixel; the tolerance is ±3 pixels (section 2.5). The name is the
viewfinder's row letter, A at the top to E at the bottom, and column
number, 1 at the left to 11 at the right; rows A and E have points over
the three inner columns only and number them 1 to 3. That is the order
in which ExifTool's published table names the numbers, read as
documentation [S][1], and the frames confirm it: 1 is the center, 13
the top of the inner columns' left one, 38 the top of the outer columns'
left one. **[F]** The mask bit is number − 1 (section 2.3).

| Number | Name | Bit | Center | Center as read | Box as read |
|---|---|---|---|---|---|
| 1 | C6 | 0 | (3008, 2007) | (3008.0, 2006.6) | 162.9 x 162.8 |
| 2 | B6 | 1 | (3008, 1755) | (3008.0, 1755.4) | 162.9 x 165.6 |
| 3 | A2 | 2 | (3008, 1503) | (3008.0, 1502.8) | 162.9 x 165.6 |
| 4 | D6 | 3 | (3008, 2258) | (3008.0, 2257.8) | 162.9 x 165.6 |
| 5 | E2 | 4 | (3008, 2510) | (3008.0, 2510.4) | 162.9 x 165.6 |
| 6 | C7 | 5 | (3247, 2007) | (3246.7, 2006.6) | 162.9 x 162.8 |
| 7 | B7 | 6 | (3247, 1755) | (3246.7, 1755.4) | 162.9 x 165.6 |
| 8 | A3 | 7 | (3247, 1503) | (3246.7, 1502.8) | 162.9 x 165.6 |
| 9 | D7 | 8 | (3247, 2258) | (3246.7, 2257.8) | 162.9 x 165.6 |
| 10 | E3 | 9 | (3247, 2510) | (3246.7, 2510.4) | 162.9 x 165.6 |
| 11 | C5 | 10 | (2768, 2007) | (2767.9, 2006.6) | 165.7 x 162.8 |
| 12 | B5 | 11 | (2768, 1755) | (2767.9, 1755.4) | 165.7 x 165.6 |
| 13 | A1 | 12 | (2768, 1503) | (2767.9, 1502.8) | 165.7 x 165.6 |
| 14 | D5 | 13 | (2768, 2258) | (2767.9, 2257.8) | 165.7 x 165.6 |
| 15 | E1 | 14 | (2768, 2510) | (2767.9, 2510.4) | 165.7 x 165.6 |
| 16 | C8 | 15 | (3486, 2007) | (3485.5, 2006.6) | 162.9 x 162.8 |
| 17 | B8 | 16 | (3486, 1705) | (3485.5, 1704.9) | 162.9 x 165.6 |
| 18 | D8 | 17 | (3486, 2308) | (3485.5, 2308.3) | 162.9 x 165.6 |
| 19 | C9 | 18 | (3724, 2007) | (3724.2, 2006.6) | 162.9 x 162.8 |
| 20 | B9 | 19 | (3724, 1705) | (3724.2, 1704.9) | 162.9 x 165.6 |
| 21 | D9 | 20 | (3724, 2308) | (3724.2, 2308.3) | 162.9 x 165.6 |
| 22 | C10 | 21 | (3963, 2007) | (3962.9, 2006.6) | 162.9 x 162.8 |
| 23 | B10 | 22 | (3963, 1705) | (3962.9, 1704.9) | 162.9 x 165.6 |
| 24 | D10 | 23 | (3963, 2308) | (3962.9, 2308.3) | 162.9 x 165.6 |
| 25 | C11 | 24 | (4203, 2007) | (4203.1, 2006.6) | 165.7 x 162.8 |
| 26 | B11 | 25 | (4203, 1705) | (4203.1, 1704.9) | 165.7 x 165.6 |
| 27 | D11 | 26 | (4203, 2308) | (4203.1, 2308.3) | 165.7 x 165.6 |
| 28 | C4 | 27 | (2529, 2007) | (2529.1, 2006.6) | 165.7 x 162.8 |
| 29 | B4 | 28 | (2529, 1705) | (2529.1, 1704.9) | 165.7 x 165.6 |
| 30 | D4 | 29 | (2529, 2308) | (2529.1, 2308.3) | 165.7 x 165.6 |
| 31 | C3 | 30 | (2289, 2007) | (2289.0, 2006.6) | 162.9 x 162.8 |
| 32 | B3 | 31 | (2289, 1705) | (2289.0, 1704.9) | 162.9 x 165.6 |
| 33 | D3 | 32 | (2289, 2308) | (2289.0, 2308.3) | 162.9 x 165.6 |
| 34 | C2 | 33 | (2050, 2007) | (2050.3, 2006.6) | 162.9 x 162.8 |
| 35 | B2 | 34 | (2050, 1705) | (2050.3, 1704.9) | 162.9 x 165.6 |
| 36 | D2 | 35 | (2050, 2308) | (2050.3, 2308.3) | 162.9 x 165.6 |
| 37 | C1 | 36 | (1812, 2007) | (1811.5, 2006.6) | 162.9 x 162.8 |
| 38 | B1 | 37 | (1812, 1705) | (1811.5, 1704.9) | 162.9 x 165.6 |
| 39 | D1 | 38 | (1812, 2308) | (1811.5, 2308.3) | 162.9 x 165.6 |

**[F]** The eleven columns lie at 1812, 2050, 2289, 2529, 2768, 3008,
3247, 3486, 3724, 3963 and 4203, about 239 pixels apart. The three
inner columns (5, 6 and 7) have five rows, at 1503, 1755, 2007, 2258
and 2510, about 252 apart; the eight outer columns have three, at 1705,
2007 and 2308, about 302 apart. The center point, 1, lies at the frame's
center (3008, 2008) within 2 pixels. The table stores the readings
rounded to the pixel, not a grid fitted to them: the readings are the
evidence, and a grid would be a guess at what the maker's software
draws.

### 2.5 How the table was read, and its tolerance

NX Studio fitted each picture to its window: at 36 % of its size for
the landscape FX frames, so that one screen pixel is about 2.8 frame
pixels and the box is 58 screen pixels wide; at 24 % for the portrait
frames (4.2 frame pixels, a box of 38); and at 54 % for the DX frames
(1.8 frame pixels, a box of 89). The screenshots were measured by pixel, not by eye: a script found
the picture's bounds in the window, taking the median of many rows
because the viewer's information overlay at the top-left fools a search
of a single row, and the pure-red box's outer bounds. Converted to the
frame's pixels and rounded, a reading is good to about 2 pixels, and
the table's tolerance is set at ±3.

**The live-view frames calibrate the reading.** Frames 53 to 56 record
their focus area in the file, in the 6016x4016 frame: an area of
540x540 centered at (343, 3673), (343, 343), (5671, 343) and
(5671, 3673), the four limits of the area's travel. The screenshots
read (342.6, 3670.8), (342.6, 342.4), (5671.9, 342.4) and
(5670.5, 3670.8), with a box of 539x539: NX Studio draws the box with
its outer edge at the recorded area's bounds, so the outer edge is what
the table records, and the reading is right to about 2 pixels. **[F]**

**The repeats read the same.** Frames 40 and 41, points 1 and 13 shot
again, read identically to their originals. **[F]**

### 2.6 The control frames

- **Portrait (frames 47 and 48, Orientation 8).** The files' bytes are
  the same as in landscape, points 13 and 38; NX Studio draws the point
  turned with the picture, at (1501, 3246) and (1703, 4202) in the
  turned 4016x6016 view, which is the landscape table's (2768, 1503)
  and (1812, 1705) rotated, within 2 pixels. The table stays in stored
  orientation, as every size and preview raw-files reports, and a
  viewer turns the point with the picture. **[F]**
- **DX crop (frames 49 and 50).** Points 38 and 27 land on the
  3936x2624 DX picture at (770, 1009) and (3162, 1613): their
  positions in the table less (1042, 696) and (1041, 695), that is,
  within 2 pixels of CropHiSpeed's origin (1040, 696), which, though
  CropHiSpeed counts the sensor's pixels, is also
  ((6016 − 3936) / 2, (4016 − 2624) / 2): the origin of the window
  centered in the output frame, in output pixels, with no correction for
  the border:
  CropHiSpeed's cropped size, 3968x2636, counts 32 and 12 pixels that
  the 3936x2624 picture does not have, as the raw image's 6080x4028
  counts 64 and 12 that the 6016x4016 output does not. The DX
  frames' NEF files hold a picture of the window's size too: on
  frames 49 to 51 the full-size preview is 3936x2624, as is the JPEG.
  So a point placed from the table on a DX frame shifts by
  CropHiSpeed's origin and is measured in that window, 3936x2624, in the
  NEF as in the JPEG
  ([ADR018](../../architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)).
  **[F]** In sensor pixels the DX crop lies 16 pixels left of the
  center, 1040 + 3968 / 2 = 3024 against 6080 / 2 = 3040, while the
  picture lies centered in the output: the left and top borders trimmed
  from the full frame and from the crop are the same, and the full
  frame loses 64 pixels across where the crop loses 32. So the frames
  cannot tell a shift by CropHiSpeed's origin from one to the window
  centered in the output, and the table keeps the window's size,
  3936x2624, measured on the frames; a file is placed on the crop only
  when CropHiSpeed's origin is that window's centered origin
  ([ADR018](../../architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)).
  **[I]** Whether the window lies centered, and CropHiSpeed records its
  origin, on other bodies is a fact per body, which the two crop
  frames of the procedure check; the D7200's 1.3x files record an
  origin that is not centered
  ([makernote-and-metadata.md](makernote-and-metadata.md#86-focus-point)).
  Two other readings miss the picture. With CropHiSpeed's cropped size,
  3968x2636, as the frame, a point scaled onto the NEF's own 3936x2624
  preview, by 3936/3968 across and 2624/2636 down, lands up to about 25
  pixels off at the far edge: point 27, at 3163 in the window, lands at
  3137. Half the output frame less that cropped size,
  ((6016 − 3968) / 2, (4016 − 2636) / 2), gives the origin (1024, 690),
  16 and 6 pixels off the frames' (1040, 696). **[I]**
- **Auto-area (frames 42 to 44).** Area mode 8; primary points 22, 22
  and 4; masks of 12, 13 and 9 bits. NX Studio draws one box per bit,
  and the union of the boxes measured spans the columns and rows the
  bits name. **[F]**
- **Dynamic area, 21 points (frames 51 and 52, AF-C).** Area mode 5,
  primary point 1, one bit set: the file records the point chosen, not
  the points the mode may use. **[F]**
- **Manual focus (frames 45 and 46).** FocusMode `MANUAL`, layout code
  0, area mode 0, point number 0, an empty mask and a zero frame: a
  manual-focus shot names no point at all. **[F]**
- **Live view (frames 53 to 56).** FocusMode `AF-S  `, detection
  method 1, area mode 4, layout code 0, point number 0, and a recorded
  position, which the existing rules for a recorded position give
  ([ADR012](../../architecture-decisions/adr012-focus-points-as-the-camera-records-them.md)).
  **[F]** Version 0100's in-focus byte is the contrast-detect result:
  the in-focus byte reads 1 on these four frames, where contrast
  detection ran, and 0 on every viewfinder frame, in focus or not.
  **[F]**

### 2.7 The fixtures

The whole session is committed: the 56 NEF files, stripped of their
pixels and personal fields as the Z 9 fixtures were
([`tests/fixtures/`](../../../tests/fixtures/README.md#the-d600-session)),
and the JPEG of frame 4, stripped as the Z 9's JPEGs were, in
`tests/fixtures/nikon-d600/`, whose
[manifest](../../../tests/fixtures/nikon-d600/README.md) lists each
frame with what it shows and its SHA-256. A test opens every frame and
checks what the reader gives it: every frame, whatever the shot, gives
the layout of the D600's 39 points from the table in the code, by its
Model; every frame shot through the viewfinder in autofocus gives the
points it names placed from the table, the primary as its focus point,
in the 3936x2624 window of the crop on a DX frame; the manual-focus
frames give none; and the live-view frames give the position they
record. The expected values were computed from the bytes and this
record's table, not from the reader. The
NX Studio screenshots stay private; the readings taken from them are in
sections 2.4 to 2.6.

Three of the frames serve the table's tests, frame 4 also as its
JPEG:

- frame 4, point 38 (B1, the top-left of the outer columns), as a NEF
  and as its JPEG: a single point far from the center, where a wrong
  table, a wrong bit order or a wrong frame shows, on both paths; the
  tests of its NEF and of its JPEG check every value of their metadata,
  point 38 at (1812, 1705) with its box of 164 by 164, as the focus
  point and in the layout, among them;
- frame 49, point 38 in DX: the shift into the crop;
- frame 42, auto-area: the mask of points used, 12 bits, with the
  primary among them.

Three files of the pairs of section 2.9 are committed beside the
session, stripped the same ways, in `tests/fixtures/nikon-d600-jpeg-sizes/`,
whose [manifest](../../../tests/fixtures/nikon-d600-jpeg-sizes/README.md)
lists them with their SHA-256: frame 7856's NEF and its Medium JPEG,
and frame 7858's Small JPEG, each shot in 3D-tracking with point 1.
The tests check that the NEF and the Small JPEG give point 1 at
(3008, 2007) in the 6016x4016 frame, and the Medium JPEG at
(3005, 2002) in the 6010x4006 window, each with the area mode
`Tracking`.

### 2.8 What the reader gives on my own files

The local corpus test, which runs the reader over a folder of camera
files and prints counts only
([docs/TESTING.md](../../TESTING.md#the-local-corpus-test)),
gives the same counts on the session's 56 NEF files as on its 56
JPEGs **[F]**:

- 54 files with a focus point: 50 placed from the table, and the 4
  live-view frames' recorded positions. The 2 manual-focus frames give
  none.
- Every file has the layout of 39 points, and every point placed from
  the table is a point of that layout, with its box, moved into the
  window on the 3 DX frames (49 to 51), whose JPEG is the window's size,
  3936x2624.
- Lists of the points used: 51 of one point, 47 of them placed from the
  table and the 4 recorded, and one each of 12, 13 and 9 points, the
  auto-area frames; 85 points in all, 81 of them with a number.
- AF-area modes, a camera setting, counted on the NEF files, each of
  which gives one: single point on 47, the 2 manual-focus frames among
  them, dynamic area on 2, auto area on 3, and tracking on the 4
  live-view frames, whose code 4 under contrast detection names subject
  tracking.

On 23 NEF and 16 JPEG files I shot with my D600 outside the session,
every NEF gives a point: 22 placed from the table, 2 of them DX frames
in the window, and 1 recorded in live view. 15 of the JPEGs gave one
when I counted them, the 2 DX JPEGs in the window. The 16th, a Medium
JPEG of 4512x3008, gave none: its shape, exactly 3:2, is further from
the table's 6016x4016 frame than the one pixel of rounding by which a
JPEG's point must fit its picture
([ADR014](../../architecture-decisions/adr014-picture-files-as-formats-of-their-own.md)),
while a Small JPEG of 3008x2008, half the frame, kept its point. The
table now keeps the window of the frame that a Medium JPEG shows,
which has its shape, and places such a JPEG's points in it (section
2.9); those 16 files have not been counted again. 19 of
the NEF files record area-mode code 9 under phase detection, read with
ExifTool, run as a reader to compare with. **[F]** Which mode they were
shot in is not recorded beside the code. The frames of section 2.2
confirm the code as 3D-tracking, so these files' lists take that mode,
`Tracking`, from the code alone; the reader has not been run on them
again to see it.

On the folder of the frames I shot on 2026-11-03, 7846 to 7859, 6 NEF
and 14 JPEG files, the reader gives every file a point placed from the
table, and every list holds points of the layout: the 6 NEF files and
the 7 JPEGs at the Large and Small sizes in the 6016x4016 frame, and
the 7 JPEGs at the Medium size in the 6010x4006 window of section 2.9.
The lists of the 6 NEF files and of the 8 JPEGs of the 3D-tracking
frames of section 2.2 take the area mode `Tracking`; the other 6 JPEGs,
shot in auto-area and single-point modes, take `Auto area` on 4 and
`Single point` on 2. **[F]**

### 2.9 The JPEG sizes

The D600 writes its JPEG at three sizes: Large, 6016x4016, the
table's frame; Medium, 4512x3008; and Small, 3008x2008. **[F]** The
table is read on the session's Large JPEGs (section 2.4), so a point
placed on a smaller JPEG must be measured in the part of the frame
that the smaller picture shows. The Small JPEG is half the frame on
both axes. The Medium JPEG is exactly 3:2, where three quarters of the
frame would be 4512x3012, so its size alone cannot tell whether its
picture is the whole frame scaled more down than across, or a part of
the frame scaled evenly.

I shot six RAW+JPEG pairs with my own D600 on 2026-11-03, outside the
session, frames 7854 to 7859 by the camera's numbering: two each at the
Large, Medium and Small sizes, of one static scene, with an AF-S Nikkor
50mm f/1.4G at f/1.4, through the viewfinder in 3D-tracking with the
center point, point 1 (the frames of section 2.2). Each JPEG was fitted
onto the full-size preview of its own NEF, 6016x4016 with the framing
of the Large JPEG, which exiv2, run as a reader, extracted: a script
written for this measurement matched small patches of the two pictures
by phase correlation, to a fraction of a pixel, and fitted a scale and
an offset on each axis to the matches, 158 to 1,122 patches a frame,
with residuals of about 0.05 pixels. **[F]**

| Frames | Size | Part of the 6016x4016 frame the JPEG shows | Scale |
|---|---|---|---|
| 7854, 7855 | Large, 6016x4016 | the whole frame, to within 0.03 pixels | 1.00000 |
| 7856, 7857 | Medium, 4512x3008 | x 2.90 to 6013.06, y 4.54 to 4011.40: 6010.2x4006.9 | 0.75072 on both axes |
| 7858, 7859 | Small, 3008x2008 | the whole frame, to within 0.05 pixels | 0.50000 |

The Medium bounds are the mean of the two frames, which agree to 0.05
pixels. **[F]** So the Medium JPEG is not the whole frame scaled more
in height than in width, nor a picture scaled by 0.75 with 4 rows cut
from it: it is a window of the frame, 6010.2x4006.9 frame pixels, 3:2,
centered to within 0.06 pixels (2.90 left and 2.94 right, 4.54 above
and 4.60 below), scaled evenly. **[F]** No tag records the window:
the Medium JPEG carries the same AFInfo2 and CropHiSpeed as its NEF
(section 2.2), CropHiSpeed recording no crop.

The table keeps that window as a whole number of frame pixels, centered
to the pixel: 6010x4006, at the origin (3, 5), the nearest such window
to the measured one
([ADR018](../../architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)).
A point placed in it and scaled onto the Medium JPEG lands within 0.08
of a Medium pixel across and 0.35 down of where the measured window
puts it, anywhere in the frame; the window of 6012x4008 at (2, 4),
exactly 3:2, would land up to 0.71 across and 0.45 down, and the whole
frame up to 2.2 across and 3.5 down. **[I]** The JPEG reader keeps the
point, since 6010x4006 has the JPEG's shape to within its one pixel of
rounding: 6010 × 3008 and 4006 × 4512 differ by 3,008, within the
longest side, 6,010, where the whole frame's products differ by 24,064.
**[F]** The Large and Small JPEGs show the whole frame and take the
table's frame. No DX frame was shot at a smaller size, so a DX JPEG
smaller than the crop's window still gives no point (section 2.6).

An indirect estimate, from the JPEG-only frames 7846 to 7853 shot the
same day with the same lens and settings, 5 Medium and 3 Small, fitted
each JPEG onto the 1632x1080 preview it embeds, and took that preview
to show the same part of the frame at every size. It gave a Medium
window about 1.5 pixels wider, 6011.7x4008. The embedded preview's own
window differs between the two batches, though: on the Small JPEGs its
margin is 5.4 frame pixels on the JPEG-only frames and 2.1 on the
pairs. So that method is indirect, and the window is the pairs'
direct fit alone; the difference is within the table's tolerance of
±3 frame pixels (section 2.5). **[F]**

A rule that mapped every JPEG of exactly 3:2 to the centered 3:2 window
of the frame, as a crop-mode JPEG's window is found from its shape,
would take the frame's whole width, 6016, where the picture shows
6010.2. It would land a point up to about 2 Medium pixels off. **[I]**
The size alone also cannot tell an export from a camera JPEG:

- An export scaled from a Large JPEG to exactly 4512x3008 is read as a
  Medium JPEG. Its points land up to about 2.3 pixels across and 3.8
  down off on the export. **[I]**
- An export cut from a larger JPEG to that size is read so too. Its
  points are off by as much as the cut moved the picture, hundreds of
  pixels. **[I]**
- An export scaled from a Medium JPEG to another size takes the whole
  frame. One taller than about 750 pixels has not the whole frame's
  shape and gives no point. At that height or less, the one pixel of
  rounding takes the two shapes for one, and its point lands under a
  pixel off. **[I]**

### 2.10 The layout on the picture

The table's frame is the body's full-size output, so the layout of the
39 points has the previews' framing only on a picture of the whole
frame. On a DX frame and on a Medium JPEG the picture is a window of the
frame (sections 2.6 and 2.9). There the layout placed on the picture is
the table's moved into the window, by the window's origin, as a point
placed from the table is
([ADR018](../../architecture-decisions/adr018-focus-points-placed-from-a-table-and-the-points-used.md)).
A point whose box the window does not hold whole is left out.

Computed from the table of section 2.4 **[I]**:

| Picture | Part of the 6016x4016 frame | Origin | Points held | Nearest box to an edge |
|---|---|---|---|---|
| FX, and a Large or Small JPEG | the whole frame | (0, 0) | 39 | 1,421 pixels |
| DX crop | 3936x2624 | (1040, 696) | 39 | 690 pixels |
| Medium JPEG | 6010x4006 | (3, 5) | 39 | 1,416 pixels |

So every window the table keeps holds every point, and no D600 file's
placed layout leaves one out. The nearest box on the DX crop is that of
the left column's points, 37 to 39.

The worked case: on a DX frame, point 38, at (1812, 1705) in the table's
frame, lies at (1812 − 1040, 1705 − 696) = (772, 1009) in the window.
NX Studio drew it on frame 49 at (770, 1009) (section 2.6). The layout
scaled onto the window without being placed would put it at
(1186, 1114), about 414 pixels right and 105 below. **[I]** The reader
gives frame 49 that placed layout, its 39 points in the 3936x2624
window, with point 38 at (772, 1009), where its focus point lies.
**[F]**

## 3. Bodies without a table

Every other body gives no point for a shot that names one, since
raw-files has no table for it. What my own files of other Nikon bodies
record, read with the same script, as counts only **[F]**:

| Body | Files | AFInfo2, layout | With a point number | Without | Live view |
|---|---|---|---|---|---|
| D300s | 647 | `0100`, 51-point (code 1) | 647, 600 of them point 1 | 0 | 0 |
| D7100 | 400 | `0100`, 51-point | 392 | 8 | 5, one of them a 16:9 crop |
| D7200 | 6,277 | `0100`, 51-point | 5,950 | 327 | 156, one of them a 1.3x movie crop |
| D3200 | 3,568 | `0100`, 11-point (code 2), numbers 1 to 11 | 3,317 | 251 | 28 |
| Z 9 | 8,976 | `0400`, no number | 0 | 8,976; 62 of the 168 with a zero frame carry a mask only (20 auto-area, 42 3D-tracking) | 8,808 with a position |

On the D300s, D7100, D7200 and D3200 files, every single-point and
dynamic-area file with a number has one mask bit set, and an auto-area
file 2 to 51; so the bit order
of the 51-point and 11-point layouts can be read the same way once
frames with known points exist. The D600's own files, 1,374 of them,
have a point number on 1,339 and none on 35 (34 through the viewfinder,
1 in live view), and the reader gives a focus point on the 1,339 and
none on the 35; 94 of them have an empty mask, the 35 and 59 with a
number (23 single-point, 36 dynamic-area), so the mask is not always
written beside the number; its 13 auto-area files, and the session's
three, set between 2 and 16 bits. **[F]**

Run over my own files, the reader gives these bodies no layout and no
point placed from a table. Of 263 D7200 NEF files, 3 give
a point, the positions recorded by live-view shots. Of 223 Z 9 NEF
files, 192 give a recorded position; the 31 without one are 27
manual-focus shots and 4 3D-tracking shots that record no position. Of
the 82 JPEGs I shot beside 82 of those NEF files, 55 give one, as those
NEF files do. **[F]**

A table for the 51-point bodies, the 11-point bodies or the Z 9's
mask-only shots needs a session on that body by the procedure of
section 1; the files above cannot give it, since no frame among them
records a known point. The public samples of raw.pixls.us show which
bodies name a point through the viewfinder
([test-data.md](test-data.md#23-files-checked-for-the-focus-point)).

## Sources

- [1] ExifTool, Nikon tags, the AFInfo2 tables and the point lists,
  read as documentation — https://exiftool.org/TagNames/Nikon.html
