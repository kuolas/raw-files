# Fuzz seeds

The files a fuzz target starts from. A fuzzer finds a valid file header only
by luck, and from an empty corpus it never builds a big-endian TIFF one, so
each target is given a few valid files to mutate. One needs none:
`raw_image_values` reads its input as plain numbers. The seeds are committed;
the corpus the fuzzer writes is not. Where this page says *my own*, it is
me, Alvaro Kuolas, who maintains raw-files, as
[`tests/fixtures/README.md`](../../tests/fixtures/README.md) says.

- `tiff_walk/` seeds the `tiff_walk` target with the test fixtures of the
  TIFF reader, three layouts in both byte orders and in both forms of TIFF,
  the 32-bit one and the 64-bit one. Beside them are the two small CR2 files of
  `open/`, whose directories form a longer chain.
- `jpeg_probe/` seeds the `jpeg_probe` target with stub JPEG streams: a
  baseline, a progressive and a lossless frame header, application segments
  before the frame header, and a frame header straight after SOI, as in a
  Sony raw tile; and one input that is not a stream but two bytes choosing
  a range inside the input, then a stream, since the target also probes the
  range those bytes name.
- `jpeg_segments/` seeds the `jpeg_segments` target with the JPEG files of
  the JPEG reader's integration tests, built in code by
  [`tests/support/jpeg_files.rs`](../../tests/support/jpeg_files.rs):
  plain and Exif layouts, a camera's layout, and Nikon and Sony cameras'
  JPEGs whose Exif segment holds a MakerNote, all but the RX100 IV's and
  the ILCE-6000's. Each file with an Exif segment comes in both byte
  orders. Beside them:
  - `canon.jpg`, whose Exif segment holds the Canon MakerNote of an early DSLR.
    [`tests/support/canon_files.rs`](../../tests/support/canon_files.rs) builds it,
    in the one byte order that Canon writes.
  - `photoshop-split.jpg`, in one byte order. It holds a list of
    Photoshop's image resources split over two APP13 segments, the cut
    inside its IIM block, with an Exif segment between them.
    `tests/fuzz_seeds.rs` builds it from a list of
    [`tests/support/iim_blocks.rs`](../../tests/support/iim_blocks.rs).
  - The five real JPEGs committed in
    [`tests/fixtures/`](../../tests/fixtures/README.md), copied as they
    are. Four are my own Z 9's: `nikon-z9-fx.jpg`, `nikon-z9-dx.jpg`,
    `nikon-z9-16x9.jpg` and `nikon-z9-pinpoint.jpg`. The fifth is
    `nikon-d600-frame-04.jpg`, frame 4 of the session on which my own
    D600's autofocus points were measured.
- `boxes/` seeds the `boxes` target with small CR3 files built in code by
  [`tests/support/cr3.rs`](../../tests/support/cr3.rs): one with JPEG pictures,
  one with HEVC, and one whose boxes have the sizes that the others lack. The
  picture data runs to the end of that file, and a box goes past its parent. Each
  has timed metadata, with a record of every type that all measured files have.
  `makernote.cr3` is the first with the Canon MakerNote of a body with an RF lens.
