// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the whole open path on damaged RAW and JPEG files, through the
//! public API; this file holds no code of the reader itself.
//!
//! A RAW library often meets truncated and corrupted files, and must
//! answer each with a result, never a panic (ADR008). The unit tests of
//! the TIFF reader hold the walk to that; the tests here hold everything
//! that opening a file runs after it to the same rule: the detection of
//! the format, the preview finder, and the metadata reader, whose values
//! come from tags all over the file.
//!
//! They damage five kinds of file:
//!
//! - files built in code that carry every metadata tag the readers read,
//!   each in both byte orders: the NEF layouts of a Nikon Z 9, a Z6III on
//!   a 1:1 crop, a D300 and a D1H, from `tests/support/nef.rs`, the Z 9's
//!   also with its MakerNote in the other byte order from the file's; and
//!   an ILCE-7M4's ARW 4, from `tests/support/arw.rs`;
//! - thirteen of the JPEG layouts of `tests/support/jpeg_files.rs`, the
//!   eleven with a TIFF structure or an MPF index in both byte orders.
//!   Every Nikon and Sony camera's JPEG of that file is among them, but
//!   the RX100 IV's and the ILCE-6000's;
//! - the two small CR3 files of `tests/support/cr3.rs`, one with JPEG pictures
//!   and one with HEVC;
//! - the two small CR2 files of `tests/support/cr2.rs`, one with a large thumbnail
//!   behind its JPEG picture. They are whole, raw data included;
//! - twelve of the real files committed in `tests/fixtures/`, which its
//!   README lists: the Z 9's three NEF files and four JPEG files, frame 4
//!   of the D600 session and its JPEG, and the three files of the
//!   D600's JPEG sizes. They hold a camera's own layout of tags, where
//!   the built files only imitate it. Frame 4 stands for the session's
//!   other frames, which share its layout, and keeps the sweeps short.
//!
//! They cut each file at every length, and overwrite each byte in turn
//! with 0x00, 0xFF and its complement.
//!
//! Each damaged file is opened as a caller would open it, with
//! [`CameraFile::from_bytes`], which reads through the same source and block
//! cache as [`CameraFile::from_reader`]. Opening may fail; when it does not,
//! every getter of the metadata is read, every fraction is shown, reduced
//! and turned into a decimal, the capture time is shown and taken apart,
//! the focus point is shown and scaled onto a small frame and onto its
//! own, and every preview is read, so that a panic anywhere on the way is
//! caught. So is every box of a file built from boxes.
//! Tests run with debug assertions, so an arithmetic overflow panics too.
//!
//! The ARW 4 file is 65,780 bytes, most of them the zeros before its two
//! lossless raw tiles, which sit at a fixed offset, and the tiles
//! themselves. Nothing reads those bytes when the file is opened: the tiles
//! are raw data, which the preview finder passes over by its tags. So the
//! ARW 4 file is cut at every length and overwritten byte by byte only up
//! to the end of what the builder lays out before them (the header, the
//! IFDs, their values and the JPEG stubs), and cut at a few lengths past
//! that: in the zeros, at each tile's start and around it, and just short
//! of the end. That keeps the whole file to a few seconds in a debug build.
//!
//! The seven stripped JPEG files are 69,998 bytes each for the Z 9 and
//! 69,876 bytes each for the D600, most of them the camera's Exif segment of
//! 65,536 bytes, kept whole so that no offset in it moves. Three spans of
//! it are zeros, which nothing parses when the file is opened, and a fourth
//! in the D600's: the value of the MakerNote's ShotInfo entry, 35,785 bytes
//! on the Z 9 and 10,494 on the D600, an enciphered block that no reader
//! reads, which the stripping zeroed; the zeros after IFD1's stub
//! thumbnail, up to the length IFD1 declares for it, 10,559 to 12,664 bytes
//! on the Z 9 and 8,975 to 9,017 on the D600, and on the D600 the zeros
//! after the stub of the MakerNote's preview, up to the length its
//! PreviewIFD declares for it, 24,821 to 24,941 bytes, which the stripping
//! wrote, and which the preview finder never reaches, as it stops at the
//! stub's frame header, and reading the preview copies without looking at
//! them; and the zeros the camera wrote after IFD1's length, up to the end
//! of the segment, 12,876 to 14,981 bytes on the Z 9 and 16,865 to 16,952
//! on the D600, at which no offset points and which the walk over the
//! segments steps over by the segment's length. So each of the seven is
//! cut at every length, and overwritten byte by byte everywhere but in those
//! spans, which the test finds from the file's own structure
//! ([`stripped_jpeg_unread`]) and checks are zeros: every segment header,
//! every IFD, every value a reader reads, the MPF segment and every stub
//! are still overwritten. That keeps the seven files to about two minutes
//! of work in a debug build, most of the run; overwriting every byte of
//! three of the Z 9 files alone took more than two minutes. The work is
//! cut into chunks that the machine's threads share ([`sweep`]), so on a
//! machine of many threads the run takes seconds.
//!
//! Every other file is swept whole: the three stripped Z 9 NEF files are
//! 4,270 bytes each and the two D600 frames' NEF files 2,452 bytes each,
//! their raw data replaced by 64 bytes, and the largest JPEG file built in
//! code, the one with zeros after its end, is 4,218 bytes.
//!
//! A last test damages one value only, the capture time, in each of the
//! RAW files, and checks that the file gives every other value exactly as the
//! undamaged file does: damage to one value costs only that value
//! (ADR011).

