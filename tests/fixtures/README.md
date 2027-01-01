# Test fixtures

Real files that a camera wrote, small enough to commit, that the tests
read as they are: seven from a Nikon Z 9, three NEF files and four JPEG
files, listed below; the 56 NEF files of a session shot with a
Nikon D600 with the JPEG of one of its frames, in
[`nikon-d600/`](nikon-d600/README.md), which lists them; and a NEF
file and two JPEG files of the same D600 at its smaller JPEG sizes, in
[`nikon-d600-jpeg-sizes/`](nikon-d600-jpeg-sizes/README.md), which
lists them; and a [DNG converted from an ARW](#the-converted-ilce-7m2-file) of
a Sony ILCE-7M2. Every other fixture is built in code.

| File | Crop mode | Frame | SHA-256 |
|---|---|---|---|
| `nikon-z9-dx.nef` | DX | 9908 | `2f8db98a8e19788f9b3427ec1530591833173962ceceaa7e693ab30579185157` |
| `nikon-z9-1x1.nef` | 1:1 | 9909 | `2ddfe140ca6f8cfbdd3aec355342a2a72fd9da13f847c5f532123c5e397bb263` |
| `nikon-z9-pinpoint.nef` | FX (no crop) | 2484 | `8005638e709625da97779840481d912d5fd129be5864c6177672641ea429862c` |

| File | Crop mode | Image size | Orientation | Frame | SHA-256 |
|---|---|---|---|---|---|
| `nikon-z9-fx.jpg` | FX (no crop) | 8256×5504, full | 1 | 9915 | `87cfa8ee041fbc823f074b94dd0026b06dfd3cf1bed66492b1812afdd5c2c10b` |
| `nikon-z9-dx.jpg` | DX | 5392×3592, full | 1 | 9936 | `2d4e0736c7cd58963b250f1de47caf1161de42f7b4b2ae34ef6411ab178a4ac1` |
| `nikon-z9-16x9.jpg` | 16:9 | 6192×3480, middle | 8, portrait | 9954 | `74106bc62d37eac2b89e3b5f2c2d07639f54d21c25feee4dc577471c81a7c017` |
| `nikon-z9-pinpoint.jpg` | FX (no crop) | 8256×5504, full | 1 | 2484 | `96a6de50530c66a21404e75899efd52ed5fb844c7dc6908660b0cdbd9dbd6970` |

## Where they come from

Where this page says *I*, it is me, Alvaro Kuolas, who maintains raw-files,
writing about my own cameras.

I took the two NEF pictures with my own Z 9 on 2026-10-19, one in DX crop
mode and one in 1:1, with a single autofocus point placed in the top-left
corner of the picture. They were taken to tell apart the two ways a crop
mode records its focus point: as a fraction of the cropped picture, which
the reader scales, or as a position in the full frame, which the reader
shifts into the cropped window. A point near the center lands in the same
place either way, and every public sample of a crop mode has its point near
the center, so no public sample can tell the two apart.

I took the three JPEG pictures with the same camera on 2026-10-22, to
check what a camera JPEG records in each crop mode and image size
([ADR015](../../docs/architecture-decisions/adr015-the-focus-point-of-a-crop-mode-jpeg.md)):
one in FX, the camera's full output, at full size; one in DX crop mode at
full size; and one in 16:9 crop mode at the middle size, taken in
portrait orientation, so that the picture is stored on its side with
Orientation 8. None of the public JPEG samples the tests use is shot in
a crop mode or in portrait orientation.

I took the pinpoint picture, a NEF and its JPEG, with the same camera
on 2026-11-19, in FX at full size, in pinpoint AF with the point placed
off-center, to confirm the area-mode code the Z 9 writes in that mode
([the NEF notes' record](../../docs/formats/nef/test-data.md#23-files-checked-for-the-focus-point)).

## What was kept, replaced and removed

### The Z 9's NEF files

Each file is the camera's file with its pixels and personal fields
removed, and its structure and the values the reader reads kept as the
camera wrote them.

- **Kept:** the TIFF header, in the camera's little-endian byte order,
  and IFD0 (Make, Model, Orientation, Software,
  DateTime, the pointers to the SubIFDs and the Exif IFD, and the small
  tags); the six SubIFDs with their tags; from the Exif IFD, the
  exposure, the capture times with their fractions of a second and
  offsets from UTC, and the lens's model and specification; the
  MakerNote, in its layout with an embedded TIFF header, with 32 of its
  80 entries: every entry whose value fits in the entry itself, and
  FocusMode, CropHiSpeed, CropArea, Lens, AFInfo2 and the PreviewIFD; and
  the raw SubIFD's block of compression parameters, NikonNEFInfo
  (0xC7D5).
- **Replaced:** every JPEG (IFD0's, SubIFD0's, SubIFD2's and the
  MakerNote's preview) by a stub JPEG of 122 bytes with no image in it,
  whose frame header keeps the original's size, the same stub the
  fixtures built in code use; the raw data, the pixels, by 64 bytes
  starting `FF 10 FF 50`; and the small gray image of SubIFD3 by 64 zero
  bytes.
- **Removed:** the serial numbers of the camera and of the lens
  (BodySerialNumber, LensSerialNumber and the MakerNote's SerialNumber);
  the shutter counts (the MakerNote's ShutterCount and
  MechanicalShutterCount); the MakerNote's encrypted blocks (ShotInfo,
  ColorBalance and LensData); the linearization table and the blocks of
  menu settings; the XMP packet; Artist, Copyright and UserComment; the
  GPS IFD; and every other MakerNote value stored outside its entry, the
  white balance setting's text (0x0005) and the white balance
  fine-tuning (0x003F) among them.

Once they were stripped, I checked that no byte sequence of the
removed serial numbers or shutter count remains in any of the three
files, that none holds a run of six or more digits, and that the focus fields,
CropHiSpeed, CropArea and the raw size are those of the camera's file.

The 64 bytes that stand for the raw data start as High Efficiency data does, and
the rest are zeros. So reading the raw data gives `Unsupported`. Without the
Cargo feature `jpeg-xs`, the error says that the feature is off. With it, the
error says that raw-files does not know the header.

### The Z 9's JPEG files

Each file keeps the camera's Exif segment, all 65,536 bytes of it, with
every IFD, value and offset where the camera put them, so that the reader
walks the camera's own layout; its images are replaced and its personal
fields zeroed in place. Each is 69,998 bytes.

- **Kept:** the start of the image (SOI); the Exif segment, in the
  camera's little-endian byte order: IFD0 (Make,
  Model, Orientation, Software, DateTime, the resolution tags and the
  pointers to the Exif and GPS IFDs), the Exif IFD (the exposure, the
  capture times with their fractions of a second and offsets from UTC,
  and the lens's model and specification), the GPS IFD's one entry and
  the Interoperability IFD, IFD1, and the MakerNote, in its layout with
  an embedded TIFF header, with all 75 of its entries, FocusMode,
  CropHiSpeed, Lens and AFInfo2 among them; and the MPF segment, whose
  index lists the main image and two smaller ones.
- **Replaced:** every image by the stub JPEG of 122 bytes with no image
  in it, whose frame header keeps the original's size, the same stub the
  fixtures built in code use. The main image's tables, frame header and
  scan give way to the stub's, after the kept segments. IFD1's thumbnail,
  160 by 120, is written where it was, and the rest of the length IFD1
  declares for it is zeros, so that nothing in the Exif segment moves.
  The two MPF images, 640 by 424 and 1620 by 1080 (640 by 360 and 1920
  by 1080 on the 16:9 shot), each of which held a small Exif segment of
  its own in the camera's file, become stubs too, written after the main
  image, and the MPF index gives each stub's offset and size.
- **Zeroed in place**, each value's bytes set to zero with its tag, type,
  count and offset kept: the serial numbers of the camera and of the
  lens (BodySerialNumber, LensSerialNumber and the MakerNote's
  SerialNumber); the shutter counts (the MakerNote's ShutterCount and
  MechanicalShutterCount); the time the camera was switched on (the
  MakerNote's PowerUpTime); the MakerNote's encrypted blocks (ShotInfo,
  ColorBalance and LensData); Artist, Copyright and UserComment; and the
  GPS IFD's one value, its version.
- **Dropped:** the XMP segment, and the zeros the camera wrote before
  each MPF image.

Once they were stripped, I checked that no byte sequence of the zeroed
serial numbers or shutter count remains in any of the four files, as
text or as a binary number in either byte order, nor the bytes of the
time the camera was switched on; that every GPS value is zero and no XMP
is left; that the Exif segment differs from the camera's only inside the
zeroed values and the thumbnail; that no run of six or more digits
remains outside the capture times but the four-digit version fields that
MakerNote blocks start with; and that every image keeps its frame size,
and the focus fields, CropHiSpeed, FocusMode, the orientation, the
exposure, the capture times and the lens are those of the camera's file.

## What they test

The crop rule of the focus point, on real camera bytes, beside the
previews and the metadata of real Z 9 files. In the full 8256 by 5504
frame, for the NEF files:

- `nikon-z9-dx.nef`, the DX crop, which cuts both sides: AFInfo2 records
  the center (636, 572) and an area of 420 by 468, and the reader scales
  them onto CropArea's 5392 by 3592, giving the center (415, 373) and an
  area of 274 by 305.
- `nikon-z9-1x1.nef`, the 1:1 crop, which keeps the height: AFInfo2
  records the center (1797, 424) and an area of 291 by 323, and the
  reader moves the center into CropArea's 5504 by 5504 window, 1376
  pixels from the frame's left edge, giving the center (421, 424) and the
  same area.

For the JPEG files, which hold no CropArea, the reader places the point
on the JPEG's own picture
([ADR015](../../docs/architecture-decisions/adr015-the-focus-point-of-a-crop-mode-jpeg.md)):

- `nikon-z9-fx.jpg`, no crop: AFInfo2 records the center (4225, 2614)
  and an area of 406 by 406 in a frame of the JPEG's own size, and the
  reader gives them as recorded.
- `nikon-z9-dx.jpg`, the DX crop: AFInfo2 records the center (1024, 718)
  and an area of 226 by 258, and the reader scales them onto the JPEG's
  5392 by 3592, giving the center (669, 469) and an area of 148 by 168.
- `nikon-z9-16x9.jpg`, the 16:9 crop at the middle size, which keeps the
  width: AFInfo2 records the center (878, 4504) and an area of 162 by
  178, and the reader moves the center into the window of the JPEG's
  shape, 8256 by 4640, 432 pixels below the frame's top edge, giving the
  center (878, 4072) and the same area. Every preview takes the file's
  Orientation 8.

Each point is the one the reader gives on the raw file of the same shot,
placed on the same frame. The tests also check each JPEG's four
previews, where the camera's layout puts them, and every value of its
metadata.

The pinpoint shot checks the area mode on real camera bytes: its NEF
and its JPEG record area mode 192 under detection method 1, contrast
detection, with no crop, and the reader gives the area mode `Pinpoint`
on both, with the point as recorded, the center (5522, 1847) and an
area of 162 by 178 in the full frame. The DX and 16:9 JPEGs write the
same code and take the same name; the two crop NEF files write 193,
single point, and the FX JPEG 207, 3D-tracking.

Each file's previews and metadata are rows of the same kinds as the
downloaded samples', and so are those of frame 4 of the D600 session and
its JPEG. The rows are in tables of their own in the `fixtures.rs` of
`tests/nef/` and of `tests/jpeg/`, `FIXTURES` and `FIXTURE_METADATA`. They
are checked whether or not the samples are downloaded. [The sample files
page](../../docs/formats/sample-files.md) says what a row holds and how
to check one by hand.

The tests check every camera setting each file gives. From the Exif
IFD, the same on all six shots but the metering: aperture priority,
multi-segment (Nikon's matrix) metering, or spot metering on the
pinpoint shot, a flash that did not fire, with no mode recorded, and
auto white balance, which the JPEG files' MakerNote
confirms with `AUTO0`. From the MakerNote: the color temperature auto
white balance chose, which differs from shot to shot; the electronic
shutter; and the image area of each crop mode, from CropHiSpeed. The NEF
files also give the large raw size, and the JPEG files a recorded zero
fine-tuning, `0/4, 0/4`; a JPEG gives no raw size, and the NEF files no
fine-tuning, since the stripping removed it. The JPEG files record the
color space sRGB in their Exif IFD, which alone decides; the NEF files,
like every Nikon raw file checked, record no ColorSpace there, so their
MakerNote's sRGB is the one given.

The tests also cut all seven files at every length and overwrite each of
their bytes, but, in the JPEG files, those of three spans of zeros that
no reader parses, the zeroed ShotInfo, the padding after the thumbnail's
stub and the camera's zeros after the thumbnail's declared length, up to
the end of the Exif segment; and the fuzzer starts from copies of them.

## The D600 session

I shot the 56 frames of [`nikon-d600/`](nikon-d600/README.md) with my
own D600 on 2026-10-26, RAW + JPEG, to measure where the body's
autofocus points lie on the picture, as the NEF notes record
([autofocus-points.md](../../docs/formats/nef/autofocus-points.md#2-nikon-d600)).
The whole session is committed, so that every value the record reads
from the files' bytes can be checked on them: the NEF files, and of the
JPEGs only frame 4's, beside its NEF, so that the point is checked on
the JPEG too. The folder's README lists each file with what it shows and
its SHA-256.

Each file is stripped by the rules of the Z 9's NEF files, adapted to
the D600's layout, and all 56 come out alike, 2,452 bytes each.

- **Kept:** the TIFF header, in the camera's big-endian byte order, and
  IFD0 (Make, Model, Orientation, Software, DateTime, DateTimeOriginal,
  the pointers to the SubIFDs and the Exif IFD, and the small tags); the
  three SubIFDs with their tags; the Exif IFD but for UserComment: the
  exposure, the capture times with their fractions of a second, and the
  other shooting settings it records; and the MakerNote, in its layout with an embedded
  TIFF header, with 31 of its 60 entries: every entry whose value fits
  in the entry itself but ShutterCount, and FocusMode, CropHiSpeed, Lens,
  AFInfo2 and the PreviewIFD, whose entries are kept but its resolution,
  stored outside its entries. The D600 writes no CropArea, no lens tags
  in the Exif IFD and no Interoperability IFD.
- **Replaced:** IFD0's thumbnail, an uncompressed RGB image of 160 by
  120, and the raw data, the pixels, each by 64 zero bytes; and every
  JPEG (SubIFD0's full-size one, 6016 by 4016, or 3936 by 2624 in DX,
  SubIFD2's of 1632 by 1080 and the MakerNote's preview of 570 by 375)
  by the stub JPEG of 122 bytes with no image in it, whose frame header
  keeps the original's size. The thumbnail's 64 bytes are not its
  160 by 120 pixels, so it gives no preview, where the original gives
  one, of pixels.
- **Removed:** the camera's serial number (the MakerNote's
  SerialNumber); the shutter count (the MakerNote's ShutterCount); the
  time the camera was switched on (the MakerNote's PowerUpTime); the
  MakerNote's encrypted blocks (ShotInfo, ColorBalance and LensData);
  the linearization table and the blocks of settings; the XMP packet;
  Artist, Copyright and UserComment; the GPS IFD; and every other
  MakerNote value stored outside its entry, the white balance setting's
  text (0x0005) among them.

Once they were stripped, I checked on each of the 56 files that no byte
sequence of the removed serial number, shutter count or switch-on time
remains, as text or as a binary number in either byte order, nor the
text of Artist, Copyright or UserComment; that it holds no GPS IFD, no
XMP, no owner's name and no serial number tag; that no run of six or
more digits remains; and that every value kept is the camera's, byte
for byte, AFInfo2, FocusMode, CropHiSpeed and the orientation among
them.

Frame 4's JPEG is stripped by the rules of the Z 9's JPEG files, and is
69,876 bytes.

- **Kept:** the start of the image (SOI); the Exif segment, all 65,536
  bytes of it, in the camera's big-endian byte order: IFD0 (Make, Model,
  Orientation, Software, DateTime, the resolution tags and the pointers
  to the Exif and GPS IFDs), the Exif IFD (the exposure, the capture
  times with their fractions of a second, ColorSpace and the other
  shooting settings it records), the GPS IFD's one entry and the
  Interoperability IFD, IFD1, and the MakerNote, in its layout with an
  embedded TIFF header, with all 56 of its entries, FocusMode,
  CropHiSpeed, Lens, AFInfo2, the white balance setting's text and the
  PreviewIFD among them; and the MPF segment, whose index lists the main
  image and one smaller one.
- **Replaced:** every image by the stub JPEG of 122 bytes with no image
  in it, whose frame header keeps the original's size: the main image,
  6016 by 4016, after the kept segments; IFD1's thumbnail, 160 by 120,
  and the MakerNote's preview, 570 by 375, each written where it was,
  the rest of the length declared for it zeros, so that nothing in the
  Exif segment moves; and the MPF image, 1632 by 1080, written after the
  main image, the MPF index giving the stub's offset and size.
- **Zeroed in place**, each value's bytes set to zero with its tag,
  type, count and offset kept: the camera's serial number (the
  MakerNote's SerialNumber); the shutter count (the MakerNote's
  ShutterCount); the time the camera was switched on (the MakerNote's
  PowerUpTime); the MakerNote's encrypted blocks (ShotInfo, ColorBalance
  and LensData); Artist, Copyright and UserComment; and the GPS IFD's
  one value, its version. The D600 writes no BodySerialNumber,
  LensSerialNumber or MechanicalShutterCount.
- **Dropped:** the XMP segment, and the zeros the camera wrote before
  the MPF image.

Once it was stripped, I checked it as the Z 9's JPEG files were
checked, with every part of Artist, Copyright and UserComment among the
byte sequences that must not remain; no run of six or more digits
remains outside the capture times at all. I checked it once more with
a second walk of its structure, sharing no code with the stripping:
that none of those sequences, nor a run of digits from the camera's XMP
segment, remains; that every zeroed value and the GPS value is zero;
that only the Exif and MPF segments are kept, with no XMP text left;
that every image is a stub of the camera's frame size, with no 16-byte
stretch of the camera's images, taken every 512 bytes, left in the
file; and that every other value is the camera's, byte for byte.

The tests open every frame and check what the reader gives it: the
model, the orientation, the image area that CropHiSpeed names, the
layout of the D600's 39 points, which the D600's table in the code
gives every frame by its Model, whatever the shot, and that layout
placed on the picture, all 39 points in the table's frame or, on the DX
frames, in the crop's window, as on frame 49, whose point 38 lies at
(772, 1009); on the frames shot through the viewfinder in autofocus,
which name their points by number, those points placed from the table,
in the crop's window on the DX frames; no focus point on the manual-focus frames, which name none; and
on the four live-view frames the point AFInfo2 records. On frame 4, shot
through the viewfinder with point 38, they check every value too: its three previews, each a stub;
the capture time, with the offset from UTC that WorldTime gives, since
the D600 writes no OffsetTimeOriginal; the exposure; the lens's range,
which only the MakerNote records; the sizes; the camera settings, from
the Exif IFD aperture priority, multi-segment metering, a flash set off
that did not fire and auto white balance, and from the MakerNote a
recorded zero fine-tuning (0x000B), whose two values fit in their entry
and so were kept, and sRGB; and point 38 at (1812, 1705) with its box of 164 by 164,
placed from the table as its focus point and in the layout. It gives
no color
temperature, shutter, image area or raw size: the D600 writes no
ColorTemperatureAuto, ShutterMode or ImageSizeRAW, the stripping
removed the white balance text, and CropHiSpeed's crop setting, 0,
names no image area.

On frame 4's JPEG they check every value too, as on the Z 9's JPEG
files: its four previews, the thumbnail, the MakerNote's preview, the
MPF image and the file itself, each where the camera's layout puts it;
the NEF's capture time, exposure and lens's range; the image size of
its frame header, 6016 by 4016, and no raw size; the NEF's camera
settings, with the color space sRGB from the Exif IFD's ColorSpace,
which the NEF lacks, and the white balance text `AUTO1`, which the JPEG
keeps and which agrees with Exif's auto; and point 38 placed from the
table where the NEF's is, at (1812, 1705) with its box of 164 by 164 in
the 6016 by 4016 frame, which is the JPEG's own size, as its focus
point and in the layout.

The tests that cut files at every length and overwrite their bytes take
frame 4, which stands for the others' layout, and its JPEG, whose bytes
they overwrite but in the spans of zeros they skip in the Z 9's JPEG
files and the zeros after the MakerNote preview's stub; and the fuzzer
starts from copies of frames 4, 42 and 49 and of frame 4's JPEG.

## The D600's JPEG sizes

I shot six RAW+JPEG pairs with the same D600 on 2026-11-03, two at each
of its JPEG sizes, to measure which part of the frame each size's
picture shows, as the NEF notes record
([autofocus-points.md](../../docs/formats/nef/autofocus-points.md#29-the-jpeg-sizes)):
the Medium JPEG, 4512x3008, shows a window of the 6016x4016 frame, not
the whole of it, and the D600's table keeps that window. Three of their
files are committed in
[`nikon-d600-jpeg-sizes/`](nikon-d600-jpeg-sizes/README.md), which
lists them with their SHA-256: frame 7856's NEF and its Medium JPEG,
and frame 7858's Small JPEG, so that the point is checked in the window
of the Medium JPEG, in the whole frame on the Small one, and in the
whole frame on the NEF of a Medium shot.

The NEF is stripped by the rules of the session's NEF files, above, and
is 2,452 bytes, with 31 of its MakerNote's 60 entries; each JPEG by the
rules of frame 4's JPEG, above, and is 69,876 bytes, its main image a
stub of its own size, 4512 by 3008 or 3008 by 2008. Once they were
stripped, I checked them as the session's files were checked: the NEF
with the checks of the session's NEF files, and each JPEG with both
walks of frame 4's, the stripping's and the second one that shares no
code with it. No byte sequence of the removed or zeroed serial number,
shutter count, switch-on time, Artist, Copyright or UserComment
remains, no run of six or more digits remains outside the capture
times, and every value kept is the camera's, AFInfo2, FocusMode and
CropHiSpeed among them.

The tests open each file and check that the NEF gives point 1 placed
from the table at (3008, 2007) in the table's 6016 by 4016 frame, as
every NEF does whatever size its JPEG was shot at; that the Medium JPEG
gives it at (3005, 2002) in the 6010 by 4006 window, its center moved
back by the window's origin, (3, 5); and that the Small JPEG gives it
at (3008, 2007) in the 6016 by 4016 frame; each with its box of 164 by
164, from a table, as the primary of a list of that point alone, with
the AF-area mode `Tracking` as a camera setting, and with the layout of the D600's 39 points,
placed on each picture in the frame or the window its point takes.

## The converted ILCE-7M2 file

`sony-ilce-7m2-converted.dng` is a DNG that Adobe's software made from an ARW I took
with my own ILCE-7M2. It has 37,965 bytes, and its SHA-256 is
`8d3b355ab7241eeadb20795637236fafd0670ce8e34a2768967a4eca70709d02`.

It tests that a Sony MakerNote is read where the converter put it. Its offsets still
count from the start of the ARW, which is not there. No public DNG was converted from a
Sony file ([the DNG notes](../../docs/formats/dng/container-and-metadata.md#what-adobes-converters-keep)).

The file is built anew, and holds only this:

- **IFD0:** Make, Model, Orientation, the two versions of DNG, and the private data
  with the MakerNote's block alone.
- **The Exif IFD:** the exposure, the capture times and the lens's name and range.
- **The raw data's directory:** its sizes and its crop. A JPEG frame header
  stands for the raw data.
- **The MakerNote:** its length, its 94 entries and its offsets, as the camera wrote them.
  28 tags that raw-files reads keep their values.

Every other byte of the MakerNote is zero. That covers the records Sony enciphers,
one of which holds a serial number of the camera, and each value that raw-files does
not read. I checked that nothing of that serial number is left, as stored or
deciphered, and nothing distinctive of the other values.

## License and changes

I, who took the photographs, publish these files under the
repository's license, GPL-3.0-or-later. Copies taken while the
repository was under MIT OR Apache-2.0 keep those terms.

The Z 9's NEF files were made on 2026-10-20, its JPEG files on
2026-10-22, the D600's NEF files on 2026-10-27, its JPEG on
2026-10-28, the files of `nikon-d600-jpeg-sizes/` on 2026-11-03,
and the ILCE-7M2's on 2026-12-29.
Only I can
regenerate them, from the camera's original files, which are not
public; that is why this page records how they were made and what was
removed. A change to any file changes its SHA-256, above, in
[`nikon-d600/README.md`](nikon-d600/README.md) or in
[`nikon-d600-jpeg-sizes/README.md`](nikon-d600-jpeg-sizes/README.md),
which must then be updated in the same change.
