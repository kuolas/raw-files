# ADR028: How a format with a published specification is read

- Status: Accepted
- Builds on: [ADR013](adr013-clean-room-and-third-party-code.md),
  clean-room implementation and third-party code;
  [ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md),
  what the file records and what raw-files reads into it;
  [ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md), raw sensor
  data as the file stores it
- Date: 2026-12-24
- Revision: 3, 2026-12-31
- Issue: #395; a format published in part, CR3 #420; files that leave their
  standard, High Efficiency #461

## Context

Nikon, Sony and Canon publish no description of their raw formats. What
raw-files knows of them was learned from files, and from what
others wrote about them. So a layout that no file shows stays unread.

DNG is the first raw format raw-files reads whose owner publishes a
specification. Adobe's
*Digital Negative (DNG) Specification*, version 1.7.1.0, says what each tag
means and how the raw data is stored. It builds on other published
documents, among them TIFF 6.0, TIFF/EP and the JPEG standard, ITU-T T.81.

We compared it with 1,233 DNG files on 2026-12-24: the 260 of our copy of
[raw.pixls.us](https://raw.pixls.us/), and 973 of my own. The
[DNG notes](../formats/dng/README.md) have the counts. The text and the
files differ in four ways:

- **The specification has more than the files show.** No file stores its
  rows or columns interleaved, or its samples in planes. None has a
  staggered pattern or a black level for each row. None uses the 64-bit
  form of TIFF
  ([the list](../formats/dng/raw-data.md#13-what-the-specification-has-and-no-file-shows)).
- **Files break its rules.** One gives DNGVersion five numbers where the
  specification has four. One states a strip shorter than its samples, which
  are all there. Three hold JPEG with loss under a code that allows only
  lossless JPEG.
- **It gives a tag a default.** Six public files record no black level, and
  three no white level. The specification says what each then is.
- **It leaves a part to source code.** It says that the algorithm of
  NewRawImageDigest, a checksum of the raw data, is documented in the source
  code of Adobe's software development kit.

The specification also speaks of files newer than the reader.
DNGBackwardVersion names the oldest version that a reader may follow, and
a reader "should not attempt to read a file" that names a version above its
own. In the files, it is 1.4 at most.

**A format can also be published in part.** Canon's CR3 is built from the boxes
of the ISO base media file format, which MP4 and HEIF files share. ISO/IEC
14496-12 defines them. What Canon puts in boxes of its own, and how it
compresses the raw data, it does not publish. The 110 public CR3 files do not
show all that the standard allows. No box in them runs to the end of its file,
which a size of 0 means
([CR3 notes](../formats/cr3/container-and-previews.md#2-how-a-box-is-read)). Nor
does any use the 32-bit form of a table of offsets.

**Files can also leave a standard that they are built on.** Nikon's High
Efficiency raw data is a form of JPEG XS, which ISO/IEC 21122-1 defines. Its
header, the order of its data and its last step are not the standard's. Its
entropy coding is, but for two rules
([the list](../formats/nef/high-efficiency.md#4-where-the-files-leave-the-standard)).
Nikon publishes nothing about the difference.

## Decision

We will read such a format **by its specification, and by the file where
the two disagree**.

- **The specification is a source like any other.** Its facts go into the
  format notes in our own words, and the code is written from the notes
  ([ADR013](adr013-clean-room-and-third-party-code.md)).
- **A file wins over the text.** Where a sound file contradicts the
  specification, raw-files reads what the file holds. The rule it gets is as
  narrow as the files that show the case, and the notes name them. Any other
  departure is damage, or a layout that raw-files does not decode.
- **A layout that the specification defines is decoded, whether or not a
  file shows it.** It is tested on files built in the tests. The notes and
  the API documentation say that it is checked on built files alone. This
  takes in what the specification refers to: every predictor of lossless
  JPEG, and every depth from 8 to 16 bits.
- **That holds within the kinds of data raw-files decodes.** For DNG these
  are whole numbers of up to 16 bits, uncompressed or as lossless JPEG, with
  one or three samples a pixel
  ([ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)). Any other
  data stays refused, in whatever layout.
- **A format published in part is read by both rules.** In a CR3, the boxes
  follow the standard, and Canon's own boxes follow the files, as a NEF does.
  - A box is read with its size in each of the standard's three forms.
  - The place of a track's data is read in both forms of its table, `stco` and
    `co64`. So is its size, in `stsz` and `stz2`.
  - That is for the first sample of a track, whose data lies in the same file, at
    an offset from the file's start. All 110 files are so. Data that the track
    places elsewhere gives no picture and no metadata.
  - A box of a version that the standard does not define is skipped, as the
    standard says.
  - raw-files reads no other part of the standard for a CR3, such as movie
    fragments.
- **Files that leave their standard are read by it only where they follow it.**
  - Where they leave it, the files and measurements say how they are read.
  - A part that they follow is read whole, with the forms of it that no file
    shows, as for a published format.
  - The header that departs is accepted as the files have it. The standard does not
    say what it would mean with other bytes, and no file has them. So any other
    header is refused by name.

  For High Efficiency,
  [ADR029](adr029-high-efficiency-by-our-own-decoder.md) says which part is which.
- **A default of the specification is a level to develop with, not a
  recorded one.** A DNG with no BlackLevel has the black level 0. One with no
  WhiteLevel has the largest number its bits hold. The getters of the
  recorded levels give `None`, so a program can tell the two apart
  ([ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
  A default that does not fit the samples is not used. The one of WhiteLevel
  counts the bits as stored. So where a table maps the samples to another
  scale, a file with no WhiteLevel gives none.
- **A file newer than the specification we follow loses its raw data
  alone.** When DNGBackwardVersion is above 1.7.1.0, reading the raw data
  gives an error of kind `Unsupported` that names the version. The file still
  opens, with its previews, metadata and entries. A file without the tag has
  the version of its DNGVersion, with the last two numbers zero, as the
  specification says. A version tag that is not four BYTEs says nothing.
- **What only source code describes is not used.** Adobe's kit is not read,
  so NewRawImageDigest checks nothing. `CameraFile::entries` lists it, as any
  tag.

Rejected:

- **Reading only what a file shows**, as for NEF and ARW. That rule exists
  because nobody vouches for their layouts. Here the owner of the format
  does. A program would also learn that a layout is missing only from the
  first file that has it.
- **Refusing such a layout by name.** The refusal takes code and a test for
  each layout too, and a program gains nothing from it.
- **Other people's descriptions of the boxes, without the standard.** A form that
  no file shows would then rest on another reader's word for it.
- **The specification over the file.** A picture whose samples are all there
  would be lost, or reported as damaged, for a wrong number beside them.
- **Accepting any departure that can be made sense of.** A damaged file
  would pass for a sound one.
- **Refusing to open a file of a newer version**, as the specification's
  words can be read. A program that shows previews would lose one it can
  show. Each capability succeeds or fails on its own
  ([ADR009](adr009-public-api-shape.md)).
- **No level where the tag is absent.** Such a file could be developed only
  by a program that knows the specification's defaults.
- **The default as the recorded level.** The file does not record it.
- **Reading the kit's source code for the digest.** The clean-room rule lets
  source code be read for a fact. But the kit is a whole DNG reader. Whoever
  has read it can no longer say that our reader owes it nothing, and one
  checksum is not worth that.

## What this decision does not cover

- **Which kinds of data are decoded.** That is
  [ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)'s decision.
- **Formats, and parts of them, that their makers do not publish.** NEF, ARW and
  Canon's part of a CR3 are read by the files, but for the JPEG XS in a High
  Efficiency NEF, as
  [ADR013](adr013-clean-room-and-third-party-code.md) and
  [ADR011](adr011-metadata-from-standard-tags.md) say.
- **RawImageDigest**, the older checksum. The specification describes it in
  full, and raw-files gives it as an entry. A check of it can be added without
  a break.
- **A later version of the specification.** Following it takes its text read
  into the notes first. The version that raw-files follows rises with that.

## Consequences

- A camera or a program that starts to use an unseen part of the
  specification is likely to be read from its first file on.
- What is checked on built files alone rests on our reading of the text. The
  reader and the built file can share one mistake. The first real file may
  show it.
- Code is kept and tested that no known file needs.
- A program that wants the levels as the file has them reads the recorded
  ones, and sees `None` where the file leaves them to the specification.