mod support;

use std::fmt::Write as _;
use std::hint::black_box;
use std::num::NonZeroUsize;
use std::ops::Range;
use std::panic;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use raw_files::{
    CameraFile, DateTime, Entry, FileBox, Focus, FocusLayout, FocusPoints, Limits, Metadata,
    Rational, SignedRational, Size, Value,
};
use support::arw::{ARW4_FULL_SIZE_JPEG, arw4_file};
use support::cr2::{cr2, cr2_with_large_thumbnail};
use support::cr3;
use support::fixtures::{
    D600_7856_MEDIUM_JPEG, D600_7856_NEF, D600_7858_SMALL_JPEG, D600_FRAME_4_JPEG, Z9_1X1,
    Z9_16X9_JPEG, Z9_DX, Z9_DX_JPEG, Z9_FX_JPEG, Z9_PINPOINT, Z9_PINPOINT_JPEG, d600_frame,
    read_fixture,
};
use support::jpeg_files::{
    CAMERA_MAKE, ILCE7M3_MAIN, MAIN, Z9Mode, a100_jpeg, camera_jpeg, camera_jpeg_with_metadata,
    d1h_jpeg, d70_jpeg, d5300_jpeg, exif_jpeg, ilce7m3_jpeg, ilce7m4_jpeg, padded_jpeg, plain_jpeg,
    z9_jpeg,
};
use support::jpeg_stub::stub;
use support::nef::{
    d1h_file, d300_file, d300_file_with_blobs, d300_thumbnail, z6iii_file, z9_file, z9_file_with,
};
use support::tiff_builder::{ORDERS, Order};

/// A fixture to damage: its name for failure messages, its bytes, and how
/// far into it the byte-by-byte damage goes.
struct Fixture {
    name: String,
    bytes: Vec<u8>,
    /// The bytes before this offset are cut at every length and
    /// overwritten one by one, but those of [`Fixture::unread`]; past it,
    /// only [`Fixture::more_lengths`] are tried.
    sweep_end: usize,
    /// Lengths past `sweep_end` to cut the file at.
    more_lengths: Vec<usize>,
    /// Spans before `sweep_end` that are cut at every length but not
    /// overwritten: bytes no reader parses, such as the zeros in a
    /// camera's stripped JPEG ([`stripped_jpeg_unread`]) or the D300
    /// fixture's thumbnail, whose pixels are read only as they are.
    unread: Vec<Range<usize>>,
}

