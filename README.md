# raw-files

A camera RAW library in pure Rust. It reads Nikon NEF and Sony ARW raw
files, and the JPEG files cameras write. It gives their previews, their
metadata and where the camera focused. Fuller RAW decoding is planned.

Pure Rust means no C or C++ library to build, link or ship, on macOS,
Linux and Windows alike.

**Status: early.** The [roadmap](docs/ROADMAP.md) says what comes next.

## What it reads

- **Previews.** The JPEG previews a file holds, read without touching
  the raw data. raw-files gives the largest, or the smallest that fills
  a given size, with the orientation to show it in.
- **Metadata.** What a viewer or a file renamer needs next to a preview:
  - when the picture was taken, to the sub-second and with the offset
    from UTC where the file records them, and when it was stored as
    digital data;
  - the camera's make, model, serial number and owner's name;
  - the maker raw-files recognizes in them, such as Nikon;
  - the name the body is sold under, such as Z6III, for the bodies the
    [notes on camera names](docs/formats/camera-names.md) list;
  - the software that wrote the file;
  - who made the picture: the artist, the copyright notice, the
    photographer, the editor, the title, the description and the
    comment;
  - where it was taken: the latitude and longitude, in decimal degrees
    too, the altitude, the GPS time, the direction the camera faced and
    the map datum;
  - the lens, with the identifier a Nikon or Sony file records for it,
    and the version of the firmware of a Nikon Z lens or a Sony E-mount
    lens;
  - the lens's maker and the name it is sold under, such as AF-S NIKKOR
    50mm f/1.4G, for the lenses the
    [notes on lens names](docs/formats/lens-names.md) list, and a text to
    show for a lens with no name: the model the file records, or one
    built from the lens's range, such as 35mm f/1.8G;
  - the exposure, with the focal length in 35 mm terms and the subject
    distance;
  - the orientation;
  - the sizes of the raw data and of the visible image.
