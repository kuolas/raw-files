<p align="center">
  <img src="https://raw.githubusercontent.com/kuolas/raw-files/master/docs/images/logo.svg" width="128" alt="">
</p>

# raw-files

[![crates.io](https://img.shields.io/crates/v/raw-files.svg)](https://crates.io/crates/raw-files)
[![docs.rs](https://img.shields.io/docsrs/raw-files)](https://docs.rs/raw-files)
[![CI](https://github.com/kuolas/raw-files/actions/workflows/ci.yml/badge.svg)](https://github.com/kuolas/raw-files/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/crates/l/raw-files.svg)](https://github.com/kuolas/raw-files/blob/master/LICENSE)

<p align="center">
  <img src="https://raw.githubusercontent.com/kuolas/raw-files/master/docs/images/hero.webp" width="880" alt="An airliner seen from below, its thumbnail behind it, and amber brackets where the camera focused. A magnifier shows that area closer, and a panel lists the camera, the lens and the exposure.">
</p>

Read Nikon, Sony, Canon and DNG raw files, and camera JPEGs and TIFFs, in pure Rust.

raw-files opens Nikon, Sony, Canon and DNG raw files, and the JPEG and TIFF
pictures cameras write. It gives their previews, what the camera recorded
about each picture and where it focused. It also decodes the raw sensor data,
but not yet that of Canon's CR3. It
is made for programs that show, sort or rename photos, such as viewers,
catalogs and file renamers. It also serves programs that develop raw files
with a demosaic algorithm of their own.

Pure Rust means no C or C++ library to build, link or ship, on macOS,
Linux and Windows alike.

The picture above shows what raw-files reads in one Nikon Z 9 frame:
previews, where the camera focused, and the exposure. They come from
its NEF and from a JPEG developed from it.
[docs/images/README.md](https://github.com/kuolas/raw-files/blob/master/docs/images/README.md) says how it was made.

**Status: early.** raw-files decodes raw sensor data, and does not develop it
into a picture. A few layouts are not decoded, such as that of Canon's CR3,
Sony's ARW 6.0 and the lossy JPEG of some DNG files. Nikon's High Efficiency is decoded
[only when a build asks for it](#install). A file whose raw data is not decoded
still gives its previews and its metadata.
The [roadmap](https://github.com/kuolas/raw-files/blob/master/docs/ROADMAP.md) says what comes next.

## What it does

- **Previews.** The previews a file holds, read without touching the
  raw data, with the orientation to show them upright: JPEG streams, and
  pixels where the file stores them as they are, such as a TIFF
  picture's own picture or the small thumbnail of most NEF files. A CR2's
  small picture of the sensor's own values is given too, marked as not ready
  to show.
- **Raw data.** The sensor's samples, decoded and not developed: Nikon's and
  Sony's compressed raws, lossless and lossy, their uncompressed ones, those
  of Nikon's compact cameras, the mosaics of Canon's CR2, and the raw data a DNG
  stores without loss as whole numbers. Nikon's High Efficiency is decoded too, in a build with the
  Cargo feature [`jpeg-xs`](#install). With them come the color filter pattern, and the levels and
  white balance gains the file records. A program that
  demosaics for itself can get the samples balanced: black removed, scaled to
  white, and each color multiplied by its gain. The small raws that a camera
  has already demosaiced come as luma and chroma, as the file stores them.
  The steps of processing that a DNG asks for come as values, and raw-files
  does none.
- **Metadata.** When and where the picture was taken, the camera and
  the lens, the exposure, and how the camera was set. Each maker's
  settings keep its own names, such as Nikon's Picture Control or
  Sony's Creative Style.
- **The camera's state.** Such as its shutter count, its temperature
  and how it was held.
- **Menu settings.** How the menus of several Nikon bodies were set,
  named as Nikon's own guides name them.
- **The focus point.** Where the camera focused, ready to draw on any
  preview, with the autofocus points it used.
- **XMP and IPTC.** Ratings, labels, keywords and titles, from the file
  or from the XMP sidecar an editor writes beside it.
- **Every entry.** Every entry of the TIFF directories raw-files reads,
  as the file records it, for tools that need more than the named
  values.

The [API documentation](https://docs.rs/raw-files) lists every value
and which files give it.

## Formats

- **Nikon NEF**, with the NRW files of Coolpix cameras.
- **Sony ARW**, with its older SRF and SR2 forms, the ARQ files, and
  the ARW files of the Sony-built Hasselblad bodies.
- **JPEG**, as a camera writes it beside its raw file or instead of it.
- **TIFF**, the uncompressed picture some cameras write in place of a
  JPEG: 8-bit RGB or YCbCr in strips, from any maker. An editor's export
  opens too: grayscale or CMYK, of 16-bit or 32-bit samples, with extra
  samples such as an alpha channel, compressed, or in tiles unless it is
  grayscale. Its picture and its thumbnail are previews, as the pixels
  the file stores, when they are uncompressed 8-bit RGB with each
  pixel's samples together, in one run of strips, and so are the JPEGs
  it holds.
- **DNG**, Adobe's published raw format, as cameras, phones, drones and
  converters write it: its previews, its standard metadata, its entries, and
  its raw data, when that is whole numbers of 8 to 16 bits, uncompressed or as
  lossless JPEG. Of a file made from a Nikon, a Sony or a Canon raw file, the
  camera's own MakerNote is read too, where the program kept it. The GPR files of GoPro's
  cameras are DNG files, whose raw data is not decoded.
- **Canon CR3**: its previews, when they are JPEGs, its metadata, its
  entries, and the boxes it is built from. Of Canon's MakerNote it gives the camera,
  the lens, how the camera was set for the shot and how it processed the picture, such as
  the Picture Style, the state it was in, such as its temperature, and where it focused. The raw data is not
  decoded.

- **Canon CR2**: its previews, its metadata, its entries and its raw data. Of Canon's
  MakerNote it gives what it gives of a CR3's. The raw data comes with its black level
  and its gains. Its white level is given as recorded, and a program sets the one to
  develop with. The raw data of Canon's small raws, sRAW and mRAW, is not decoded.

Any other file is refused with an error. A TIFF of
another form, such as an editor's bilevel or palette export, is
refused too, but under a Nikon or a Sony Make it is still taken for a
raw file when it is stored in strips. Fujifilm's files and others are
planned, in the order the [roadmap](https://github.com/kuolas/raw-files/blob/master/docs/ROADMAP.md#formats) gives.

Where this page says *my own*, it is me, Alvaro Kuolas, who maintains
raw-files. raw-files is checked on public sample files from
[raw.pixls.us](https://raw.pixls.us/) and Wikimedia Commons, and on
files of my own, from Nikon, Sony and Canon cameras. Each format's test data
lists them:
[NEF](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/test-data.md#2-what-is-committed-and-what-is-downloaded),
[ARW](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/test-data.md#2-what-is-committed-and-what-is-downloaded),
[JPEG](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/test-data.md#2-the-sample-files),
[TIFF](https://github.com/kuolas/raw-files/blob/master/docs/formats/tiff/test-data.md#2-the-built-files),
[DNG](https://github.com/kuolas/raw-files/blob/master/docs/formats/dng/test-data.md#the-sample-files),
[CR3](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/test-data.md#which-files-are-samples) and
[CR2](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr2/test-data.md#which-files-are-samples).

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
        let bytes = file.read_preview(&preview)?;
        println!("a {} preview of {} bytes", preview.size(), bytes.len());
    }
    Ok(())
}
```

The [API documentation](https://docs.rs/raw-files) has more examples.

## Safe on untrusted files

A damaged or hostile file gets a result, never a panic: an error, or a
value that holds what is sound. raw-files holds no unsafe code. The
[API documentation](https://docs.rs/raw-files/latest/raw_files/#guarantees)
lists every guarantee, such as the caps on the memory a file can ask
for.

## Install

raw-files is on [crates.io](https://crates.io/crates/raw-files):

```sh
cargo add raw-files
```

It needs Rust 1.95 or later, and depends on no other crate.

The raw data of Nikon's High Efficiency and High Efficiency\* files needs the
Cargo feature `jpeg-xs`, which is off by default. [Patents](#patents) says why:

```sh
cargo add raw-files --features jpeg-xs
```

## Get involved

- **Found a bug or want a feature?** Open an
  [issue](https://github.com/kuolas/raw-files/issues/new/choose).
- **Want to try raw-files on your own photos?** A test runs it over a
  folder of your camera files. It prints totals only, tied to no file,
  so its output can go into an issue.
  [docs/TESTING.md](https://github.com/kuolas/raw-files/blob/master/docs/TESTING.md#the-local-corpus-test) shows how.
- **Found a security problem?** Please don't open a public issue; see
  [SECURITY.md](https://github.com/kuolas/raw-files/blob/master/SECURITY.md).
- **Want to contribute code or docs?** Read [CONTRIBUTING.md](https://github.com/kuolas/raw-files/blob/master/CONTRIBUTING.md).

Everyone taking part is expected to follow the
[Code of Conduct](https://github.com/kuolas/raw-files/blob/master/CODE_OF_CONDUCT.md).

## Documentation

- [API documentation](https://docs.rs/raw-files): every type, with
  examples and the guarantees.
- [Roadmap](https://github.com/kuolas/raw-files/blob/master/docs/ROADMAP.md): what raw-files aims for and what comes
  next.
- [Format notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/README.md): what NEF, ARW, CR3, CR2, DNG, camera
  JPEG and TIFF files hold, and where each fact comes from.
- [CHANGELOG.md](https://github.com/kuolas/raw-files/blob/master/CHANGELOG.md): what changed in each release.
- For working on raw-files: [CONTRIBUTING.md](https://github.com/kuolas/raw-files/blob/master/CONTRIBUTING.md),
  [docs/TESTING.md](https://github.com/kuolas/raw-files/blob/master/docs/TESTING.md),
  [docs/ARCHITECTURE.md](https://github.com/kuolas/raw-files/blob/master/docs/ARCHITECTURE.md) and the
  [decision records](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/README.md).

## Acknowledgments

- **Phil Harvey**, the creator of [ExifTool](https://exiftool.org/).
  raw-files learned most of what the format notes record of the Nikon,
  Sony and Canon MakerNotes from its published tag documentation. Its Perl
  source was read to settle facts the documentation left open, but not for
  Canon's. The program, run on the sample files as an independent reader, has
  checked what raw-files reads again and again. None of its code or tables is
  in raw-files, which is written from the notes under its clean-room rule
  ([ADR013](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr013-clean-room-and-third-party-code.md)).
- The **exiv2** project. The notes also draw on its
  [MakerNote documentation](https://exiv2.org/makernote.html), and its
  source was read as ExifTool's was. Its metadata listings on
  raw.pixls.us say which version of a block each body writes.
- **Laurent Clévy**, for the
  [NEF file format notes](http://lclevy.free.fr/nef/). They are the
  backbone of what the notes record of the NEF container: its byte
  order, its IFD tree and where its previews sit. His notes on
  [Sony's raw files](https://github.com/lclevy/sony_raw) and on
  [CR3](https://github.com/lclevy/canon_cr3) serve the ARW and the CR3
  pages the same way.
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
  ([ADR013](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr013-clean-room-and-third-party-code.md)).
- [**raw.pixls.us**](https://raw.pixls.us/) and the photographers who
  gave their raw files to it under CC0. The public samples that CI
  downloads, and that the format notes cite file by file, are theirs.
- [**RawDB**](https://rawdb.dnglab.org/), the sample site of the dnglab
  project. CI takes many of those samples from it when raw.pixls.us is
  down.
- **Wikimedia Commons** and the photographers whose camera JPEGs check
  the JPEG reader, under CC0, public-domain dedications and CC BY
  licenses. [`tests/samples.tsv`](https://github.com/kuolas/raw-files/blob/master/tests/samples.tsv) names each author
  whose license asks for credit.

## Trademarks

Nikon and NEF, Sony and ARW, Canon, CR3 and CR2, Hasselblad, and the other camera
and format names in this repository are trademarks of their owners. raw-files
is an independent project. It is not affiliated with, endorsed by or sponsored
by Nikon, Sony, Canon, Hasselblad or any other camera maker. The formats it
reads are described from public sources and public sample files, as the
format notes record.

## Patents

I give raw-files away free of charge, under the GPL. The GPL covers the
rights of the people who wrote it. It cannot cover patents that others
hold.

One format is known to raise the question. Nikon's High Efficiency raw
data is a form of JPEG XS, a standard with a patent pool that charges
license fees. Whether that concerns you depends on where you live and on
what you do with the software. A commercial product has more reason to
ask.

So the decoder for it is off by default. The Cargo feature `jpeg-xs`
turns it on. Without it, raw-files still reads the previews and metadata
of these files.

[docs/PATENTS.md](https://github.com/kuolas/raw-files/blob/master/docs/PATENTS.md)
says what is known. None of this is legal advice.

## License

Copyright (C) 2026 Alvaro Kuolas and the raw-files contributors.

raw-files is free software: you can redistribute it and/or modify it
under the terms of the GNU General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option)
any later version. It is distributed in the hope that it will be useful,
but WITHOUT ANY WARRANTY; without even the implied warranty of
MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See
[LICENSE](https://github.com/kuolas/raw-files/blob/master/LICENSE) for the full text.

raw-files takes the license of the projects it studied: most of the
readers whose documentation and source it read for facts are under the
GPL or the LGPL, and GPL-3.0 is a license all of them can meet (the
license decision, [ADR002](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr002-license-mit-or-apache-2.md)).
Releases up to 0.10.0, and the repository before the change, were
published under MIT OR Apache-2.0, and copies of them keep those terms.

Any contribution you submit for inclusion in raw-files is licensed under
the same terms, GPL-3.0-or-later, without any additional terms or
conditions; a contribution offered under other terms cannot be accepted.