/// The Z 9 fixture, with IFD0's Orientation 8, in both byte orders, and
/// with its MakerNote in the other byte order from the file's; the Z6III
/// and the D300 fixtures, with Orientation 8, in both byte orders; the D1H
/// fixture, which records no orientation, in both byte orders; the
/// ARW 4 fixture, with Orientation 8, in both byte orders; the seven files
/// stripped from my own Z 9 shots, as they are committed: three NEF
/// files, in DX and 1:1 crop modes and in pinpoint AF, and four JPEG
/// files, in FX, in DX and 16:9 crop modes and in pinpoint AF; frame 4 of
/// my own D600 session, its NEF and its JPEG, and frame 7856's NEF and
/// Medium JPEG and frame 7858's Small JPEG of my own D600, as they are
/// committed; and the JPEG files: without Exif,
/// with zeros after its end, and, in both byte orders, with an Exif
/// segment, a camera's with every value the metadata reads, a camera's
/// with a JFIF segment first, whose Exif segment holds only the
/// orientation and the thumbnail, the Nikon JPEGs of a Z 9 in FX and on a
/// 1:1 crop, of a D5300, of a D70 and laid out as a D1H's would be, and
/// the Sony JPEGs of an ILCE-7M3, an ILCE-7M4 and a DSLR-A100; the two small
/// CR3 files; and the two small CR2 files.
fn fixtures() -> Vec<Fixture> {
    let mut fixtures = Vec::new();
    for order in ORDERS {
        let bytes = z9_file(order, 8).bytes;
        fixtures.push(Fixture {
            name: format!("Z 9, {order:?}"),
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: Vec::new(),
            bytes,
        });
    }
    for (order, makernote_order) in [(Order::Little, Order::Big), (Order::Big, Order::Little)] {
        let bytes = z9_file_with(order, 8, makernote_order).0.bytes;
        fixtures.push(Fixture {
            name: format!("Z 9, {order:?}, MakerNote {makernote_order:?}"),
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: Vec::new(),
            bytes,
        });
    }
    for order in ORDERS {
        let bytes = z6iii_file(order, 8).bytes;
        fixtures.push(Fixture {
            name: format!("Z6III, {order:?}"),
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: Vec::new(),
            bytes,
        });
    }
    for order in ORDERS {
        let (built, blobs) = d300_file_with_blobs(order, 8);
        let start = usize::try_from(built.blob_offset(blobs.thumbnail)).unwrap();
        let thumbnail = Range {
            start,
            end: start + d300_thumbnail().len(),
        };
        let bytes = built.bytes;
        fixtures.push(Fixture {
            name: format!("D300, {order:?}"),
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: vec![thumbnail],
            bytes,
        });
    }
    for order in ORDERS {
        let bytes = d1h_file(order).bytes;
        fixtures.push(Fixture {
            name: format!("D1H, {order:?}"),
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: Vec::new(),
            bytes,
        });
    }
    for order in ORDERS {
        let (built, blobs) = arw4_file(order, 8);
        let at = |offset: u64| usize::try_from(offset).unwrap();
        // IFD2's JPEG is the last blob the builder lays out before the
        // tiles, which it places at their own offset.
        let ifd2_jpeg = blobs.ifd2_jpeg.unwrap();
        let laid_out = at(built.blob_offset(ifd2_jpeg)) + stub(ARW4_FULL_SIZE_JPEG).len();
        let tiles: Vec<usize> = blobs
            .raw
            .iter()
            .map(|&tile| at(built.blob_offset(tile)))
            .collect();
        assert!(laid_out < tiles[0], "ARW 4, {order:?}: the tiles come last");
        let len = built.bytes.len();
        let mut more_lengths = vec![(laid_out + tiles[0]) / 2, len - 1, len];
        for &tile in &tiles {
            more_lengths.extend([tile - 1, tile, tile + 1]);
        }
        fixtures.push(Fixture {
            name: format!("ARW 4, {order:?}"),
            bytes: built.bytes,
            sweep_end: laid_out,
            more_lengths,
            unread: Vec::new(),
        });
    }
    for (name, file) in [
        ("Z 9 DX, stripped", Z9_DX.to_owned()),
        ("Z 9 1:1, stripped", Z9_1X1.to_owned()),
        ("Z 9 pinpoint, stripped", Z9_PINPOINT.to_owned()),
        ("D600 frame 4, stripped", d600_frame(4)),
        ("D600 frame 7856, stripped", D600_7856_NEF.to_owned()),
    ] {
        let bytes = read_fixture(&file);
        fixtures.push(Fixture {
            name: name.to_owned(),
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: Vec::new(),
            bytes,
        });
    }
    for (name, file) in [
        ("Z 9 FX JPEG, stripped", Z9_FX_JPEG),
        ("Z 9 DX JPEG, stripped", Z9_DX_JPEG),
        ("Z 9 16:9 JPEG, stripped", Z9_16X9_JPEG),
        ("Z 9 pinpoint JPEG, stripped", Z9_PINPOINT_JPEG),
        ("D600 frame 4 JPEG, stripped", D600_FRAME_4_JPEG),
        (
            "D600 frame 7856 Medium JPEG, stripped",
            D600_7856_MEDIUM_JPEG,
        ),
        ("D600 frame 7858 Small JPEG, stripped", D600_7858_SMALL_JPEG),
    ] {
        let bytes = read_fixture(file);
        fixtures.push(Fixture {
            name: name.to_owned(),
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: stripped_jpeg_unread(&bytes),
            bytes,
        });
    }
    let mut jpegs = vec![
        ("JPEG without Exif".to_owned(), plain_jpeg().bytes),
        ("JPEG with padding".to_owned(), padded_jpeg().bytes),
    ];
    for order in ORDERS {
        jpegs.extend([
            (
                format!("JPEG with Exif, {order:?}"),
                exif_jpeg(order).0.bytes,
            ),
            (
                format!("camera JPEG, {order:?}"),
                camera_jpeg_with_metadata(order).0.bytes,
            ),
            (
                format!("camera JPEG, JFIF first, {order:?}"),
                camera_jpeg(order, true).0.bytes,
            ),
            (
                format!("Z 9 JPEG, {order:?}"),
                z9_jpeg(order, order, Z9Mode::Fx, MAIN, false).built.bytes,
            ),
            (
                format!("Z 9 JPEG, 1:1, {order:?}"),
                z9_jpeg(order, order, Z9Mode::Square, (2752, 2752), false)
                    .built
                    .bytes,
            ),
            (
                format!("D5300 JPEG, {order:?}"),
                d5300_jpeg(order).built.bytes,
            ),
            (
                format!("D70 JPEG, {order:?}"),
                d70_jpeg(order, false).0.built.bytes,
            ),
            (
                format!("D1H JPEG, {order:?}"),
                d1h_jpeg(order, CAMERA_MAKE, |_, _| {}).0.built.bytes,
            ),
            (
                format!("ILCE-7M3 JPEG, {order:?}"),
                ilce7m3_jpeg(order, ILCE7M3_MAIN).built.bytes,
            ),
            (
                format!("ILCE-7M4 JPEG, {order:?}"),
                ilce7m4_jpeg(order).built.bytes,
            ),
            (
                format!("A100 JPEG, {order:?}"),
                a100_jpeg(order).built.bytes,
            ),
        ]);
    }
    let canon = [
        ("CR3", cr3::file(&cr3::cr3())),
        ("CR3, HEVC", cr3::file(&cr3::hevc_cr3())),
        ("CR2", cr2().bytes()),
        ("CR2, large thumbnail", cr2_with_large_thumbnail().bytes()),
    ];
    let canon = canon.map(|(name, bytes)| (name.to_owned(), bytes));
    for (name, bytes) in jpegs.into_iter().chain(canon) {
        fixtures.push(Fixture {
            name,
            sweep_end: bytes.len(),
            more_lengths: Vec::new(),
            unread: Vec::new(),
            bytes,
        });
    }
    fixtures
}

