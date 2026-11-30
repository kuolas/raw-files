# Fuzz seeds

The files a fuzz target starts from. A fuzzer finds a valid file header only
by luck, and from an empty corpus it never builds a big-endian TIFF one, so
each target is given a few valid files to mutate. The seeds are committed;
the corpus the fuzzer writes is not. Where this page says *my own*, it is
me, Alvaro Kuolas, who maintains raw-files, as
[`tests/fixtures/README.md`](../../tests/fixtures/README.md) says.

- `tiff_walk/` seeds the `tiff_walk` target with the test fixtures of the
  TIFF reader, three layouts in both byte orders.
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
  orders. Beside them are the four real JPEGs committed in
  [`tests/fixtures/`](../../tests/fixtures/README.md), copied as they
  are: my own Z 9's three, and frame 4 of the session on which my own
  D600's autofocus points were measured, named
  `nikon-d600-frame-04.jpg`. `photoshop-split.jpg` holds a list of
  Photoshop's image resources split over two APP13 segments, the cut
  inside its IIM block, with the Exif segment between them.
- `open/` seeds the `open` target with the integration tests' fixtures of
  the RAW formats, built in code by
  [`tests/support/nef.rs`](../../tests/support/nef.rs) and
  [`tests/support/arw.rs`](../../tests/support/arw.rs): the NEF layouts
  of four Nikon bodies, the D1H's again with the short-header MakerNote
  of the earliest Coolpix bodies, and files of each generation of Sony's
  family, in both byte orders. Beside them are five real files committed in
  [`tests/fixtures/`](../../tests/fixtures/README.md), copied as they
  are: my own Z 9's two NEF files, and frames 4, 42 and 49 of the D600
  session, named `nikon-d600-frame-04.nef` and so on. The target also
  takes the `tiff_walk/` and `jpeg_segments/` seeds as further corpus
  directories, since a plain TIFF file and a JPEG file are also
  something it must open.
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
- `photoshop/` seeds the `photoshop` target with lists of Photoshop's
  image resources built by the same file: a block among other
  resources, one with a name of odd length, and two blocks one after
  the other, as joined segments hold them.

The files are generated from the fixtures in
`src/container/tiff/robustness.rs`, the stubs in
`src/container/jpeg/mod.rs` and the integration tests' fixtures, built in
code or committed in `tests/fixtures/`, through `tests/fuzz_seeds.rs`,
never edited by hand, and a test for each folder
(`the_fuzz_seeds_match_the_fixtures`, `the_jpeg_fuzz_seeds_match_the_stubs`,
`the_jpeg_segments_fuzz_seeds_match_the_fixtures`,
`the_open_fuzz_seeds_match_the_fixtures`,
`the_xmp_fuzz_seeds_match_the_packets` and
`the_iim_and_photoshop_fuzz_seeds_match_the_blocks`) fails when a file is missing or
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
