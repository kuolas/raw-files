# ARW: open questions

What the [ARW documentation](README.md) does not yet settle. Part 1 lists
decisions for the maintainers. Part 2 lists facts that sample files can
establish, collected from the pages' own open questions with duplicates
merged. Part 3 lists sources that were not read or could not be reached.
Part 4 lists questions that the sample checks have already settled, so
readers can see what moved from open to settled, and Part 5 the decisions
of Part 1 that a decision record or the code has settled. Each item names
the page it affects; [test-data.md](test-data.md) describes the samples
that would answer Part 2.

## 1. Decisions for the maintainers

1. **Provenance of data a decoder must bring itself.** Raw decoding needs
   some data that the file does not carry
   ([raw-data.md](raw-data.md),
   [licenses-and-references.md](licenses-and-references.md)). Most of it
   is published in copyleft projects and in dcraw, whose header frees all
   its code outside the Foveon functions for all uses but whose license is
   still described as informal. That is an input to the decision, not legal
   advice. Unlike NEF, most items reduce to a rule or a formula:
   - the ARW1 prefix code, published as an 18-entry table in dcraw, LibRaw
     and rawkit, reduces to a short rule, checked on nine files;
   - the inverse of the MakerNote cipher is computable from b³ mod 249,
     and the SR2 keystream is a formula with two constants. Both are
     settled (Part 5).

   What remains:
   - color matrices: every decoder uses Adobe-derived per-body matrices,
     and the meaning of Sony's own 0x7800 is unknown;
   - YCbCr to RGB coefficients for the M and S sizes, if raw-files ever
     converts them (LibRaw uses BT.601, a public standard);
   - **the ARW 6.0 delinearization curve, the hard case**: 4096 entries,
     not in the file, construction unknown, and published only as tables
     extracted from existing decoders (LibRaw's embedded table, under its
     own license, and an unlicensed write-up's).

   The tables of autofocus points and the per-body facts, the crops of
   older bodies without crop tags, the level fallbacks and the CFA
   patterns, are settled (Part 5). The options for the rest are:
   - (a) treat a short table as a format fact, transcribed from two
     independent sources with provenance recorded;
   - (b) derive it from sample files;
   - (c) a clean-room process, in which the person who reads the copyleft
     source is not the person who writes the code.

   Graphite's rawkit does not change the picture: it matches dcraw
   element for element, so reading it is reading dcraw. A table that
   turned out to be a published formula would remove the problem for the
   ARW 6.0 curve. The decision needs to be recorded in an ADR before the
   first table enters raw-files.
2. **ARW 6.0.** raw-files refuses Compression 32766 with a typed
   unsupported error, and still reads the previews and metadata of these
   files
   ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md),
   [security.md](security.md)). Lifting the
   refusal needs two answers: where the curve comes from (decision 1), and
   the patent position. The stream's names suggest Sony's LLVC wavelet
   codec, disclosed as SMPTE RDD 34:2015, which directs IP inquiries to
   Sony; that link is an inference, and the JPEG XS patent pool may be
   relevant if the codec uses JPEG XS techniques
   ([licenses-and-references.md](licenses-and-references.md)). These are
   legal questions, not engineering ones, and the same posture as NEF
   HE/HE\*.
3. **Strictness and output where implementations disagree.** One
   behavior should be picked and tested for each
   ([raw-data.md](raw-data.md),
   [makernote-and-metadata.md](makernote-and-metadata.md)). cRAW's are
   settled (Part 5). What remains:
   - **Black-level channel order** on non-RGGB bodies: fixed color order
     (LibRaw) or CFA position (rawspeed, rawler). They differ only on the
     R1.

## 2. Facts to establish from sample files