/// The spans of a stripped camera JPEG, one of my own Z 9's or the D600's,
/// that hold only zeros and that no reader parses, found from the file's
/// own structure: the value of the MakerNote's ShotInfo entry (tag
/// 0x0091), an enciphered block that no reader reads, zeroed in place by
/// the stripping; the zeros after IFD1's stub thumbnail, up to the length
/// IFD1 declares for it, and, in a MakerNote with a PreviewIFD (tag
/// 0x0011), as the D600's has, the zeros after that preview's stub, up to
/// the length the PreviewIFD declares for it, both of which the stripping
/// kept so that no offset moves; and the zeros the camera wrote after
/// IFD1's length, up to the end of the Exif segment, which no offset in
/// the segment points at. The entries that point at these spans, and the
/// stubs themselves, stay outside them.
///
/// Panics when the file is not laid out as a stripped camera JPEG is, or
/// a span holds a byte that is not zero: a mistake in the fixture.
fn stripped_jpeg_unread(bytes: &[u8]) -> Vec<Range<usize>> {
    // The Exif segment follows SOI, and its TIFF structure follows the
    // segment's marker, its length and `Exif` with two zero bytes. The
    // length, big-endian, counts itself and what follows it, so the
    // segment ends that many bytes after the marker.
    assert_eq!(bytes[..4], [0xFF, 0xD8, 0xFF, 0xE1]);
    assert_eq!(bytes[6..12], *b"Exif\0\0");
    let segment_end = 4 + usize::from(u16::from_be_bytes([bytes[4], bytes[5]]));
    let exif = Tiff::at(bytes, 12);
    let ifd0 = exif.u32(4);
    let ifd1 = exif.u32(ifd0 + 2 + 12 * u32::from(exif.u16(ifd0)));
    let thumbnail = exif.at_offset(exif.field(ifd1, 0x0201));
    let declared = thumbnail + usize::try_from(exif.field(ifd1, 0x0202)).unwrap();
    assert!(declared <= segment_end, "{declared} past {segment_end}");
    // The MakerNote: `Nikon`, a zero byte, its version and two zero bytes,
    // then a TIFF header of its own, from which its offsets count.
    let makernote = exif.field(exif.field(ifd0, 0x8769), 0x927C);
    let at = exif.at_offset(makernote);
    assert_eq!(bytes[at..at + 6], *b"Nikon\0");
    let inner = Tiff::at(bytes, at + 10);
    let makernote_ifd = inner.u32(4);
    let shot_info = inner.at_offset(inner.field(makernote_ifd, 0x0091));
    let shot_info_len = usize::try_from(inner.count(makernote_ifd, 0x0091)).unwrap();
    let mut spans = vec![
        shot_info..shot_info + shot_info_len,
        stub_end(bytes, thumbnail, declared)..declared,
        declared..segment_end,
    ];
    if inner.has(makernote_ifd, 0x0011) {
        let preview_ifd = inner.field(makernote_ifd, 0x0011);
        let preview = inner.at_offset(inner.field(preview_ifd, 0x0201));
        let preview_declared = preview + usize::try_from(inner.field(preview_ifd, 0x0202)).unwrap();
        spans.push(stub_end(bytes, preview, preview_declared)..preview_declared);
    }
    for span in &spans {
        assert!(
            bytes[span.clone()].iter().all(|&byte| byte == 0),
            "{span:?}"
        );
    }
    spans
}

/// Where the stub JPEG that starts at `start` in `bytes` ends: just past
/// its first end-of-image marker, before `declared`, the end of the length
/// declared for it. No other byte pair of a stub is `FF D9`.
fn stub_end(bytes: &[u8], start: usize, declared: usize) -> usize {
    assert_eq!(bytes[start..start + 3], [0xFF, 0xD8, 0xFF]);
    start
        + bytes[start..declared]
            .windows(2)
            .position(|pair| pair == [0xFF, 0xD9])
            .unwrap()
        + 2
}

/// A TIFF structure inside a file: where its header lies, and its byte
/// order, read from that header. Its reads panic past the end of the file,
/// which only [`stripped_jpeg_unread`] makes, on committed fixtures.
struct Tiff<'a> {
    bytes: &'a [u8],
    base: usize,
    little: bool,
}

impl<'a> Tiff<'a> {
    /// The TIFF structure whose header lies at `base` in `bytes`.
    fn at(bytes: &'a [u8], base: usize) -> Self {
        let little = match &bytes[base..base + 2] {
            b"II" => true,
            b"MM" => false,
            order => panic!("no TIFF byte order at {base}: {order:?}"),
        };
        Self {
            bytes,
            base,
            little,
        }
    }

    /// Where `offset`, counted from the header, lies in the file.
    fn at_offset(&self, offset: u32) -> usize {
        self.base + usize::try_from(offset).unwrap()
    }

    /// The SHORT at `offset` from the header.
    fn u16(&self, offset: u32) -> u16 {
        let at = self.at_offset(offset);
        let pair = [self.bytes[at], self.bytes[at + 1]];
        if self.little {
            u16::from_le_bytes(pair)
        } else {
            u16::from_be_bytes(pair)
        }
    }

    /// The LONG at `offset` from the header.
    fn u32(&self, offset: u32) -> u32 {
        let at = self.at_offset(offset);
        let four = self.bytes[at..at + 4].try_into().unwrap();
        if self.little {
            u32::from_le_bytes(four)
        } else {
            u32::from_be_bytes(four)
        }
    }

    /// Where the entry of `tag` lies in the IFD at `ifd`, from the header,
    /// if it has one.
    fn find(&self, ifd: u32, tag: u16) -> Option<u32> {
        (0..u32::from(self.u16(ifd)))
            .map(|index| ifd + 2 + 12 * index)
            .find(|&entry| self.u16(entry) == tag)
    }

    /// Whether the IFD at `ifd` has an entry of `tag`.
    fn has(&self, ifd: u32, tag: u16) -> bool {
        self.find(ifd, tag).is_some()
    }

