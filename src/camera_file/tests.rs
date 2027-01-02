// SPDX-License-Identifier: GPL-3.0-or-later

use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use super::*;
use crate::entries::{Directory, Entries};
use crate::error::ErrorKind;
use crate::metadata::camera::Camera;
use crate::orientation::Orientation;
use crate::preview::PreviewFormat;
use crate::testing::size;
use crate::tiff_builder::{ORDERS, Order, TiffBuilder};

/// A JPEG preview of `width` by `height` pixels, `length` bytes at
/// `offset`, upright.
fn preview(offset: u64, length: u64, width: u32, height: u32) -> Preview {
    Preview::new(
        offset,
        length,
        size(width, height),
        PreviewFormat::Jpeg,
        Orientation::NoTransforms,
    )
}

/// The offsets of `previews`, in order, which name them.
fn offsets(previews: &[Preview]) -> Vec<u64> {
    previews.iter().map(|p| p.byte_range().start).collect()
}

/// A handle over `reader`, of format NEF, with `previews` in the order
/// given and no metadata, under `limits`.
fn handle<R: Read + Seek>(reader: R, previews: Vec<Preview>, limits: Limits) -> CameraFile<R> {
    let parsed = formats::Parsed {
        previews,
        metadata: Metadata::default(),
        entries: Entries::new(),
        cipher: Cipher::None,
        raw: None,
    };
    CameraFile::from_parts(
        Source::new(reader).unwrap(),
        Format::Nef,
        parsed,
        Vec::new(),
        limits,
    )
}

/// The bytes of a stand-in preview: what reading must return.
const BLOB: &[u8] = b"\xFF\xD8 a preview's bytes \xFF\xD9";

/// A one-IFD TIFF file holding [`BLOB`], and the blob's offset.
fn file_with_blob() -> (Vec<u8>, u64) {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd = builder.ifd();
    builder.ascii(ifd, 0x010F, "Nikon");
    let blob = builder.blob(BLOB);
    let built = builder.build();
    let offset = built.blob_offset(blob);
    (built.bytes, offset)
}

/// Three previews over the blob's bytes, out of order.
fn three(offset: u64) -> Vec<Preview> {
    let len = u64::try_from(BLOB.len()).unwrap();
    vec![
        preview(offset, len, 1_620, 1_080),
        preview(offset + 1, len - 1, 160, 120),
        preview(offset + 2, len - 2, 640, 480),
    ]
}

#[test]
fn previews_are_the_ones_given_smallest_first() {
    let (bytes, at) = file_with_blob();
    let file = handle(Cursor::new(bytes), three(at), Limits::default());
    assert_eq!(offsets(file.previews()), [at + 1, at + 2, at]);
}

#[test]
fn the_largest_preview_is_the_last_when_all_are_to_show() {
    let (bytes, at) = file_with_blob();
    let file = handle(Cursor::new(bytes), three(at), Limits::default());
    assert_eq!(file.largest_preview(), file.previews().last().copied());
    assert_eq!(
        file.largest_preview().map(|p| p.size()),
        Some(size(1_620, 1_080))
    );
}

#[test]
fn no_previews_gives_none() {
    let (bytes, _) = file_with_blob();
    let file = handle(Cursor::new(bytes), Vec::new(), Limits::default());
    assert!(file.previews().is_empty());
    assert_eq!(file.largest_preview(), None);
    assert_eq!(file.preview_at_least(size(0, 0)), None);
}

#[test]
fn preview_at_least_gives_the_smallest_that_fits_or_the_largest() {
    let (bytes, at) = file_with_blob();
    let file = handle(Cursor::new(bytes), three(at), Limits::default());
    let preview_size = |p: Option<Preview>| p.map(|p| p.size());
    assert_eq!(
        preview_size(file.preview_at_least(size(300, 200))),
        Some(size(640, 480))
    );
    assert_eq!(
        preview_size(file.preview_at_least(size(4_000, 3_000))),
        Some(size(1_620, 1_080))
    );
}

#[test]
fn limits_are_those_the_file_is_read_under() {
    let limits = Limits::default().with_max_preview_bytes(7);
    let file = handle(Cursor::new(Vec::new()), Vec::new(), limits);
    assert_eq!(file.limits(), limits);
}

