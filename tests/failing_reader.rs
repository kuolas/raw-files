// SPDX-License-Identifier: GPL-3.0-or-later

//! A reader that fails gives an I/O error, and is never taken for damage in
//! the file.
//!
//! Damage costs only the part of a file it touches, so the library passes
//! over it at many places (ADR011). A disk or a network share that fails for a
//! moment must not look like that, or a program would show a file with values
//! missing as if the camera had not recorded them.
//!
//! So each file here is read through a reader that fails once: at the first
//! call the library makes of it, then at the second, and so on to the last. A
//! call is a `read` or a `seek`. Every other call succeeds, so a failure that
//! was passed over would show as a call that succeeds. The same is done for
//! opening the file and for each kind of read of the open handle.
//!
//! The library caches the last few blocks of 64 KiB. In a small file, one read
//! would serve every directory. So the parts of these files lie farther apart
//! than that where their builder can place them ([`TiffBuilder::apart`]).

mod support;

use std::cell::Cell;
use std::fmt::Debug;
use std::io::{self, Cursor, Read, Seek, SeekFrom};

use raw_files::{CameraFile, Error, ErrorKind, Opcode};
use support::arw::arw4_file;
use support::built_raw::{RawFile, words};
use support::cr3::{self, BoxBuilder};
use support::dng::dng_file_in;
use support::high_efficiency::{HighEfficiency, Precinct};
use support::jpeg_files::{MAIN, Z9Mode, camera_jpeg_with_metadata, z9_jpeg};
use support::lossless_jpeg::LosslessJpeg;
use support::nef::z9_file_in;
use support::nikon_codes::{LOSSLESS_14, encode, lossless_block};
use support::packed::{Packed, in_two_fields};
use support::raw_dng::{Cut, RawDng, opcode_list};
use support::sony_arw1::Bits;
use support::sony_blocks::{self, USUAL_KNOTS};
use support::sony_private::{BLACK_LEVEL, EncryptedBlock, KEY};
use support::tiff_builder::{Order, SHORT, TiffBuilder};
use support::tiff_picture;

/// The length of the blocks that the library caches.
const BLOCK: u64 = 64 * 1024;

/// Which call of a reader fails, counted from 0, and how many there were.
struct Calls {
    made: Cell<usize>,
    fails_at: Cell<Option<usize>>,
}

impl Calls {
    fn new() -> Self {
        Self {
            made: Cell::new(0),
            fails_at: Cell::new(None),
        }
    }

    /// Counts from 0 again, up to the call `fails_at`, which fails.
    fn restart(&self, fails_at: Option<usize>) {
        self.made.set(0);
        self.fails_at.set(fails_at);
    }

    /// One call: it fails when it is the one to fail.
    fn make(&self) -> io::Result<()> {
        let call = self.made.replace(self.made.get() + 1);
        if self.fails_at.get() == Some(call) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }
}

/// A reader over bytes in memory whose calls `Calls` counts and fails.
struct FailsOnce<'a> {
    inner: Cursor<&'a [u8]>,
    calls: &'a Calls,
}

impl Read for FailsOnce<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.calls.make()?;
        self.inner.read(buf)
    }
}

impl Seek for FailsOnce<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.calls.make()?;
        self.inner.seek(to)
    }
}

type Handle<'a> = CameraFile<FailsOnce<'a>>;

/// Opens the file `bytes` through a reader whose calls are `calls`.
fn open<'a>(bytes: &'a [u8], calls: &'a Calls) -> Result<Handle<'a>, Error> {
    CameraFile::from_reader(FailsOnce {
        inner: Cursor::new(bytes),
        calls,
    })
}

/// Checks that `result` is the error of the call `failed`, and that the
/// library made no call after it.
#[track_caller]
fn assert_failed<T>(result: Result<T, Error>, calls: &Calls, failed: usize, what: &str) {
    let Err(error) = result else {
        panic!("{what}: the failure of call {failed} was passed over");
    };
    assert_eq!(error.kind(), ErrorKind::Io, "{what}, call {failed}");
    let error = io::Error::from(error);
    assert_eq!(error.kind(), io::ErrorKind::PermissionDenied, "{what}");
    assert_eq!(calls.made.get(), failed + 1, "{what}: a call after it");
}

/// Fails each call that opening `bytes` makes. Returns how many there are.
fn fail_each_call_of_opening(bytes: &[u8], what: &str) -> usize {
    let calls = Calls::new();
    open(bytes, &calls).unwrap_or_else(|error| panic!("{what}: {error}"));
    let count = calls.made.get();
    for failed in 0..count {
        calls.restart(Some(failed));
        assert_failed(open(bytes, &calls).map(drop), &calls, failed, what);
    }
    count
}

