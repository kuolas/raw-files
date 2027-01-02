# Canon CR2

What raw-files needs to know about CR2, the raw format of Canon's cameras before
CR3: its DSLRs, the first EOS M bodies and many PowerShots. Canon publishes no
description of it. The facts come from the bytes of sample files, from the TIFF
and JPEG standards, and from what others have published about it.

Where these notes say *I*, it is me, Alvaro Kuolas, who maintains raw-files.
I have no CR2 file of my own, so every file here is a public one.

**raw-files reads a CR2**: its JPEG pictures and its small picture, its standard metadata,
the values of Canon's MakerNote and every entry of its directories. It decodes the raw data
of a mosaic, with its levels and its white balance. It does not decode a small raw.
[#472](https://github.com/kuolas/raw-files/issues/472) lists the work that is left.
The code is written from these pages
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).

## Status

I measured all 138 CR2 files in a copy of
[raw.pixls.us](https://raw.pixls.us/) made on 3 November 2026. The measurement read
the directories, the tags, the sizes and the JPEG pictures, and decoded the raw data.

| Topic | Checked against files | Where |
|---|---|---|
| The header and the directories | The 138 files, by two walkers written apart from each other | [container-and-previews.md, sections 1 to 3](container-and-previews.md#1-the-header) |
| The two JPEG pictures | The same | [container-and-previews.md, sections 4 to 6](container-and-previews.md#4-the-jpeg-picture) |
| The small picture that is not a JPEG | Its place and size on the 138 files. Its numbers on the 107 that LibRaw decodes | [container-and-previews.md, section 7](container-and-previews.md#7-the-small-picture) |
| The standard metadata and where the MakerNote lies | The 138 files | [makernote-and-metadata.md](makernote-and-metadata.md) |
| The values of Canon's MakerNote | The 138 files, by one walker. raw-files gives the same, and was compared with ExifTool | [makernote-and-metadata.md, section 6](makernote-and-metadata.md#6-what-raw-files-gives), and [the CR3 notes, sections 6 to 14](../cr3/makernote-and-metadata.md#6-canons-makernote-the-files-measured) |
| How the raw data is stored | The 138 files, by a decoder written for these notes. LibRaw gives the same samples of the 107 mosaics, and places one file's two columns further left. raw-files gives the 107 as my decoder does | [raw-data.md](raw-data.md) |
| The levels and the white balance | The samples of the 107 mosaics. raw-files gives the values that ExifTool does, but for the gains of two [multiple exposures](raw-data.md#multiple-exposures) | [raw-data.md, sections 5 to 7](raw-data.md#5-colordata) |
| The numbers of the small raws | The 31 files, against their pictures, and 12 of them against a mosaic of the same scene | [raw-data.md, section 8](raw-data.md#8-small-raws) |

[open-questions.md](open-questions.md) lists what is unknown.

## Pages

| Page | Read it for |
|---|---|
| [container-and-previews.md](container-and-previews.md) | How a CR2 is recognized, its directories, and where its three pictures lie |
| [makernote-and-metadata.md](makernote-and-metadata.md) | Where the metadata lies, and the sizes that Canon's MakerNote gives |
| [raw-data.md](raw-data.md) | How the samples are stored, where the levels and the white balance are, and what a small raw holds |
| [test-data.md](test-data.md) | The public files, their terms, and which can be sample files |
| [security.md](security.md) | What a damaged or hostile file can claim, and what a reader has to check |
| [licenses-and-references.md](licenses-and-references.md) | How each source was used, and the sources |
| [open-questions.md](open-questions.md) | Facts still to establish |

## Confidence tags

Claims carry a tag:

- **[P]**: stated in a primary source: a standard, cited by section or page, or a
  camera maker's own documentation.
- **[S]**: secondary: another program's documentation or output, or a person's
  write-up.
- **[I]**: inferred, or a recommendation. Treat it as a hypothesis to test on
  sample files.
- **[F]**: measured on sample files.

Where a sample contradicts a source, the pages follow the sample and record the
disagreement.

A file is cited by its number on raw.pixls.us, as "file 980", or by counts. A count
with no other word is of the 138 files. A *mosaic* is a file whose raw data has one
color for each pixel. A *small raw* is one that Canon calls sRAW or mRAW.

## CR2 at a glance

- **A CR2 is a TIFF file**, little-endian. Eight more bytes after the TIFF header
  name the format and point to the raw data's directory. **[F]**
- **All 138 files have one structure.** They come from 102 model names, from the
  EOS-1D Mark II to the EOS 4000D. **[F]**
- **Four directories in a chain**, each with one picture: a JPEG, a JPEG thumbnail,
  a small picture of raw numbers, and the raw data. **[F]**
- **One file has a fifth directory**, with a second raw image. It is the one Dual
  Pixel RAW file, 980. **[F]**
- **The JPEG picture is not always of the photo's size.** It is smaller on 38 files,
  and larger on 30 of the 31 small raws. **[F]**
- **The small picture is not ready to show.** Most are linear, with the black level
  in them. **[F]** raw-files gives it as a preview of a kind of its own, and never as the
  one to show.
- **The raw data is a lossless JPEG**, whose samples fill the image in vertical slices. **[F]**
- **A small raw holds luma and two color differences**, linear and with a white balance in
  them. **[F]**
- **The metadata is where a TIFF picture has it**: in the first directory, the Exif
  directory and Canon's MakerNote. **[F]**