- `open/` seeds the `open` target with the integration tests' fixtures of
  the RAW formats, built in code by
  [`tests/support/nef.rs`](../../tests/support/nef.rs) and
  [`tests/support/arw.rs`](../../tests/support/arw.rs): the NEF layouts
  of four Nikon bodies, the D1H's again with the short-header MakerNote
  of the earliest Coolpix bodies, and files of each generation of Sony's
  family, in both byte orders. The D300's hold their thumbnail's whole
  57,600 bytes of pixels, as the sample they copy does, so that the
  target reaches a NEF's preview of pixels: 58,718 bytes each, where the
  other layouts stand a few bytes in for each image.
  - `canon-merged.dng` and `canon-converted.dng` are the small DNG file with a Canon
    MakerNote, under Exif's tag and in the private data.
  - `canon.cr2` and `canon-large-thumbnail.cr2` are small CR2 files built by
    [`tests/support/cr2.rs`](../../tests/support/cr2.rs). The second has another JPEG
    behind its JPEG picture, listed in an MPF index. Their raw data is a sound stream
    of lossless JPEG, whose header opening the file reads.
  - `nikon-z9-menu-block-le.nef` and `nikon-z9-menu-block-be.nef` are
    small NEF files built there too. Each holds a Z 9 menu block that
    passes its checks, in a ShotInfo encrypted with the key of a made-up
    serial number. Each also holds the plain record 0x004E, with a
    setting the block lacks. They let the target reach the step that
    takes a file's menu settings from the block, or else from 0x004E. The real files below
    have their serial numbers taken out, so they give no key, and no
    block is read from them.
  - `tiff-picture-nikon.tif` is a TIFF picture built by
    [`tests/support/nikon_tiff.rs`](../../tests/support/nikon_tiff.rs):
    the Exif standard's sample uncompressed file, big-endian as the
    sample is, so in one byte order only, with a Nikon MakerNote that
    holds a small JPEG. Its picture is 16 by 10 pixels, so that the
    seed stays small. It lets the target reach the TIFF reader, and the
    Nikon MakerNote reader through it.

  - `dng-le.dng` and `dng-be.dng` are a small DNG built by
    [`tests/support/dng.rs`](../../tests/support/dng.rs), with previews as
    pixels and as JPEG beside its raw data and an enhanced image. The raw
    data is a stream of lossless JPEG, whose header opening the file reads.
    `dng-64-bit-le.dng` and `dng-64-bit-be.dng` are the same in the 64-bit form
    of TIFF.

  Beside them are six real files committed in
  [`tests/fixtures/`](../../tests/fixtures/README.md), copied as they
  are:
  - my own Z 9's three NEF files, `nikon-z9-dx.nef`, `nikon-z9-1x1.nef`
    and `nikon-z9-pinpoint.nef`;
  - frames 4, 42 and 49 of the D600 session, `nikon-d600-frame-04.nef`,
    `nikon-d600-frame-42.nef` and `nikon-d600-frame-49.nef`.

  The target also takes the `tiff_walk/`, `jpeg_segments/` and `boxes/` seeds
  as further corpus directories, since a plain TIFF file, a JPEG file and a CR3
  file are also something it must open.
- `xmp/` seeds the `xmp` target with the XMP packets built in code by
  [`tests/support/xmp_packets.rs`](../../tests/support/xmp_packets.rs).
  Five hold one of each form a value takes, simple, structures, arrays
  and qualifiers, and the XML features the reader reads. Three are in
  the shapes measured files show, with values written by hand. They are
  a Nikon Z 9's packet, a darktable sidecar, and a Lightroom packet from
  a JPEG file.
- `iim/` seeds the `iim` target with the IIM blocks built in code by
  [`tests/support/iim_blocks.rs`](../../tests/support/iim_blocks.rs): one
  in the shape editors write, with the datasets measured blocks hold
  most, one of every dataset IPTC Core reads, and one that declares no
  character set, with a Latin-1 byte and NUL padding. The values are
  written by hand.
- `decipher/` seeds the `decipher` target with records built in code
  by the unit tests of
  [`src/formats/makernote/nikon/cipher.rs`](../../src/formats/makernote/nikon/cipher.rs),
  each with a made-up serial number: the clues and encrypted records of
  a Nikon file whose key the tables give, one whose key only its own
  values give, a Nikon 1's, and one whose tables and values give two
  keys, in the fields the target splits its input into; and a Sony
  record enciphered whole.
- `menu_settings/` seeds the `menu_settings` target with records of
  Nikon's plain record 0x004E built in code by the unit tests of
  [`src/formats/makernote/nikon/menu_settings.rs`](../../src/formats/makernote/nikon/menu_settings.rs),
  each after the byte that picks the body and the byte order: a D6's,
  little-endian, a Z 7II's, big-endian, with a setting recorded twice,
  and one of a body the pages of menu settings do not name. The values
  are chosen in the test's code.
