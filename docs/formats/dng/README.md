# Adobe DNG

What raw-files needs to know about DNG, the raw format Adobe publishes.
Cameras, phones, drones and scanners write it, and converters write it
from other makers' raw files. The facts come from Adobe's specification,
version 1.7.1.0, and from the bytes of sample files.

Where these notes say *I* or *my own* files, it is me, Alvaro Kuolas, who
maintains raw-files. They are of my own cameras and shots. They stay
private, and are cited by counts.

**raw-files opens DNG files**, and gives their previews, their standard
metadata and their entries. Of their raw data, it decodes the mosaics and the
linear raw of whole numbers stored without loss, uncompressed or as lossless JPEG,
with their levels and gains. It refuses any other with an `Unsupported` error that names the
layout. These pages say more than the code does, since it is written from them
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).

## Status

I measured the 262 files with the extension `.dng` in a copy of
[raw.pixls.us](https://raw.pixls.us/) made on 3 November 2026, and 973 DNG
files of my own. The measurement read tags, sizes and the headers of
compressed data. It decoded no raw sample, except where a page or the table
says so.

| Topic | Checked against files | Where |
|---|---|---|
| Which files are DNG files, and where their directories lie | The 262 public files, and my own | [container-and-metadata.md](container-and-metadata.md) |
| The previews, the Exif tags and the private data | The same files | [container-and-metadata.md, section 3](container-and-metadata.md#3-previews) and the sections after it |
| What raw-files gives of a file: its previews, its raw size and its entries | The 260 public files, by a walk written apart from raw-files | [container-and-metadata.md, section 3](container-and-metadata.md#what-raw-files-gives) |
| The MakerNote that Adobe's converters keep | The 10 public files that have one, a Nikon D80's among them. My 973 files, compared with the raw files they were made from | [container-and-metadata.md, section 6](container-and-metadata.md#what-raw-files-reads-of-it) |
| How the raw data is stored | The same files, by their tags, their sizes and the headers of their JPEG streams | [raw-data.md](raw-data.md) |
| The samples of a mosaic in lossless JPEG | All 69 public files that have one, and 30 of my own, against the samples LibRaw gives | [raw-data.md, section 14](raw-data.md#14-what-libraw-gives) |
| The samples of an uncompressed mosaic | All 159 public files that have one, against the same | [raw-data.md, section 14](raw-data.md#14-what-libraw-gives) |
| The samples of linear raw | All 20 public files that have it uncompressed or in lossless JPEG, against the same | [raw-data.md, section 14](raw-data.md#14-what-libraw-gives) |
| What the raw data's tags say: the pattern, the levels, the areas, the white as shot | The same files | [raw-data.md, section 6](raw-data.md#6-the-pattern) and the sections after it |
| The parameters of the opcodes, and where their places count from | The 138 public files with an opcode | [raw-data.md, section 10](raw-data.md#10-opcode-lists) |

[open-questions.md](open-questions.md) lists what is still unknown.

## Pages

| Page | Read it for |
|---|---|
| [container-and-metadata.md](container-and-metadata.md) | How a DNG file is recognized, its directories, its previews, where its metadata lies, and what converters keep of the original file |
| [raw-data.md](raw-data.md) | How the raw data is stored, and the tags that describe it |
| [test-data.md](test-data.md) | The public files by layout, and which can be sample files |
| [licenses-and-references.md](licenses-and-references.md) | The specification's terms, how each source was used, and the sources |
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

A public file is cited by its number on raw.pixls.us, as "file 1988", or
by counts. My own files are cited by counts, and marked as mine.

## DNG at a glance

- **A DNG is a TIFF 6.0 file with more tags.** DNGVersion in its first
  directory marks it. [P]
- **The raw data has a directory of its own**, whose NewSubfileType is 0.
  It is the first directory itself on 96 of the 260 public files, and a
  SubIFD on the others. [F]
- **Most raw data is a mosaic**, 237 files of 260. The rest is what the
  specification calls linear raw: 18 files of three samples a pixel, and 5
  of one. [F]
- **Most of it is stored without loss**: 254 files. It is uncompressed, a
  lossless JPEG or, on three files, Deflate. Six of the 254 files hold
  floating-point numbers. Five other files hold JPEG with loss. The last
  holds JPEG XL, and no tag of it says whether that lost anything. [F]
- **The file says how to read its samples**: the pattern, the black and
  white levels, the picture's place and the white as shot. No table of
  camera bodies is needed. [P]
- **Seventy files describe no preview at all.** [F]
- **GoPro's GPR files are DNG files** whose raw data is VC-5, which raw-files does
  not decode. They are counted apart. [F]
