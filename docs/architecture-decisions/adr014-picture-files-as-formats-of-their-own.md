# ADR014: Picture files as formats of their own

- Status: Accepted
- Builds on: [ADR009](adr009-public-api-shape.md), the shape of the
  public API; [ADR011](adr011-metadata-from-standard-tags.md), metadata
  from the standard tags; [ADR012](adr012-focus-points-as-the-camera-records-them.md),
  focus points as the camera records them
- Date: 2026-10-21
- Revision: 11, 2027-01-01
- Issue: #35; the handle's name #107; the MPF previews #53; TIFF
  pictures #302; editors' TIFF exports #303; their other shapes #314;
  DNG files and the 64-bit form of TIFF #395; how a CR3 is told, and
  Canon's MakerNote in a picture file #420; how a CR2 is told, and
  the second JPEG of some CR2 files, #472

## Context

Many photographers have the camera write a JPEG beside each raw file, or
shoot JPEGs alone, and keep the JPEGs an editor exports beside the raw
files they came from. Some cameras can write the picture as an
uncompressed TIFF file in place of the JPEG, and editors export TIFF
files too. A culler shows all of these in one list. From a
JPEG it needs what it takes from a raw file: the capture time, the camera
and lens, the exposure and the orientation, small previews for its grid,
and the focus point to judge sharpness. It also needs to tell a raw file
from a JPEG, to pair the two files of one shot.