- `menu_block/` seeds the `menu_block` target with decrypted menu
  blocks built in code by the unit tests of
  [`src/formats/makernote/nikon/menu_block.rs`](../../src/formats/makernote/nikon/menu_block.rs),
  each after the byte that picks the layout and the plain values, and
  the seven bytes that give them: a block of each of the four layouts
  whose copies agree with the plain values. The values are chosen in the
  test's code.
- `canon_makernote/` seeds the `canon_makernote` target with the three Canon
  MakerNotes that
  [`tests/support/canon.rs`](../../tests/support/canon.rs) builds in code: that of a
  body with an RF lens, that of an early DSLR and that of a compact. Three more are the
  compact's with a record that develops the raw data of a CR2: a ColorData stored as
  SHORTs, one stored as bytes, and the WBInfo of a PowerShot G9. Each is without the
  TIFF header before it. The names and the serial number are made up.
- `photoshop/` seeds the `photoshop` target with lists of Photoshop's
  image resources built in code by
  [`tests/support/iim_blocks.rs`](../../tests/support/iim_blocks.rs),
  two in all: a block among other resources, one of which has a name
  of odd length, and two blocks one after the other, as joined segments
  hold them.

- `raw_image/` seeds the `raw_image` target with tiny raw files built in
  code by
  [`tests/support/built_raw.rs`](../../tests/support/built_raw.rs):
  - five of 14-bit samples in 16-bit words: a Nikon file in each byte order,
    one whose last two words are out of range, a Sony file, and one with
    the big-endian words of an SR2;
  - seven of packed samples, one for each form that a DSLR, a Z body or the
    Coolpix P340 writes: six of Nikon's, one of them in three strips, and one of
    Sony's. The packer of
    [`tests/support/packed.rs`](../../tests/support/packed.rs) writes them;
  - six of the other layouts of Nikon's compact cameras: 32-bit words with a
    record of the levels, and with a tail after the last row; 16-bit words with
    the sample in the upper bits, and in the lower ones with one out of range;
    and two fields, once with four colors;
  - three of Nikon's compressed data: a lossless one, a lossy one with a
    split row, and the same cut short. The encoder of
    [`tests/support/nikon_codes.rs`](../../tests/support/nikon_codes.rs)
    writes them;
  - one of Nikon's High Efficiency data, which the writer of
    [`tests/support/high_efficiency.rs`](../../tests/support/high_efficiency.rs)
    makes;
  - two of Sony's lossy compressed data: one with a block of each step, and
    the same with a block that contradicts itself and one whose codes lie
    past the curve. The encoder of
    [`tests/support/sony_blocks.rs`](../../tests/support/sony_blocks.rs)
    writes them;
  - two of Sony's lossless tiles: a picture of two tiles, and the same with a
    sample above 14 bits and a tile cut short. The writer of
    [`tests/support/lossless_jpeg.rs`](../../tests/support/lossless_jpeg.rs)
    makes them;
  - three of YCbCr: a medium raw of Sony's of two tiles, a small one with a
    sample above 15 bits and a tile cut short, and a small raw of Nikon's. The
    same writer makes the tiles;
  - two of the raw data of Sony's first ARW files, whole and damaged;
  - six CR2 files, built by [`tests/support/cr2.rs`](../../tests/support/cr2.rs), of a
    mosaic in slices: without a list of them, and with one, two and three. One more has a
    second raw frame, and the record of the levels and the gains of both. The last has a
    sample out of range, and its stream is cut short;
  - seven DNG files, built by
    [`tests/support/raw_dng.rs`](../../tests/support/raw_dng.rs), of a mosaic as
    lossless JPEG: in tiles, the same damaged, in strips, in strips with restart
    markers, in tiles whose streams have rows of two of theirs with a table, one
    of DNG 1.0, and one with every tag that the reader of the levels and the gains
    reads;
  - five more of an uncompressed mosaic, from the same place: in 16-bit words, in
    strips; packed in 12 and in 11 bits, in tiles; in 8 bits with a table; and in
    one strip that states too few bytes;
  - one of the same kind with the three opcode lists: one cut short, one whole
    and one empty;
  - five of linear raw, from the same place: of three samples a pixel, as lossless
    JPEG in tiles, in a strip with restart markers and in strips of which one is
    damaged, and uncompressed with levels of its own for each sample; and of one
    sample a pixel;
  - two that store their samples in another order than rows, from the same place: a
    mosaic in interleaved fields and blocks, and linear raw in interleaved fields
    with a plane for each color;
  - one in the 64-bit form of TIFF, from the same place: the first of the
    mosaics as lossless JPEG;
  - three of 14-bit words with what develops them, so that the readers of
    the levels and the gains are reached: a Nikon file with a black level
    and an encrypted ColorBalance, one with WB_RBLevels, and a Sony file
    with its encrypted directory and a white level.