#[test]
fn format_is_the_one_detected() {
    let (bytes, _) = file_with_blob();
    let file = handle(Cursor::new(bytes), Vec::new(), Limits::default());
    assert_eq!(file.format(), Format::Nef);
}

#[test]
fn metadata_is_the_one_the_reader_found() {
    let (bytes, _) = file_with_blob();
    let metadata = Metadata::default()
        .with_camera(Camera::default().with_recorded_model("NIKON Z 9"))
        .with_orientation(Orientation::Rotate90);
    let parsed = formats::Parsed {
        previews: Vec::new(),
        metadata: metadata.clone(),
        entries: Entries::new(),
        cipher: Cipher::None,
        raw: None,
    };
    let file = CameraFile::from_parts(
        Source::new(Cursor::new(bytes)).unwrap(),
        Format::Nef,
        parsed,
        Vec::new(),
        Limits::default(),
    );
    assert_eq!(file.metadata(), &metadata);
}

#[test]
fn read_preview_returns_exactly_the_stored_bytes() {
    let (bytes, at) = file_with_blob();
    let len = u64::try_from(BLOB.len()).unwrap();
    let blob = preview(at, len, 1, 1);
    let file = handle(Cursor::new(bytes), vec![blob], Limits::default());
    assert_eq!(file.read_preview(&blob).unwrap(), BLOB);
    // A preview inside the blob: its own bytes and no more.
    let inner = preview(at + 2, len - 4, 1, 1);
    assert_eq!(file.read_preview(&inner).unwrap(), BLOB[2..BLOB.len() - 2]);
}

#[test]
fn read_preview_into_clears_the_buffer_first() {
    let (bytes, at) = file_with_blob();
    let len = u64::try_from(BLOB.len()).unwrap();
    let blob = preview(at, len, 1, 1);
    let file = handle(Cursor::new(bytes), vec![blob], Limits::default());
    let mut buf = b"left over from the last preview, and longer than this one".to_vec();
    file.read_preview_into(&blob, &mut buf).unwrap();
    assert_eq!(buf, BLOB);
}

#[test]
fn a_preview_over_the_limit_is_refused_before_allocating() {
    let (bytes, at) = file_with_blob();
    let len = u64::try_from(BLOB.len()).unwrap();
    let limits = Limits::default().with_max_preview_bytes(4);
    // Both far longer than the buffer's capacity, so reading either
    // would grow it: the blob, which lies in the file and would be read
    // whole without the limit, and a preview longer than the file.
    let blob = preview(at, len, 1, 1);
    let huge = preview(at + 1, 1 << 40, 1, 1);
    let file = handle(Cursor::new(bytes), vec![blob, huge], limits);
    for preview in [blob, huge] {
        let mut buf = Vec::with_capacity(4);
        buf.extend_from_slice(b"old");
        let capacity = buf.capacity();
        assert!(preview.byte_len() > 4 * u64::try_from(capacity).unwrap());
        let err = file.read_preview_into(&preview, &mut buf).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{preview:?}");
        assert_eq!(err.offset(), Some(preview.byte_range().start));
        assert!(buf.is_empty(), "{preview:?}");
        assert_eq!(buf.capacity(), capacity, "{preview:?}");
    }
}

#[test]
fn a_preview_at_the_limit_is_read() {
    let (bytes, at) = file_with_blob();
    let len = u64::try_from(BLOB.len()).unwrap();
    let blob = preview(at, len, 1, 1);
    let file = handle(
        Cursor::new(bytes),
        vec![blob],
        Limits::default().with_max_preview_bytes(len),
    );
    assert_eq!(file.read_preview(&blob).unwrap(), BLOB);
}

#[test]
fn a_preview_past_the_end_of_the_file_is_malformed() {
    let (bytes, _) = file_with_blob();
    let end = u64::try_from(bytes.len()).unwrap();
    // As a preview of another, longer file would be.
    let elsewhere = preview(end - 4, 8, 1, 1);
    let file = handle(Cursor::new(bytes), vec![], Limits::default());
    let mut buf = b"stale".to_vec();
    let err = file.read_preview_into(&elsewhere, &mut buf).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Malformed);
    assert_eq!(err.offset(), Some(end - 4));
    assert!(buf.is_empty());
}