A claim tagged **[S]** alone rests on a secondary source. A fact learned
only from another program's source code waits for a sample file before
it is coded. One learned from documentation may be coded first, and the
notes say so
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).
The [Status](README.md#status) table lists the topics that files have
checked.

### Container and previews

- **ZV-1M2 without IFD2.** The only ZV-1M2 dump on raw.pixls.us
  (FileFormat `4 0 0 0`, firmware 2.01) shows no IFD2. Check that file's
  bytes for IFD1's next pointer and any large JPEG, and whether other
  1-inch compacts at 4.0 and later lack IFD2
  ([container-and-previews.md](container-and-previews.md)).
- **IFD2 on bodies not byte-checked.** ILCE-7RM5, ILCE-7CR, DSC-RX1RM3,
  ILCE-7CM2, ILME-FX2, ILME-FX3, ILME-FX30, ZV-E1 and ZV-E10M2: confirm
  SOF0, 8-bit, 4:2:2, no APP segment, and an SOF size equal to the tags
  ([container-and-previews.md](container-and-previews.md)).
- **ARW 6.0 bodies other than the ILCE-7M5.** Whether the ILCE-7RM6 has the
  same IFD2 layout ([container-and-previews.md](container-and-previews.md)).
- **Aspect ratio on 4.0 and later.** In a file shot at 16:9, 1:1 or 4:3,
  whether IFD2 carries the crop, as IFD0 does, or the full 3:2
  DefaultCropSize. Measure both SOF sizes
  ([container-and-previews.md](container-and-previews.md)).
- **4:3 IFD0 preview.** Which files' PreviewImageSize (MakerNote 0xB02C)
  says 1440×1080, and whether their IFD0 SOF agrees
  ([container-and-previews.md](container-and-previews.md)).
- **ILCE-7M5 RAW and HEIF before firmware 1.01.** Which embedded JPEG
  carried the noise that Sony's firmware note describes
  ([container-and-previews.md](container-and-previews.md)).
- **ARQ variants.** Whether ARQs from 16 shots (ILCE-7RM4 and later) and
  from 4.0-and-later frames keep the source frame's IFD0, IFD1 and IFD2 as
  file 3255 does, and their raw dimensions, Photometric and crop (A7R V,
  A7CR, A1 II) ([container-and-previews.md](container-and-previews.md),
  [raw-data.md](raw-data.md)).
- **Files edited by Sony's software.** In an ARW edited in Image Data
  Converter or Imaging Edge: whether IDCPreview JPEGs appear, whether IFD0
  or IFD2 is rewritten, whether the 0x7240 + 6 link survives, and whether
  the 0x7241 and version IFDs really count offsets from their own start. No
  checked file was edited (0x7241 is 0 everywhere)
  ([container-and-previews.md](container-and-previews.md),
  [makernote-and-metadata.md](makernote-and-metadata.md),
  [security.md](security.md)).
- **The 0x7240 + 6 link.** What the six zero bytes and the offset mean, and
  whether a writer must keep the link to IFD2 or the raw SubIFD
  ([container-and-previews.md](container-and-previews.md),
  [makernote-and-metadata.md](makernote-and-metadata.md)).
- **Third-party re-saves.** In a file re-saved by Photo Mechanic, ExifTool
  or Lightroom: whether IFD0 moves and whether IFD2 survives. Every checked
  file has IFD0 at offset 8
  ([container-and-previews.md](container-and-previews.md),
  [security.md](security.md)).
- **A100 firmware 1.00.** A file whose IFD1 offset is 0x10000 too small, to
  confirm the 65,536-byte offset error; file 2346 is firmware 1.04
  ([container-and-previews.md](container-and-previews.md),
  [security.md](security.md)).
- **SRF details.** Whether the DSC-V3 has the F828's IFD0 and IFD1 layout,
  and whether the 672×492 RGB image reported in SRF6 exists in file 1351
  ([container-and-previews.md](container-and-previews.md)).
- **Hasselblad Stellar, HV and Lusso.** Make, MakerNote header (`VHAB` or
  none) and preview layout; raw.pixls.us has none of them
  ([container-and-previews.md](container-and-previews.md),
  [makernote-and-metadata.md](makernote-and-metadata.md)).
- **Byte order.** Any Sony raw file with an `MM` header. One would also
  settle the SR2SubIFDKey byte-order disagreement
  ([container-and-previews.md](container-and-previews.md),
  [makernote-and-metadata.md](makernote-and-metadata.md)).
- **Non-baseline previews.** Any Sony file whose embedded JPEG is
  progressive, not 4:2:2, or carries an APP segment
  ([container-and-previews.md](container-and-previews.md)).
- **Format identification.** Whether PRONOM's DROID tool identifies ARW 4.0
  and later files at all; a run on files 4466, 7361 and 8846 would show it
  ([licenses-and-references.md](licenses-and-references.md)).

### MakerNote and metadata

- **First body with OffsetTime\* and plain 0x7310/0x7313.** Both appear
  between ARW 2.3.1 (ILCE-7RM2) and 2.3.3 (ILCE-9). Read the bytes, not the
  exiv2 dumps, of the ARW 2.3.2 bodies (ILCE-6500, ILCE-7SM2, ILCA-99M2,
  DSC-RX100M5) and of one file per body up to `3 3 5 0` (for example
  DSC-RX10M3, ILCE-7M3, ILCE-9M2)
  ([makernote-and-metadata.md](makernote-and-metadata.md),
  [test-data.md](test-data.md)).
- **SubSecTime\* writers.** Which ARW 2.3.5 bodies write it (the dumps show
  some; the ILCE-7RM3 sample does not), and whether it depends on firmware
  ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **0x74C7 on older bodies.** Which bodies before ARW 2.3.3 write
  SonyCropTopLeft and SonyCropSize, and whether the ILCE-7RM3's (0, 8)
  against DefaultCropOrigin (8, 8) holds on other firmware or other 2.3.5
  bodies (ILCE-7RM4, ILCE-9M2)
  ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **APS-C mode marker.** Whether any tag other than the smaller raw size
  (and 0x202E = 3) marks Super 35 capture on ILCE bodies. The enciphered
  0x9050's byte 276 is the APS-C capture setting on the full-frame
  bodies of layout a, not the area captured: a cropped ILCE-7S raw holds
  it off. What the menu's Auto setting writes there, and which of the
  five documented places layout b and 0x9416 use on each body, are open
  ([makernote-and-metadata.md](makernote-and-metadata.md#what-the-deciphered-blocks-hold)).
- **0x9050 layouts of the ILCE-9M3 and ILCE-1M2.** No layout's exposure
  time and f-number agree with Exif's on their files, and file 7835's
  block is mostly `FF`. The ILCE-6700 passes layout d. It matters to
  full metadata, for the shutter count and the shutter used
  ([makernote-and-metadata.md](makernote-and-metadata.md#what-the-deciphered-blocks-hold)).
- **Focus point.** What no sample shows yet
  ([makernote-and-metadata.md](makernote-and-metadata.md#96-focus-point),
  its section 13):
  - the meaning of FocusFrameSize's third value (257 or 0);
  - the point numbers in CameraInfo (0x0010) of the A-mount and NEX
    bodies and in AFPointSelected (0x201E) of the ILCE-7S, which no
    check decoded, and the A100's Minolta block;
  - whether the ILCA bodies write FocusLocation;
  - whether any plain tag, or the enciphered 0x940E block on ILCE
    bodies, records that focus was confirmed;
  - a rotated shot with a focus point, and a big-endian file;
  - a file with FocusLocation2 and no FocusLocation;
  - an autofocus shot whose FocusFrameSize is zero.

### Raw data

- **The A100's last row.** Every second sample of row 2607 of file 2346 is
  out of place, and the data holds one column more than the sensor has. A
  second file would show whether it always is so
  ([raw-data.md](raw-data.md#the-dslr-a100)).
- **SRF2 to SRF6.** Where SRF2 starts in file 1351 and with which key (the
  byte order of SRF2Key, and whether the keystream continues from SRF1);
  whether SRF3 to SRF5 are plain; then read RawDataOffset and
  RawDataLength from SRF2 and compare them with 862,144 and 16,531,200. This
  decides where SRF white balance lives and whether the chain can be walked
  without other decoders' fixed file positions ([raw-data.md](raw-data.md),
  [makernote-and-metadata.md](makernote-and-metadata.md),
  [security.md](security.md)).
- **F828 CFA.** Decrypt and decode file 1351 and look for four distinct
  channel means in the RGBE (or Y R / B G) arrangement; the DSC-V3's
  pattern and data offset need a file that raw.pixls.us does not have
  ([raw-data.md](raw-data.md)).
- **R1 black-level order.** 0x7300's channel order against the R1's GRBG
  CFA. The masked columns of file 3221 fit no order of the four numbers
  ([raw-data.md](raw-data.md#black-level)).
- **A100 levels.** The MRW block of file 2346 holds no black or white level.
  Measuring them takes more files than that one
  ([raw-data.md](raw-data.md#black-level)).
- **M/S YCbCr.** The luma's black and white levels. No sample of the 19
  public files is below 1024, which is rawler's doubled black level, but no
  tag says that it is black. The collection has no M or S file of the ILCE-1
  ([raw-data.md](raw-data.md#m-and-s-sizes-ycbcr-tiles)).
- **ARW 6.0 stream.** The meaning of the tile-stream header bytes 4 to 7
  and 12 to 15 on the ILCE-7M5; the ILCE-7RM6's tile layout (2×2?) and
  stream tag (`0000`?), from dnglab's RawDB files after a license check;
  whether Compressed and Compressed (HQ) differ only in quantizer choice
  ([raw-data.md](raw-data.md), [test-data.md](test-data.md)).
- **ColorMatrix 0x7800.** What it maps; compare with Adobe's matrix for the
  ILCE-9 (file 1542) ([raw-data.md](raw-data.md)).

### Security

- **Enciphered block lengths.** The actual lengths of 0x2010 and 0x9050 on,
  for example, the ILCE-9, ILCE-1, ILCE-7M4 and ILCE-7M5. Compare them with
  the largest offset at which LibRaw or ExifTool reports a field. raw-files
  checks each place it reads against the block's own length, so it matters
  only to a field not read yet ([security.md](security.md)).

Other questions that bear on security (edited and re-saved files, SRF,
12-bit fallback, A100 firmware 1.00) are
listed under the pages above.

### Test data

- **Pixel output.** Whether decoded pixels match a reference decoder, for
  the layouts raw-files does not decode yet. Those it decodes do, but for the
  YCbCr tiles, which match a decoder of my own
  ([raw-data.md](raw-data.md#how-to-read-this-page)).
- **The catalog's license field.** Whether it can change after upload;
  compare the `set=noncc0` view at intervals ([test-data.md](test-data.md)).
- **Stable ids and URLs.** Whether raw.pixls.us ids and download URLs stay
  put; compare the catalog's URLs with `filelist.sha256` paths at
  intervals ([test-data.md](test-data.md)).
- **dnglab's RawDB files.** The license of its ILCE-7RM6 and DSC-RX10M5
  files, the only public source for the ILCE-7RM6's ARW 6.0 layout
  ([test-data.md](test-data.md)).

## 3. Sources not consulted

- **Sony.** No public specification or decoding SDK was found. The Camera
  Remote SDK is for remote control, is distributed on application under a
  license that forbids reverse engineering, and describes no file format;
  it was not used ([licenses-and-references.md](licenses-and-references.md)).
- **Not reachable.** The ExifTool forum was unavailable; claims from it
  rest on search extracts and are tagged [S]. dcraw's original site did not
  respond, so every page read dcraw 9.28 from a mirror not verified against
  the original ([security.md](security.md)).
  The per-file licenses in dnglab's RawDB could not be read, because the site
  is a JavaScript application ([test-data.md](test-data.md)).
- **Read only through search extracts or summaries.** Sony's support
  article on 12-bit modes and its Pixel Shift Multi Shooting and RAW Driver
  pages; several forum and blog posts (Fred Miranda, XnView, Capture One,
  Jim Kasson, Lloyd Chambers, the ILCE-7M5 support reports); Google
  Patents' records for the cRAW patents. Claims from them are tagged [S].
- **Not opened.** ZDI's advisory pages and the OSS-Fuzz issue tracker
  ([security.md](security.md)); the LibRaw 0.18.2 release tarball, which
  may differ from its git tag ([security.md](security.md)); the status of
  EP 1841233, the European counterpart of the cRAW patent
  ([licenses-and-references.md](licenses-and-references.md)).
- **Read in part, deliberately.** arw6_decode has no license, so only its
  README was read; LibRaw's ARW 6.0 decoder was read for its header,
  identifiers and the curve's shape only; SMPTE RDD 34 was read for pages 1
  to 8 ([licenses-and-references.md](licenses-and-references.md),
  [raw-data.md](raw-data.md)).
- **Paid standards.** ISO 12234-2 (TIFF/EP) and ISO/IEC 21122 (JPEG XS)
  were not read ([licenses-and-references.md](licenses-and-references.md)).
- **Samples not used.** The nine non-CC0 Sony files on raw.pixls.us,
  including the only DSLR-A850 file, were not downloaded, and bodies
  absent from the site (ILCE-7RM6, DSC-V3, the Hasselblad Stellar, HV and
  Lusso) were not examined ([test-data.md](test-data.md)).

## 4. Questions settled by the sample checks

Each of these was open, or answered differently by different sources,
before the sample checks. The file that settled it is named; its URL and
SHA-256 are in [test-data.md](test-data.md#files-checked).

- **Where the largest preview lives on ARW 4.0 and later**: a full-size
  JPEG in IFD2 of the IFD0 chain, in all 16 checked files at 4.0 or later
  (for example file 4466), not in a SubIFD; IFD0's ~1616×1080 before
  ([container-and-previews.md](container-and-previews.md)).
- **Raw tiles that look like JPEGs**: every lossless tile starts
  `FF D8 FF C3` (files 4466, 6929, 6930, 6931), and the tiles are stored
  column by column (file 4466)
  ([container-and-previews.md](container-and-previews.md),
  [raw-data.md](raw-data.md)).
- **FileFormat follows firmware, not body**: files 3751, 3251 and 6929
  write versions other than the published per-body tables, and file 4466
  (ILCE-1, firmware 1.00) writes ARW 4.0
  ([container-and-previews.md](container-and-previews.md)).
- **MakerNote headers**: the A100's ARW MakerNote has the `SONY DSC` header
  (file 2346), and the Hasselblad Lunar's is headerless with no "SONY"
  string in the file (file 4051)
  ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **0x9400 CameraOrientation in the 9400a layout**: byte 0x28 of the
  deciphered block holds 8 in the rotated SLT-A99V file, agreeing with
  IFD0 (file 3751), and 1 in the unrotated 9400a files 5811 and 4051. The
  offsets for 9400b (0x24) and 9400c (0x29) rest on ExifTool alone; IFD0
  Orientation remains the value to use
  ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **The order of 0x74C7**: (left, top), as LibRaw reads it, not (top, left)
  (files 3012, 3015) ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **Plain level copies and time-zone tags begin with ARW 2.3.3**, not ARW
  4.0: files 1541 and 1542 (ILCE-9) have both, files 1310 and 1311
  (ILCE-7RM2, ARW 2.3.1) neither
  ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **Where the samples clip**: at the top of the 14-bit scale, as 0xC61D
  says, and never at 0x787F's 15360. 24 uncompressed public files show it,
  and 47 compressed ones ([raw-data.md](raw-data.md#white-level)).
- **The scale of uncompressed 12-bit data**: 14 bits, every sample a multiple
  of 4 (files 1311, 2044, 3478, 4830)
  ([raw-data.md](raw-data.md#12-bit-fallback-modes)).
- **The SR2SubIFD key**: the bytes `11 22 33 44` on every checked ARW, from
  file 2271 to file 8846, with another key only on the R1 (file 3221)
  ([makernote-and-metadata.md](makernote-and-metadata.md)).
- **The A100 raw width**: 3881 columns are stored, and the image is the 3880
  on the right, whose pattern is RGGB (file 2346)
  ([raw-data.md](raw-data.md#the-dslr-a100)).
- **ARW1 under Compression 32767**: written by eight bodies, from the DSLR-A200
  to the A390. The data holds eight rows more than the raw directory says.
  Sony's private directory records the larger height
  ([raw-data.md](raw-data.md#the-eight-rows-more)).
- **Level scaling**: 12-bit uncompressed data are stored at 14-bit scale
  (file 1311), while 12-bit packed data need the levels divided by 4 (file
  5858) ([raw-data.md](raw-data.md)).
- **SonyRawFileType does not mean what ExifTool says** (files 1311, 2271,
  4466), and BitsPerSample of cRAW can be 8, 12 or 14 (files 2521, 1310,
  1541) ([raw-data.md](raw-data.md)).
- **cRAW since ARW 2.0**: the DSLR-A700 writes it (file 2521), not only
  from ARW 2.1 ([raw-data.md](raw-data.md)).
- **SR2 and SRF data**: the R1's raw is plain big-endian 14-bit words (file
  3221), and the F828's decrypted data are 14-bit, not 12-bit (file 1351)
  ([raw-data.md](raw-data.md)).
- **The ILCE-7M5's two compressed modes**: both Compression 32766, told
  apart by MakerNote Quality, with one tile on full-frame files, not four
  (files 8846, 8847) ([raw-data.md](raw-data.md)).
- **ARQ layout**: four samples per pixel, Photometric 32892, R, G, G2, B,
  inside the source frame's unchanged container (files 3255, 3251)
  ([raw-data.md](raw-data.md),
  [container-and-previews.md](container-and-previews.md)).

Two were settled by every sample of the 115 cRAW files:

- **cRAW at full scale**: code 2047 does not occur. The highest code is
  2029, whose sample is 16628. Highlights clip at code 2021, 16372
  ([raw-data.md](raw-data.md#white-level)).
- **The scale of 12-bit cRAW**: the files that say 12 bits hold their samples
  at 14-bit scale, as the uncompressed ones do
  ([raw-data.md](raw-data.md#black-level)).

These were settled by the 209 files of raw.pixls.us in Sony's formats. Their
tags, data sizes and tile headers were read without decoding a sample
([raw-data.md](raw-data.md#how-to-read-this-page)):

- **Which bodies store other 0x7010 knots**: the NEX-3 and the NEX-5 (files
  348 and 1457). The other 113 cRAW files share one set, and so do the 12-bit
  and 14-bit files of ten bodies
  ([raw-data.md](raw-data.md#the-0x7010-tone-curve)).
- **What the tags of 12-bit files say**: BitsPerSample says 12, and
  SonyRawFileType says the same as on 14-bit files. The strip's size, the
  curve's knots and the black level do not change, so the layout is told
  apart as before
  ([raw-data.md](raw-data.md#bitspersample-is-not-reliable)).
- **Lossless data at 12-bit precision**: none. The frames of all 19 lossless
  Bayer files declare 14, although file 8021 (ZV-E10M2) says 12 in
  BitsPerSample ([raw-data.md](raw-data.md#bayer-tiles)).
- **The subsampling of the M and S sizes**: 4:2:0 for M and 4:2:2 for S, on
  all seven bodies
  ([raw-data.md](raw-data.md#m-and-s-sizes-ycbcr-tiles)).
- **How the 4:2:0 tiles are predicted**: as T.81 has it, but for the first
  sample of each unit's upper line of luma
  ([raw-data.md](raw-data.md#m-and-s-sizes-ycbcr-tiles)).
- **The scale of the M and S samples**: 15 bits, with a chroma of 16384 where
  there is no color ([raw-data.md](raw-data.md#m-and-s-sizes-ycbcr-tiles)).
- **The ILCE-7 file** (1536): cRAW, with BitsPerSample 14. Its catalog label
  is right, and the "uncompressed" of its file name is not.
- **File 8845** (ILCE-7M5, full frame): lossless Bayer tiles, with the same
  tags as the APS-C file 8848 and a size of its own.

## 5. Questions settled by a decision or by the code

Each of these was a decision for the maintainers in Part 1. A decision
record or the code of raw-files has answered it; each names what did.

- **What raw-files does with SRF, ARQ and the A100's raw data**
  ([raw-data.md](raw-data.md)). It refuses the first two with a typed
  unsupported error, and still reads their previews and metadata
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)):
  - SRF until a file confirms its layout;
  - ARQ until there is a kind of image for four samples a pixel.

  It decodes the A100's. File 2346 shows its pattern, and which of the columns
  it stores are the image.
- **The form of the M and S sizes** ([raw-data.md](raw-data.md#m-and-s-sizes-ycbcr-tiles)):
  a YCbCr image of three planes as stored, with no RGB conversion
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
- **cRAW where the readers disagree**
  ([raw-data.md](raw-data.md#disagreements-1)). The samples are the curve's
  values, with no dither and no division. A block whose two positions are
  equal, or whose maximum is below its minimum, leaves its 16 samples zero
  and counted as missing. A file whose width is no multiple of 32 is
  refused. No file has any of the three.
- **Corrupt raw data.** What can be decoded is decoded. A value out of
  range, such as a sum of ARW1's, takes the nearest value in range. The
  image counts such samples and the missing ones
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
- **The MakerNote cipher and the SR2 keystream**, and whether to
  decrypt at all. The code computes the inverse of the substitution from
  its rule, with no table, and reads the enciphered blocks in its default
  build. The keystream reduces to a rule too. The record states what was
  checked of patents and of the makers' terms, and is not legal advice
  ([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).
  The SR2SubIFD is read with the raw data, and the SRF chain waits.
- **The white level of a file that records two.** It is 0xC61D's, where
  uncompressed samples clip. Those of cRAW clip at the curve's step under
  it. 0x787F's 15360 is not given
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md),
  [raw-data.md](raw-data.md#white-level)).

- **Tables of autofocus points**, which turn the point number that the
  A-mount, NEX and early ILCE bodies record into a position
  ([makernote-and-metadata.md](makernote-and-metadata.md#96-focus-point)):
  no open source of them is known, and none is needed. The project
  measures each table on frames shot with the body, by the procedure of
  [the NEF notes](../nef/autofocus-points.md#1-the-procedure), and takes
  one from another project only by a decision made together with it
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
  with the file and the method, tagged **[F]**. The levels measured so far
  are in [measured-levels.md](../measured-levels.md). Until a crop is measured, a
  body that records none gives none
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
  Such a fact is never transcribed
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
- **Size and framing for metadata.** Which "image dimensions" to report:
  the stored size, the visible size from DefaultCrop, the in-camera
  framing from SonyCrop, or 0x7038's usable area. The decision to read
  the metadata from the standard tags settles the sizes
  ([ADR011](../../architecture-decisions/adr011-metadata-from-standard-tags.md)):
  the raw size is the stored size of the raw data, or 0x7038's in lossless
  tiles, whose padding is no raw data
  ([ADR026](../../architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
  The image size is the default crop (DefaultCropSize) when it lies inside
  the raw size, else the raw size. Neither Sony's aspect-ratio crop
  (SonyCrop), nor a per-body trim table, nor the Exif pixel dimensions gives
  the image size. The recommendation of
  [makernote-and-metadata.md](makernote-and-metadata.md#12-recommendation-for-raw-files)
  also offered SonyCrop as the in-camera framing; that framing is a value
  the file records, for full metadata, every metadata value a file records,
  to read ([the roadmap](../../ROADMAP.md)).
- **Test-data strategy.** The proposal was to download CC0 samples from
  raw.pixls.us in CI, pinned by SHA-256, and commit only small fixtures
  ([test-data.md](test-data.md)), with a minimal set of 25 files and the
  one ARQ (325 MiB) in an opt-in large tier; the server ignores range
  requests, so even a preview test fetches the whole file. The sample
  list ([tests/samples.tsv](../../../tests/samples.tsv)) does so with 38
  files of the Sony family and the ARQ in the large tier, and CI keeps
  the files in a cache that a workflow on `master` fills, so a pull
  request downloads nothing unless it changes the list
  ([CONTRIBUTING.md](../../../CONTRIBUTING.md)). The set is larger than
  the proposed minimal one, and a pull request that leaves the list alone
  downloads none of it.
- **One preview finder for NEF and ARW.** The NEF algorithm walks the
  whole IFD0 chain and rejects lossless SOF markers, and the ARW one
  adds a role filter that skips raw IFDs
  ([container-and-previews.md](container-and-previews.md),
  [../nef/container-and-previews.md](../nef/container-and-previews.md)).
  One finder serves NEF, ARW and JPEG files
  ([src/formats/preview_finder.rs](../../../src/formats/preview_finder.rs)),
  with the role filter on every format and the ARW rule in both
  divergences: a candidate without a SOF is dropped, where NEF step 6
  ranks it last, and a preview must start `FF D8 FF`, where NEF makes
  the third `FF` optional. ExifTool 13.55, run as a reader to compare
  with on the 35 NEF and NRW files of the sample list, finds 66 IFDs of
  the TIFF tree that declare a JPEG, and the role filter skips none of
  them.
- **How strict the SubIFD check should be.** The reader follows a SubIFD
  pointer only when its target parses as an IFD with every entry of a
  known type and inside the file, the rule of
  [container-and-previews.md](container-and-previews.md) §7.1 step 2 that
  rejects the A100's raw-data pointer, and the reader's walk applies that
  rule ([src/containers/tiff/walk.rs](../../../src/containers/tiff/walk.rs)).
  The same rule drops a real SubIFD with one entry of a vendor-private
  type, or one whose out-of-line value lies past the end of a truncated
  file, even when its preview is still readable; chain IFDs and the Exif
  IFD are kept with such entries. A looser rule (reject only when few or
  no entries can be read) would also reject the A100's pointer, whose
  entry types are garbage. A sample or corpus check that shows the strict
  rule losing a preview would reopen the question.