- `lossless_jpeg/` seeds the `lossless_jpeg` target with streams that the writer
  of [`tests/support/lossless_jpeg.rs`](../../tests/support/lossless_jpeg.rs)
  makes, each after the byte that picks the kind: one for each predictor, of one
  to four components, one with restart markers, one with bits left out, one as
  DNG 1.0 has it and one cut short.
- `high_efficiency/` seeds the `high_efficiency` target with streams that the writer
  of [`tests/support/high_efficiency.rs`](../../tests/support/high_efficiency.rs)
  makes, each without its header and after the two bytes that pick the size:
  - one of two slices and a wide one, coded as the cameras code them;
  - one of every other way of coding, and one of many quantizations;
  - two with a precinct that cannot be decoded, the second with a wrong length too.
- `opcode_list/` seeds the `opcode_list` target with four lists: one of two
  opcodes, the same cut inside the second, one of none, and one with an opcode of
  each kind whose parameters raw-files reads.

The files are generated from the fixtures in
`src/containers/tiff/tests.rs`, the stubs in
`src/containers/jpeg/tests.rs` and the integration tests' fixtures, built in
code or committed in `tests/fixtures/`, through `tests/fuzz_seeds.rs`,
the records built by the unit tests of the Nikon cipher and of the
readers of menu settings, and the MakerNotes of `tests/support/canon.rs`, never edited by hand, and a test for each folder
(`the_fuzz_seeds_match_the_fixtures`, `the_jpeg_fuzz_seeds_match_the_stubs`,
`the_jpeg_segments_fuzz_seeds_match_the_fixtures`,
`the_boxes_fuzz_seeds_match_the_builder`,
`the_open_fuzz_seeds_match_the_fixtures`,
`the_raw_image_fuzz_seeds_match_the_files`,
`the_lossless_jpeg_fuzz_seeds_match_the_streams`,
`the_high_efficiency_fuzz_seeds_match_the_streams`,
`the_opcode_list_fuzz_seeds_match_the_lists`,
`the_xmp_fuzz_seeds_match_the_packets`,
`the_iim_and_photoshop_fuzz_seeds_match_the_blocks`,
`the_decipher_fuzz_seeds_match_the_records`,
`the_menu_settings_fuzz_seeds_match_the_records`,
`the_menu_block_fuzz_seeds_match_the_blocks` and
`the_canon_makernote_fuzz_seeds_match_the_notes`) fails when a file is missing or
differs from what it is generated from. `.gitattributes` keeps Git from
changing their line ends on checkout, as it does to text files on
Windows.
After changing a fixture, a stub or a packet, regenerate them all from the
repository root:

```sh
cargo test write_fuzz_seeds -- --ignored
```

The fuzzer saves what it finds to `fuzz/corpus/`, which git ignores; see
[docs/TESTING.md](../../docs/TESTING.md#fuzzing) for how to run it.