    /// Where the entry of `tag` lies in the IFD at `ifd`, from the header.
    fn entry(&self, ifd: u32, tag: u16) -> u32 {
        self.find(ifd, tag)
            .unwrap_or_else(|| panic!("no tag {tag:#06X} in the IFD at {ifd}"))
    }

    /// The count of the entry of `tag` in the IFD at `ifd`.
    fn count(&self, ifd: u32, tag: u16) -> u32 {
        self.u32(self.entry(ifd, tag) + 4)
    }

    /// The four-byte field of the entry of `tag` in the IFD at `ifd`, read
    /// as a LONG: the value of a LONG, or the offset of a value stored
    /// outside the entry.
    fn field(&self, ifd: u32, tag: u16) -> u32 {
        self.u32(self.entry(ifd, tag) + 8)
    }
}

/// Opens `bytes` and, when that succeeds, reads everything a caller can
/// read from the file: every value of its metadata, in every form the
/// library gives it, every preview, every entry with its value, shown, and
/// every box.
/// Returns whether the file opened.
///
/// Reading a preview or an entry's value may fail; it must not panic.
fn open_and_read_everything(bytes: &[u8]) -> bool {
    let Ok(file) = CameraFile::from_bytes(bytes) else {
        return false;
    };
    let mut seen = String::new();
    show_metadata(file.metadata(), &mut seen);
    for preview in file.previews() {
        let _ = black_box(file.read_preview(preview));
    }
    let entries = file.entries();
    for &directory in entries.directories() {
        let _ = write!(seen, "{directory} {}", entries.skipped_entries(directory));
    }
    let skipped = entries.skipped_directories();
    let cap = usize::try_from(Limits::default().max_ifds()).unwrap();
    assert!(
        skipped.len() <= cap,
        "{} directories left out",
        skipped.len()
    );
    for skipped in skipped {
        let _ = write!(
            seen,
            "{} {:?} {:?} {}",
            skipped.parent(),
            skipped.tag(),
            skipped.offset(),
            skipped.kind()
        );
    }
    for entry in entries {
        show_entry(entry, &mut seen);
        if let Ok(value) = file.read_value(entry) {
            show_value(&value, &mut seen);
        }
    }
    let mut boxes: Vec<&FileBox> = file.boxes().iter().collect();
    while let Some(file_box) = boxes.pop() {
        let _ = write!(seen, "{file_box:?} {}", file_box.box_type());
        let _ = black_box(file.read_box(file_box));
        boxes.extend(file_box.children());
    }
    black_box(seen);
    true
}

/// Writes everything `entry` says of itself to `out`.
fn show_entry(entry: &Entry, out: &mut String) {
    let _ = write!(
        out,
        "{} {:#06X} {:?} {} {} {} {:?} {entry:?}",
        entry.directory(),
        entry.tag(),
        entry.name(),
        entry.field_type(),
        entry.count(),
        entry.value_len(),
        entry.byte_range(),
    );
}

/// Writes `value` to `out` in the forms the library gives it: its type,
/// its length, its bytes' length and its text where it has them, and its
/// short form, cut by default and at no value. The value itself goes to
/// `black_box` rather than through `Debug`: a MakerNote's is a hundred
/// kilobytes, written for every damaged copy.
fn show_value(value: &Value, out: &mut String) {
    let _ = write!(
        out,
        "{} {} {} {:?} {:?} {} {:.0}",
        value.field_type(),
        value.len(),
        value.is_empty(),
        value.as_bytes().map(<[u8]>::len),
        value.to_text(),
        value.display(),
        value.display(),
    );
    black_box(value);
}

/// Writes every value of `metadata` to `out`, through every getter and in
/// every form the library offers: each fraction shown, reduced and as a
/// decimal; the capture time shown and taken apart; the focus point and
/// the focus points shown, and scaled onto a small frame and onto their
/// own; and the layout of the body's points shown.
fn show_metadata(metadata: &Metadata, out: &mut String) {
    let _ = write!(
        out,
        "{:?} {:?} {:?} {:?}",
        metadata.camera().recorded_make(),
        metadata.camera().recorded_model(),
        metadata.camera().serial_number(),
        metadata.orientation()
    );
    if let Some(time) = metadata.capture_time() {
        let _ = write!(
            out,
            " {time} {}-{}-{} {}:{}:{} {} {:?}",
            time.year(),
            time.month(),
            time.day(),
            time.hour(),
            time.minute(),
            time.second(),
            time.nanosecond(),
            time.offset_minutes()
        );
    }
    let exposure = metadata.exposure();
    let _ = write!(out, " {:?}", exposure.iso());
    for fraction in [
        exposure.exposure_time(),
        exposure.f_number(),
        exposure.focal_length(),
    ] {
        show_fraction(fraction, out);
    }
    show_signed_fraction(exposure.exposure_bias(), out);
    let lens = metadata.lens();
    let _ = write!(
        out,
        " {:?} {:?} {:?}",
        lens.recorded_make(),
        lens.recorded_model(),
        lens.serial_number()
    );
    for fraction in [
        lens.min_focal_length(),
        lens.max_focal_length(),
        lens.f_number_at_min_focal_length(),
        lens.f_number_at_max_focal_length(),
    ] {
        show_fraction(fraction, out);
    }
    for size in [metadata.raw_size(), metadata.image_size()]
        .into_iter()
        .flatten()
    {
        let _ = write!(out, " {}x{}", size.width, size.height);
    }
    if let Some(focus) = metadata.focus_points().and_then(FocusPoints::primary_focus) {
        show_focus(focus, out);
        // Placed on a small preview's frame, and on its own, which scales
        // by one.
        for frame in [SMALL_FRAME, focus.frame()] {
            if let Ok(scaled) = focus.scaled_to(frame) {
                show_focus(scaled, out);
            }
        }
    }
    if let Some(points) = metadata.focus_points() {
        show_focus_points(points, out);
        // Placed on a small preview's frame, and on its own, as the focus
        // is.
        for frame in [SMALL_FRAME, points.frame()] {
            if let Ok(scaled) = points.scaled_to(frame) {
                show_focus_points(&scaled, out);
            }
        }
    }
    if let Some(layout) = metadata.focus_layout() {
        show_focus_layout(layout, out);
    }
}