#[test]
fn into_inner_returns_the_reader() {
    let (bytes, at) = file_with_blob();
    let file = handle(Cursor::new(bytes.clone()), three(at), Limits::default());
    // Move the reader, so that seeking back is the test's job.
    let first = file.previews()[0];
    file.read_preview(&first).unwrap();
    let mut reader = file.into_inner();
    reader.seek(std::io::SeekFrom::Start(at)).unwrap();
    let mut byte = [0];
    reader.read_exact(&mut byte).unwrap();
    assert_eq!(byte[0], BLOB[0]);
    assert_eq!(reader.into_inner(), bytes);
}

/// A NEF in byte order `order`: IFD0 with its Make and its Exif IFD,
/// which holds DateTimeOriginal (0x9003) and an UNDEFINED value of
/// `undefined` bytes (0x927C), with an ExposureTime held in its entry.
fn nef(order: Order, undefined: usize) -> Vec<u8> {
    let mut builder = TiffBuilder::new(order);
    let (ifd0, exif) = (builder.ifd(), builder.ifd());
    builder
        .ascii(ifd0, 0x010F, "NIKON CORPORATION")
        .exif(ifd0, exif)
        .rational(exif, 0x829A, &[(1, 250)])
        .ascii(exif, 0x9003, "2026:11:09 10:11:12")
        .short(exif, 0x9207, &[5])
        .undefined(exif, 0x927C, &vec![0xAB; undefined]);
    builder.build().bytes
}

#[test]
fn the_entries_are_the_files_and_their_values_are_read_on_request() {
    for order in ORDERS {
        let bytes = nef(order, 64);
        let file = CameraFile::from_bytes(&bytes).unwrap();
        let directories: Vec<Directory> = file.entries().directories().to_vec();
        assert_eq!(directories, [Directory::Ifd(0), Directory::Exif]);
        assert_eq!(file.entries().len(), 6, "{order:?}");
        let time = file.entries().entry(Directory::Exif, 0x9003).unwrap();
        assert_eq!(time.name(), Some("DateTimeOriginal"));
        let pointer = file.entries().entry(Directory::Ifd(0), 0x8769).unwrap();
        assert_eq!(pointer.name(), Some("Exif IFD Pointer"));
        let value = file.read_value(&time).unwrap();
        assert_eq!(value.to_text().as_deref(), Some("2026:11:09 10:11:12"));
        let metering = file.entries().entry(Directory::Exif, 0x9207).unwrap();
        assert_eq!(file.read_value(&metering).unwrap(), Value::Short(vec![5]));
        let undefined = file.entries().entry(Directory::Exif, 0x927C).unwrap();
        assert_eq!(
            file.read_value(&undefined).unwrap(),
            Value::Undefined(vec![0xAB; 64])
        );
    }
}

#[test]
fn a_value_is_read_up_to_the_value_cap_and_refused_past_it() {
    let bytes = nef(Order::Little, 1000);
    let limits = |n| Limits::default().with_max_value_bytes(n);
    let file = Options::new()
        .with_limits(limits(1000))
        .from_bytes(&bytes)
        .unwrap();
    let undefined = file.entries().entry(Directory::Exif, 0x927C).unwrap();
    assert_eq!(file.read_value(&undefined).unwrap().len(), 1000);

    let file = Options::new()
        .with_limits(limits(999))
        .from_bytes(&bytes)
        .unwrap();
    let err = file.read_value(&undefined).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{err:?}");
    assert_eq!(err.offset(), Some(undefined.byte_range().unwrap().start));
    // The cap bounds one value, not the file: the others still read.
    let time = file.entries().entry(Directory::Exif, 0x9003).unwrap();
    assert_eq!(file.read_value(&time).unwrap().len(), 20);
    // A value held in its entry is never refused. The lowest cap the
    // file opens under is its Make's length, 18 bytes, which the
    // capture time's 20 pass.
    let file = Options::new()
        .with_limits(limits(18))
        .from_bytes(&bytes)
        .unwrap();
    let metering = file.entries().entry(Directory::Exif, 0x9207).unwrap();
    assert_eq!(file.read_value(&metering).unwrap(), Value::Short(vec![5]));
    let err = file.read_value(&time).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{err:?}");
}

/// A NEF whose IFD0 holds its Make, a short Artist and an
/// ImageDescription of `description` bytes, which the metadata reads
/// with no limit of its own on its length.
fn nef_with_description(description: usize) -> Vec<u8> {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = builder.ifd();
    builder
        .ascii(ifd0, 0x010F, "NIKON CORPORATION")
        .ascii(ifd0, 0x013B, "Claude Monet")
        .ascii(ifd0, 0x010E, &"a".repeat(description));
    builder.build().bytes
}

