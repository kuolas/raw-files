# NEF: open questions

What the [NEF documentation](README.md) does not yet settle. Part 1 lists
decisions for the maintainers. Part 2 lists facts that sample files can
establish. Part 3 lists sources that were never read. Part 4 lists questions
that sample files have already settled, and Part 5 the questions that a
decision record or the code has settled. Each item names the page it
affects, and test-data.md describes the sample set that would answer Part 2.

## 1. Decisions for the maintainers

1. **Provenance of format data tables.** Raw decoding needs data that is
   published in copyleft projects and in dcraw, whose header states that
   all its code outside a single restricted (Foveon) block is free for all
   uses; dcraw's license is still described as ambiguous for the whole file
   ([licenses-and-references.md](licenses-and-references.md)). That is an
   input to the decision, not legal advice. The data:
   - the symbol lists of the six NEF Huffman tables
     ([raw-data.md](raw-data.md)). Their structure, the counts per code
     length, is already documented.

   The tables of autofocus points and the per-body facts are settled
   (Part 5): the CFA phase, the crop trims and the levels. So are the
   MakerNote cipher's two tables. The options for the rest are:
   - (a) treat them as format facts, transcribed from two independent sources
     with provenance recorded;
   - (b) derive them from sample files;
   - (c) a clean-room process, in which the person who reads the copyleft
     source is not the person who writes the code.

   The decision on the Huffman tables needs to be recorded in an ADR
   before the first of them enters raw-files.
2. **HE / HE\*.** The recommendation is to detect these files and return an
   "unsupported" error ([raw-data.md](raw-data.md)). Implementing a decoder
   would touch the JPEG XS patent pool. That is a legal question, not an
   engineering one.
3. **Byte-order mismatch in raw decoding.** Nikon software can leave a NEF
   whose MakerNote byte order differs from the file's. Previews and
   metadata tolerate it (Part 5); the question is whether to reject it for
   raw decoding, as rawler does.
4. **Strictness on corrupt data.** Implementations differ in three places
   ([raw-data.md](raw-data.md)):
   - what a value past the curve's end decodes to;
   - whether a curve whose anchor points do not tile the range decodes at
     all;
   - whether a truncated bitstream gives an error or zero-filled rows.

## 2. Facts to establish from sample files

