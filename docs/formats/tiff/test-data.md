# TIFF pictures: test data

The TIFF tests use files built in code, laid out as the Exif standard
lays out its sample uncompressed file. No camera's TIFF picture is
among them: I found none published under an open license. This page
says why, what the built files hold, what they do not cover, and how the
local corpus test counts TIFF files. Back to
[the TIFF overview](README.md).

Claims carry the confidence tags of the TIFF notes
([README](README.md#confidence-tags)), which also says how files are
cited.

## Contents

1. [Sources and their license status](#1-sources-and-their-license-status)
2. [The built files](#2-the-built-files)
3. [What the built files do not cover](#3-what-the-built-files-do-not-cover)
4. [TIFF files in the local corpus test](#4-tiff-files-in-the-local-corpus-test)

## 1. Sources and their license status

| Source | What it holds | In the tests? |
|---|---|---|
| Wikimedia Commons | No TIFF picture as a camera wrote it, among the files of 26 Nikon bodies I searched: each one of a camera's own size that I opened was saved by an editor ([licenses-and-references.md](licenses-and-references.md#2-the-files)). **[F]** | No |
| raw.pixls.us | Raw files only, under CC0. Some are named `.tif`. They are what tells a picture from a raw file ([container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement)). **[F]** | Through the local corpus test only (section 4) |
| The D810 file | One TIFF that a D810 wrote, which its owner publishes on his own site. I read its directories there and kept no copy ([container-and-metadata.md, section 1.3](container-and-metadata.md#13-one-file-a-d810-wrote)). | No: I may not pass it on |
| Files built in code | The project's own, GPL-3.0-or-later. | Yes (section 2) |

## 2. The built files

Every test file is the standard's sample uncompressed RGB file of Annex
A.1 (CIPA DC-008-2026, Tables 39 and 40), as
[`tests/support/tiff_picture.rs`](../../../tests/support/tiff_picture.rs)
builds it: big-endian, a picture of 640 by 480 in 96 strips, an Exif
IFD of eight entries, and a thumbnail of 80 by 60 in IFD1. Each byte of
the pixels is its place in its image, modulo 251, so a test that reads a
preview of pixels compares every byte. As built, the file's previews are
its thumbnail and its picture, smallest first, with IFD0's orientation.
A test changes one thing at a time:

- **The Make**: Nikon's, Sony's, Hasselblad's, or the sample's own
  `DSCompany`. The file opens as TIFF under each.
- **NewSubfileType 0**, which an editor writes in the first IFD. The
  file is still a picture, has no raw size, and its picture is a
  preview.
- **PhotometricInterpretation 6**, YCbCr, with the rest unchanged. The
  file opens as TIFF, and its picture is no preview.
- **The picture's strips**: one strip of the exact length, two halves
  with a gap between them, three thirds out of order, one strip a byte
  short or a byte long, a run past the end of the file or of its
  block, and lists longer than the cap on one value. Only one run of
  exactly the picture's bytes is a preview.
- **The picture's other tags**: 16-bit samples, YCbCr, a
  PlanarConfiguration of 2, a tile tag, a width or a height of 0, and a
  width and a height whose product does not fit in 32 bits. None gives
  a preview of pixels.
- **An editor's export** under Nikon's and Sony's Makes: 8-bit
  grayscale, CMYK, 16-bit or 32-bit samples, LZW, Deflate, or an alpha
  channel. Each opens as TIFF, with the camera's model, and its
  thumbnail is its one preview. So does RGB in tiles, with no strips.
  A tiled grayscale export under the same Makes is refused.
- **An ORF's header** on a grayscale picture: 0x4F52 or 0x5352 in place
  of 42. The file is refused as no TIFF file.
- **An XMP packet** in the first IFD's tag 0x02BC. It is read as in a
  raw file.
- **A Make longer than the cap on one value.** The file opens as TIFF
  all the same.
- **A tag of the four points changed or left out**, for the tests of
  how a picture is told from a raw file. Each such file is refused as a
  TIFF picture, or taken for one, as
  [container-and-metadata.md, section 2](container-and-metadata.md#2-how-a-picture-is-told-from-a-raw-file)
  says.

[`tests/support/nikon_tiff.rs`](../../../tests/support/nikon_tiff.rs)
adds a Nikon MakerNote to the sample, in the layout the D810's file
has. Its PreviewIFD holds a stub JPEG of 640 by 424, the D810's size.
Its IFD holds the Z 9's AFInfo2, whose frame is 3:2, and a Quality and
a JPGCompression that a Nikon JPEG would give as its own. Built with a
picture of 96 by 64, which is 3:2, the file gives that JPEG as its
largest preview, after the thumbnail and the picture, and the AFInfo2's
focus point. Built at 640 by 480, which is 4:3, it gives the JPEG
between the thumbnail and the picture, and no focus point. In both, its
JPEG quality and compression are `None`.

The fuzz target `open` starts from this Nikon file too, built with a
picture of 16 by 10 so that the seed stays small:
`fuzz/seeds/open/tiff-picture-nikon.tif`.

The tests are in [`tests/tiff.rs`](../../../tests/tiff.rs),
[`tests/open.rs`](../../../tests/open.rs) and the unit tests of
`src/formats/`.

## 3. What the built files do not cover

- **A camera's own layout.** The D810's picture is one strip, the
  sample's 96. Its MakerNote holds 60 entries, the built one four.
  Which MakerNote values a camera writes in a TIFF picture is not
  known from a file. **[I]**
- **The YCbCr sample of Annex A.2**, with its YCbCrSubSampling and
  YCbCrPositioning. The built YCbCr file only changes the
  PhotometricInterpretation. **[I]**
- **An ICC profile**, which Nikon's D300S manual says a TIFF taken in
  Adobe RGB embeds
  ([container-and-metadata.md, section 1.2](container-and-metadata.md#12-what-nikons-manual-says)).
  **[P]**
- **A Sony MakerNote in a TIFF picture.** No Sony camera's TIFF picture
  is known. **[I]**
- **A real editor's export.** A built one changes one tag of the
  sample. The real exports measured are my own, and stay private
  ([container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement)).

## 4. TIFF files in the local corpus test

The local corpus test opens every file whose extension names a format
raw-files reads, `.tif` and `.tiff` among them
([docs/TESTING.md](../../TESTING.md#the-local-corpus-test)). A TIFF
file that is no picture is common: raw files of other makers are named
`.tif`, and so may be an editor's export of a shape no camera writes,
such as a palette. So the test counts four cases apart, and fails on
none:

- **a file named as a TIFF that raw-files refuses** as a file of an
  unknown format;
- **a file that opens as TIFF whose picture is not among its
  previews**: a picture whose pixels are not three 8-bit RGB samples,
  compressed other than as one JPEG stream, in tiles, in planes of one
  sample each, or in strips that are not one run, is no preview
  ([container-and-metadata.md, section 4.2](container-and-metadata.md#42-what-the-rule-leaves-out));
- **a preview longer than the default cap on preview bytes**, which
  the default limits refuse to read, such as the picture of a TIFF
  picture of more than 89 million pixels;
- **a file named as a TIFF that opens as a raw format and has no
  preview**: an editor's bilevel export under a Nikon or a Sony Make,
  which raw-files takes for a raw file.

Any other file named `.tif` that opens as another format, such as a NEF
renamed, is checked as that format's files are. Every preview of
pixels a file holds is read, and one within the cap must be exactly its
width times its height times 3 bytes.

What raw-files gives such files, as I measured it on 9 December 2026
with raw-files' own readers, point 2 as the second run of
[container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement)
asked it **[F]**:

| Files | Named `.tif` or `.tiff` | Refused | Opened as TIFF | Opened as NEF, with previews | Opened as NEF, no preview |
|---|---|---|---|---|---|
| Public: my copy of raw.pixls.us | 20 | 20 | 0 | 0 | 0 |
| My own: my photo archive | 36 | 0 | 5 | 31 | 0 |

The 31 are NEF files of my D7100 named `.tif`. The 5 are exports of
16 bits from an editor, which keep the camera's Make
([container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement)).
Each opens as TIFF with its picture's size, its camera's model and its
time of capture, and no raw size. None has a preview: its pixels are
16-bit, and it holds no thumbnail. Before point 2 took editors'
exports, raw-files opened the 5 as NEF files with no preview.