#[test]
fn the_metadata_is_read_under_the_value_cap_of_the_limits() {
    let bytes = nef_with_description(300);
    let read = |limits: Limits| {
        Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .unwrap()
    };

    // The default cap and a cap of 301 bytes, the value with its NUL,
    // read the description; a cap of 200 does not, and still reads the
    // artist, whose value is shorter.
    for (cap, read_whole) in [(None, true), (Some(301), true), (Some(200), false)] {
        let limits = cap.map_or_else(Limits::default, |n| {
            Limits::default().with_max_value_bytes(n)
        });
        let file = read(limits);
        let authorship = file.metadata().authorship();
        assert_eq!(authorship.artist(), Some("Claude Monet"), "{cap:?}");
        let description = authorship.description().map(str::len);
        assert_eq!(description, read_whole.then_some(300), "{cap:?}");
        // The caller's read of the same value goes the same way.
        let entry = file.entries().entry(Directory::Ifd(0), 0x010E).unwrap();
        assert_eq!(file.read_value(&entry).is_ok(), read_whole, "{cap:?}");
    }
}

#[test]
fn unlimited_limits_lift_the_cap_on_the_metadatas_values() {
    // One byte more than the default cap, with the NUL two.
    let bytes = nef_with_description(1024 * 1024 + 1);
    let default = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(default.metadata().authorship().description(), None);
    let unlimited = Options::new()
        .with_limits(Limits::unlimited())
        .from_bytes(&bytes)
        .unwrap();
    let description = unlimited.metadata().authorship().description();
    assert_eq!(description.map(str::len), Some(1024 * 1024 + 1));
}

#[test]
fn a_make_longer_than_the_value_cap_fails_the_open() {
    // "NIKON CORPORATION" and its NUL: 18 bytes.
    let bytes = nef(Order::Little, 8);
    let make = CameraFile::from_bytes(&bytes)
        .unwrap()
        .entries()
        .entry(Directory::Ifd(0), 0x010F)
        .unwrap();
    let at = make.byte_range().unwrap().start;
    for cap in [0, 17] {
        let limits = Limits::default().with_max_value_bytes(cap);
        let err = Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{cap}: {err:?}");
        assert_eq!(err.offset(), Some(at), "{cap}");
    }
    let limits = Limits::default().with_max_value_bytes(18);
    assert!(
        Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .is_ok()
    );
}

#[test]
fn the_default_value_cap_reads_a_value_of_a_whole_makernote() {
    // A Nikon 1 NEF's MakerNote entry, the largest value measured on
    // camera files: 993,826 bytes.
    let bytes = nef(Order::Big, 993_826);
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let makernote = file.entries().entry(Directory::Exif, 0x927C).unwrap();
    assert_eq!(file.read_value(&makernote).unwrap().len(), 993_826);
}

#[test]
fn an_entry_whose_value_lies_outside_this_file_is_malformed() {
    // An entry of a longer file, read through the handle of a shorter
    // one, as a `Copy` entry can be.
    let long = nef(Order::Little, 4000);
    let short = nef(Order::Little, 8);
    let undefined = CameraFile::from_bytes(&long)
        .unwrap()
        .entries()
        .entry(Directory::Exif, 0x927C)
        .unwrap();
    let file = CameraFile::from_bytes(&short).unwrap();
    let err = file.read_value(&undefined).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Malformed, "{err:?}");
}

/// A reader that is not `Debug`.
struct Opaque(Cursor<Vec<u8>>);

impl Read for Opaque {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
}

impl Seek for Opaque {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        self.0.seek(pos)
    }
}

#[test]
fn threads_sharing_a_handle_each_read_their_own_preview() {
    let (bytes, at) = file_with_blob();
    let len = u64::try_from(BLOB.len()).unwrap();
    let whole = preview(at, len, 2, 2);
    let inner = preview(at + 2, len - 4, 1, 1);
    let file = handle(Cursor::new(bytes), vec![whole, inner], Limits::default());
    let file = &file;
    std::thread::scope(|scope| {
        for (preview, expected) in [(whole, BLOB), (inner, &BLOB[2..BLOB.len() - 2])] {
            scope.spawn(move || {
                let mut buf = Vec::new();
                for _ in 0..1_000 {
                    file.read_preview_into(&preview, &mut buf).unwrap();
                    assert_eq!(buf, expected);
                }
            });
        }
    });
}