A claim tagged **[S]** alone rests on a secondary source. A fact learned
only from another program's source code waits for a sample file before
it is coded. One learned from documentation may be coded first, and the
notes say so
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).
The [Status](README.md#status) table lists the topics that files have
checked.

### Container and previews

- **Largest preview per body.** The dimensions and count of embedded JPEGs on
  the D3, D6 and the Z bodies not yet checked, such as the Z 7 and Z 8.
  The Z 9 is answered: four JPEGs of 160×120, 640×424, 1620×1080 and
  8256×5504 (files 5146 to 5148). So are the 25 bodies of the other 32 files
  of the CI set, the D300, D700, D850, D5, Z 6 and Z f among them; the Z f's
  second JPEG is 1620×1080, not the 1616×1080 reported (file 6887). Each
  file's JPEGs are listed in
  [test-data.md](test-data.md#21-the-ci-set)
  ([container-and-previews.md](container-and-previews.md)).
- **JPEG encoding.** Whether any body embeds a progressive JPEG, or one with
  unusual chroma subsampling. The Z 9's four are baseline (files 5146 to
  5148), and so is every JPEG of the other 32 files of the CI set; their
  subsampling was not read.
- **Early bodies.** The D1H is answered: its only JPEG is a 570×375
  preview (24,567 bytes at offset 3688) in the PreviewIFD of its
  headerless MakerNote, which raw-files reads, so the file opens with that
  preview, and with the ISO and the lens range the MakerNote records
  (file 5364) **[F]**. So is the D1X: its MakerNote preview, its only
  JPEG, is 570×375, 27,540 bytes at offset 4,878 on file 1785 and 26,984
  bytes at 3,688 on file 1786, and both files were read **[F]**. The D1
  (file 201, not in the CI set) has no PreviewIFD and no JPEG at all: its
  only image besides the raw is the 160×120 uncompressed strip of IFD0,
  so it opens with that thumbnail of pixels as its only preview **[F]**
  ([container-and-previews.md, section 7.3](container-and-previews.md#73-the-thumbnail-of-pixels)). The D100's MakerNote preview, its
  only JPEG, is 570×375 (file 2996).
- **Coolscan NEF.** The exact structure of a scanner NEF, and which IFD holds
  NikonScanIFD (0x0E10).
- **NikonNEFInfo.** Which IFD hosts tag 0xC7D5 (NikonNEFInfo) across bodies.
  Its contents are documented and do not affect previews
  ([container-and-previews.md](container-and-previews.md)).
- **PreviewIFD offset base.** Whether the PreviewIFD offsets of the
  short-header MakerNote count from the outer TIFF header, as inferred
  ([container-and-previews.md](container-and-previews.md)). The
  short-header MakerNotes of the early Coolpix JPEGs checked hold no
  PreviewIFD, though their other offsets count from that header
  **[F]**, so no file shows it. The headerless one's do: the D1H's
  PreviewIFD and its JPEG are where offsets counted from the file's own
  TIFF header put them (file 5364), and the early Coolpix JPEGs'
  PreviewIFDs are where offsets counted from the Exif segment's TIFF
  header put them **[F]**.
- **The short header in a big-endian file.** A camera-original file
  whose short-header MakerNote lies in a big-endian structure would
  show which byte order its numbers take; no such file is known
  ([makernote-and-metadata.md](makernote-and-metadata.md#in-a-jpeg-file)).
- **Multi-strip previews.** Whether any SubIFD JPEG is stored in several
  strips. On the Z 9 every JPEG is in one piece, through 0x0201/0x0202 (files
  5146 to 5148), and so is every JPEG of the other 32 files of the CI set;
  other bodies are open
  ([container-and-previews.md](container-and-previews.md)).
- **Truncation and padding.** How common truncated JPEGs or padding after the
  end-of-image marker are in real files. The Z 9 has neither: each JPEG ends
  with the end-of-image marker exactly at its declared length (files 5146 to
  5148), as does every JPEG of the other 32 files of the CI set. Of 4,942
  files from my D600 and D3200, none is truncated and nine declare
  a length 513 bytes past the end-of-image marker, with leftover
  bytes rather than padding after it; other bodies are open
  ([container-and-previews.md](container-and-previews.md)).
- **Preview Exif.** Whether a SubIFD or PreviewIFD JPEG ever carries its own
  Exif APP1 with an Orientation. Not on the Z 9, whose JPEGs have no APP
  segment at all (files 5146 to 5148), nor on the other 32 files of the CI
  set, whose JPEGs have none before their frame header; other bodies are
  open
  ([container-and-previews.md](container-and-previews.md)).
- **Z 9 SubIFDs without a preview.** What the Z 9's 384×256 uncompressed
  8-bit gray SubIFD and its two empty SubIFDs (width, height and strip
  length 0) are for (files 5146 to 5148). A preview finder skips all three
  ([container-and-previews.md](container-and-previews.md)).

### MakerNote and metadata

- **Z-series white balance.** Whether 0x000C WB_RBLevels is present and
  correct on every Z body. Every decoder gives 0x000C's white balance on
  a Z body, and no failure has been reported.
- **Crop area.** Which body first wrote 0x0045 CropArea: the D5 (2016)
  does (file 2218) and the D810 (2014) does not, and no body in between
  was checked.
  And how the raw IFD size maps to the visible size on the bodies without
  it, for which raw-files gives the raw size, border pixels included
  ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **Focus point.** What no sample shows yet
  ([makernote-and-metadata.md](makernote-and-metadata.md#86-focus-point),
  its section 11):
  - a DSLR in live view on a DX or 1.2x crop on a body with a CropArea:
    my D7200, which has none, records the cropped frame in its 1.3x
    movie crop;
  - CropHiSpeed's sizes on uncropped files, after the D810's four-pixel
    difference under mode 11 (file 2036);
  - which bodies write FaceDetect (0x0021);
  - crops that cut both sides and change the aspect, such as a DX crop
    at 1:1 on an FX body: scaled like DX or a window like 1:1;
  - where an aspect crop's window lies: centered, as raw-files assumes,
    or at CropHiSpeed's offsets, up to eight pixels away;
  - whether a Z body records a crop mode on a small raw, and how;
  - the bit order of the mask of points used on every layout but the
    39-point, measured on my D600, and the 11-point, which ExifTool
    documents ([autofocus-points.md](autofocus-points.md));
  - what the point fields of the 0101 and 03xx versions hold beside a
    valid point, beyond their presence on the D850 and the D780.

### Raw data

- **0x0096 version bytes.** The version bytes written by lossy type 1 bodies:
  D1H, D1X, D70 and D2H are unconfirmed. Separately, which bodies write 0x49 or
  0x58, and what the 2110 bytes before the seeds hold in those files.
- **Predictor seed order.** dcraw and LibRaw give the four seeds of 0x0096
  to the even row first, rawspeed and rawler to column 0 first. Read the
  four seeds from samples; if they are always equal the question is moot
  ([raw-data.md](raw-data.md)).
- **NEFCompression 5 and 6.** Which bodies write them.
- **NEFCompression 9.** Whether Z bodies write 9 for 12-bit uncompressed
  files, or whether it comes only from Coolpix.
- **NEFCompression on Z bodies.** Tag 0x0093 is absent from the Z 9 files,
  the lossless one included (files 5146 to 5148), as the claim that Z bodies
  keep the value in tag 0x0051 predicts; but the Z fc and the Z 30 write
  0x0093, value 3, and no 0x0051 (files 8559, 5812), so reading the
  compression on Z bodies must try both. Byte 10 of 0x0051, read as a u16
  in the MakerNote's byte order, reads 3, 14 and 13 on files 5146 to 5148,
  their lossless, HE\* and HE files
  ([makernote-and-metadata.md](makernote-and-metadata.md#2-key-tags));
  since all three MakerNotes are little-endian, those files do not tell
  which byte order the sources mean ([raw-data.md](raw-data.md)).
- **Lossless debut.** Whether lossless compression first appeared on the
  D3/D300.
- **Curve sizes.** How Claff's encoding-table sizes relate to the stored
  number of curve values N on bodies after 2009
  ([raw-data.md](raw-data.md#the-curve)).
- **D850 RAW M/S.** Confirmation at the byte level that these are a smaller
  Bayer CFA with 12-bit lossless compression, and which Huffman table they use.
  Also whether the Z 9 and the original Z 6/Z 7 write M/S NEF.
- **BlackLevel.** Which body first wrote 0x003D BlackLevel, and its channel
  order on any non-RGGB body that carries it.
- **Z 7 header.** The byte order of a Z 7 TIFF header; the Z 6's is `II`
  (file 3587). Their 12-bit packing is little-endian either way.
- **sNEF.** A reference conversion for sNEF (D810, D4S), where implementations
  disagree.

## 3. Sources not consulted

- **Nikon SDK.** Nikon's SDK portal, which was not reachable. Any SDK is
  under NDA, so it could not inform an open implementation anyway.
- **Not reachable.** The ExifTool forum, which was down, and the oss-fuzz
  issue tracker, which is not publicly indexed.
- **Blocked.** DPReview and Photography Life articles. Claims that rest on
  them are tagged [S] from search extracts.

## 4. Questions settled by sample files

Each of these was open before the sample files were checked. The files
that settled it are named; their SHA-256 hashes are in
[test-data.md](test-data.md#2-what-is-committed-and-what-is-downloaded).
These were settled by the three CC0 Z 9 files of the CI set:

- **HE / HE\* layout**: HE and HE\* files do not differ from lossless ones
  in IFD or preview layout. The IFD layout, the SubIFD order, the tags of
  every IFD of the tree and of the PreviewIFD, and the four preview sizes
  are the same in the lossless, HE\* and HE files; the raw strip's content
  and length differ; and the MakerNote IFD differs by one tag, 0x0096,
  present in the lossless file only (files 5146 to 5148)
  ([container-and-previews.md](container-and-previews.md)).

These were settled by the other 20 NEF files of the CI set, of 18 bodies
from the D1H to the Z6III, listed in
[test-data.md](test-data.md#21-the-ci-set) with the previews of each:

- **Outer byte order**: big-endian (`MM`) on the D1H, D100, D70, D200,
  D300, D700, D7000 and Coolpix A (files 5364, 2996, 2060, 8079, 928,
  2255, 961, 2238); little-endian (`II`) on the D750, D810, D850, D780,
  Z 6, Z f and Z6III, as on the Z 9, and on the E5700, the Nikon 1 J1 and
  the Coolpix P7800, whose file is an NRW (files 895, 2036, 1835, 3827,
  3587, 6887, 7808 to 7810, 4456, 2956, 1425). Every embedded MakerNote
  header has its file's byte order
  ([container-and-previews.md](container-and-previews.md)).
- **Z 6III previews**: the Z6III follows the second-JPEG pattern,
  1620×1080 at 3:2, and at its other aspect ratios writes a JPEG 1080
  pixels high of the same shape, 1920×1080 at 16:9 and 1080×1080 at 1:1
  (files 7810, 7809, 7808).

The following were settled by the 23 files checked for metadata, listed in
[test-data.md](test-data.md#21-the-ci-set) with their SHA-256 hashes; the
details are in
[makernote-and-metadata.md](makernote-and-metadata.md).

- **Time-zone tags**: the D850 and every later checked body write
  OffsetTimeOriginal (0x9011) with OffsetTime and OffsetTimeDigitized,
  and the MakerNote's WorldTime agrees with it in all of them (files
  1835, 3827, 3587, 6887, 7808 to 7810, 5146 to 5148). Older bodies write
  no Exif offset; from the D300 on they have WorldTime, which is taken to
  mean the same but cannot be compared there.
- **Make and Model strings**: NUL-terminated and unpadded on every checked
  body except the D100, whose Model has one trailing space (file 2996).
- **Crop area on recent bodies**: the D850, D780 and Z bodies write 0x0045
  CropArea, and it is the visible image inside the stored raw (files 1835,
  3827, 3587, 6887, 7808 to 7810, 5146 to 5148).

## 5. Questions settled by a decision or by the code

Each of these was a decision for the maintainers in Part 1, or, where
it says so, a question of Part 2. A decision record or the code of
raw-files has answered it; each names what did.

- **The MakerNote cipher's two tables**
  ([makernote-and-metadata.md](makernote-and-metadata.md#5-the-decryption-algorithm)):
  raw-files measures its own on files. Each file states its key in the
  clear. The second table is held whole, and every entry of the first
  that public files show. No other
  project's table was read or compared
  ([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md),
  [key-tables.md](key-tables.md)).
- **Serial numbers that are not all digits**, once Part 1's question on
  which key byte to take: no rule is needed. Such a file is read by its
  own key, found as the tables were
  ([makernote-and-metadata.md §5.1](makernote-and-metadata.md#51-non-numeric-serial-numbers),
  [ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).

- **Tables of autofocus points**, which turn the point number of a DSLR
  shot through the viewfinder, a Nikon 1 shot or a Z body's auto-area
  mask into a position
  ([makernote-and-metadata.md](makernote-and-metadata.md#86-focus-point)):
  the project measures each table on frames shot with the body, by the
  procedure of [autofocus-points.md](autofocus-points.md#1-the-procedure),
  and takes one from another project only by a decision made together
  with it
  ([ADR017](../../architecture-decisions/adr017-per-body-tables-measured-by-the-project.md)).
  The next item settles the per-body facts; the rest of Part 1's
  decision 1 stays open.
- **Per-body facts a raw decoder needs**: the color filter's phase, the
  crop that trims the border around the picture, and the black and white
  levels ([raw-data.md](raw-data.md)). A fact a file records in a tag is
  read from the tag. A fact a file shows only in its pixels, such as
  where the border ends, the color filter's phase, a level the file
  records nowhere or where highlights clip below the white level a tag
  records, counts as a fact the file holds, a fact of the format. It is
  derived from sample files of the body and recorded in the format notes
  with the file and the method, tagged **[F]**. It is never transcribed
  from another project's per-body table: the values the raw data notes
  quote from other decoders are there to be checked against the samples.
  The decision to measure per-body tables in the project leaves such
  facts to the files; its procedure, frames shot with the body, is for
  facts that no file holds, such as where an autofocus point lies
  ([ADR017](../../architecture-decisions/adr017-per-body-tables-measured-by-the-project.md)).
  This changes nothing in the image size raw-files reports, which comes
  from the tags and, on a body that records no crop, includes the border
  pixels
  ([ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)).
- **Byte-order mismatch, for previews and metadata.** The question was
  whether to tolerate a MakerNote whose byte order differs from the
  file's for previews and metadata, as recommended. The reader takes
  every number inside the MakerNote in the byte order of the MakerNote's
  own header
  ([src/formats/makernote/nikon/block.rs](../../../src/formats/makernote/nikon/block.rs)),
  so such a file gives the same previews and the same metadata as one
  whose orders agree, which the tests check on a MakerNote written in the
  other byte order ([tests/nef/main.rs](../../../tests/nef/main.rs)).
  Whether raw decoding rejects it stays open in Part 1.
- **The short-header layout**, a question of Part 2: whether to read the
  MakerNote that starts `Nikon\0\1\0`, written by the Coolpix E700 to
  E950, whose byte order the sources disagree on. raw-files reads it
  only in a little-endian structure, the case of every file checked and
  the one where the sources agree. It lists the entries and reads no
  value from them
  ([makernote-and-metadata.md](makernote-and-metadata.md#in-a-jpeg-file),
  [src/formats/makernote/nikon/block.rs](../../../src/formats/makernote/nikon/block.rs)).
  The big-endian case stays open in Part 2.
- **Test data strategy.** The proposal was to download large samples in
  CI, pinned by SHA-256, and commit only tiny fixtures
  ([test-data.md](test-data.md)). The sample list
  ([tests/samples.tsv](../../../tests/samples.tsv)) does so with 35 Nikon
  raw files, and CI keeps the files in a cache that a workflow on
  `master` fills, so a pull request downloads nothing unless it changes
  the list ([CONTRIBUTING.md](../../../CONTRIBUTING.md)).
