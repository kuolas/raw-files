# Canon CR3

What raw-files needs to know about CR3, the raw format of Canon's newer cameras,
the EOS R bodies among them. Canon publishes no description of
it. The facts come from the bytes of sample files, from the standard its
container follows, and from what others have published about it.

Where these notes say *I*, it is me, Alvaro Kuolas, who maintains raw-files.
I have no CR3 file of my own, so every file here is a public one.

**raw-files gives the previews, the standard metadata, the entries and the boxes
of a CR3.**

- `CameraFile::previews` lists the JPEGs.
- `CameraFile::metadata` has what the standard tags of the TIFF blocks record, the
  two sizes and the XMP packet.
- `CameraFile::entries` lists the entries of the four TIFF blocks, and those of the
  directories in the timed metadata.
- `CameraFile::boxes` lists the boxes.
- `CameraFile::raw_frames` lists the full-size raw image. Its raw data is refused
  by the name of its compression.

raw-files reads the camera, the lens, the settings and the picture's processing from
Canon's MakerNote. The camera's state and the focus are planned in
[#420](https://github.com/kuolas/raw-files/issues/420). The code is written from
these pages
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).

## Status

I measured all 110 CR3 files in a copy of
[raw.pixls.us](https://raw.pixls.us/) made on 3 November 2026. The
measurement read boxes, tags, sizes and the headers of the JPEG pictures. It
decoded no raw sample. Pictures were decoded for one question alone: which way
the focus record counts
([makernote-and-metadata.md, section 13](makernote-and-metadata.md#which-way-y-points)).

| Topic | Checked against files | Where |
|---|---|---|
| The boxes, Canon's own box and the tracks | The 110 files, by two walkers written apart from each other | [container-and-previews.md, sections 1 to 4](container-and-previews.md#1-the-file) |
| The three pictures, and the six files whose pictures are HEVC | The 110 files, by one walker and a separate recount of the bytes | [container-and-previews.md, sections 5 and 6](container-and-previews.md#5-the-three-pictures) |
| The four TIFF blocks and the XMP packet | The 110 files, by two walkers written apart from each other | [makernote-and-metadata.md, sections 1 to 3](makernote-and-metadata.md#1-the-four-tiff-blocks) |
| The timed metadata | The same | [makernote-and-metadata.md, section 4](makernote-and-metadata.md#4-the-timed-metadata) |
| The picture's size, and the crop of an aspect ratio | The same | [makernote-and-metadata.md, section 5](makernote-and-metadata.md#5-the-pictures-size-and-the-aspect-ratio) |
| What the raw tracks say of themselves | The 110 files, by one walker and a separate recount. Their compressed data was not read | [raw-data.md](raw-data.md) |
| The values of Canon's MakerNote | The 110 files, 138 CR2 files and 13 DNG files, by one walker. ExifTool, run beside it, gives the same numbers | [makernote-and-metadata.md, sections 6 to 14](makernote-and-metadata.md#6-canons-makernote-the-files-measured) |

[open-questions.md](open-questions.md) lists what is still unknown.

## Pages

| Page | Read it for |
|---|---|
| [container-and-previews.md](container-and-previews.md) | How a CR3 is recognized, its boxes and tracks, and where its pictures lie |
| [makernote-and-metadata.md](makernote-and-metadata.md) | The TIFF blocks, the XMP packet, the timed metadata, the sizes and the crop. What Canon's MakerNote records, in a CR3, a CR2, a DNG and a JPEG |
| [raw-data.md](raw-data.md) | What the raw tracks store, and why they are refused |
| [test-data.md](test-data.md) | The public files, their terms, and which can be sample files |
| [security.md](security.md) | What a damaged or hostile file can claim, and what a reader has to check |
| [licenses-and-references.md](licenses-and-references.md) | How each source was used, and the sources |
| [open-questions.md](open-questions.md) | Facts still to establish |

## Confidence tags

Claims carry a tag:

- **[P]**: stated in a primary source: a standard, cited by clause, or a camera
  maker's own documentation.
- **[S]**: secondary: another program's documentation or output, or a person's
  write-up.
- **[I]**: inferred, or a recommendation. Treat it as a hypothesis to test on
  sample files.
- **[F]**: measured on sample files.

Where a sample contradicts a source, the pages follow the sample and record the
disagreement.

A file is cited by its number on raw.pixls.us, as "file 5907", or by counts. A
count with no other word is of the 110 files.

## CR3 at a glance

- **A CR3 is a file of boxes**, the units that MP4 and HEIF files are built
  from too. It is not a TIFF file. **[P]** **[F]**
- **All 110 files have one structure.** They come from 29 model names, among
  them the EOS M50 and the EOS R6 Mark III. **[F]**
- **The metadata is TIFF inside boxes.** Four small TIFF blocks hold what a TIFF
  file keeps in IFD0, the Exif directory, the MakerNote and the GPS directory.
  **[F]**
- **More MakerNote directories lie among the picture data**, in a track of their
  own after the raw image. **[F]**
- **104 files hold three JPEG pictures**: a thumbnail, a preview and the
  full-size picture. The other six hold HEVC pictures and no JPEG. **[F]**
- **The raw data has a compression of Canon's own**, called CRX. It is lossless
  on 59 files and lossy on 51, which Canon calls C-RAW. **[F]** **[S]**