/// A small preview's frame, to place a focus point on: IFD0's JPEG of the
/// Z 9 fixture.
const SMALL_FRAME: Size = Size {
    width: 160,
    height: 120,
};

/// Writes `focus` to `out`: its frame, its center, its size and whether
/// focus was confirmed.
fn show_focus(focus: Focus, out: &mut String) {
    let (frame, center) = (focus.frame(), focus.center());
    let _ = write!(
        out,
        " {}x{} ({}, {}) {:?} {:?}",
        frame.width,
        frame.height,
        center.x,
        center.y,
        focus.size(),
        focus.in_focus()
    );
}

/// Writes `points` to `out`: how many there are and each one's center.
fn show_focus_points(points: &FocusPoints, out: &mut String) {
    let _ = write!(out, " {} points:", points.points().len());
    for point in points.points() {
        let center = point.center();
        let _ = write!(out, " ({}, {})", center.x, center.y);
    }
}

/// Writes `layout` to `out`: the model it is for and how many points it
/// has.
fn show_focus_layout(layout: FocusLayout, out: &mut String) {
    let _ = write!(
        out,
        " layout of {}: {} points",
        layout.recorded_model(),
        layout.points().len()
    );
}

/// Writes `fraction`, when there is one, to `out`: as stored, reduced, and
/// as a decimal.
fn show_fraction(fraction: Option<Rational>, out: &mut String) {
    if let Some(fraction) = fraction {
        let _ = write!(
            out,
            " {fraction} {} {}",
            fraction.reduced(),
            fraction.to_f64()
        );
    }
}

/// Writes `fraction`, when there is one, to `out`: as stored, reduced, and
/// as a decimal.
fn show_signed_fraction(fraction: Option<SignedRational>, out: &mut String) {
    if let Some(fraction) = fraction {
        let _ = write!(
            out,
            " {fraction} {} {}",
            fraction.reduced(),
            fraction.to_f64()
        );
    }
}

/// Opens `bytes` and reads everything from it, failing the test, with the
/// damage `what` names, if anything panics. Returns whether the file
/// opened.
fn check(bytes: &[u8], what: impl Fn() -> String) -> bool {
    match panic::catch_unwind(|| open_and_read_everything(bytes)) {
        Ok(opened) => opened,
        Err(_) => panic!("opening or reading {} panicked", what()),
    }
}

/// How many of a fixture's damaged files opened, and how many failed.
#[derive(Clone, Copy, Default)]
struct Outcomes {
    opened: usize,
    failed: usize,
}

impl Outcomes {
    /// Counts one damaged file, by whether it opened.
    fn count(&mut self, opened: bool) {
        if opened {
            self.opened += 1;
        } else {
            self.failed += 1;
        }
    }
}

/// How many points of a sweep one thread takes at a time: enough that
/// handing out a chunk costs nothing beside opening its files, few
/// enough that each of the largest fixtures is shared among the threads.
const CHUNK: usize = 256;

/// Runs `run` on every point of every fixture's sweep, a length to cut
/// the file at or an offset to overwrite, as `points` lists them, and
/// gives each fixture's [`Outcomes`], in the order of `fixtures`.
///
/// The sweeps take minutes on one thread, so they are cut into chunks of
/// [`CHUNK`] points, which the machine's threads take in turn. Each point
/// is damaged as it would be on one thread; only the order in which they
/// run changes. A panic in `run`, as [`check`] raises, fails the test once
/// every thread has finished, and the damage that caused it is in the
/// test's output ([`a_panic_at_one_point_fails_the_sweep`]).
fn sweep(
    fixtures: &[Fixture],
    points: impl Fn(&Fixture) -> Vec<usize>,
    run: impl Fn(&Fixture, &[usize]) -> Outcomes + Sync,
) -> Vec<Outcomes> {
    let points: Vec<Vec<usize>> = fixtures.iter().map(points).collect();
    let chunks: Vec<(usize, &[usize])> = points
        .iter()
        .enumerate()
        .flat_map(|(fixture, points)| points.chunks(CHUNK).map(move |chunk| (fixture, chunk)))
        .collect();
    let next = AtomicUsize::new(0);
    let threads = thread::available_parallelism().map_or(1, NonZeroUsize::get);
    let opened: Vec<AtomicUsize> = fixtures.iter().map(|_| AtomicUsize::new(0)).collect();
    let failed: Vec<AtomicUsize> = fixtures.iter().map(|_| AtomicUsize::new(0)).collect();
    // The scope joins every worker itself, and panics when one did.
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                while let Some(&(fixture, chunk)) = chunks.get(next.fetch_add(1, Ordering::Relaxed))
                {
                    let ran = run(&fixtures[fixture], chunk);
                    opened[fixture].fetch_add(ran.opened, Ordering::Relaxed);
                    failed[fixture].fetch_add(ran.failed, Ordering::Relaxed);
                }
            });
        }
    });
    opened
        .into_iter()
        .zip(failed)
        .map(|(opened, failed)| Outcomes {
            opened: opened.into_inner(),
            failed: failed.into_inner(),
        })
        .collect()
}