/// A reader that panics on its next read once `armed` is set, which
/// that read clears.
struct PanicsWhenArmed {
    inner: Cursor<Vec<u8>>,
    armed: Arc<AtomicBool>,
}

impl Read for PanicsWhenArmed {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        assert!(
            !self.armed.swap(false, Ordering::SeqCst),
            "the reader panicked"
        );
        self.inner.read(buf)
    }
}

impl Seek for PanicsWhenArmed {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        self.inner.seek(pos)
    }
}

#[test]
fn a_read_that_panicked_leaves_the_handle_readable() {
    let bytes = nef(Order::Little, 64);
    let armed = Arc::new(AtomicBool::new(false));
    let reader = PanicsWhenArmed {
        inner: Cursor::new(bytes.clone()),
        armed: Arc::clone(&armed),
    };
    let file = CameraFile::from_reader(reader).unwrap();
    let undefined = file.entries().entry(Directory::Exif, 0x927C).unwrap();
    // The UNDEFINED value's 64 bytes, read as a preview's would be.
    let range = undefined.byte_range().unwrap();
    let block = preview(range.start, range.end - range.start, 1, 1);

    armed.store(true, Ordering::SeqCst);
    let panicked = std::panic::catch_unwind(AssertUnwindSafe(|| file.read_preview(&block)));
    assert!(panicked.is_err());
    assert!(file.src.is_poisoned());

    assert_eq!(
        file.read_value(&undefined).unwrap(),
        Value::Undefined(vec![0xAB; 64])
    );
    assert_eq!(file.read_preview(&block).unwrap(), vec![0xAB; 64]);
    assert_eq!(file.into_inner().inner.into_inner(), bytes);
}

#[test]
fn a_value_held_in_its_entry_is_read_while_another_read_holds_the_lock() {
    let bytes = nef(Order::Little, 64);
    let file = CameraFile::from_bytes(&bytes).unwrap();
    let metering = file.entries().entry(Directory::Exif, 0x9207).unwrap();
    assert_eq!(metering.byte_range(), None, "held in the entry");
    let time = file.entries().entry(Directory::Exif, 0x9003).unwrap();
    assert!(time.byte_range().is_some(), "stored out of line");

    let (held, held_read) = mpsc::channel();
    let (out_of_line, out_of_line_read) = mpsc::channel();
    let guard = file.source();
    std::thread::scope(|scope| {
        scope.spawn(|| held.send(file.read_value(&metering)));
        scope.spawn(|| out_of_line.send(file.read_value(&time)));
        let value = held_read.recv_timeout(Duration::from_secs(10));
        // A value out of line is read under the lock, so its read
        // gives nothing until the guard goes.
        let waited = out_of_line_read.recv_timeout(Duration::from_millis(100));
        drop(guard);
        assert_eq!(value.unwrap().unwrap(), Value::Short(vec![5]));
        assert!(waited.is_err());
        let taken = out_of_line_read.recv().unwrap().unwrap();
        assert_eq!(taken.to_text().as_deref(), Some("2026:11:09 10:11:12"));
    });
}

#[test]
fn debug_shows_the_format_and_previews_without_the_reader() {
    let (bytes, at) = file_with_blob();
    let file = handle(Opaque(Cursor::new(bytes)), three(at), Limits::default());
    let text = format!("{file:?}");
    assert!(
        text.starts_with("CameraFile { format: Nef, previews: ["),
        "{text}"
    );
    assert!(text.contains("width: 1620"), "{text}");
    assert!(text.contains("entries: 0"), "{text}");
    assert!(text.ends_with(", .. }"), "{text}");
}

#[test]
fn debug_shows_the_limits_the_file_is_read_under() {
    let (bytes, at) = file_with_blob();
    let limits = Limits::default().with_max_preview_bytes(4321);
    let file = handle(Cursor::new(bytes), three(at), limits);
    let text = format!("{file:?}");
    assert!(text.contains(&format!("limits: {limits:?}")), "{text}");
    assert!(text.contains("max_preview_bytes: 4321"), "{text}");
}
