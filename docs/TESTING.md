# Testing

This page says how to run the tests that need more than `cargo test`.
They are the sample files, the ignored tests, the local corpus test,
the check for breaking changes and fuzzing. The page also says what CI
runs.
[CONTRIBUTING.md](../CONTRIBUTING.md#code-style-and-checks) has the seven
commands to run before a pull request, and the rules a change follows.

## The sample files

Some tests read real camera files, the sample files, which are too
large to commit. [The sample files page](formats/sample-files.md) says
what they are for and how a sample comes in. They are listed in
[`tests/samples.tsv`](../tests/samples.tsv): RAW files from
raw.pixls.us and camera JPEGs from Wikimedia Commons, as its source
column says. Some RAW files have a mirror on RawDB.

`scripts/fetch-samples.sh` downloads the pinned set, about 3 GB, and
checks each file's SHA-256. It saves them into `raw-samples/` at the
repository's root, a folder that git ignores and that `cargo clean`
leaves alone. `cargo test` then runs those tests too. When the files are
absent, those tests print a note and pass, so the suite runs offline.

The script tries a download four times. When a site cannot be reached, it
takes that site's files from their mirrors. It goes on without the files that
have none, or whose mirror fails too, and ends with exit code 3. RawDB gave
one address about 20 files in ten minutes on 30 December 2026. To get more
than that, run the script again later: it keeps the files it has.

Seven of the committed fixtures have rows of the same kinds, in tables of
their own, which are checked either way.
`scripts/fetch-samples.sh nef` (or `arw`, `jpeg`, `dng`, `cr3` or `cr2`) fetches the
files of one format only.

Three environment variables change what the script and the tests do:

| Variable | What it does |
|---|---|
| `RAW_FILES_SAMPLES` | Names the directory the files are saved into and read from, in place of `raw-samples/`. |
| `RAW_FILES_LARGE` | Set to `1`, the script also fetches the large tier: one file, the 325 MiB ARQ. |
| `RAW_FILES_REQUIRE_SAMPLES` | Set to `1`, a missing sample file fails its test instead of skipping. A file of the large tier fails only when `RAW_FILES_LARGE=1` is set too. |

## The ignored tests

These tests are ignored by default: `cargo test` reports them as ignored
and runs none of them.

| Test | What it does | How to run it |
|---|---|---|
| `every_file_of_the_local_corpus_opens_and_gives_a_whole_jpeg`, in `tests/local_corpus/main.rs` | Runs the reader over a folder of your own camera files | As [the local corpus test](#the-local-corpus-test) says |
| `write_fuzz_seeds`, in `src/containers/tiff/tests.rs` | Writes the seeds of the `tiff_walk` fuzz target again | `cargo test write_fuzz_seeds -- --ignored` |
| `write_fuzz_seeds`, in `src/containers/jpeg/tests.rs` | Writes the seeds of the `jpeg_probe` fuzz target again | The same command |
| `write_fuzz_seeds`, in `tests/fuzz_seeds.rs` | Writes the seeds of the `open`, `jpeg_segments`, `boxes`, `raw_image`, `lossless_jpeg`, `high_efficiency`, `opcode_list`, `xmp`, `iim` and `photoshop` fuzz targets again | The same command |
| `write_fuzz_seeds`, in `src/formats/makernote/nikon/cipher/tests.rs` | Writes the seeds of the `decipher` fuzz target again | The same command |
| `write_fuzz_seeds`, in `src/formats/makernote/nikon/menu_settings/tests.rs` | Writes the seeds of the `menu_settings` fuzz target again | The same command |
| `write_fuzz_seeds`, in `src/formats/makernote/nikon/menu_block/tests.rs` | Writes the seeds of the `menu_block` fuzz target again | The same command |
| `write_fuzz_seeds`, in `src/formats/makernote/canon/tests.rs` | Writes the seeds of the `canon_makernote` fuzz target again | The same command |

The seed writers run after a fixture, a stub, a packet or a record
changes; the command, from the repository root, runs them all.
[`fuzz/seeds/README.md`](../fuzz/seeds/README.md) says what the seeds
are.

## The local corpus test

One test runs the reader over a folder of your own camera files, RAW,
JPEG and TIFF. It shows whether raw-files copes with cameras and settings
that the tests' own files do not cover. It only reads the folder.

The test is ignored by default. Run it in release mode, because it
reads every file:

```sh
RAW_FILES_LOCAL_CORPUS=/path/to/photos cargo test --release --test local_corpus -- --ignored --nocapture
```

It reads the folder and its subfolders, and follows no symbolic link.
Without `RAW_FILES_LOCAL_CORPUS` it checks nothing and passes. To see
what it prints before you point it at your own photos, run it on
`tests/fixtures`.

### What it prints

The test prints totals: first over the folder, then one section for
each format the folder holds. A total is tied to no file. The output
never holds:

- a path or a file name;
- a text as a file records it: a make, a model, a software or a lens's
  name;
- any of the texts on who made a picture, or the camera's owner, since
  they name people, nor any XMP text or IIM dataset, an IPTC Core value
  among them: an XMP value is counted by its name alone, a rating by its
  variant, and an IIM dataset by its record and number;
- a serial number, a capture time, an exposure, or a lens's range or
  identifier;
- a coordinate, an altitude, a GPS time or a map datum, since they name
  places;
- where a focus point lies, how large its area is, or its number;
- an entry's value, or its tag, but where a directory is named by one,
  such as `MakerNote 0x0011`, and the tags of the MakerNote records a
  maker hides, counted by the second read: those deciphered by tag, and
  those it cannot decipher by tag and the four digits of their version,
  such as `0x0097 0800`, which name a layout and no camera. Those whose
  second read fails otherwise are counted by tag and kind of error.

So the whole output can go into an issue. It does show, as totals,
which makers' cameras the folder holds, the sizes of their pictures and
the settings they were shot with. Each of these is one file's value:

- the lowest and the highest color temperature;
- the number of datasets in the largest IIM block;
- the lowest and the highest ambient and camera temperature;
- the lowest and the highest battery level;
- the most bytes that opening a file read, and the largest share of a
  file that opening it and its largest preview read.

In a section of one file, every total is that file's own.

Each format's section counts what reading the raw data gave, one outcome
a file:

| Line | What it counts |
|---|---|
| `files with no raw data` | JPEG files and TIFF pictures |
| `raw data decoded` | Images that report no damage. Each kind says how the file says the data is stored, its depth, and the pattern and depth it decoded to |
| `raw data decoded with damage` | Images that report damage, by the same |
| `raw data not decoded` | Files whose layout this version does not decode, by the error's text, which names the layout. |
| `raw data not read, by kind of error` | Files whose raw data contradicts the file, or that crossed a limit |

None of these fails the test.

### When it fails

The test stops at once when the folder cannot be read. Otherwise it
prints every total first, then fails when:

- something inside the folder cannot be listed;
- the folder holds no file of a format raw-files reads;
- a file does not open, has no preview, or cannot read its largest
  preview or any of its previews of pixels, all of which are read. Six
  cases are counted, not failed:
  - a file named `.tif`, `.tiff` or `.cr2` that raw-files refuses as a file of
    an unknown format, which is no TIFF picture and no CR2: a raw file of
    another maker, an editor's export of a shape no camera writes, such as
    a palette, or a `.cr2` with no TIFF header;
  - a file that opens as TIFF whose picture is not among its previews:
    a picture whose pixels are not three 8-bit RGB samples, compressed
    other than as one JPEG stream, in tiles, in planes of one sample
    each, or in strips that do not follow one another, is no preview;
  - a preview longer than the default cap on preview bytes, which
    reading it under the default limits refuses: a TIFF picture's
    pixels, or a JPEG file, which is its own largest preview;
  - a file named `.tif` or `.tiff` that opens as a raw format and has no
    preview, as an editor's bilevel export under a Nikon or a Sony
    Make does, which raw-files takes for a raw file, when it holds no
    thumbnail of 8-bit pixels: one that does gives that thumbnail as its
    preview;
  - a DNG with no preview;
  - a CR3 with no preview, as one whose pictures are HEVC;
- a file's largest preview is not a whole JPEG, or one of its previews
  of pixels is not exactly its width times its height times 3 bytes, or 6
  for a CR2's sensor values of 16 bits. Other data after a DNG's JPEG is
  counted, not failed;
- a box of a CR3 cannot be read. One longer than the default cap on a box is
  counted, not failed, as its `mdat` is;
- a value of a file's entries cannot be read. One longer than the default
  cap on a value is counted, not failed;
- a raw image is not of the raw size the metadata gives, or its crop not
  of the image size;
- the metadata or the focus point of a file breaks one of the checks;
- a camera's shutter count or mechanical shutter's count, over at
  least 21 files, falls in capture order on more than one step in 100.
  The order is by the time the camera's clock showed, so a camera
  whose clock was set back during its files may fail it, and so may two
  bodies of one model that record no serial number, as most Sony
  bodies, since they count as one camera;
- a camera's place in a burst or shots since power-up, judged the same
  way, falls to a number other than 1 between two files less than
  1.5 s apart on more than one step in 100. A fall to 1 starts a new
  burst, or the camera was switched on again. A fall between files
  further apart is not judged, since a folder may hold some frames of a
  burst and not its first;
- a file gives the camera's pitch or yaw but no roll;
- among at least 20 files of one body turned to portrait by their
  orientation, the roll of more than one in 100 says another turn.

A failure says which check failed, and never names a file. The module
docs of [`tests/local_corpus/main.rs`](../tests/local_corpus/main.rs) say what
each check holds a file to, and what the test counts.

If it fails on your files, please open an issue with the output and the
camera's model.

## The check for breaking changes

CI compares the crate's public API with the newest version on
crates.io, with `cargo-semver-checks`. So a change that would break
callers of the last release is caught before it is merged. It catches
many breaking changes, such as a removed or renamed item, but not all.
A changed type or behavior is still for review to find. Adding to the
API needs no new version to pass.
[CONTRIBUTING.md](../CONTRIBUTING.md#code-style-and-checks) says when a
breaking change may be made.

To run it yourself, install it once, then run it in the repository
root:

```sh
cargo install cargo-semver-checks --locked
cargo semver-checks
```

The first run downloads the published version from crates.io. The
check is not one of the seven commands, because it needs that install
and the network.

## Fuzzing

The readers take files from anyone, so they must answer any input with
a result: never a panic, and never unbounded memory. Fuzzing tests that
on inputs nobody would write by hand.

The fuzz targets live in [`fuzz/`](../fuzz/), a separate crate that is
not part of the published package. They need nightly Rust and
[cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz):

```sh
rustup toolchain install nightly
cargo install cargo-fuzz
```

There are seventeen targets:

| Target | What it reads | Its seeds |
|---|---|---|
| `tiff_walk` | The input as a TIFF file: the header, the walk, and every value of every IFD found | `fuzz/seeds/tiff_walk` |
| `jpeg_probe` | The search for a JPEG preview's frame header | `fuzz/seeds/jpeg_probe` |
| `jpeg_segments` | The input as a JPEG file: the walk over its segments, the TIFF structure of its Exif segment with every value in it, the index of its MPF segment, and its segments of Photoshop's image resources joined and walked | `fuzz/seeds/jpeg_segments` |
| `boxes` | The input as a CR3 file: the walk over its boxes, with the list checked against what the docs of `FileBox` promise | `fuzz/seeds/boxes` |
| `open` | The input opened as a caller would: its metadata, its focus points and layout placed on a preview, every preview, every entry of its directories with its value, deciphered where its maker hides it, every box, and its raw data | `fuzz/seeds/open`, `fuzz/seeds/tiff_walk`, `fuzz/seeds/jpeg_segments` and `fuzz/seeds/boxes` |
| `xmp` | The input as an XMP packet: the XML reader, the RDF walk, and every value at every depth through each getter | `fuzz/seeds/xmp` |
| `iim` | The input as an IIM block: the dataset reader, every dataset looked up, and every IPTC Core value | `fuzz/seeds/iim` |
| `photoshop` | The input as a list of Photoshop's image resources: the walk that finds the IIM block, then the block read as `iim` reads one | `fuzz/seeds/photoshop` |
| `decipher` | The input deciphered whole by Sony's cipher, then split into a Nikon file's clues and records: the key searched for, and each record decrypted with it | `fuzz/seeds/decipher` |
| `menu_settings` | The input as Nikon's plain record of menu settings, 0x004E: a first byte that picks the body and the byte order, then the head and the records, each setting named for that body | `fuzz/seeds/menu_settings` |
| `menu_block` | The input as a Z body's decrypted menu block: a first byte that picks the layout and which plain values the file records, seven bytes of plain values, then the block, checked and read | `fuzz/seeds/menu_block` |
| `canon_makernote` | The input as the directory of a Canon MakerNote with its values, as a CR3 holds them after a header: its records checked and read, and the metadata asked for everything it gives | `fuzz/seeds/canon_makernote` |
| `raw_image` | The raw data of the input, opened as a camera file under a lower cap on a raw image: the layout, the pattern and every sample, with the image checked against what its docs promise, and balanced | `fuzz/seeds/raw_image` |
| `lossless_jpeg` | The input as a lossless JPEG, after a first byte that picks which kind: its headers, then every row of its samples, with the rows and their places in the file checked against what the decoder's docs promise | `fuzz/seeds/lossless_jpeg` |
| `high_efficiency` | The input as the slices of a High Efficiency stream, after two bytes that pick the size: every sample, with what is missing and the place of the damage checked against what the decoder's docs promise | `fuzz/seeds/high_efficiency` |
| `opcode_list` | The input as an opcode list of a DNG: the count and each opcode, written again and checked against the bytes they were read from; and the parameters of each, checked against what their docs say | `fuzz/seeds/opcode_list` |
| `raw_image_values` | No file: the input as the numbers a program builds a raw image from, each value that is accepted read back, and checked against the main rules of its docs, and a mosaic balanced | none, since any bytes build values |

The seeds are a few valid files, committed in
[`fuzz/seeds/`](../fuzz/seeds/README.md), which says what each folder
holds. Without them the fuzzer never builds a big-endian header, and
half of the reader goes unfuzzed. The `open` target takes four
folders, since a plain TIFF file, a JPEG file and a CR3 file are also something
it must open.

To fuzz the TIFF reader for a minute, from the repository root:

```sh
mkdir -p fuzz/corpus/tiff_walk
cargo +nightly fuzz run tiff_walk fuzz/corpus/tiff_walk fuzz/seeds/tiff_walk -- -max_total_time=60 -timeout=25 -malloc_limit_mb=256
```

The first directory is where the fuzzer saves what it finds. It is not
committed, and libFuzzer refuses to start when it does not exist, hence
the `mkdir`. The directories after it hold the seeds it starts from.
The targets `jpeg_probe`, `boxes`, `xmp`, `iim` and `photoshop` run the same
way, each with its name in place of `tiff_walk` throughout. So do
`decipher`, `menu_settings`, `menu_block`, `canon_makernote`, `raw_image`, `lossless_jpeg`, `high_efficiency` and `opcode_list`. `raw_image_values`
runs the same way without the last directory, since it has no seeds. The other two:

```sh
mkdir -p fuzz/corpus/jpeg_segments
cargo +nightly fuzz run jpeg_segments fuzz/corpus/jpeg_segments fuzz/seeds/jpeg_segments -- -max_total_time=60 -timeout=25 -malloc_limit_mb=256
```

```sh
mkdir -p fuzz/corpus/open
cargo +nightly fuzz run open fuzz/corpus/open fuzz/seeds/open fuzz/seeds/tiff_walk fuzz/seeds/jpeg_segments fuzz/seeds/boxes -- -max_total_time=60 -timeout=25 -malloc_limit_mb=256
```

The allocation limit makes a runaway allocation a finding: the run
stops on any one allocation over 256 MiB. The run also stops once the
whole process passes 2 GiB, libFuzzer's own limit. A lower limit trips
on the sanitizer's own bookkeeping, not on the reader. The timeout makes
a hang a finding too. By default, libFuzzer waits 1200 seconds for one
input, longer than the CI job lasts. A parse takes milliseconds, so 25
seconds is a hang.

An input that fails is saved in `fuzz/artifacts/`, and a hang as a
`timeout-*` file there. A fix for it comes with a regression test that
reads that input, as for any other bug.

## What CI runs

CI runs three workflows, in
[`.github/workflows/`](../.github/workflows/). On every pull request,
`ci.yml` runs four jobs:

- **commits and hooks**: every commit message against the `commit-msg`
  hook, no merge commits in the pull request, `scripts/test-hooks.sh`,
  `shellcheck` over the scripts and the hooks, and every hook and
  script committed executable.
- **cargo**, on Linux and Windows: the seven commands of
  [CONTRIBUTING.md](../CONTRIBUTING.md#code-style-and-checks), in the
  same order. On Linux, it fetches the sample files before the tests,
  but not the large tier. There it runs the tests with
  `RAW_FILES_REQUIRE_SAMPLES=1`: a wrong path or a misplaced cache
  cannot pass the sample tests without reading a file. When a site
  cannot be reached, the job warns and goes on with the files it has. The
  switch is then off, so the tests of the missing files skip. On
  Windows the sample tests skip.

  On Linux, the job then runs clippy, the tests and the three forms of
  `cargo doc` once more with `--features jpeg-xs`. Without that Cargo feature,
  nothing compiles the decoder of High Efficiency raw data or its tests.

  No other build compiles the fuzz code, so on Linux the
  job also checks that both parts of it compile, on stable Rust:
  - the library's entry points, with
    `RUSTFLAGS="--cfg fuzzing" cargo clippy --workspace --all-targets -- -D warnings`;
  - the fuzz crate, with
    `RUSTFLAGS="--cfg fuzzing" cargo check --manifest-path fuzz/Cargo.toml`.

  Last, on Linux, the job runs `scripts/check-package.sh`. The script
  runs the unit tests and doctests from the packaged crate, the files
  that crates.io publishes. They fail there when the package leaves out
  a file they need.

  No job runs on macOS. The same commands are run there by hand before
  each release
  ([CONTRIBUTING.md](../CONTRIBUTING.md#preparing-a-release-maintainers)).
- **cargo (msrv)**: builds and tests the crate with Rust 1.95, the
  oldest version it supports, and builds it with the Cargo feature `jpeg-xs`.
- **cargo (semver)**: [the check for breaking
  changes](#the-check-for-breaking-changes).

`samples.yml` keeps the sample files in a cache that every pull
request can restore. So a pull request downloads nothing unless it
changes the list. A second job reads the large tier, which no pull
request fetches. Once a week and on request, it runs the tests with
`RAW_FILES_LARGE=1` and `RAW_FILES_REQUIRE_SAMPLES=1`, so every sample
must be present and is read. It keeps the files in a cache of their
own, which its weekly run keeps from expiring. Both jobs go on when a site
cannot be reached, as `ci.yml` does. Neither is a required check.

`fuzz.yml` runs every fuzz target for ten minutes, twice a
week and on request, started by hand from the Actions tab. It runs the
commands above, with `-max_total_time=600`. It keeps the corpus each
run found in the Actions cache for the next run. It uploads any failing
input as a run artifact for thirty days. It is not a required
check, so a finding there is a bug to fix, not a blocked pull request.

Every action the workflows use is pinned to a commit, with its release
tag in a comment beside it. A tag can be moved to other code, and a
commit cannot. Once a month, Dependabot opens one pull request that
updates them all, as
[`.github/dependabot.yml`](../.github/dependabot.yml) sets up.