- **Camera settings.**
  - the white balance, with its color temperature and fine-tuning, the
    kind of fluorescent lamp and on Nikon files the preset slot;
  - the exposure program;
  - the metering mode;
  - the flash, with red-eye reduction, whether its return light was
    detected and its compensation; on Nikon files which flash it was,
    how its output was controlled and its sync, and on Sony files
    whether it was an external flash;
  - the shutter;
  - Sony's electronic front curtain setting, and the APS-C capture
    setting of its first full-frame bodies;
  - the image area and the raw image size; for a Nikon body raw-files'
    table of bodies holds, the table gives the image area where the file
    records the crop as off or not at all, and the raw size where a raw
    file records none;
  - the color space;
  - the focus mode;
  - the AF-area mode, whether or not the file gives a focus point;
  - AF fine-tune, on Nikon files;
  - whether auto ISO was on, on Nikon files and those of some Sony
    bodies;
  - the stabilization, with its mode on Nikon files;
  - the exposure fine-tuning;
  - the release mode, and whether the picture is one of a bracketed
    series;
  - whether the clock was on daylight saving time, on Nikon files;
  - the raw data's bit depth and compression, on raw files;
  - the JPEG quality, and on Nikon files the JPEG compression;
  - how the camera processed the picture, in Exif's words: the
    directions of contrast, saturation and sharpness, the scene capture
    type, custom rendering and gain control;
  - the picture style, under its maker's own name, with its name and
    values: on Nikon files the Picture Control, and on Sony files the
    Creative Style or the Creative Look;
  - the dynamic range optimization, under its maker's own name: on Nikon
    files Active D-Lighting, and on Sony files the D-Range Optimizer;
  - the high dynamic range setting, under its maker's own name, on or
    off with its parts: on Nikon files HDR, and on Sony files Auto HDR;
  - the noise reductions: the high ISO one, in each maker's steps, and
    whether the long exposure one was on; on Sony files the multi-frame
    one too;
  - the vignetting correction, under its maker's own name: on Nikon
    files vignette control, and on Sony files the shading compensation;
  - the distortion correction, under its maker's own name: on Nikon
    files auto distortion control, and on Sony files the distortion
    compensation;
  - on Sony files the chromatic aberration compensation;
  - the scene, under its maker's own name: on Nikon files the scene
    mode, the camera's own text, such as `PORTRAIT` or `AUTO`, and on
    Sony files the Scene Selection, such as Intelligent Auto;
  - [`CameraSettings`](https://docs.rs/raw-files/latest/raw_files/struct.CameraSettings.html)
    says which a maker's files leave out: Sony's give no image area or
    raw image size, and the shutter and auto ISO only on the bodies
    whose files check the enciphered record that holds each.
- **The camera's state.** What state the camera was in when it took the
  picture.
  - the shutter count, on Nikon files and on Sony files of the bodies
    whose files check it, and the mechanical shutter's count on Nikon's
    newer bodies and on four of Sony's newest;
  - the temperature around the camera, on Sony files of the bodies
    whose files check it;
  - the camera's own temperature, the battery level and the shots since
    power-up, on ILCE-7M2 files;
  - how the camera was held, as its roll, pitch and yaw, on Nikon D7200,
    Z 9 and Z 30 files;
  - a picture's place in its burst or bracket, on Sony files of most
    bodies and on the recent Nikon Z bodies' files;
  - [`CameraState`](https://docs.rs/raw-files/latest/raw_files/struct.CameraState.html)
    says which files give each.
- **The menu settings.** How the camera's menus were set, its custom
  settings among them, as a list.
  - On the Nikon bodies that write the plain record 0x004E: the D6,
    D7500, D780 and D850 and the Z 5, Z 6, Z 6II, Z 7, Z 7II, Z 30,
    Z 50 and Z fc.
  - Each setting is named as Nikon's guides name it, and so is its
    value where the guides give the value a name. The number the file
    records comes with it.
  - [`MenuSettings`](https://docs.rs/raw-files/latest/raw_files/struct.MenuSettings.html)
    says how to look one up.
- **The focus point.** Where the camera focused, ready to place on any
  preview.
  - Nikon mirrorless bodies, Nikon DSLRs in live view and Sony bodies
    from the ILCE-7RM2 on record its position.
  - A Nikon DSLR shot through the viewfinder names only the number of an
    autofocus point. raw-files places that point from its own table of
    the body's points, measured on frames shot with that body.
  - The Nikon D600 is the first body with a table. Further bodies join
    as their tables are measured.
  - With the point come the autofocus points the camera used. A body
    with a table also gives the layout of all its points, for a viewer
    to draw on any preview, a crop's included.
  - Some shots give no point, such as one in manual focus.
    [`Metadata::focus`](https://docs.rs/raw-files/latest/raw_files/struct.Metadata.html#method.focus)
    says which.
- **JPEG files.** The JPEG files cameras write beside their raw files or
  instead of them. A JPEG's previews are the file itself and the smaller
  copies of the picture it holds. An image its Multi-Picture Format list
  gives another type, such as a gain map, is not one. A Nikon or Sony
  camera's JPEG also gives what its MakerNote records, the focus point
  among it. Any other camera's JPEG gives what its Exif segment records.
  A JPEG gives no point when its picture's shape differs from the frame
  the point is measured in, and
  [`Metadata::focus`](https://docs.rs/raw-files/latest/raw_files/struct.Metadata.html#method.focus)
  names the exceptions.
- **Every entry.** Every entry of the TIFF directories raw-files walks,
  as the file records it. Each comes with its directory, tag, type and
  count, and the name a published standard gives its tag. Its value is
  read when asked for, and has a short form to print.
  [`CameraFile::entries`](https://docs.rs/raw-files/latest/raw_files/struct.CameraFile.html#method.entries)
  lists the directories. The MakerNote records Sony enciphers and
  Nikon encrypts are read deciphered by a second read,
  [`CameraFile::read_deciphered_value`](https://docs.rs/raw-files/latest/raw_files/struct.CameraFile.html#method.read_deciphered_value).
- **XMP.** The XMP packet a NEF, ARW or JPEG file embeds, read when
  the file is opened, and the XMP sidecar an editor writes beside a
  picture, read by its path, its bytes or a reader. raw-files gives
  every property a packet holds, with its structures, arrays and
  qualifiers, each named by its namespace and local name. The rating,
  the label and the IPTC's Core properties, such as the keywords, the
  title and the creators, come as typed values. raw-files never looks
  for a sidecar itself: the caller names it, and
  [`Xmp::open`](https://docs.rs/raw-files/latest/raw_files/struct.Xmp.html#method.open)
  shows how under either name tools give it.
- **IPTC.** The IPTC block, IIM, a NEF, ARW or JPEG file embeds, the
  older form editors still write beside XMP. raw-files gives every
  dataset, and the same IPTC Core properties as typed values, apart
  from the XMP packet's:
  [`Metadata::iim`](https://docs.rs/raw-files/latest/raw_files/struct.Metadata.html#method.iim).
- **Not yet.** Decoding the raw sensor data. The
  [roadmap](docs/ROADMAP.md) says what comes after.

## Example

Open a file, print when the picture was taken, and read its largest
preview:

```rust,no_run
use raw_files::CameraFile;

fn main() -> raw_files::Result<()> {
    let file = CameraFile::open("photo.nef")?;
    if let Some(time) = file.metadata().capture_time() {
        println!("taken {time}");
    }
    if let Some(preview) = file.largest_preview() {
        let jpeg = file.read_preview(&preview)?;
        println!("a {} preview of {} bytes", preview.size(), jpeg.len());
    }
    Ok(())
}
```

The [API documentation](https://docs.rs/raw-files) guides through the
rest of the library, with eight examples.

## Guarantees

A malformed file returns an error, never a panic. The
[API documentation](https://docs.rs/raw-files/latest/raw_files/#guarantees)
lists every guarantee, from damaged metadata to the caps on an
untrusted file.

## Formats

Where this README says *my own* files, it is me, Alvaro Kuolas, who
maintains raw-files. They come from my own cameras and stay private.

- **Nikon NEF**, with the NRW files of Coolpix cameras
  ([format notes](docs/formats/nef/README.md)). Checked on:
  - 35 CC0 files from raw.pixls.us, of 26 bodies from the D1H to the
    Z5II, which CI downloads;
  - among them, three of the Z 9: lossless, HE and HE\*;
  - test files laid out like a Z 9's, a Z6III's, a D300's and a D1H's;
  - three stripped files of my own Z 9;
  - the frames on which I measured my own D600's autofocus points,
    stripped of their pixels
    ([the fixtures](tests/fixtures/README.md#the-d600-session));
  - the NEF of one more D600 frame, shot as a pair with a Medium JPEG.
- **Sony ARW**, with the SRF, SR2 and ARQ files of the same family and
  the ARW files of the Sony-built Hasselblad bodies
  ([format notes](docs/formats/arw/README.md)). Checked on:
  - 36 CC0 files from raw.pixls.us, from the DSC-F828's SRF to the
    ILCE-7M5's ARW 6.0, of which CI downloads all but the large ARQ;
  - test files laid out like each generation of the format.
- **JPEG**, as a camera writes it beside its raw file or instead of it,
  or as an editor exports it
  ([format notes](docs/formats/jpeg/README.md)). Checked on:
  - eleven camera JPEGs from Wikimedia Commons, which CI downloads: five
    of Sony bodies, five of Nikon bodies, three of them early Coolpix
    bodies, and one of a Canon;
  - four stripped JPEG files of my own Z 9 and three of my own D600;
  - JPEG files built in the tests.

Any other file, a DNG among them whatever its Make says, is refused with
the `UnknownFormat` error.

## Build and test

raw-files is on [crates.io](https://crates.io/crates/raw-files). Add it
to a project with `cargo add raw-files`. It needs Rust 1.95 or later. To
build from source on macOS, Linux or Windows:

```sh
cargo build
cargo test
```

Some tests read real sample files, which `scripts/fetch-samples.sh`
downloads (about 1.6 GB). Without the files, those tests skip.
`scripts/fetch-samples.sh nef`, `arw` or `jpeg` fetches one format only.
The 325 MiB ARQ file comes only with `RAW_FILES_LARGE=1`.

Another test runs the reader over a folder of your own camera files, RAW
and JPEG. It prints totals only, tied to no file, so its output can go
into an issue:

```sh
RAW_FILES_LOCAL_CORPUS=/path/to/photos cargo test --release --test local_corpus -- --ignored --nocapture
```

[docs/TESTING.md](docs/TESTING.md#the-local-corpus-test) lists what the
output never holds.

[CONTRIBUTING.md](CONTRIBUTING.md) lists the full checks.

## Get involved

- **Found a bug or want a feature?** Open an
  [issue](https://github.com/kuolas/raw-files/issues/new/choose).
- **Found a security problem?** Please don't open a public issue; see
  [SECURITY.md](SECURITY.md).
- **Want to contribute code or docs?** Read [CONTRIBUTING.md](CONTRIBUTING.md).

Everyone taking part is expected to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Documentation

- **To use the library:** the [API documentation](https://docs.rs/raw-files),
  with examples and the guarantees.
- **To change it:**
  - [CONTRIBUTING.md](CONTRIBUTING.md): how to build, test and send a
    change;
  - [docs/TESTING.md](docs/TESTING.md): the sample files, the ignored
    tests, fuzzing and what CI runs;
  - [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md): which file holds what;
  - the [decision records](docs/architecture-decisions/README.md): why
    the code has its shape.
- **To know what a file holds:** the
  [format notes](docs/formats/README.md) record what NEF, ARW and camera
  JPEG files hold, and where each fact comes from.

[docs/ROADMAP.md](docs/ROADMAP.md) says what raw-files aims for, what it
reads so far, and what comes next. [CHANGELOG.md](CHANGELOG.md) lists the
user-visible changes.

## Acknowledgments

- **Phil Harvey**, the creator of [ExifTool](https://exiftool.org/).
  raw-files learned most of what the format notes record of the Nikon
  and Sony MakerNotes from its published tag documentation, and its Perl
  source was read to settle facts the documentation left open. The
  program, run on the sample files as an independent reader, has checked
  what raw-files reads again and again. None of its code or tables is in
  raw-files, which is written from the notes under its clean-room rule
  ([ADR013](docs/architecture-decisions/adr013-clean-room-and-third-party-code.md)).
- The **exiv2** project. The notes also draw on its
  [MakerNote documentation](https://exiv2.org/makernote.html), and its
  source was read as ExifTool's was. Its metadata listings on
  raw.pixls.us say which version of a block each body writes.
- **Laurent Clévy**, for the
  [NEF file format notes](http://lclevy.free.fr/nef/). They are the
  backbone of what the notes record of the NEF container: its byte
  order, its IFD tree and where its previews sit. The Sony raw notes of
  the same site serve the ARW pages the same way.
- The other community notes the format pages cite, among them the
  pixls.us forum threads, ozhiker's Nikon tag notes and DPReview's
  article on Nikon's white balance encryption.
- The open-source readers whose source was read to settle facts about
  the formats: **dcraw**, **LibRaw**, **rawspeed**, **rawler**,
  **rawloader**, **libopenraw**, **metadata-extractor** and Graphite's
  **rawkit**. Reading them taught what a published description did not
  say. None of their code was copied or translated, whatever its
  license. Every fact learned from them went through the notes and a
  sample file before it was coded, under the same clean-room rule
  ([ADR013](docs/architecture-decisions/adr013-clean-room-and-third-party-code.md)).
- [**raw.pixls.us**](https://raw.pixls.us/) and the photographers who
  gave their raw files to it under CC0. The public samples that CI
  downloads, and that the format notes cite file by file, are theirs.
- **Wikimedia Commons** and the photographers whose camera JPEGs check
  the JPEG reader, under CC0, public-domain dedications and CC BY
  licenses. [`tests/samples.tsv`](tests/samples.tsv) names each author
  whose license asks for credit.

## Trademarks

Nikon and NEF, Sony and ARW, Hasselblad, and the other camera and format
names in this repository are trademarks of their owners. raw-files is an
independent project. It is not affiliated with, endorsed by or sponsored
by Nikon, Sony, Hasselblad or any other camera maker. The formats it
reads are described from public sources and public sample files, as the
format notes record.

## License

Copyright (C) 2026 Alvaro Kuolas and the raw-files contributors.

raw-files is free software: you can redistribute it and/or modify it
under the terms of the GNU General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option)
any later version. It is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See
[LICENSE](LICENSE) for the full text.

raw-files takes the license of the projects it studied: most of the
readers whose documentation and source it read for facts are under the
GPL or the LGPL, and GPL-3.0 is a license all of them can meet (the
license decision, [ADR002](docs/architecture-decisions/adr002-license-mit-or-apache-2.md)).
Releases up to 0.10.0, and the repository before the change, were
published under MIT OR Apache-2.0, and copies of them keep those terms.

Any contribution you submit for inclusion in raw-files is licensed under
the same terms, GPL-3.0-or-later, without any additional terms or
conditions; a contribution offered under other terms cannot be accepted.