/// Fails each call that `read` makes of a file just opened from `bytes`, so
/// that its cache is as opening leaves it. Then checks that the same handle
/// gives what it would have, since a failure costs nothing but the read it
/// ends. Returns how many calls there are.
fn fail_each_call_of<T: PartialEq + Debug>(
    bytes: &[u8],
    what: &str,
    read: impl Fn(&Handle<'_>) -> Result<T, Error>,
) -> usize {
    let calls = Calls::new();
    let file = open(bytes, &calls).unwrap();
    calls.restart(None);
    let whole = read(&file).unwrap_or_else(|error| panic!("{what}: {error}"));
    let count = calls.made.get();
    for failed in 0..count {
        calls.restart(None);
        let file = open(bytes, &calls).unwrap();
        calls.restart(Some(failed));
        assert_failed(read(&file), &calls, failed, what);
        assert!(read(&file).unwrap() == whole, "{what}, after {failed}");
    }
    count
}

/// A builder of a file in byte order `order` whose every part takes a read of
/// its own.
fn apart(order: Order) -> TiffBuilder {
    let mut builder = TiffBuilder::new(order);
    builder.apart(BLOCK);
    builder
}

/// A small CR3 with a block between each two of its boxes.
fn cr3_apart() -> Vec<u8> {
    let mut boxes: Vec<BoxBuilder> = Vec::new();
    for found in cr3::cr3() {
        let gap = vec![0; usize::try_from(BLOCK).unwrap()];
        boxes.extend([found, BoxBuilder::new(b"free").with(&gap)]);
    }
    cr3::place(&mut boxes);
    cr3::file(&boxes)
}

/// A file of each format, by its name.
fn files() -> Vec<(&'static str, Vec<u8>)> {
    let order = Order::Big;
    vec![
        ("a NEF", z9_file_in(apart(order), 8, order).0.bytes),
        ("an ARW", arw4_file(Order::Little, 1).0.bytes),
        ("a DNG", dng_file_in(apart(order), "Google").bytes),
        ("a CR3", cr3_apart()),
        ("a JPEG", camera_jpeg_with_metadata(order).0.bytes),
        (
            "a Nikon JPEG",
            z9_jpeg(order, order, Z9Mode::Fx, MAIN, false).built.bytes,
        ),
        (
            "a TIFF picture",
            tiff_picture::sample("DSCompany", "Example").bytes(),
        ),
    ]
}

/// Files whose raw data is decoded, by the name of its layout. Each place that
/// reads samples from a file reads those of one of them.
fn raw_files() -> Vec<(&'static str, Vec<u8>)> {
    let mut files = nikon_raw_files();
    files.extend(sony_raw_files());
    files.extend(dng_raw_files());
    files
}

/// The samples of a small image, in rows of 16.
fn samples() -> Vec<u16> {
    (100..228).collect()
}

/// More samples of 12 bits than a decoder reads at a time, 1 MiB of them.
fn many_samples() -> Vec<u16> {
    (0..800_000_u32)
        .map(|at| (at * 1_237 % 4_093) as u16)
        .collect()
}

fn nikon_raw_files() -> Vec<(&'static str, Vec<u8>)> {
    let values: Vec<i32> = samples().into_iter().map(i32::from).collect();
    let compressed = RawFile::nikon_compressed(
        Order::Big,
        (16, 8),
        14,
        encode(&values, 16, LOSSLESS_14, None).bytes(),
        lossless_block(Order::Big),
    );
    // Every two places of luma and their chroma take 6 bytes.
    let small = RawFile {
        bits: 12,
        compression: Some(34713),
        ..RawFile::nikon(Order::Little, (16, 8), vec![vec![0x55; 16 * 3 * 4]; 2])
    };
    let packed = Packed::Uncompressed12;
    let mut files = vec![
        ("Nikon's compression", compressed.build()),
        ("Nikon's small raw", small.build()),
        ("packed samples", packed.file(&samples(), 16, 3).build()),
        (
            "packed samples in a long row",
            packed.file(&many_samples(), 800_000, 1).build(),
        ),
        (
            "packed samples in two fields",
            in_two_fields(&samples(), 16, 3).build(),
        ),
    ];
    // A build without the feature reads none of its data. Filler sets the precincts
    // farther apart than a block, so each header is a read of its own, and so is that
    // of the second slice.
    if cfg!(feature = "jpeg-xs") {
        let mut precinct = Precinct::new([1; 8]);
        precinct.filler = BLOCK as usize + 1;
        let high_efficiency = RawFile {
            compression: Some(34713),
            ..RawFile::nikon(
                Order::Little,
                (40, 72),
                vec![HighEfficiency::new((40, 72), &precinct).write().bytes],
            )
        };
        files.push(("High Efficiency", high_efficiency.build()));
    }
    files
}

fn sony_raw_files() -> Vec<(&'static str, Vec<u8>)> {
    // The encrypted directory, which holds the levels, lies in a block of its
    // own, past the samples.
    let encrypted = |at| {
        Some(EncryptedBlock::new(
            at,
            KEY,
            &[(BLACK_LEVEL, SHORT, &[512; 4])],
        ))
    };
    let halves = samples()
        .chunks(64)
        .map(|half| words(Order::Little, half))
        .collect();
    let in_words = RawFile {
        encrypted: encrypted(200_001),
        ..RawFile::sony((16, 8), halves)
    };
    let tile = vec![1_000; 512 * 512];
    let tiles = RawFile {
        encrypted: encrypted(2_000_001),
        ..RawFile::sony_lossless((512, 512), vec![LosslessJpeg::sony_tile().encode(&tile)])
    };
    // Two of luma and one of each chroma for every two places.
    let units = LosslessJpeg::sony_ycbcr_tile((2, 1)).encode(&vec![1_000; 512 * 512 * 2]);
    let ycbcr = RawFile::sony_ycbcr((512, 512), [2, 1], vec![units]);
    let blocks = RawFile::sony_compressed((64, 2), sony_blocks::encode(&samples()), USUAL_KNOTS);
    let arw1: Vec<u16> = (100..356).collect();
    let arw1 = RawFile::sony_arw1((16, 16), Bits::of(&arw1, 16).bytes_with_end());
    vec![
        ("words in two strips", in_words.build()),
        ("Sony's lossless tiles", tiles.build()),
        ("Sony's lossless YCbCr", ycbcr.build()),
        ("Sony's lossy compression", blocks.build()),
        ("the first ARW files' compression", arw1.build()),
    ]
}

fn dng_raw_files() -> Vec<(&'static str, Vec<u8>)> {
    let stream = |width| LosslessJpeg {
        width,
        sampling: vec![0x11],
        ..LosslessJpeg::sony_tile()
    };
    let tiles = RawDng {
        table: Some((0..256).collect()),
        ..RawDng::new(Order::Big, &samples(), 16, Cut::Tiles(8, 8), &stream(8), 0)
    };
    let long = RawDng::new(
        Order::Big,
        &many_samples(),
        1_000,
        Cut::Strips(800),
        &stream(1_000),
        0,
    );
    assert!(long.pieces[0].len() > 1024 * 1024, "it takes two reads");
    let packed = RawDng::uncompressed(Order::Big, &samples(), 16, Cut::Strips(3), 12, 0);
    // OpcodeList2, past the strips.
    let opcodes = opcode_list(&[Opcode::new(9, [1, 3, 0, 0], vec![7; 40])]);
    let packed = packed.build_with(|builder, ifd| {
        let list = builder.blob_at(300_000, &opcodes);
        builder.undefined_blob(ifd, 0xC741, list);
    });
    vec![
        ("a DNG's lossless JPEG", tiles.build()),
        ("a DNG's long lossless JPEG", long.build()),
        ("a DNG's packed samples", packed),
    ]
}

#[test]
fn a_failure_while_a_file_is_opened_is_an_io_error() {
    for (what, bytes) in files() {
        let calls = fail_each_call_of_opening(&bytes, what);
        // The length, then a seek and a read at least.
        assert!(calls >= 3, "{what}: {calls} calls");
    }
    for (what, bytes) in raw_files() {
        fail_each_call_of_opening(&bytes, what);
    }
}

#[test]
fn a_failure_while_a_value_is_read_is_an_io_error() {
    for (what, bytes) in files() {
        let entries = CameraFile::from_bytes(&bytes).unwrap().entries().clone();
        let mut calls = 0;
        for entry in &entries {
            let what = format!("{what}, tag {:#06X}", entry.tag());
            calls += fail_each_call_of(&bytes, &what, |file| file.read_value(entry));
        }
        // Opening one of the other files leaves every value cached.
        assert!(calls > 0 || !matches!(what, "a NEF" | "a DNG"), "{what}");
    }
}

#[test]
fn a_failure_while_a_preview_is_read_is_an_io_error() {
    for (what, bytes) in files() {
        let file = CameraFile::from_bytes(&bytes).unwrap();
        assert!(!file.previews().is_empty(), "{what}");
        for preview in file.previews() {
            let calls = fail_each_call_of(&bytes, what, |file| file.read_preview(preview));
            assert_eq!(calls, 2, "{what}: a seek and a read");
        }
    }
}

#[test]
fn a_failure_while_a_box_is_read_is_an_io_error() {
    let bytes = cr3_apart();
    for found in CameraFile::from_bytes(&bytes).unwrap().boxes() {
        let what = found.box_type().to_string();
        let calls = fail_each_call_of(&bytes, &what, |file| file.read_box(found));
        assert_eq!(calls, 2, "{what}: a seek and a read");
    }
}

#[test]
fn a_failure_while_raw_data_is_decoded_is_an_io_error() {
    for (what, bytes) in raw_files() {
        let calls = fail_each_call_of(&bytes, what, |file| {
            let image = file.read_raw_image()?;
            assert!(image.is_some(), "{what}");
            Ok(image)
        });
        // A seek and a read, for the samples at least.
        assert!(calls >= 2, "{what}: {calls} calls");
        let of_frame = fail_each_call_of(&bytes, what, |file| {
            file.read_raw_frame(&file.raw_frames()[0])
        });
        assert_eq!(of_frame, calls, "{what}");
    }
}