/// A panic at one point of a sweep fails the sweep, however many points
/// around it pass and in whichever thread it happens.
#[test]
fn a_panic_at_one_point_fails_the_sweep() {
    let fixture = Fixture {
        name: "zeros".to_owned(),
        bytes: vec![0; 4 * CHUNK],
        sweep_end: 4 * CHUNK,
        more_lengths: Vec::new(),
        unread: Vec::new(),
    };
    let swept = panic::catch_unwind(|| {
        sweep(
            &[fixture],
            |fixture| (0..fixture.sweep_end).collect(),
            |_, points| {
                assert!(
                    !points.contains(&(2 * CHUNK + 1)),
                    "the damage at one point"
                );
                Outcomes {
                    opened: points.len(),
                    failed: 0,
                }
            },
        )
    });
    assert!(swept.is_err());
}

/// A file cut short anywhere, in its header, a JPEG segment, an IFD, a
/// value, a MakerNote or a JPEG stub, opens or fails, and never panics,
/// nor does reading what it gives.
#[test]
fn a_file_cut_short_opens_or_fails_without_a_panic() {
    let fixtures = fixtures();
    let lengths = |fixture: &Fixture| {
        (0..=fixture.sweep_end)
            .chain(fixture.more_lengths.iter().copied())
            .collect()
    };
    let outcomes = sweep(&fixtures, lengths, |fixture, lengths| {
        let mut outcomes = Outcomes::default();
        for &len in lengths {
            outcomes.count(check(&fixture.bytes[..len], || {
                format!("{} cut to {len} bytes", fixture.name)
            }));
        }
        outcomes
    });
    for (fixture, outcomes) in fixtures.iter().zip(outcomes) {
        // Both outcomes occur: the sweep reaches past the header and the
        // walk, into what the readers read.
        assert!(
            outcomes.opened > 0 && outcomes.failed > 0,
            "{}",
            fixture.name
        );
        // Uncut, the file opens, by the same check as its cuts.
        assert!(
            check(&fixture.bytes, || fixture.name.clone()),
            "{}",
            fixture.name
        );
    }
}

/// A file with any one byte set to 0x00, to 0xFF or to its complement opens
/// or fails, and never panics, nor does reading what it gives.
#[test]
fn a_file_with_a_byte_overwritten_opens_or_fails_without_a_panic() {
    let fixtures = fixtures();
    let offsets = |fixture: &Fixture| {
        (0..fixture.sweep_end)
            .filter(|at| !fixture.unread.iter().any(|span| span.contains(at)))
            .collect()
    };
    let outcomes = sweep(&fixtures, offsets, |fixture, offsets| {
        let mut outcomes = Outcomes::default();
        let mut damaged = fixture.bytes.clone();
        for &at in offsets {
            let original = fixture.bytes[at];
            for byte in [0x00, 0xFF, !original] {
                if byte == original {
                    continue;
                }
                damaged[at] = byte;
                let what = || format!("{} with byte {at} set to {byte:#04X}", fixture.name);
                outcomes.count(check(&damaged, what));
            }
            damaged[at] = original;
        }
        outcomes
    });
    for (fixture, outcomes) in fixtures.iter().zip(outcomes) {
        assert!(
            outcomes.opened > 0 && outcomes.failed > 0,
            "{}",
            fixture.name
        );
    }
}

/// Asserts that `damaged` gives every value of `undamaged` but the capture
/// time, which it does not give; `what` names the file in a failure.
fn assert_all_but_the_capture_time(damaged: &Metadata, undamaged: &Metadata, what: &str) {
    assert_eq!(damaged.capture_time(), None, "{what}");
    assert!(undamaged.capture_time().is_some(), "{what}");
    assert_eq!(
        damaged.digitized_time(),
        undamaged.digitized_time(),
        "{what}"
    );
    assert_all_but_the_times(damaged, undamaged, what);
}

/// Asserts that `damaged`, read from a copy of a file whose DateTimeDigitized
/// was made to name no real date, gives no digitized time, and every other
/// value that `undamaged`, the file itself, gives.
fn assert_all_but_the_digitized_time(damaged: &Metadata, undamaged: &Metadata, what: &str) {
    assert_eq!(damaged.digitized_time(), None, "{what}");
    assert!(undamaged.digitized_time().is_some(), "{what}");
    assert_eq!(damaged.capture_time(), undamaged.capture_time(), "{what}");
    assert_all_but_the_times(damaged, undamaged, what);
}

/// Asserts that `damaged` gives every value but the two times that
/// `undamaged` gives.
fn assert_all_but_the_times(damaged: &Metadata, undamaged: &Metadata, what: &str) {
    assert_eq!(damaged.camera(), undamaged.camera(), "{what}");
    assert_eq!(damaged.orientation(), undamaged.orientation(), "{what}");
    assert_eq!(damaged.exposure(), undamaged.exposure(), "{what}");
    assert_eq!(damaged.lens(), undamaged.lens(), "{what}");
    assert_eq!(damaged.raw_size(), undamaged.raw_size(), "{what}");
    assert_eq!(damaged.image_size(), undamaged.image_size(), "{what}");
    assert_eq!(
        damaged.focus_points().and_then(FocusPoints::primary_focus),
        undamaged
            .focus_points()
            .and_then(FocusPoints::primary_focus),
        "{what}"
    );
    assert_eq!(damaged.focus_points(), undamaged.focus_points(), "{what}");
    assert_eq!(damaged.focus_layout(), undamaged.focus_layout(), "{what}");
}

