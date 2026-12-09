# TIFF pictures

What raw-files needs to know about the TIFF files that hold a picture
and no raw data. Some cameras write one in place of a JPEG, and editors
export files of the same form. The Exif standard (CIPA DC-008) defines
the file, on top of TIFF 6.0. These pages cite both by section and page.

Where these notes say *I* or *my own* files, it is me, Alvaro Kuolas, who
maintains raw-files, writing about my own cameras and shots: they stay
private, and are cited by counts or by frame numbers.

raw-files does not read these files: it refuses one as a file of an
unknown format, whatever camera wrote it. Reading them is planned. A
TIFF picture is to open as a format of its own, with its metadata and
its previews ([#302](https://github.com/kuolas/raw-files/issues/302)).
What these pages settle is the step before that: how a TIFF picture is
told from a raw file. NEF and ARW files are TIFF files too, and a
picture carries the same Make as its camera's raw files.

## Status

These pages were written in December 2026 from the Exif standard and
TIFF 6.0, in the editions listed in
[licenses-and-references.md](licenses-and-references.md). What a file
shows is tagged **[F]**. Two things were checked against files:

| Topic | Checked against files | Where |
|---|---|---|
| How a picture is told from a raw file | The 1,084 files of raw.pixls.us that start with a TIFF header, and raw files of my own | [container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement) |
| What a camera's TIFF picture holds | The directories of one TIFF that a Nikon D810 wrote | [container-and-metadata.md, section 1.3](container-and-metadata.md#13-one-file-a-d810-wrote) |

No camera's TIFF picture is among the test files: I found none under an
open license
([licenses-and-references.md](licenses-and-references.md#2-the-files)).
The tests build a file as the standard lays out its sample.
[open-questions.md](open-questions.md) lists what is still unknown,
among it any body older than the D810, any other maker's file and a
picture in YCbCr.

## Pages

| Page | Read it for |
|---|---|
| [container-and-metadata.md](container-and-metadata.md) | What the Exif standard calls an uncompressed file, what Nikon's manual and one D810 file say of it, and how raw-files tells a picture from a raw file |
| [licenses-and-references.md](licenses-and-references.md) | Where the standards are published and on what terms, why no camera's file is a sample, and the clean-room rule |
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
  itself**, as plain pixels: three 8-bit samples to a pixel, in RGB or
  in YCbCr, not compressed. The Exif standard calls it an uncompressed
  file. [P]
- **The camera's metadata lies in the same IFDs as in a raw file**:
  IFD0, the Exif IFD and the MakerNote. [P][F]
- **The thumbnail is plain pixels too**, in IFD1. The standard forbids a
  JPEG thumbnail beside an uncompressed picture. [P]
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

## License hygiene

raw-files is GPL-3.0-or-later ([ADR002](../../architecture-decisions/adr002-license-mit-or-apache-2.md))
and a clean-room implementation ([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).
These pages restate the standards in their own words, citing section and
page, and quote at most a few words of them; they copy no code and no
other project's tables. Keep it that way when extending them.
