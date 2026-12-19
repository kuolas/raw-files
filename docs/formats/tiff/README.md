# TIFF pictures

What raw-files needs to know about the TIFF files that hold a picture
and no raw data. Some cameras write one in place of a JPEG, and editors
export files of the same form, or of others: grayscale or CMYK, 16-bit
or 32-bit samples, extra samples such as an alpha channel, compressed
pixels or tiles. The Exif standard (CIPA DC-008) defines the
camera's file, on top of TIFF 6.0. These pages cite both by section and page.

Where these notes say *I* or *my own* files, it is me, Alvaro Kuolas, who
maintains raw-files, writing about my own cameras and shots: they stay
private, and are cited by counts or by frame numbers.

raw-files opens a TIFF picture as a format of its own, `Format::Tiff`,
whatever camera or editor wrote it, with its metadata, and with its
picture, its thumbnail and the JPEGs it holds as previews
([#302](https://github.com/kuolas/raw-files/issues/302),
[#303](https://github.com/kuolas/raw-files/issues/303),
[#314](https://github.com/kuolas/raw-files/issues/314)). These pages
say how a TIFF picture is told from a raw file, which comes first: NEF
and ARW files are TIFF files too, and a picture carries the same Make
as its camera's raw files. Then they say what raw-files reads from it.

## Status

These pages were written in December 2026 from the Exif standard and
TIFF 6.0, in the editions listed in
[licenses-and-references.md](licenses-and-references.md). What a file
shows is tagged **[F]**. The table says what was checked, and against
which files:

| Topic | Checked against files | Where |
|---|---|---|
| How a picture is told from a raw file | The 1,084 files of raw.pixls.us that start with a TIFF header, and files of my own, five editors' exports among them | [container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement) |
| What a camera's TIFF picture holds | The directories of one TIFF that a Nikon D810 wrote | [container-and-metadata.md, section 1.3](container-and-metadata.md#13-one-file-a-d810-wrote) |
| What raw-files reads from a TIFF picture | Files built as the standard's sample, with and without a Nikon MakerNote | [container-and-metadata.md, section 3](container-and-metadata.md#3-what-raw-files-reads) |
| When pixels are a preview | Files built as the standard's sample, with their strips changed | [container-and-metadata.md, section 4](container-and-metadata.md#4-pixels-as-previews) |

No camera's TIFF picture is among the test files: I found none under an
open license
([licenses-and-references.md](licenses-and-references.md#2-the-files)).
The tests build a file as the standard lays out its sample
([test-data.md](test-data.md)).
[open-questions.md](open-questions.md) lists what is still unknown,
among it any body older than the D810, any other maker's file and a
picture in YCbCr.

## Pages

| Page | Read it for |
|---|---|
| [container-and-metadata.md](container-and-metadata.md) | What the Exif standard calls an uncompressed file, what Nikon's manual and one D810 file say of it, how raw-files tells a picture from a raw file, what it reads from one, and when its pixels are a preview |
| [licenses-and-references.md](licenses-and-references.md) | Where the standards are published and on what terms, why no camera's file is a sample, and the clean-room rule |
| [test-data.md](test-data.md) | The files the tests build, what they do not cover, and how the local corpus test counts TIFF files |
| [open-questions.md](open-questions.md) | Facts still to establish |

## Confidence tags

Claims carry a tag:

- **[P]**: stated in a primary source:
  - a specification, cited by section, table or figure and printed page;
  - a camera maker's own documentation;
  - a project's, publisher's or site's own pages, for what they say of
    it: its license, terms, releases, contents or security record; and
    the NVD.
- **[S]**: secondary:
  - another program's documentation, source code or output;
  - a person's write-up, or an archive's format registry;
  - a forum post, issue or review, or a page read only through a search
    extract.
- **[I]**: inferred, derived by arithmetic, recalled without a source,
  taken from a single unconfirmed report, or a recommendation. Treat it
  as a hypothesis to test on sample files.
- **[F]**: measured on a named sample file.

Where a sample contradicts a source, the pages follow the sample and
record the disagreement.

Files are cited in three ways:

- **A file of raw.pixls.us** by its body and its number there, as "the
  Mamiya ZD file (562)", or by counts.
- **My own files** by counts.
- **The D810 file.** It is one TIFF that a Nikon D810 wrote, which its
  owner publishes on his own site. I read its directories there and
  kept no copy. I may not pass it on, so it has no name and no hash
  here, and what it shows is tagged **[F]** all the same.

## TIFF pictures at a glance

- **A TIFF picture is a TIFF 6.0 file whose first IFD holds the picture
  itself.** A camera stores it as plain pixels: three 8-bit samples to
  a pixel, in RGB or in YCbCr, not compressed. The Exif standard calls
  it an uncompressed file. [P] An editor may export grayscale or CMYK,
  16-bit or 32-bit samples, extra samples, compressed pixels or tiles,
  and raw-files takes that for a picture too, but for grayscale in
  tiles. [F]
- **The camera's metadata lies in the same IFDs as in a raw file**:
  IFD0, the Exif IFD and the MakerNote. [P][F]
- **The thumbnail is plain pixels too**, in IFD1. The standard forbids a
  JPEG thumbnail beside an uncompressed picture. [P] raw-files gives the
  picture and the thumbnail as previews, as the pixels the file stores,
  beside the JPEGs a file holds, such as the one in a Nikon MakerNote.
  Each is a preview only when it is uncompressed 8-bit RGB with each
  pixel's samples together, in one run of strips. A picture stored as
  one JPEG stream is a JPEG preview.
- **A raw file's first IFD holds a small copy of the picture and says
  so**, in every NEF and ARW file measured. That mark, and three more
  points, tell a picture from a raw file. [F]
- **Some raw files of other makers keep a small picture in the first
  IFD that is not marked as a copy.** Their other IFDs, or the size
  their Exif IFD records, give them away. [F]

## Where to start

- **What the file is**:
  [container-and-metadata.md](container-and-metadata.md), section 1.
- **Why a file is, or is not, taken for a picture**: the same page,
  section 2.
- **What a TIFF picture gives**: the same page, section 3.
- **When its pixels are a preview**: the same page, section 4.

## License hygiene

raw-files is GPL-3.0-or-later ([ADR002](../../architecture-decisions/adr002-license-mit-or-apache-2.md))
and a clean-room implementation ([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).
These pages restate the standards in their own words, citing section and
page, and quote at most a few words of them; they copy no code and no
other project's tables. Keep it that way when extending them.