A file format is three things that vary independently. Its container
arranges the file's parts: NEF and ARW files are TIFF structures, a
JPEG is a series of marker segments, and Canon's CR3 files, built from
boxes, are neither. The codecs of the images inside
it are another matter: Nikon's HE and HE\* NEF files keep the TIFF
container and code their raw data with a codec based on JPEG XS (see
the [NEF notes](../formats/nef/raw-data.md#he-and-he)). Whether it holds
a camera's raw sensor data is a third: a JPEG holds none. None of the
three says what a caller can get from a file. An HE\* NEF gives its
previews and its metadata whether or not its raw data can be decoded,
as [ADR009](adr009-public-api-shape.md) has every capability succeed or
fail on its own; a JPEG, which is neither a TIFF structure nor a raw
file, records the same metadata and holds previews of its own. Until a
format is read, `open` refuses its files with the `UnknownFormat`
error, the one for a file whose format raw-files does not recognize.

What a JPEG file holds is set out in public standards:

- **The JPEG standard** (ITU-T T.81) describes a JPEG stream as a series
  of marker segments: the start of the image (SOI), tables and
  application data, the frame header, which gives the image's size and
  how it is coded, and then the scan, which holds the compressed image up
  to the end marker (EOI). A lossless frame keeps every sample value
  exactly, which is how some raw files store their raw data, not a
  picture to show.
- **JFIF** (ITU-T T.871) puts an APP0 segment right after SOI, and Exif
  puts its APP1 segment there. Neither standard mentions the other, so
  in a file that follows both, one of the two segments comes second.
- **Exif** (CIPA DC-008) puts the camera's metadata in an APP1 segment:
  the word `Exif` and two zero bytes, then a whole TIFF structure, the
  same structure a NEF or an ARW file is, whose offsets count from its
  own header inside the segment. Its IFD0 and Exif IFD hold the standard
  tags that [ADR011](adr011-metadata-from-standard-tags.md) reads; its
  IFD1 holds a small JPEG thumbnail; its MakerNote holds the
  manufacturer's own data, in a layout the standard leaves to the
  manufacturer. A segment's length is a two-byte number, so all of it
  fits in less than 64 KiB.
- **The Multi-Picture Format** (CIPA DC-007, MPF) lets a file hold more
  images after the end of the first: an APP2 segment lists them, each with
  its type, size and offset, counted from the list's own header. The
  types are:
  - the main image, which is the file itself;
  - large thumbnails for screens, copies of the picture with its aspect
    ratio, in five classes of at most 640×480, 1920×1080, 3840×2160,
    7680×4320 and 15360×8640 pixels, at most one of each class;
  - a frame of a multi-frame file: one view of a panorama, of a stereo
    pair or of a set of views;
  - an original kept for preservation, the picture as it was before an
    edit;
  - a gain map, from which a viewer rebuilds a high dynamic range
    picture: data, not a picture to show;
  - an undefined type, which says nothing of what the image is;
  - a family of type addition images, each type defined apart from the
    standard.

  Each of these images is a whole JPEG stream, so each passes the checks
  that a preview's bytes pass.

We read eight camera-original JPEGs published on Wikimedia Commons under
open licenses, one from each of eight bodies, checked byte by byte to be
as the camera wrote them:

| Body | File on Wikimedia Commons |
|---|---|
| Sony ILCE-7M3 | `Acanthodactylus_erythrurus_2025.jpg` |
| Sony ILCE-7RM2 | `Ulpu_Pajari_puhumassa_vastaanotettuaan_tiedonjulkistamisen_valtionpalkinnon_2.jpg` |
| Sony DSC-RX100M4 | `여의도한강공원샛강생태공원문화다리_09.jpg` |
| Sony ILCE-6000 | `140319_MS_Queen_Elizabeth_Kobe_Japan01o.JPG` |
| Sony DSLR-A100 | `"Krone"_flag_on_line_5_tram_(2564030031).jpg` |
| Nikon D5300 | `"Tours"_French_restaurant_in_Omotesando.JPG` |
| Nikon D70 | `"Stadswandeling".JPG` |
| Canon PowerShot G7 X | `DC-3_OH-LCH_at_EFJM_20160717.jpg` |

They showed:

- **Each is laid out as the Exif standard says.** The Exif APP1 segment
  comes right after SOI. IFD0 names the make, the model and the
  orientation; the Exif IFD holds the capture time and the exposure; IFD1
  holds a JPEG thumbnail of 160×120 pixels (128×85 on the D70). The
  thumbnail and the MakerNote lie inside the segment, and the size in the
  frame header equals the size the Exif tags record (PixelXDimension and
  PixelYDimension) on every file. No file has a second Exif segment.
- **Most hold larger previews in MPF.** The four newer Sony files and the
  G7 X list one image of 1616×1080 or 1620×1080 pixels, the D5300 two, of
  640×424 and 1620×1080, all stored after the end of the main image. Each
  is a large thumbnail, of class 2, or of classes 1 and 2 on the D5300.
  The D70 and the A100 hold no MPF segment.
- **The MakerNotes are those of the raw files, with offsets counted from
  the segment's TIFF header.** The D5300 and D70 files hold the Nikon
  layout that NEF files use, which carries a TIFF header of its own as the
  base of its offsets. Every Sony file starts its MakerNote with the
  12-byte header `SONY DSC ` and three zero bytes, which among the ARW
  samples only the A100's has, and counts its offsets from the TIFF
  header inside the Exif segment, as an ARW counts them from the start of
  the file. Read that way, the ILCE-7M3 records its focus point off
  center, at (1783, 1804) in a frame of 3936×2624, the size of its
  picture, and the ILCE-7RM2 at the exact center (3976, 2652) of
  7952×5304.
- **The D70's MakerNote holds a preview too.** Its PreviewIFD holds a
  JPEG of 564×372 pixels, inside the length the MakerNote declares; the
  D70's NEF sample holds one of the same size (raw.pixls.us file 2060).
- **One value points outside the segment.** The ILCE-6000's MakerNote
  tag 0x2001 points at 549,518 bytes inside the MPF image after the main
  image. No reader in raw-files reads that tag.
- **Sony pads its files.** The ILCE-7M3, ILCE-7RM2 and ILCE-6000 files
  end with zeros after the last image's end marker, 28,400 to 31,620
  bytes of them, up to a multiple of 64 KiB; the RX100M4 and the A100
  end at the marker.

A JPEG holds no raw data, so nothing in it gives a raw size, and its
pixels are the picture.

An editor that exports a JPEG writes new pixels: it may crop them, scale
them, or turn them upright and record that no turn is needed. It may
also copy the camera's Exif segment, MakerNote included, into the export
unchanged, since it cannot rewrite a block whose layout it does not know.
Such a file's MakerNote still records the frame and focus point of the
camera's picture, which may no longer be the file's.

A program that takes any file whose extension `Format::from_extension`
knows for a raw file would take every `.jpg` for one, once JPEG is a
`Format`, and every `.tif` once TIFF is one.

The Exif standard (CIPA DC-008-2026) defines the TIFF a camera writes,
which it calls an uncompressed file:

- It is a TIFF 6.0 file. Its first IFD holds the picture itself, as
  plain pixels: three samples of 8 bits to a pixel, RGB or YCbCr, not
  compressed, in strips (4.4.3, 4.5.1 to 4.5.3).
- Its Exif IFD holds the same tags as a JPEG's Exif segment, its
  MakerNote among them. IFD1 holds a thumbnail, which beside an
  uncompressed picture is uncompressed too (4.5.8).
- PixelXDimension and PixelYDimension, which a JPEG's Exif IFD records,
  "shall not exist" in it (4.6.6.3.1, 4.6.6.3.2). Its name ends in
  `.TIF` (4.8.3.1).

Nikon's D300S manual names such a file among the image qualities, TIFF
(RGB). It carries its camera's Make, as the camera's raw files do, and a
NEF or an ARW is a TIFF file too. So the Make cannot tell the picture
from the raw file. What the first IFD describes can. We read the 1,084
files of raw.pixls.us that start with a TIFF header:

- In every NEF, NRW, ARW, ARQ and SR2 file, the first IFD is marked as a
  reduced copy of the picture (NewSubfileType 1). In the one SRF file it
  holds 14-bit samples and no strips.
- 50 raw files of other makers have a first IFD in 8-bit RGB that is not
  marked as a copy. The Mamiya ZD file keeps its raw data in another
  IFD. The 43 Phase One and 4 Leaf files keep it inside the MakerNote,
  and their Exif IFD records the real picture's size, not the first
  IFD's. The two Canon files, of the EOS-1D and EOS-1Ds, show both
  signs.
- No file of the 1,084 holds a picture in its first IFD and shows
  neither sign.

No TIFF a camera wrote is published under an open license that we
found: on Wikimedia Commons, each one of a camera's own size among the
files of 26 Nikon bodies was saved by an editor. One TIFF that a D810
wrote, which its owner publishes on his own site, was read where it
lies and not kept. It is laid out as the standard says: a picture of
7,360 by 4,912 in one strip, a thumbnail of 160 by 120 in IFD1, no
NewSubfileType, no Exif size tags, and an XMP packet in IFD0. Its Nikon
MakerNote, in the layout NEF files use, holds a JPEG of 640 by 424 in
its PreviewIFD.

Editors export TIFFs of the same form, and of others: grayscale or
CMYK, 16-bit or 32-bit samples, compressed pixels, tiles, or extra
samples such as an alpha channel. Five files of my own archive are
editors' exports of 16-bit RGB under a Nikon Make, which raw-files
opened as NEF files. Nikon's NX Studio exports 16-bit samples
compressed with LZW. Adobe Photoshop exports CMYK of 8 bits, and
grayscale of 8 and 16 bits, among copies of my files on another drive,
which no count here includes. Point 2 below, widened to these shapes,
still passes the same 50 files of raw.pixls.us, and no other.

Two kinds of raw file look like such an export in their first IFD:

- The first IFD of 4 Leaf MOS raw files of raw.pixls.us holds tiled
  16-bit grayscale raw data.
- 99 of the 112 ORF and ORI files of raw.pixls.us hold one 16-bit
  grayscale sample to a pixel, in strips, in their first IFD. Their
  header holds another number than TIFF's 42, so they are not among
  the 1,084.

In the files of raw.pixls.us, no monochrome camera keeps its raw data
as a grayscale first IFD. The Leica M Monochrom's and M Monochrom (Typ 246)'s
are DNGs, and the Pentax K-3 Mark III Monochrome's PEF holds 14-bit
LinearRaw samples in its first IFD. None of 16,117 NEF, NRW, ARW, SRF,
SR2 and ARQ files, of raw.pixls.us and of my own, has a first IFD in
tiles.

## Decision

We will accept a file format for what raw-files can read from its
files, its metadata and its previews, whatever its container, the
codecs inside it, and whether it holds raw data. On that ground we will
open a JPEG file as a format of its own, `Format::Jpeg`, and a TIFF
picture as another, `Format::Tiff`, through the same handle and into the
same types as a raw file, and report from each what the file records
about its own picture.

- **Detected by its content: the container first, then the format.**
  `open` recognizes the container by the file's first bytes and builds
  its structure, and the formats that container can hold are then asked
  whether the structure is theirs. A file whose container raw-files does
  not know, or that no format claims, is refused with the `UnknownFormat`
  error. A new format adds a `Format` variant and a reader; a format in a
  new container, such as CR3, also adds that container's structure. A
  JPEG begins with `FF D8 FF`; its segments are walked from SOI to the
  start of the scan, for at most as many steps as `Limits` allows, and it
  opens as `Format::Jpeg` when they hold a frame header that gives a
  size, neither side zero, and is not lossless. A NEF's embedded JPEG,
  saved on its own, is a JPEG. A TIFF file's formats are NEF, ARW, TIFF,
  DNG and CR2, and each claims files the others refuse, so their order
  does not decide.
- **A DNG is told by its DNGVersion**, in the IFD0 of a TIFF file, whatever
  its Make and its name. One public JPEG file holds that tag in its Exif
  segment and is named `.dng`. Its container is a JPEG's, so it opens as
  `Format::Jpeg`.
- **A CR3 is told by its brand and by Canon's box.** All 110 public files start
  with an `ftyp` box, whose major brand is `crx `. The version text in Canon's
  box starts with `CanonCR3`
  ([CR3 notes](../formats/cr3/container-and-previews.md#1-the-file)). Both are
  asked. By a published description, Canon's raw movies have the same brand and
  another text. Any other file of boxes is refused with the `UnknownFormat`
  error, such as an MP4 movie from the same memory card. So is a file of the
  brand whose version text cannot be read.
- **A CR2 is told by what follows its TIFF header.** All 138 public files are
  little-endian and have their first directory at byte 16. Bytes 8 to 11 are `CR`,
  2 and 0 ([CR2 notes](../formats/cr2/container-and-previews.md#1-the-header)). All
  of this is asked, and neither the Make nor the file's name. NEF, ARW and TIFF
  refuse a file with this header, and CR2 refuses one with a DNGVersion. Of the
  public files with a name in `.cr2`, four are no CR2:
  - One has a DNG's content, and opens as `Format::Dng`.
  - Three have no TIFF header, and are refused with the `UnknownFormat` error.
- **A TIFF picture is told from a raw file by what its IFDs describe,
  never by its Make.** A TIFF file is a picture when all four hold:
  1. it is not a DNG: its IFD0 holds no DNGVersion;
  2. its first IFD describes an image in grayscale, RGB, YCbCr or
     CMYK, with its colors' samples and up to four more, such as an
     alpha channel, all of 8, 16 or 32 bits, compressed or not, in
     strips, or in tiles unless it is grayscale, with a width and a
     height, and NewSubfileType is missing or its bit 0, the mark of a
     reduced copy, is clear. A missing SamplesPerPixel is 1, as TIFF
     6.0 has it;
  3. no other IFD describes raw data: samples of a color filter array,
     sequential as in Sony's ARQ files or not, or of linear raw; samples
     wider than the first IFD's; tiles; or NewSubfileType 0. The Exif, GPS and
     Interoperability IFDs hold no image and are not asked;
  4. the Exif IFD's PixelXDimension and PixelYDimension, where it holds
     both, equal the first IFD's width and height.

  A tag of point 2 that cannot be read makes the file no picture, and
  an IFD of point 3 whose role cannot be read says nothing. `Format::Tiff`
  claims a picture, whatever its Make, as a JPEG opens whatever its
  maker. NEF and ARW claim a file only when it is no picture, and ask
  before they read the Make, so that a picture whose Make is too long to
  read opens too. A NEF's or an ARW's first IFD fails point 2 on tags
  held in their entries, so asking costs it no read. NEF and ARW also
  refuse a file whose first IFD has a tile tag, as no NEF or ARW
  measured has: a tiled file that is no picture, such as a grayscale
  export, is refused under any Make.
- **TIFF's 64-bit form is read for DNG alone.** A TIFF file's header holds
  42, and that of the 64-bit form, BigTIFF, holds 43. The DNG specification
  allows both. TIFF 6.0 does not have the second, and no file of another
  format shows it. So a BigTIFF file that is no DNG is refused with the
  `UnknownFormat` error, as is a file with any other number. Its directories
  are read first, since one of them says whether it is a DNG. A file whose
  directories cannot be read, or pass a cap, fails as one with a 42 does. A
  structure inside a file, such as a JPEG file's Exif segment or a MakerNote,
  never has the form.
- **Whether a format holds raw data is said by the format.** `Format::Jpeg`
  and `Format::Tiff` are listed by `Format::all` and found by
  `Format::from_extension` (`jpg`, `jpeg`; `tif`, `tiff`).
  `Format::is_raw` is true for a format whose files hold a camera's raw
  sensor data, as NEF, ARW and DNG do, and false for JPEG and TIFF, so that a
  program tells raw formats from the others without matching every
  variant of an enum that will gain more. It says nothing of the
  container or the codecs: a NEF and a TIFF picture are both TIFF files.
  The handle's documentation says that it opens a camera file raw-files
  reads, a raw file, a JPEG or a TIFF picture; its name is
  [ADR009](adr009-public-api-shape.md)'s.
- **A JPEG's first Exif segment holds the metadata.** It is the first APP1
  segment before the scan whose payload starts with `Exif` and two zero
  bytes, wherever it lies. A later one is skipped, as color profiles
  and the other application segments are. The XMP and IPTC segments
  are read as the record on XMP and IPTC decides
  ([ADR024](adr024-xmp-and-iptc.md)).
- **The Exif segment is a bounded block.** Its TIFF structure is read
  with the position of its header as the base of every offset, and every
  IFD, value, thumbnail and MakerNote must lie inside the segment. One
  that lies outside is left out as damage, as an entry that lies outside
  a MakerNote is.
- **A JPEG without usable Exif still opens.** When the file has no Exif
  segment, or the segment's TIFF header or IFD0 cannot be read, it opens
  with every metadata value absent and its previews shown as stored.
  Such a segment costs the metadata and the previews that it holds, the
  thumbnail and the MakerNote's preview, never the file: the file itself
  and the large thumbnails of its MPF list, a segment of its own, remain
  previews.
- **A JPEG's previews are the file and the smaller images it holds.** The
  file itself is a preview: its whole byte range, exactly as stored, the
  MPF images and any padding after the main image included, with the size
  of its frame header. A decoder stops at the end of the first image. The
  others are IFD1's thumbnail; the large thumbnails of the MPF list,
  at their offsets from the list's header, as the next point says; and,
  on a Nikon file, the JPEG of the MakerNote's PreviewIFD, under the rule
  that holds in a NEF: it must lie wholly inside the length the
  MakerNote declares. Each must lie inside the file, the thumbnail
  inside the Exif segment. Each JPEG must start with SOI and hold,
  within its own bytes, a frame header that gives a size and is not
  lossless, as every JPEG preview raw-files reports. A thumbnail stored
  uncompressed, which the Exif standard allows, is a preview of the
  pixels the file stores, under the rule that holds in a TIFF picture
  (below). Each takes IFD0's orientation.
- **Of the MPF list, only the large thumbnails, the first of each
  class.** A preview is an entry whose MP type is 0x010001 to 0x010005,
  and of each class only the first in the list's order. Every other
  entry is not a preview, whatever it holds: the main image's, since the
  file itself already is one; a frame of a multi-frame file; an original
  kept for preservation; a gain map; an image of undefined type; and one
  of a type the standard adds later.
  - A large thumbnail is, by its type, a smaller copy of the picture with
    the picture's aspect ratio, which is what a caller takes a preview to
    be. The other types are other images or data, and an undefined type
    gives no ground to take an image for a copy of the picture.
  - One of each class is what the standard allows. Taking the first of
    each bounds what a list costs at five images to check, however many
    entries it has. A later entry of a class already taken is left out,
    even when the first is found to hold no image and the later one
    would. An entry at offset 0, the main image's place, takes no class.
  - The type is read from the entry alone, from the low 24 bits of its
    attribute. The flags and the image data format above them are not
    read. Each large thumbnail kept is still checked as every preview
    is, and its size is measured from its own frame header, not taken
    from its class.
- **The JPEG picture of a CR2 is read as a JPEG file is.** On 19 of the 138
  public CR2 files its strip holds a second JPEG, listed in an MPF index as in a
  camera's JPEG file
  ([CR2 notes](../formats/cr2/container-and-previews.md#6-the-second-jpeg-of-some-files)).
  So the picture is a preview with its whole strip, and each large thumbnail of its
  list is one too, when it lies wholly inside the strip. On some of these files it is
  the one size between 160 pixels and 6,000.
- **The image size is the picture's.** A picture file has no raw size.
  A JPEG's image size is the size in the file's frame header, and a TIFF
  picture's the width and height of its first IFD, even where that IFD
  says it is the full-resolution image, holds samples wider than 8 bits
  or lies in tiles, as raw data does. The Exif pixel dimensions are not
  read, as [ADR011](adr011-metadata-from-standard-tags.md) decided for the
  raw files built from TIFF, and a Nikon CropArea does not change the image
  size of a picture file.
- **The metadata is read as in a raw file.** The reader of
  [ADR011](adr011-metadata-from-standard-tags.md) reads IFD0 and the Exif
  IFD. Then, by IFD0's Make, the Nikon, the Sony or the Canon MakerNote
  reader reads what it reads in that maker's raw files, with the TIFF
  header inside a JPEG's Exif segment in place of the start of the file
  wherever the maker counts from the outer TIFF header. A TIFF picture has no
  JPEG quality or JPEG compression: it holds no JPEG the camera wrote, though
  its MakerNote may record the camera's setting for one. A TIFF picture's
  XMP packet and IIM block are read from IFD0, as in a NEF
  ([ADR024](adr024-xmp-and-iptc.md)), and its entries are those of its
  IFDs, then its MakerNote's.
- **A TIFF picture's previews are its pixels and the JPEGs it holds.**
  Its picture and its thumbnail are previews as the pixels the file
  stores, `PreviewFormat::Rgb8`, as the record on the API's shape lets
  a preview be ([ADR009](adr009-public-api-shape.md)). The picture is
  IFD0's, whatever its NewSubfileType says, and is given only when it is
  uncompressed 8-bit RGB, three samples to a pixel, each pixel's
  samples together, in strips that are one run of its size's length. A
  picture of other samples, compressed other than as one JPEG stream,
  in tiles, in planes of one sample each, or in strips that are not one
  run, is no preview, and the file still opens.
  The JPEGs are the streams its IFDs declare, IFD0's whatever its
  NewSubfileType says, so a picture stored as one JPEG stream is one,
  and, on
  a Nikon file, the JPEG of the MakerNote's PreviewIFD, under the rule
  that holds in a NEF. Each is checked as every preview is, and every
  preview takes IFD0's orientation.
- **The focus point only where its frame fits the picture.** The rules of
  [ADR012](adr012-focus-points-as-the-camera-records-them.md) apply
  first, unchanged. Then the point is kept only when its frame has the
  picture's aspect ratio, to within one pixel of rounding in either of
  the two sizes: when the frame's width times the picture's height and
  the frame's height times the picture's width differ by at most the
  longest of the four sides, all in the stored orientation. A camera's
  own JPEG passes, and so does a camera's TIFF picture. An export
  cropped to another shape, or turned upright in its pixels, gives no
  focus point. A point that is kept is scaled onto any preview as in a
  raw file.
- **The walk is capped by a limit.** The segment walk stops after
  `Limits::max_jpeg_markers` steps, a marker or a fill byte each. So
  does each search for a preview's frame header, a walk of its own. A
  caller can raise or lift the limit as any other
  ([ADR009](adr009-public-api-shape.md)). The other bounds are those
  that already hold:
  - the Exif segment is bounded by its two-byte length;
  - the MPF list is an IFD under the limit on entries, and gives at
    most five candidates;
  - reading a preview, the file included, stays under the limit on
    preview bytes.

Rejected:

- **TIFF pictures of Nikon and Sony alone**, or of Nikon alone, the
  makers whose raw files the picture's points were first measured on. A
  JPEG opens whatever its maker, and an editor's export of the same form
  carries any Make. Points 3 and 4 keep out the raw files of the other
  makers measured.
- **The Make, as for NEF and ARW, to tell a TIFF picture.** A camera's
  picture carries the Make of its raw files.
- **Point 2 as the standard defines a camera's picture alone**:
  uncompressed, three samples of 8 bits to a pixel, as this record
  first had it. It took an editor's export under a Nikon or a Sony
  Make for a raw file when it held 16-bit samples, compressed pixels or
  an alpha channel. Five of my own exports opened as NEF files so.
- **Point 2 as RGB or YCbCr alone**, three samples to a pixel or four,
  all of 8 bits or all of 16, in strips, as this record had it next. It
  took an editor's grayscale, CMYK, 32-bit or tiled export under a
  Nikon or a Sony Make for a raw file. Widening it lets in no more of
  the public raw files measured.
- **Grayscale in tiles in point 2 too.** It would let in the 4 Leaf
  MOS files of raw.pixls.us, whose first IFD holds tiled grayscale raw
  data.
- **Samples wider than 8 bits as raw data in point 3, whatever the
  picture's.** A 16-bit picture whose thumbnail is 16-bit too would be
  taken for a raw file. Samples wider than the picture's own still
  refuse the Canon EOS-1D file, whose IFD1 holds 16-bit samples beside
  an 8-bit first IFD.
- **NEF and ARW claiming a file only on a sign of raw data**, in place
  of refusing a tiled first IFD. A NEF whose raw data cannot be read
  for damage would be refused, where damage elsewhere in raw-files
  costs only the part of the file it touches.
- **NEF and ARW refusing every first IFD that holds a whole image** when
  no other IFD describes raw data. It would refuse the exports point 2
  still leaves out, such as bilevel or palette ones, and cost a NEF no
  read, but no measured file needs it.
- **The Make asked before the picture's points in the NEF and ARW
  claims.** A picture whose Make is too long to read would fail to open,
  and the order of the list would decide which format claims it.
- **Canon's Make as the sign of a CR2.** A TIFF picture of a Canon camera has it
  too, and so has a DNG made from a CR2.
- **BigTIFF for every format.** No file we have measured shows a NEF, an
  ARW or a picture in that form.
- **A TIFF file itself as a preview, as a JPEG file is one.** A caller
  would need a TIFF decoder to show pixels that lie in the file as they
  are.
- **A TIFF picture's JPEG quality and compression read from its
  MakerNote**, as a JPEG's are. The file holds no JPEG the camera wrote,
  and the MakerNote may record the camera's setting for one.
- **A record of its own for TIFF pictures.** Two records would decide
  one problem: what raw-files reads from a file whose pixels are the
  picture.
- **Refusing a JPEG without Exif with the `UnknownFormat` error, or a
  damaged Exif segment with an error of its own.** A culler would lose a
  picture it can still show, for the want of the data beside it.
- **The file and IFD1's thumbnail only.** A culler's grid and loupe would
  have nothing between a 160×120 thumbnail and the full image, which it
  would decode at full size to show a tile, although most camera JPEGs
  hold an image of 1616×1080 or 1620×1080 for that.
- **Leaving the MakerNote's preview out.** A D70 JPEG would give fewer
  previews than the raw file of the same body.
- **Every image the MPF list holds after its first**, as this record
  first had it. A gain map, a frame of a panorama or one view of a
  stereo pair would be offered as the picture, at the size of a preview
  of it. A caller that asks for the smallest preview of a given size
  could be handed a phone's gain map in place of the picture. And a
  hostile list of 4,092 entries cost 4,091 images to check, about 0.14
  seconds a file in a release build.
- **Every MPF image but the types known not to be pictures**, the
  multi-frame images and the gain map. An image of undefined type, or an
  original kept for preservation, would still be offered as a copy of
  the picture. So would an image of a type the standard adds later,
  until it was named here.
- **Every large thumbnail, with no limit per class.** A list of 4,092
  entries, as many as a segment holds, would cost 4,091 images to check,
  to take images the standard does not allow.
- **A budget of walking steps shared by all of a file's MPF images.** A
  list's wrong entries could spend the budget before a right one is
  checked, and a preview the file holds would be lost.
- **The size the MPF list gives the first image, as the extent of the
  file's own preview.** The whole file is what a viewer opens, decoders
  stop at the end of the first image anyway, and a file without MPF has
  no such size, while a damaged or edited list could give a wrong one.
- **A tolerance of the frame's longer side only.** It allows for a pixel
  of rounding in the JPEG's size, not in the frame's: a 640×427 frame,
  3:2 rounded, against a 6000×4000 JPEG differs by 2,000, more than 640,
  and a correct point would be dropped.
- **Two Exif segments taken as damage.** A program that adds a segment
  after the camera's would cost the file its metadata; skipping the later
  one keeps the camera's.
- **The Exif pixel dimensions as the image size, or the picture's size
  as the raw size too.** The pixel dimensions are a tag that an editor
  may leave unchanged, while the frame header, or a TIFF picture's first
  IFD, is the picture; and a raw size would claim raw data that a
  picture file does not hold.
- **The Exif structure bounded by the file only.** The standard puts all
  of it inside the segment, and a value outside, such as the ILCE-6000's
  pointer into its MPF image, is not one the standard tags describe.
- **The focus point whatever its frame**, which misplaces it on an export
  cropped to another shape; **no focus point in any JPEG**, which costs
  every camera JPEG its point; and **no focus point in any file an editor
  has touched**, judged by marks such as a JFIF segment or a raw file's
  CropArea. Such marks do not tell whether the pixels still have the
  camera's framing, and whether the frame fits the picture does.
- **Leaving `jpg` or `tif` out of `Format::from_extension`.** It and
  `Format::all` would disagree, and a file picker built from them would
  not offer JPEGs or TIFF pictures.
- **A note in the changelog in place of `Format::is_raw`.** The next
  format that is not raw, such as HEIF, would set the same trap.
- **A fixed cap on the walk's steps, outside `Limits`.**
  `Limits::unlimited()` would not lift it, and a caller could not change
  it as any other cap (ADR009).
- **Opening a JPEG outside the table of formats.** There would be two
  ways to open a file, and a third container would add a third.
- **Accepting only raw formats, or only formats in a TIFF structure.**
  Neither says what a caller can get from a file: the JPEG beside a raw
  file records the same metadata, and a raw format in another container,
  such as CR3, would be refused for its container alone.

## What this decision does not cover

Other containers that cameras and phones write, such as HEIF; TIFF files
of other forms, bilevel, with a palette, in a Lab or LogLuv form, in
CMYK of fewer than four inks, of samples of another width than 8, 16 or
32 bits, of five or more samples beyond the colors', grayscale in tiles,
of several pictures whose second page is marked as the full-resolution
image, or a tiled pyramid; a raw format nobody measured whose first IFD
holds a picture and that shows neither sign of points 3 and 4; the XMP
segment, which can record an editor's crop, rating or labels; the other
images of an MPF list read for what they are, such as a gain map to
rebuild a high dynamic range picture, or the frames of a panorama; the
MP Attribute IFD that an image other than the first may carry; images
that a file holds after its first without an MPF list; the second JPEG that
19 of the 138 public CR2 files hold behind their thumbnail, since no list inside a
thumbnail is read; the MP Index IFD of a CR2's JPEG picture, as entries; the MakerNotes of
other makers; telling an exported JPEG from a camera's by anything but
the shape of its picture; decoding a JPEG's pixels; writing or editing
files; and pairing a JPEG with the raw file of the same shot. Each is a
decision of its own, which builds on this one. One is taken: the record
on XMP and IPTC ([ADR024](adr024-xmp-and-iptc.md)) decides the XMP and
IPTC segments.

## Consequences

- A culler lists JPEGs and TIFF pictures beside raw files through one
  API, gets the same `Metadata` from each, and tells them apart with
  `Format::is_raw`.
- `Format::from_extension("jpg")` returns `Some(Format::Jpeg)`, and
  `Format::from_extension("tif")` `Some(Format::Tiff)`, where each
  returned `None`. A program that took any known extension for a raw
  file must switch to `Format::is_raw`; the changelog says so, since a
  check of the API's signatures cannot see a change of behavior.
- A TIFF picture from a Nikon or a Sony camera opens as TIFF, where the
  Make alone took it for a NEF or an ARW, and one of any other maker
  opens where it was refused.
- Opening a NEF or an ARW asks the picture's points first, and costs no
  read: its first IFD fails point 2 on tags held in their entries. A
  TIFF picture costs a read of its BitsPerSample in each claim. A
  camera's is a few bytes, which the reader's cache holds after the
  first. Point 2 reads at most eight values, as many as SamplesPerPixel
  says. Point 3 reads no BitsPerSample of more than four values: no raw
  data has more samples to a pixel
  ([#305](https://github.com/kuolas/raw-files/issues/305)).
- A TIFF picture from a D810 gives three previews: its thumbnail of
  160 by 120 and its picture of 7360 by 4912, as pixels, and its
  MakerNote's JPEG of 640 by 424 between them. One whose MakerNote holds
  no JPEG, as the standard's sample, gives its thumbnail and its
  picture.
- A raw file that only point 3 refuses, as the Mamiya ZD's, opens as a
  small TIFF picture when the IFD that holds its raw data lies beyond
  the walk: behind a damaged link, or past the caller's `Limits`.
- An editor's TIFF in grayscale or CMYK, of 16 or 32 bits, compressed,
  tiled or with extra samples opens as TIFF, but for grayscale in
  tiles, under a Nikon or a Sony Make too
  ([#303](https://github.com/kuolas/raw-files/issues/303),
  [#314](https://github.com/kuolas/raw-files/issues/314)). Its picture
  is no preview unless it is stored as one JPEG stream, so it gives its
  thumbnail and its JPEGs, or no preview at all.
- An editor's TIFF that is bilevel, with a palette, in a Lab or LogLuv
  form, in CMYK of fewer than four inks, of samples of another width
  than 8, 16 or 32 bits, or of five or more samples beyond the colors'
  fails point 2. Under a
  Nikon or a Sony Make it is still taken for a NEF or an ARW when its
  first IFD is in strips. One whose first IFD is in tiles, such as
  grayscale in tiles, is refused under any Make, where it opened as a
  NEF or an ARW under those Makes.
- The first IFD of most ORF files would pass all four points, and only
  their header's number, not 42, keeps them out. Should the TIFF
  container accept that number, the test for a picture must ask for
  42.
- Opening a JPEG reads its segments up to the scan, the Exif and MPF
  segments, and the start of each large thumbnail kept up to its frame
  header, which can lie after the image's own application segments: one
  to three blocks of 64 KiB on the Commons files. Nothing more is read
  for the metadata.
- Opening a JPEG checks at most five MPF images, whatever its list
  holds. Every Commons file keeps every MPF image it lists.
- A file whose smaller copies of the picture are of another MP type, or
  of the undefined one, loses them as previews. The file itself and its
  Exif thumbnail remain. No camera file read writes them so.
- A JPEG with more fill bytes before its scan than the walk's steps
  allow is refused, although the JPEG standard allows any number of
  them. None of the Commons files has a single one; the cap also bounds
  how much of the file `open` reads.
- The largest preview of a JPEG is the file itself, and reading it reads
  the whole file. Its bytes can run past the main image's end marker,
  through the MPF images and Sony's zeros, so a check that a preview ends
  with an end marker must allow what follows it.
- A JPEG larger than the limit on preview bytes, 256 MiB by default,
  opens, but its own preview cannot be read without raising the limit.
- An Exif segment whose TIFF header or IFD0 cannot be read costs the
  metadata, the thumbnail and the MakerNote's preview; the file and its
  large thumbnails remain. A single damaged value costs only itself.
- An export that keeps the shape of the camera's picture keeps its focus
  point, which scales with the picture. An export cropped to the same
  shape, or a square picture turned upright, cannot be told from the
  camera's own picture, and its point is in the wrong place. A JPEG
  whose points the body's table places in a window of the frame, kept
  for its size alone
  ([ADR018](adr018-focus-points-placed-from-a-table-and-the-points-used.md)),
  is the exception both ways: an export scaled from it to another size
  takes the whole frame, and keeps its point only when small enough for
  the rule's rounding to pass the whole frame, about 750 pixels tall on
  the D600's Medium JPEG; and an export of a larger JPEG cut or scaled
  to exactly that size is read as such a JPEG.
- A Nikon JPEG shot in a crop mode gives a point when, after the crop
  rule of [ADR012](adr012-focus-points-as-the-camera-records-them.md),
  its frame fits the picture. What such a JPEG records is not checked on
  a public file.
- Whether a camera stores its thumbnail and MPF images already turned on
  a picture taken in portrait orientation, which would make IFD0's
  orientation wrong for them, is not checked on a public file: every
  Commons file has orientation 1.
- The Sony MakerNote gives a JPEG what it gives an ARW, the focus point
  alone; the A100's, whose tags are of an older layout, gives nothing.
- A Canon JPEG's MakerNote gives what
  [ADR011](adr011-metadata-from-standard-tags.md) and
  [ADR012](adr012-focus-points-as-the-camera-records-them.md) say of Canon's.
  The JPEGs of Fujifilm and of other makers give the standard metadata and
  previews, and no focus point.
- A JPEG or a TIFF picture has no raw data: the raw-data APIs, once they
  exist, report none for it.
- A format in a new container, as CR3 is, adds that
  container's structure beside the others, its formats are
  asked of it in the same way, and it is accepted on the same ground:
  what raw-files can read from its files.