/// A capture time that names no real date, in an otherwise undamaged file,
/// costs the capture time and nothing else: every other value is the one
/// the undamaged file gives, and so are the previews. A digitized time that
/// names no real date costs the digitized time alone, in the same way.
///
/// The damage goes into each copy of the time's text in turn. A file can
/// hold the same text in other tags: the Z 9's DX and 1:1 files hold it in
/// IFD0's DateTime and DateTimeOriginal and in the Exif IFD's
/// DateTimeOriginal and DateTimeDigitized. The capture time is read from
/// the Exif IFD's DateTimeOriginal alone, and the digitized time from its
/// DateTimeDigitized alone. So damage to exactly one copy costs the
/// capture time, damage to one more costs the digitized time when the file
/// records it as the same text, and damage to any other copy changes
/// nothing.
#[test]
fn an_impossible_capture_time_costs_only_the_capture_time() {
    let mut fixtures = Vec::new();
    for order in ORDERS {
        fixtures.extend([
            (
                format!("Z 9, {order:?}"),
                z9_file(order, 8).bytes,
                "2022:02:05 13:46:41",
            ),
            (
                format!("Z6III, {order:?}"),
                z6iii_file(order, 8).bytes,
                "2024:06:29 15:38:53",
            ),
            (
                format!("D300, {order:?}"),
                d300_file(order, 8).bytes,
                "2008:05:17 10:22:31",
            ),
            (
                format!("D1H, {order:?}"),
                d1h_file(order).bytes,
                "2022:03:24 10:09:27",
            ),
            (
                format!("ARW 4, {order:?}"),
                arw4_file(order, 8).0.bytes,
                "2023:10:19 16:13:48",
            ),
        ]);
    }
    fixtures.extend([
        (
            "Z 9 DX, stripped".to_owned(),
            read_fixture(Z9_DX),
            "2026:10:19 19:26:32",
        ),
        (
            "Z 9 1:1, stripped".to_owned(),
            read_fixture(Z9_1X1),
            "2026:10:19 19:26:52",
        ),
        (
            "D600 frame 4, stripped".to_owned(),
            read_fixture(&d600_frame(4)),
            "2026:10:26 13:15:08",
        ),
    ]);
    // Damage that cost a digitized time, over every fixture: at least one
    // fixture records it as the same text as its capture time.
    let mut digitized_costs = 0;
    for (name, undamaged_bytes, time) in fixtures {
        let undamaged = CameraFile::from_bytes(&undamaged_bytes).unwrap();
        let copies: Vec<usize> = undamaged_bytes
            .windows(time.len())
            .enumerate()
            .filter(|(_, window)| *window == time.as_bytes())
            .map(|(at, _)| at)
            .collect();
        assert!(!copies.is_empty(), "{name}: no DateTimeOriginal");
        // Where the damage goes in `YYYY:MM:DD HH:MM:SS`, and what it
        // writes there.
        // Whether the digitized time is the same text as the capture time,
        // and so one of the copies.
        let to_second = |time: DateTime| {
            (
                time.year(),
                time.month(),
                time.day(),
                time.hour(),
                time.minute(),
                time.second(),
            )
        };
        let undamaged_metadata = undamaged.metadata();
        let same_text = undamaged_metadata.digitized_time().map(to_second)
            == undamaged_metadata.capture_time().map(to_second);
        for (damage, offset, replacement) in
            [("month 13", 5, b"13"), ("a letter in the day", 8, b"0x")]
        {
            let (mut costly, mut costly_digitized) = (0, 0);
            for &at in &copies {
                let what = format!("{name}, {damage} in the copy at byte {at}");
                let mut bytes = undamaged_bytes.clone();
                let start = at + offset;
                bytes[start..start + 2].copy_from_slice(replacement);
                let damaged = CameraFile::from_bytes(&bytes).unwrap();
                let damaged_metadata = damaged.metadata();
                if damaged_metadata.capture_time().is_none() {
                    costly += 1;
                    assert_all_but_the_capture_time(damaged_metadata, undamaged_metadata, &what);
                } else if damaged_metadata.digitized_time() != undamaged_metadata.digitized_time() {
                    costly_digitized += 1;
                    assert_all_but_the_digitized_time(damaged_metadata, undamaged_metadata, &what);
                } else {
                    // A copy the reader does not read.
                    assert_eq!(damaged_metadata, undamaged_metadata, "{what}");
                }
                assert_eq!(damaged.previews(), undamaged.previews(), "{what}");
            }
            assert_eq!(
                costly, 1,
                "{name}, {damage}: the copies at {copies:?} hold one capture time"
            );
            assert_eq!(
                costly_digitized,
                usize::from(same_text && undamaged_metadata.digitized_time().is_some()),
                "{name}, {damage}: the copies at {copies:?} and the digitized time"
            );
            digitized_costs += costly_digitized;
        }
    }
    assert!(
        digitized_costs > 0,
        "no fixture's digitized time was damaged"
    );
}
