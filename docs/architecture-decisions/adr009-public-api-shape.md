# ADR009: The shape of the public API

- Status: Accepted
- Date: 2026-10-11
- Revision: 22, 2027-01-01
- Issue: #119; the handle's name #107; reads through `&self` #89; the
  numbers to sort times by #103; a value's text form #148; the JPEG
  walk's cap #144; pixels as previews #302; changed defaults #308; the
  lists of strips read #312; a record's text and order, which values are
  records and how one grows #343; no `unstable` feature, and the setters of
  a decoded image #364; what a new format adds, and 64-bit
  counts and lengths #395; the boxes of a file #420; the lock a decode takes
  for each read #458; the Cargo feature `jpeg-xs` #461; previews of sensor
  values #472

## Context

Two kinds of program set the scope of raw-files. A culler, such as
[photography-workbench](https://github.com/kuolas/photography-workbench),
opens thousands of files to show their embedded previews, often from a
network share, and cannot afford to read a 50 MB file to show a 1 MB JPEG.
An editing application needs more of the same file later: metadata, raw
data, a developed image. Both open files from anyone, so every file is
untrusted input.

Before deciding, we read the APIs of other RAW and image libraries, in Rust
and in other languages. The ones that serve previews well open a file into a
handle and answer questions about it afterwards, instead of decoding
everything up front. They list the previews with their sizes and fetch the
chosen one's bytes separately, and a preview carries the orientation needed
to show it upright. The Rust image crates mark their enums
`#[non_exhaustive]`, cap allocations with explicit limits, and report errors
by category; callers mostly need to tell "not supported" from "corrupt".

For input, the options were a byte slice (simple, but the whole file must be
in memory), a `Read + Seek` source, or both through separate types.

A preview was first always a JPEG stream. A camera's TIFF picture
stores its picture and its thumbnail as pixels instead, 8-bit red,
green and blue in strips ([ADR014](adr014-picture-files-as-formats-of-their-own.md)),
and so do most NEF files their small thumbnail
([the NEF notes](../formats/nef/container-and-previews.md)). Other
libraries hand such an image over in three ways, by their
documentation: LibRaw gives a thumbnail as a JPEG as it is or as a
bitmap of 8-bit RGB triplets with its width and height; exiv2 hands
every preview over as a file, pixels wrapped in a small TIFF; and the
`image` crate names the layout `ColorType::Rgb8`, and builds an image
from a width, a height and those bytes.

Canon's CR2 files hold a third kind of picture, in the sensor's own red, green
and blue. All 138 public files have one, 352 to 670 pixels wide. It is not
compressed, and has 16 bits a sample on 127 files and 8 on 11. It is not ready to
show ([the CR2 notes](../formats/cr2/container-and-previews.md#7-the-small-picture)):

- its colors are in no standard color space;
- the 16-bit ones that we could measure are linear. Some have a white balance in
  them, which need not be the one as shot;
- beside a mosaic the 16-bit ones have the black level in them. Beside a small raw
  it is gone, or about half of it is left;
- the 8-bit ones have a tone curve.

Canon's CR3 files are neither TIFF nor JPEG. They are built from *boxes*,
as MP4 and HEIF files are. A box has a size, a type of four characters and
its content, which can be more boxes. The 110 public CR3 files hold 102 to
147 boxes each, nested nine levels deep
([the CR3 notes](../formats/cr3/container-and-previews.md#2-how-a-box-is-read)).
We read how three crates give the parts of such files, in their
documentation alone, on 2026-12-29:

- mp4 0.14.0 has a `BoxHeader` of a name and a size;
- mp4-atom 0.18.0 gives a tree whose nodes own their children;
- img-parts 0.4.2 lists a JPEG's segments, and gives the parts of a RIFF
  file with their children inside them.

A program also builds values without a file, for its tests: a time, a
fraction, a location, a focus point. Their constructors check their
arguments. They first returned `None` for a refused value, which does
not say which rule refused it. `Focus::with_size` and
`FocusPoints::with_point` each have three rules, so a test that got
`None` had to work out which one it broke.

## Decision

We will expose **one handle, `CameraFile<R>`, generic over any
`R: Read + Seek`**. It is named for what it opens: a camera file, a raw
file or a picture file, a JPEG or a TIFF picture
([ADR014](adr014-picture-files-as-formats-of-their-own.md)).

- `CameraFile::open(path)` returns a `CameraFile<File>`. Small reads go
  through a block cache inside raw-files, so walking a file's scattered TIFF
  directories costs one read per block. Callers do not wrap the file in a
  `BufReader`, which discards its buffer on every seek.
- Bytes already in memory, including a memory-mapped file, are opened with
  `CameraFile::from_bytes`, a `CameraFile<Cursor<&[u8]>>`: the same handle
  and the same code path.
- Reading takes `&self`. A read names its own offset and length, those
  of an `Entry` or a `Preview`, and seeks before it reads, so it
  changes nothing a caller can see, and a program reads a value or a
  preview while it goes through the list it came from. The reader sits
  behind a `Mutex` inside the handle: threads that share a handle read
  in turn, and a value an entry holds itself is read without the lock.
  A lock that a panicking read left poisoned is taken all the same,
  since a read that fails leaves the block cache as it was.
- **Decoding raw data locks the reader for each of its reads**, not until the
  image is done. So a program can show a preview while another thread decodes
  the same file. A preview, an entry's value or a box is one read, and holds the
  lock while it lasts. Each decode has a block cache of its own, of at most
  256 KiB, so the handle keeps the directories it has cached.
- Opening reads the file's structure, and its metadata as
  [ADR011](adr011-metadata-from-standard-tags.md) decides. Each other
  capability, such as the previews or the raw data, then succeeds or fails
  on its own, so a file whose raw data is not supported still gives its
  previews.
- The format is detected from the file's content, never from its name.
  Format modules produce format-neutral public types. Supporting a new
  format adds a `Format` variant. It adds a type only where its files hold
  a kind of value that no format had before, such as linear raw data in a
  DNG. Such a type is named for what it holds, not for the format. There is
  no public decoder trait; dispatch stays inside the crate.
- The count, the length and the place of an entry's value are `u64`, for
  every format. The 64-bit form of TIFF writes them so, and one type spares a
  program from asking which form its file has.
- **The boxes of a file are a tree of slices.** `CameraFile::boxes` gives
  the boxes of the file itself, as a `&[FileBox]`. `FileBox::children` gives
  those inside one. Both are empty where there is none, as in a TIFF file.
  Which boxes are listed is
  [ADR023](adr023-every-entry-a-file-records.md)'s decision.
- **A `FileBox` says what a box is and where it lies.** It gives:
  - its type;
  - its range in the file;
  - the range of its payload, which is every byte after the size and the type. In
    some boxes the payload starts with a version and flags, which nothing before
    it shows.

  A `FileBox` owns its children, so it is `Clone` and not `Copy`. Only a file
  gives one, as it does a `Preview`.
- **`CameraFile::read_box` reads a box's payload**, as `read_preview` reads a
  preview. A program with the file in memory slices it by the payload's range.
- **A box is looked up one level at a time.** `CameraFile::first_box` finds one of
  the file's own, and `FileBox::first_child` one inside another. Each name says
  "first", since several boxes can have one type, as a file's tracks have.
- **A box's type is a `BoxType`**, the standard's own word. It is an enum of the
  standard's two forms: `Compact`, four characters, and `Extended`, the 16 bytes
  that a company chose for a box of its own.
  - One value says what a box is, so one lookup finds a box of either form.
  - In a file, the four characters `uuid` say that an extended type follows. They
    are the type of no box.
  - `Display` writes a compact type as text, `moov`, and an extended one as a
    UUID.
  - The enum is not `#[non_exhaustive]`, since the standard has no third form.
- **The public module `box_types` has a constant for each type raw-files
  reads.** It holds the standard's types, Canon's, and the extended ones. A
  maker's tags have no constants, since their names come
  from other readers ([ADR023](adr023-every-entry-a-file-records.md)). A box's
  type of four characters is its own name, as the file writes it.
- No third-party types in the public API. Conversions to other crates' types
  can come later behind optional features.
- A preview is bytes the file holds, exactly as stored, never bytes
  built for the caller: a JPEG stream, or pixels stored as they are. Pixels
  are given in one order: rows from the top, each pixel its red, green and
  blue, no padding. Only an image the file stores as one run of bytes in
  that order is offered.
  Every preview has its `byte_range` in the file and its size, and
  `PreviewFormat` says how to read its bytes. `PreviewFormat::mime_type`
  and `PreviewFormat::extension` return an `Option`: pixels are no file
  of their own, and have neither.
- **Pixels are of three kinds**, and `PreviewFormat` has a variant for each:
  - `Rgb8` is a picture to show, with a byte a sample;
  - `SensorRgb8` is the sensor's own red, green and blue, with a byte a sample;
  - `SensorRgb16` is the same with two bytes a sample, the low byte first.

  So a preview's byte length is its width times its height times 3, or times 6
  for the last. The docs of the two sensor kinds say what the files showed of
  their numbers. They do not promise that a white balance is in them, nor that
  none is.
- **`PreviewFormat::is_ready_to_show` tells a picture to show from sensor
  values.** It is true for `Jpeg` and `Rgb8`, and false for the two sensor kinds.
  - `CameraFile::largest_preview` and `CameraFile::preview_at_least` choose among
    the previews for which it is true. They give `None` for a file that has no
    such preview.
  - `CameraFile::previews` lists every preview. A program that chooses from that
    list by a rule of its own asks the method too.
- **Only a CR2 gives sensor values as a preview**, those of its third directory.
  The length of the data decides, and not its Compression tag: 21 sound files
  call it compressed, and it is not. A picture of any other length is none.
- An HEVC picture is no preview. Six public CR3 files hold their pictures so,
  and what a decoder needs lies in another box than the picture. They list no
  preview, and still give their metadata, entries and boxes.
- An error from reading a file is one opaque `Error` with a
  `#[non_exhaustive]` `ErrorKind` (I/O, unknown format, unsupported,
  malformed, limit exceeded) and, when known, the byte offset in the file.
  Something a file does not contain is `None`, not an error.
- A function that refuses its arguments returns `Result<_, ValueError>`.
  `ValueError` is a small `Copy` enum with one variant per rule, so a
  caller learns which rule refused the value. When several rules are
  broken, the first in the function's documented order is returned.
- A lookup, such as `Format::from_extension`, and a getter return
  `Option`: no value there is an answer, not a refusal.
- Enums that may gain variants are `#[non_exhaustive]`. A record keeps its
  fields private and gives each value through a getter, so it can gain a
  value without breaking a caller. Only small fixed value types such as
  `Size` have public fields.
- A record that may be empty, such as `Metadata`, `Exposure` or `Lens`,
  starts from its empty `default()`, and a `with_…` method sets each
  value. It has no separate builder type. A decoded raw image is no such
  record: its values are set in place
  ([ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)).
- A record that may gain a value that cannot be copied is `Clone` and
  not `Copy`, even when every value it holds can be copied. Such a value
  would otherwise break callers. `Exposure`, `CameraSettings` and
  `Options` are such records. A record of plain numbers, such as
  `Limits`, `Preview` or `Focus`, is `Copy`.
- A value that keeps what the file stored is equal to another only
  when both were stored the same way. `Rational` and `Latitude` are
  such values. Such a value has no `Ord`, since an order by value would
  disagree with that equality. A caller sorts by a method that gives the
  value, such as `Rational::to_f64`.
- `DateTime` has no order, because local times do not order by their
  fields. 10:00 at an offset of `+02:00` came before 09:00 at `+00:00`.
  A time without an offset cannot be placed against either. A caller
  sorts by one of two numbers of nanoseconds instead:
  `DateTime::to_local_nanoseconds`, the order of one camera's clock, or
  `DateTime::to_unix_nanoseconds`, the moment, when the time has an
  offset. They are `i128`, since the years 0 to 9999 in nanoseconds do
  not fit in an `i64`. `Direction` has no order because a bearing turns
  round to its start.
- `Value` has no `Eq` or `Hash`. Its FLOAT and DOUBLE values are
  floating-point numbers, and a NaN is not equal to itself. It has no
  `PartialOrd` either: values of two types have no order between them,
  and its fractions have none.
  Nor has it `Display`: std's docs advise a display adapter, such as
  `Path::display`, for a type with no one obvious text form, and
  `Value::display` is one.
- A record gathers values that a caller reads one at a time, by a getter
  of their own or by a key. `Metadata`, `Exposure` and `Preview` are
  records, and so is `Xmp`. So are the settings of several values, such
  as `Flash`, `Stabilization` and `Hdr`. A record has no `Display` and no
  `Ord`, since it has no one text to show and no one order to sort by. A
  caller prints and sorts by the values it gives. A small value whose
  parts make one thing, such as a `Size`, a `Point`, a `DateTime` or a
  `FirmwareVersion`, is not a record.
- A value with no empty state that means anything, such as a `Size`, a
  `Point`, a `Flash` or a `WhiteBalanceFineTune`, has no `Default`.
- `Limits` caps what a file could make large, long or deep:
  - every allocation whose size comes from the file;
  - the IFDs a walk visits, the entries each holds, and how deep they
    nest;
  - the markers a walk over a JPEG stream reads;
  - the boxes a walk lists, how deep they nest, and the bytes of the one
    that `read_box` reads;
  - how deep an XMP packet's XML nests, and how many values it gives;
  - the datasets an IIM block holds.

  A walk of boxes stops at its cap, as a walk over a JPEG stream does, and
  that is no error.

  Its defaults are safe for untrusted input, and `Limits::unlimited()`
  sets every cap to the largest value its type holds. A minor release
  may raise a default, so that what it learns to read can be read. A
  lowered default is a breaking change, since what was read may then
  fail. A program that needs a bound sets the cap itself. A bound that
  follows from the file's own length is no cap. The lists of strips
  read for previews of pixels while one file opens add up to at most
  that length, which a sound file does not reach.
- raw-files stays **one crate**. The raw-data and development APIs are a
  normal part of it, with no Cargo feature in front of them. Whether a
  part of the API needs one is decided when 1.0 is planned.
- **A Cargo feature may switch a decoder, and never a public item.** The one we
  decided on is `jpeg-xs`, off by default. It adds the decoder of Nikon's High
  Efficiency raw data
  ([ADR029](adr029-high-efficiency-by-our-own-decoder.md)).
  - The types, the methods and their documentation are the same in both builds.
    So a program compiles whether or not another crate of its build turns the
    feature on.
  - Without the feature, `read_raw_image` and `read_raw_frame` give an error of
    kind `Unsupported` for such a file. Its text names the feature.

The first release has this surface:

- `CameraFile`: `open`, `from_bytes`, `from_reader`, `format`, `previews`,
  `largest_preview`, `preview_at_least`, `read_preview`,
  `read_preview_into`, `into_inner`;
- `Options` and `Limits`, to open with other limits;
- `Format`, with a name and file extensions for file pickers;
- `Preview` (size, format, orientation, byte range) and `PreviewFormat`;
- `Orientation`, `Size`, `Error`, `ErrorKind` and `Result`.

Rejected:

- **Byte slices only.** The whole file would be read to show its preview:
  the cost a culler on a network share cannot pay.
- **The name `RawFile`**, which the handle had while raw-files read only
  raw files. It also opens JPEG files, for which `Format::is_raw` is
  false, so "raw" had two senses in one API. The rename costs a caller
  an edit wherever the type is written, and gives a name that is true of
  every file the handle opens.
- **`RawFile` kept as a deprecated alias.** One type would have two
  names until it was removed, and the changelog already says what a
  caller changes.
- **Reads through `&mut self`**, as the handle had them before. The
  lists of entries and previews borrow the handle, so a program could
  not read from one while it went through it, and every caller copied
  the list first.
- **A public trait of reads at an offset as the bound**, whose reads
  take `&self`, as std's `FileExt::read_at`, parquet's `ChunkReader`
  and positioned-io's `ReadAt` do. Two threads could read one handle at
  once, which no program asks for, at the cost of a public trait and
  code for each platform, and the block cache would still need a lock.
  Those three APIs' docs were read for their signatures; none of their
  code was.
- **The lock held until a whole raw image is decoded**, as before. A preview
  read on another thread then waited for the image: a quarter of a second or
  more on a file of a Nikon Z 9, whose preview alone takes a few milliseconds.
- **The file opened a second time** to show a preview during a decode. Every
  program that shares a handle would have to know it, and a reader that is no
  file may not open twice.
- **An iterator that yields each entry with its value.** It serves only
  a program that reads every value, and leaves the previews as they
  were.
- **`entries()` returning an owned list**, shared and cheap to clone.
  The getter would give an owned value for a reason no caller sees.
- **The getters as a time's only sort key**, as before. A caller built
  a tuple of seven of them for the most common use of a time.
- **Whole seconds in an `i64`** to sort times by, with
  `DateTime::nanosecond` as a second part. The frames of a burst share
  their second, so a caller would build a tuple again.
- **`SystemTime` for the moment.** Its range and precision differ from
  one platform to another.
- **A preview built for the caller**, such as pixels wrapped in a small
  TIFF, as exiv2 hands one over. The bytes would not be in the file, so
  `Preview::byte_range` could not give them, and raw-files would write
  files.
- **A TIFF picture itself as its preview**, as a JPEG file is its own.
  A caller would need a TIFF decoder to reach pixels that lie in the
  file as they are.
- **Pixels in a list beside `previews()`.** A program choosing what to
  show would look in two places, and `preview_at_least` could not choose
  among both.
- **A media type and an extension for pixels**, to keep the two getters
  without an `Option`. Pixels with no header are no file of their own,
  so either would name a file raw-files does not give.
- **No preview for a CR2's sensor values**, and their entries alone. No viewer
  could show them by mistake. But raw-files would not hand over a picture that
  every such file holds.
- **One kind `Rgb16`, and a property of `Preview`** that says whether its colors
  are finished. The pictures of 8 bits would come as `Rgb8`. A program that does
  not know the property would show them as they are.
- **The sensor values of 16 bits alone.** The same picture would be given on
  most files and withheld on the others.
- **`UnfinishedRgb8` and `UnfinishedRgb16`** as names. They say what the picture
  is not. That the colors are the sensor's is true of every one.
- **No `is_ready_to_show`, with the kinds listed in the docs.** Each caller that
  chooses for itself would repeat the list. Its wildcard arm could not answer for
  a kind added later.
- **A new kind of preview for HEVC pictures**, before any HEIF file is read.
  Its shape would rest on six files of two bodies.
- **The boxes kept inside raw-files**, as a JPEG's segments are. A program that
  wants a box raw-files takes no value from would need a second reader.
- **A flat list of boxes, each with its depth**, as `Entries` lists the entries.
  Every caller that wants the tree would build it again from the depths.
- **`IsoBox` or `BoxHeader`** in place of `FileBox`. The standard does not use
  the first. The second leaves out that the value has a place and children.
- **`FourCc`** in place of `BoxType`. It is the usual name in other crates, but
  it is shortened, and says how the value is stored rather than what it is.
- **A lookup by a path of types**, from the file to a box. A path reaches only the
  first box of each type, so of a CR3's tracks it reaches one.
- **An extended type as a value of its own**, beside a `BoxType` of four
  characters. No lookup by `BoxType` could find such a box, and the walk of the
  boxes needed both in one value itself.
- **A `BoxType` with private bytes**, and a constructor for each form. Its getters
  would stand in for the two variants.
- **No constants for the types of boxes**, since four letters read as they are
  written. A slip in one of them would compile and find nothing.
- **`Limits::max_value_bytes` as the cap of `read_box`.** Its default is 1 MiB,
  and four of the public CR3 files hold a preview's box above it.
- **Separate types for slices and readers.** Two code paths to keep in step.
  `Cursor<&[u8]>` covers slices through the one handle, and
  `Preview::byte_range` lets a slice caller borrow a preview's bytes instead
  of copying them.
- **Several crates**, such as one for containers and one for decoding.
  They would turn internal boundaries into public ones before those
  boundaries have settled.
- **An `unstable` Cargo feature in front of the raw-data and development
  APIs**, as before, until an application has used them. A caller would
  turn a feature on to reach the raw data, and the tests, the
  documentation and CI would run with it and without it. Before 1.0 a
  minor release may break the API in any case.
- **A `cfg` on a public item that only `jpeg-xs` needs**, such as a method that
  says whether the decoder is there. The documentation would differ between
  builds. The error already tells a program.
- **`Option` from every constructor**, as before. It cannot say which
  rule refused a value, and after 1.0 a reason could not be added.
- **`Result` for the focus types alone.** `?` cannot mix `Option` and
  `Result` in one chain, and the fractions feed every other type.
- **An error type per family of values.** `?` could not mix them in one
  chain either.
- **`Error` with a new `ErrorKind`.** Each refusal would allocate, and
  its rules could be told apart only by their text.
- **A conversion from `ValueError` into `Error`.** `Error` would then
  mean something that no reading of a file returns. A function that
  opens a file and builds values returns `Box<dyn std::error::Error>`.
- **List methods that borrow the list**, so that a refused point keeps
  the list built so far. They would leave the `with_…` convention, and
  the error now tells a test's author what to fix.
- **A cap of its own outside `Limits`**, as the JPEG walk's steps had.
  `Limits::unlimited()` would not lift it, and a caller could not change
  it. The limits of the `image` and `tiff` crates are each one value
  whose constructor lifts every cap.
- **The bound on the lists of strips as a cap of `Limits`.** A sound
  file does not reach it, so a caller would have no reason to change
  it, and after 1.0 a cap could not be taken away again.
- **Defaults tuned in any minor release**, as the docs of `Limits` once
  said. After 1.0 a minor release may not break a caller, and a lowered
  default can make a file that opened fail.
- **Defaults changed only in a major release.** New cameras outgrow a
  default, as a 45.7 megapixel TIFF picture outgrew a preview cap of
  128 MiB, and their pictures could not be read until the next major
  release. The `image` crate says its default may change in a major
  version.
- **`Ord` derived on every record**, as the guidelines' list of common
  traits would have it. A derived order compares the fields as the struct
  lists them, so the order of that list would be part of the API. A field
  moved, or added before another, would change how a caller's list sorts.
- **A `Display` that lists a record's values.** `Debug` prints that list
  already.
- **A record as values that each mean something alone**, as before. The
  mode of a `Flash` means nothing until it says whether it fired, and a
  `Flash` has no one text and no one order either.
- **`#[non_exhaustive]` on a record**, as `Limits` once had. Its fields
  are private, so no caller could build it or match it by them, and the
  attribute changed nothing.
- **`PartialOrd` derived on `Value`.** It would order values of two types
  by the order of the variants, which means nothing.
- **A separate builder type**, as the builder pattern of the Rust API
  Guidelines has it (C-BUILDER). Every value of such a record is
  optional, so the empty record is already a valid start for every
  chain. A builder would be a second type with the same methods.

## Consequences

- Callers can rely on getting a result, never a panic, for any file
  ([ADR008](adr008-lints-and-panics.md)); on allocations and walks
  bounded by `Limits`; and on detection by content, so a renamed file
  opens as what it is.
- Showing a preview reads the file's structure, a few blocks of 64 KiB,
  plus the preview's own bytes, whether the file is on disk, on a network
  share or in memory.
- `CameraFile<R>` is `Send` when `R` is, and `Sync` when `R` is `Send`,
  so files can be opened and read on a thread pool. Threads that share
  one handle read from the file one at a time, and wait for a read of
  another, not for a whole decode. A program that wants two
  reads at once opens the file twice.
- Raw data and development arrive as new methods and types, as metadata
  did, and new formats as new `Format` variants, without changing what
  exists.
- Before 1.0, a minor release may still break the API; `#[non_exhaustive]`
  and getters keep most additions from needing to.
- Buffering is raw-files' job: the block cache is tuned on real files, and
  a caller's own buffering only adds a copy.
