// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::ErrorKind;
use crate::jpeg_builder::{Built, JpegBuilder};
use crate::jpeg_stub::{FRAME_HEADER_AT, jpeg_stub, segment};
use crate::testing::{FAR, FailsFar};
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Every frame header marker.
const FRAME_MARKERS: [u8; 13] = [
    0xC0, 0xC1, 0xC2, 0xC3, 0xC5, 0xC6, 0xC7, 0xC9, 0xCA, 0xCB, 0xCD, 0xCE, 0xCF,
];

/// The frame header a stub of `width` by `height` with SOF0 gives.
fn baseline(width: u16, height: u16) -> Option<Frame> {
    Some(Frame {
        width,
        height,
        precision: 8,
        marker: 0xC0,
    })
}

/// Probes the `len` bytes at `offset` of `bytes`.
fn probe_in(bytes: &[u8], offset: u64, len: u64) -> Result<Option<Frame>> {
    probe(
        &mut Source::new(Cursor::new(bytes)).unwrap(),
        offset,
        len,
        &Limits::default(),
    )
}

/// Probes all of `bytes`.
fn probe_all(bytes: &[u8]) -> Result<Option<Frame>> {
    probe_in(bytes, 0, u64::try_from(bytes.len()).unwrap())
}

/// Probes all of `bytes` within `limits`.
fn probe_all_within(bytes: &[u8], limits: &Limits) -> Result<Option<Frame>> {
    probe(
        &mut Source::new(Cursor::new(bytes)).unwrap(),
        0,
        u64::try_from(bytes.len()).unwrap(),
        limits,
    )
}

/// The default cap on the steps of a walk.
fn default_cap() -> usize {
    usize::try_from(Limits::default().max_jpeg_markers()).unwrap()
}

/// `bytes` with `extra` inserted at `at`.
fn insert(bytes: &[u8], at: usize, extra: &[u8]) -> Vec<u8> {
    let mut out = bytes[..at].to_vec();
    out.extend_from_slice(extra);
    out.extend_from_slice(&bytes[at..]);
    out
}

/// SOI, then `segments`, then a baseline frame header for 640 by 480.
fn soi_then(segments: &[Vec<u8>]) -> Vec<u8> {
    let stub = jpeg_stub(640, 480, 0xC0);
    let mut bytes = vec![0xFF, 0xD8];
    for s in segments {
        bytes.extend_from_slice(s);
    }
    bytes.extend_from_slice(&stub[FRAME_HEADER_AT..]);
    bytes
}

/// A stream as a camera writes a preview: SOI, a JFIF segment (APP0), an
/// Exif segment (APP1) and a comment, then a baseline frame header for
/// 640 by 480.
fn with_app_segments() -> Vec<u8> {
    let mut exif = b"Exif\0\0".to_vec();
    exif.extend_from_slice(&[b'I', b'I', 42, 0, 8, 0, 0, 0, 0, 0]);
    soi_then(&[
        segment(0xE0, b"JFIF\0\x01\x02\0\0\x01\0\x01\0\0"),
        segment(0xE1, &exif),
        segment(0xFE, b"a comment"),
    ])
}

/// The streams the fuzz target `jpeg_probe` starts from: each file name
/// with the bytes it holds.
///
/// A fuzzer finds the `FF D8 FF` that opens a stream only by luck, and
/// a frame header behind well-formed segments hardly ever, so it starts
/// from these, committed as files in `fuzz/seeds/jpeg_probe/`: the stub
/// with a baseline, a progressive and a lossless frame header, a stream
/// with application segments and a comment before its frame header, and
/// one whose frame header comes first, as in a Sony raw tile.
///
/// The fuzz target reads the first two bytes of its input as a range
/// inside it to probe as well, and every stream starts `FF D8`, which
/// names a range no seed is long enough to hold. The last seed is not a
/// stream but a fuzz input: the two bytes that choose the range, 2 and
/// 0, then the baseline stub, so that the range they choose is exactly
/// the stub and the range probe starts from a valid stream too.
fn seeds() -> Vec<(&'static str, Vec<u8>)> {
    let mut in_a_range = vec![2, 0];
    in_a_range.extend(jpeg_stub(640, 480, 0xC0));
    vec![
        ("baseline.jpg", jpeg_stub(640, 480, 0xC0)),
        ("progressive.jpg", jpeg_stub(640, 480, 0xC2)),
        ("lossless.jpg", jpeg_stub(640, 480, 0xC3)),
        ("with-app-segments.jpg", with_app_segments()),
        ("sof-first.jpg", sof_first(512, 256, 0xC3)),
        ("in-a-range.bin", in_a_range),
    ]
}

/// Where the seed files live, under the crate's root.
fn seeds_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds/jpeg_probe")
}

/// A stream whose first marker after SOI is the frame header, with
/// marker `marker`, for `width` by `height`: the layout of the lossless
/// JPEG tiles of a Sony raw file, which start `FF D8 FF C3`. Then a scan
/// of 4 bytes, and EOI.
fn sof_first(width: u16, height: u16, marker: u8) -> Vec<u8> {
    let mut frame = vec![8];
    frame.extend_from_slice(&height.to_be_bytes());
    frame.extend_from_slice(&width.to_be_bytes());
    frame.extend_from_slice(&[1, 1, 0x11, 0]);
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(marker, &frame));
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(&[0x12, 0x34, 0x56, 0x78, 0xFF, 0xD9]);
    bytes
}

#[test]
fn every_frame_marker_gives_the_size() {
    for marker in FRAME_MARKERS {
        let frame = probe_all(&jpeg_stub(6048, 4024, marker))
            .unwrap()
            .unwrap_or_else(|| panic!("no frame for marker {marker:02X}"));
        assert_eq!(frame.width, 6048, "marker {marker:02X}");
        assert_eq!(frame.height, 4024, "marker {marker:02X}");
        assert_eq!(frame.marker, marker);
    }
}

#[test]
fn lossless_frames_are_told_apart() {
    const LOSSLESS: [u8; 4] = [0xC3, 0xC7, 0xCB, 0xCF];
    for marker in LOSSLESS {
        assert!(
            FRAME_MARKERS.contains(&marker),
            "marker {marker:02X} is not found as a frame"
        );
        let frame = probe_all(&jpeg_stub(640, 480, marker))
            .unwrap()
            .unwrap_or_else(|| panic!("no frame for marker {marker:02X}"));
        assert!(frame.is_lossless(), "marker {marker:02X}");
    }
    let others: Vec<u8> = FRAME_MARKERS
        .into_iter()
        .filter(|marker| !LOSSLESS.contains(marker))
        .collect();
    assert_eq!(others.len(), 9);
    for marker in others {
        let frame = probe_all(&jpeg_stub(640, 480, marker))
            .unwrap()
            .unwrap_or_else(|| panic!("no frame for marker {marker:02X}"));
        assert!(!frame.is_lossless(), "marker {marker:02X}");
    }
}

#[test]
fn markers_among_the_frame_markers_that_are_not_frames() {
    for marker in [0xC4, 0xC8, 0xCC] {
        assert_eq!(
            probe_all(&jpeg_stub(640, 480, marker)).unwrap(),
            None,
            "marker {marker:02X}"
        );
    }
}

#[test]
fn app_and_comment_segments_are_walked_over() {
    assert_eq!(probe_all(&with_app_segments()).unwrap(), baseline(640, 480));
}

#[test]
fn fill_bytes_before_a_marker_are_skipped() {
    let stub = jpeg_stub(640, 480, 0xC0);
    // Before the first marker after SOI, and before the frame header.
    let bytes = insert(&stub, FRAME_HEADER_AT, &[0xFF, 0xFF, 0xFF]);
    let bytes = insert(&bytes, 2, &[0xFF, 0xFF, 0xFF]);
    assert_eq!(probe_all(&bytes).unwrap(), baseline(640, 480));
}

#[test]
fn standalone_markers_are_skipped() {
    let mut standalone = vec![0xFF, 0x01];
    for code in 0xD0..=0xD8 {
        standalone.extend_from_slice(&[0xFF, code]);
    }
    let stub = jpeg_stub(640, 480, 0xC0);
    let bytes = insert(&stub, FRAME_HEADER_AT, &standalone);
    assert_eq!(probe_all(&bytes).unwrap(), baseline(640, 480));
}

#[test]
fn sos_before_the_frame_header_means_no_frame() {
    let sos = segment(0xDA, &[1, 1, 0x00, 0, 63, 0]);
    assert_eq!(probe_all(&soi_then(&[sos])).unwrap(), None);
}

#[test]
fn eoi_before_the_frame_header_means_no_frame() {
    // EOI followed by the frame header, and followed by two bytes that
    // would make it a 2-byte segment if it had a length: either way the
    // walk ends at EOI.
    let stub = jpeg_stub(640, 480, 0xC0);
    for eoi in [&[0xFF, 0xD9][..], &[0xFF, 0xD9, 0x00, 0x02]] {
        let bytes = insert(&stub, FRAME_HEADER_AT, eoi);
        assert_eq!(probe_all(&bytes).unwrap(), None, "{eoi:02X?}");
    }
}

#[test]
fn a_byte_other_than_ff_where_a_marker_starts_means_no_frame() {
    let stub = jpeg_stub(640, 480, 0xC0);
    let bytes = insert(&stub, FRAME_HEADER_AT, &[0x00]);
    assert_eq!(probe_all(&bytes).unwrap(), None);
}

#[test]
fn a_stuffed_byte_where_a_marker_starts_means_no_frame() {
    // `FF 00`, then 2 bytes that, read as a segment length, would land
    // the walk exactly on the frame header after them.
    let stub = jpeg_stub(640, 480, 0xC0);
    let bytes = insert(&stub, FRAME_HEADER_AT, &[0xFF, 0x00, 0x00, 0x02]);
    assert_eq!(probe_all(&bytes).unwrap(), None);
}

#[test]
fn a_frame_header_right_after_soi_is_found() {
    for marker in [0xC3, 0xC0] {
        let frame = probe_all(&sof_first(512, 256, marker))
            .unwrap()
            .unwrap_or_else(|| panic!("no frame for marker {marker:02X}"));
        assert_eq!((frame.width, frame.height), (512, 256), "{marker:02X}");
        assert_eq!(frame.marker, marker);
    }
}

#[test]
fn a_segment_length_below_2_means_no_frame() {
    for length in [0, 1] {
        let stub = jpeg_stub(640, 480, 0xC0);
        let bytes = insert(&stub, FRAME_HEADER_AT, &[0xFF, 0xFE, 0, length]);
        assert_eq!(probe_all(&bytes).unwrap(), None, "length {length}");
    }
}

#[test]
fn a_segment_running_past_the_range_means_no_frame() {
    // A comment whose length, counted from its own 2 bytes, claims every
    // byte after it, and one more.
    let stub = jpeg_stub(640, 480, 0xC0);
    let rest = u16::try_from(stub.len() - FRAME_HEADER_AT).unwrap();
    let mut comment = vec![0xFF, 0xFE];
    comment.extend_from_slice(&(rest + 2 + 1).to_be_bytes());
    let bytes = insert(&stub, FRAME_HEADER_AT, &comment);
    assert_eq!(probe_all(&bytes).unwrap(), None);
    // Ending exactly at the range's end is not past it, but leaves no
    // room for a frame header.
    let mut comment = vec![0xFF, 0xFE];
    comment.extend_from_slice(&(rest + 2).to_be_bytes());
    let bytes = insert(&stub, FRAME_HEADER_AT, &comment);
    assert_eq!(probe_all(&bytes).unwrap(), None);
    // A frame header that claims more than the range holds, although
    // the size fits in it.
    let mut bytes = stub.clone();
    bytes[FRAME_HEADER_AT + 2..FRAME_HEADER_AT + 4].copy_from_slice(&rest.to_be_bytes());
    assert_eq!(probe_all(&bytes).unwrap(), None);
    bytes[FRAME_HEADER_AT + 2..FRAME_HEADER_AT + 4].copy_from_slice(&(rest - 2).to_be_bytes());
    assert_eq!(probe_all(&bytes).unwrap(), baseline(640, 480));
}

#[test]
fn a_frame_header_cut_by_the_range_end_means_no_frame() {
    let stub = jpeg_stub(640, 480, 0xC0);
    let frame_end = u64::try_from(FRAME_HEADER_AT + 13).unwrap();
    for len in u64::try_from(FRAME_HEADER_AT).unwrap()..frame_end {
        assert_eq!(probe_in(&stub, 0, len).unwrap(), None, "len {len}");
    }
    assert_eq!(probe_in(&stub, 0, frame_end).unwrap(), baseline(640, 480));
}

#[test]
fn a_frame_header_too_short_for_the_size_means_no_frame() {
    // Length 6: the precision, the height and one byte of the width.
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xC0, &[8, 0x01, 0xE0, 0x02]));
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(&[0x12, 0x34, 0xFF, 0xD9]);
    assert_eq!(probe_all(&bytes).unwrap(), None);
}

#[test]
fn a_zero_width_or_height_means_no_frame() {
    for (width, height) in [(0, 480), (640, 0), (0, 0)] {
        assert_eq!(
            probe_all(&jpeg_stub(width, height, 0xC0)).unwrap(),
            None,
            "{width}x{height}"
        );
    }
}

#[test]
fn bytes_not_starting_with_soi_and_a_marker_are_no_jpeg() {
    let stub = jpeg_stub(640, 480, 0xC0);
    for len in 0..3 {
        assert_eq!(probe_in(&stub, 0, len).unwrap(), None, "len {len}");
    }
    let tiff = [b'I', b'I', 42, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(probe_all(&tiff).unwrap(), None);
    for start in [[0xFF, 0xD8, 0x00], [0xFF, 0xD9, 0xFF], [0x00, 0xD8, 0xFF]] {
        let mut bytes = stub.clone();
        bytes[..3].copy_from_slice(&start);
        assert_eq!(probe_all(&bytes).unwrap(), None, "{start:02X?}");
    }
}

#[test]
fn only_the_range_is_read() {
    let stub = jpeg_stub(640, 480, 0xC0);
    // Junk before the range, and after it a frame header that the range
    // does not include.
    let before = [
        0xFF, 0xD8, 0xFF, 0xC0, 0, 11, 8, 0, 9, 0, 9, 1, 1, 0x11, 0, 0,
    ];
    let after = jpeg_stub(1234, 567, 0xC0)[FRAME_HEADER_AT..].to_vec();
    let at = before.len();
    let offset = u64::try_from(at).unwrap();

    let mut file = before.to_vec();
    file.extend_from_slice(&stub);
    file.extend_from_slice(&after);
    let len = u64::try_from(stub.len()).unwrap();
    assert_eq!(probe_in(&file, offset, len).unwrap(), baseline(640, 480));

    // The stub without its frame header: the walk reaches the end of the
    // range, where the other frame header starts, and stops there.
    let mut file = before.to_vec();
    file.extend_from_slice(&stub[..FRAME_HEADER_AT]);
    file.extend_from_slice(&after);
    let len = u64::try_from(FRAME_HEADER_AT).unwrap();
    assert_eq!(probe_in(&file, offset, len).unwrap(), None);
    // With the range grown over it, it is found.
    let len = u64::try_from(file.len() - at).unwrap();
    assert_eq!(probe_in(&file, offset, len).unwrap(), baseline(1234, 567));
}

#[test]
fn the_walk_gives_up_at_the_default_cap() {
    let comment = segment(0xFE, &[]);
    // Each comment and the frame header take one step each.
    let within_cap = vec![comment.clone(); default_cap() - 1];
    assert_eq!(
        probe_all(&soi_then(&within_cap)).unwrap(),
        baseline(640, 480)
    );
    for count in [default_cap(), default_cap() + 1] {
        let past_cap = vec![comment.clone(); count];
        assert_eq!(probe_all(&soi_then(&past_cap)).unwrap(), None, "{count}");
    }
    // Fill bytes count as steps too.
    let stub = jpeg_stub(640, 480, 0xC0);
    let fill = vec![0xFF; 2000];
    assert_eq!(probe_all(&insert(&stub, 2, &fill)).unwrap(), None);
}

#[test]
fn a_raised_cap_finds_the_frame_header_after_many_fill_bytes() {
    // 2,000 fill bytes, then the stub's DQT, DHT and frame header: the
    // frame header is the step 2,003.
    let stub = jpeg_stub(640, 480, 0xC0);
    let bytes = insert(&stub, 2, &[0xFF; 2000]);
    for (limits, found) in [
        (Limits::default(), None),
        (Limits::default().with_max_jpeg_markers(2002), None),
        (
            Limits::default().with_max_jpeg_markers(2003),
            baseline(640, 480),
        ),
        (Limits::unlimited(), baseline(640, 480)),
    ] {
        assert_eq!(
            probe_all_within(&bytes, &limits).unwrap(),
            found,
            "{limits:?}"
        );
    }
}

#[test]
fn a_cap_of_zero_probes_nothing_and_does_not_fail() {
    let stub = jpeg_stub(640, 480, 0xC0);
    let limits = Limits::default().with_max_jpeg_markers(0);
    assert_eq!(probe_all_within(&stub, &limits).unwrap(), None);
}

#[test]
fn a_range_whose_end_overflows_holds_no_jpeg() {
    let stub = jpeg_stub(640, 480, 0xC0);
    assert_eq!(probe_in(&stub, 1, u64::MAX).unwrap(), None);
    assert_eq!(probe_in(&stub, u64::MAX, 3).unwrap(), None);
}

#[test]
fn a_range_past_the_end_of_the_file_is_a_read_error() {
    let stub = jpeg_stub(640, 480, 0xC0);
    let len = u64::try_from(stub.len()).unwrap();
    // The range starts past the end of the file.
    let err = probe_in(&stub, len + 10, 10).expect_err("past the end");
    assert_eq!(err.kind(), ErrorKind::Malformed, "{err:?}");
    assert_eq!(err.offset(), Some(len + 10));
    // The range covers the whole stub, but the file ends before the
    // frame header.
    let err = probe_in(&stub[..FRAME_HEADER_AT], 0, len).expect_err("past the end");
    assert_eq!(err.kind(), ErrorKind::Malformed, "{err:?}");
    assert_eq!(err.offset(), Some(u64::try_from(FRAME_HEADER_AT).unwrap()));
}

#[test]
fn damaged_stubs_never_panic() {
    for marker in [0xC0, 0xC3] {
        let stub = jpeg_stub(640, 480, marker);
        let len = u64::try_from(stub.len()).unwrap();
        for cut in 0..=stub.len() {
            let short = &stub[..cut];
            // Probed whole, and with the range of the stub before it was
            // cut, which runs past the end of the file.
            let _ = probe_all(short);
            let _ = probe_in(short, 0, len);
        }
        for at in 0..stub.len() {
            for value in [0x00, 0xFF, !stub[at]] {
                let mut bytes = stub.clone();
                bytes[at] = value;
                let _ = probe_all(&bytes);
            }
        }
    }
}

/// Writes the seeds to `fuzz/seeds/jpeg_probe/`, where the fuzz target
/// starts from them. Ignored, as it writes to the source tree; run it
/// after changing a seed or the stub:
/// `cargo test write_fuzz_seeds -- --ignored`, which also writes the
/// TIFF reader's seeds and those of the `jpeg_segments` and `open`
/// targets.
#[test]
#[ignore = "writes the seed files; run it to regenerate them"]
fn write_fuzz_seeds() {
    let dir = seeds_dir();
    std::fs::create_dir_all(&dir).unwrap();
    for (name, bytes) in seeds() {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
}

/// The committed seed files hold the seeds' bytes, so that a changed
/// stub cannot leave the fuzzer starting from a stale file.
///
/// The skip is keyed on `fuzz/Cargo.toml`, which the repository has and
/// the packaged crate leaves out: without it the test is skipped with a
/// note. With it, every seed file must exist and match, so a renamed or
/// deleted seeds directory fails instead of silently skipping.
#[test]
fn the_jpeg_fuzz_seeds_match_the_stubs() {
    let fuzz_manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/Cargo.toml");
    if !fuzz_manifest.is_file() {
        eprintln!(
            "skipped: {} does not exist, as in the packaged crate",
            fuzz_manifest.display()
        );
        return;
    }
    let dir = seeds_dir();
    for (name, bytes) in seeds() {
        let path = dir.join(name);
        let committed = std::fs::read(&path).ok();
        assert!(
            committed.as_deref() == Some(&bytes[..]),
            "fuzz/seeds/jpeg_probe/{name} is missing or differs from its stub: \
                 regenerate it with `cargo test write_fuzz_seeds -- --ignored`"
        );
    }
}

/// The TIFF structure of the Exif segments the tests build: a
/// little-endian header with IFD0 at 8, and an empty IFD0. The walk
/// never reads it; it only has to be there.
const TIFF: [u8; 14] = [b'I', b'I', 42, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0];

/// What the MPF segments the tests build hold: the identifier, then an
/// MP header, big-endian with the index at 8, as a TIFF header is laid
/// out, and an empty IFD. The walk never reads past the identifier.
const MPF: [u8; 18] = [
    b'M', b'P', b'F', 0, b'M', b'M', 0, 42, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0,
];

/// The SOS segment of the stub, which starts the scan.
const SOS: [u8; 6] = [1, 1, 0x00, 0, 63, 0];

/// The segments the walk finds in `bytes`, walked from SOI over all of
/// them; `None` when they do not start with SOI and a marker.
fn walked(bytes: &[u8]) -> Option<Vec<Segment>> {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let len = src.len();
    let walk = Walk::from_soi(&mut src, 0, len, Limits::default().max_jpeg_markers()).unwrap()?;
    Some(walk.map(Result::unwrap).collect())
}

/// The markers of `segments`, in order.
fn markers(segments: &[Segment]) -> Vec<u8> {
    segments.iter().map(|segment| segment.marker).collect()
}

/// What [`segments`] gives for the file `bytes`: `None` when it is no
/// JPEG file.
fn read_segments(bytes: &[u8]) -> Option<Segments> {
    segments(
        &mut Source::new(Cursor::new(bytes)).unwrap(),
        &Limits::default(),
    )
    .unwrap()
}

/// The segments of the JPEG file `bytes`.
fn segments_of(bytes: &[u8]) -> Segments {
    read_segments(bytes).expect("a JPEG file")
}

/// The segments of the JPEG file `bytes`, walked within `limits`.
fn segments_within(bytes: &[u8], limits: &Limits) -> Segments {
    segments(&mut Source::new(Cursor::new(bytes)).unwrap(), limits)
        .unwrap()
        .expect("a JPEG file")
}

/// The block of the `n`th Exif segment of `built`, from where the
/// builder says its TIFF structure lies.
fn exif_block(built: &Built, n: usize) -> Block {
    let tiff = built.exif_tiff(n);
    Block::new(tiff.start, tiff)
}

/// The block of the MPF index in the `n`th APP2 segment of `built`:
/// from the MP header, 4 bytes into the payload where the builder says
/// it starts, to the end of the segment.
fn mpf_block(built: &Built, n: usize) -> Block {
    let payload = built.app2_payload(n);
    let base = payload.start + 4;
    Block::new(base, base..payload.end)
}

/// A camera's JPEG: SOI, JFIF, Exif, an XMP segment, MPF, a comment, the
/// main image of 640 by 480, a smaller image after it and zeros.
fn camera_jpeg() -> Built {
    let mut builder = JpegBuilder::new();
    builder
        .jfif()
        .exif(&TIFF)
        .xmp("<x:xmpmeta/>")
        .app2(&MPF)
        .segment(0xFE, b"a comment")
        .after_eoi(&jpeg_stub(160, 120, 0xC0))
        .pad(64);
    builder.build()
}

/// The segments found in a camera's JPEG: its frame header, its Exif
/// segment, its XMP segment and its MPF segment.
fn camera_jpeg_segments(built: &Built) -> Segments {
    Segments {
        frame: baseline(640, 480),
        exif: Some(exif_block(built, 0)),
        xmp: Some(built.xmp_packet(0)),
        mpf: Some(mpf_block(built, 0)),
        photoshop: Vec::new(),
    }
}

/// A frame header's payload for `width` by `height`, with one
/// component.
fn frame_payload(width: u16, height: u16) -> Vec<u8> {
    let mut payload = vec![8];
    payload.extend_from_slice(&height.to_be_bytes());
    payload.extend_from_slice(&width.to_be_bytes());
    payload.extend_from_slice(&[1, 1, 0x11, 0]);
    payload
}

/// A file whose walk reads past [`FAR`] before its Exif segment and
/// frame header: two comments of 60,000 bytes after SOI.
fn far_jpeg() -> Vec<u8> {
    let big = vec![0x20; 60_000];
    let mut builder = JpegBuilder::new();
    builder.segment(0xFE, &big).segment(0xFE, &big).exif(&TIFF);
    let bytes = builder.build().bytes;
    assert!(u64::try_from(bytes.len()).unwrap() > FAR);
    bytes
}

#[test]
fn the_walk_yields_each_segment_with_its_payload() {
    let built = camera_jpeg();
    let found = walked(&built.bytes).unwrap();
    // JFIF, Exif, XMP, MPF, the comment, then the stub's DQT, DHT and
    // frame header; the walk ends at SOS.
    assert_eq!(
        markers(&found),
        [0xE0, 0xE1, 0xE1, 0xE2, 0xFE, 0xDB, 0xC4, 0xC0]
    );
    // Each payload follows its marker and its length, and each segment
    // starts where the one before it ends.
    let mut marker_at = 2;
    for segment in &found {
        assert_eq!(segment.payload.start, marker_at + 4, "{segment:?}");
        let at = usize::try_from(marker_at).unwrap();
        assert_eq!(built.bytes[at..at + 2], [0xFF, segment.marker]);
        let length = u16::from_be_bytes([built.bytes[at + 2], built.bytes[at + 3]]);
        assert_eq!(segment.payload.end, marker_at + 2 + u64::from(length));
        marker_at = segment.payload.end;
    }
    assert_eq!(found[1].payload.start + 6, built.exif_tiff(0).start);
    assert_eq!(found[1].payload.end, built.exif_tiff(0).end);
    assert_eq!(found[3].payload, built.app2_payload(0));
    assert_eq!(found[7].payload.start - 4, built.frame_header());
}

#[test]
fn a_camera_jpeg_gives_its_frame_exif_xmp_and_mpf() {
    let built = camera_jpeg();
    let found = segments_of(&built.bytes);
    assert_eq!(found, camera_jpeg_segments(&built));
    // Exactly where the builder says, which the blocks above are built
    // from: the TIFF header after the Exif segment's identifier, at 2
    // bytes of SOI, 18 of JFIF and 10 of the Exif segment's marker,
    // length and identifier, and the MP header after `MPF` and a zero.
    let exif = found.exif.unwrap();
    assert_eq!(exif.base(), 2 + 18 + 10);
    assert_eq!(exif.bounds(), &(30..30 + 14));
    let at = usize::try_from(exif.base()).unwrap();
    assert_eq!(built.bytes[at..at + 4], [b'I', b'I', 42, 0]);
    let mpf = found.mpf.unwrap();
    let at = usize::try_from(mpf.base()).unwrap();
    assert_eq!(built.bytes[at - 4..at + 4], MPF[..8]);
    assert_eq!(mpf.bounds().end, built.app2_payload(0).end);
}

#[test]
fn fill_bytes_before_markers_are_skipped() {
    let mut builder = JpegBuilder::new();
    builder
        .fill(1)
        .exif(&TIFF)
        .fill(3)
        .app2(&MPF)
        .fill(7)
        .segment(0xFE, b"a comment")
        .fill(2);
    let built = builder.build();
    assert_eq!(
        segments_of(&built.bytes),
        Segments {
            frame: baseline(640, 480),
            exif: Some(exif_block(&built, 0)),
            xmp: None,
            mpf: Some(mpf_block(&built, 0)),
            photoshop: Vec::new(),
        }
    );
    // The fill bytes come before the markers, so each payload is still
    // the 4 bytes after its marker's `FF`.
    let walked = walked(&built.bytes).unwrap();
    for segment in &walked {
        let at = usize::try_from(segment.payload.start - 4).unwrap();
        assert_eq!(built.bytes[at..at + 2], [0xFF, segment.marker]);
        assert_ne!(built.bytes[at + 2], 0xFF, "{segment:?}");
    }
}

#[test]
fn standalone_markers_are_taken_as_they_are() {
    let mut builder = JpegBuilder::new();
    builder.marker(0x01).exif(&TIFF);
    for code in 0xD0..=0xD7 {
        builder.marker(code);
    }
    // SOI again, which may repeat, then MPF.
    builder.marker(0xD8).app2(&MPF).marker(0xD3);
    let built = builder.build();
    assert_eq!(
        segments_of(&built.bytes),
        Segments {
            frame: baseline(640, 480),
            exif: Some(exif_block(&built, 0)),
            xmp: None,
            mpf: Some(mpf_block(&built, 0)),
            photoshop: Vec::new(),
        }
    );
    // They have no length and nothing to yield.
    assert_eq!(
        markers(&walked(&built.bytes).unwrap()),
        [0xE1, 0xE2, 0xDB, 0xC4, 0xC0]
    );
}

#[test]
fn a_length_below_2_ends_the_walk_keeping_what_came_before() {
    for length in [0, 1] {
        let mut builder = JpegBuilder::new();
        builder.exif(&TIFF).raw(&[0xFF, 0xFE, 0, length]).app2(&MPF);
        let built = builder.build();
        assert_eq!(
            segments_of(&built.bytes),
            Segments {
                frame: None,
                exif: Some(exif_block(&built, 0)),
                xmp: None,
                mpf: None,
                photoshop: Vec::new(),
            },
            "length {length}"
        );
        // The walk yields nothing from the bad segment on.
        assert_eq!(
            markers(&walked(&built.bytes).unwrap()),
            [0xE1],
            "length {length}"
        );
    }
    // A length of 2, an empty comment, is a segment.
    let mut builder = JpegBuilder::new();
    builder.exif(&TIFF).raw(&[0xFF, 0xFE, 0, 2]).app2(&MPF);
    let built = builder.build();
    assert_eq!(
        segments_of(&built.bytes),
        Segments {
            frame: baseline(640, 480),
            exif: Some(exif_block(&built, 0)),
            xmp: None,
            mpf: Some(mpf_block(&built, 0)),
            photoshop: Vec::new(),
        }
    );
}

#[test]
fn a_segment_running_past_the_end_of_the_file_ends_the_walk() {
    // MPF, then an Exif segment cut by the end of the file: the segment
    // is not taken, and what came before it is kept.
    let mut builder = JpegBuilder::new();
    builder.app2(&MPF).exif(&TIFF);
    let built = builder.build();
    let tiff = built.exif_tiff(0);
    let mpf = Some(mpf_block(&built, 0));
    for cut in tiff.start..tiff.end {
        let bytes = built.truncated(usize::try_from(cut).unwrap());
        assert_eq!(
            segments_of(&bytes),
            Segments {
                frame: None,
                exif: None,
                xmp: None,
                mpf: mpf.clone(),
                photoshop: Vec::new(),
            },
            "cut at {cut}"
        );
    }
    // Ending exactly at the end of the file is not past it.
    let bytes = built.truncated(usize::try_from(tiff.end).unwrap());
    assert_eq!(
        segments_of(&bytes),
        Segments {
            frame: None,
            exif: Some(exif_block(&built, 0)),
            xmp: None,
            mpf,
            photoshop: Vec::new(),
        }
    );
}

#[test]
fn a_second_exif_segment_is_skipped() {
    let mut other = TIFF;
    other[..2].copy_from_slice(b"MM");
    let mut builder = JpegBuilder::new();
    builder.exif(&TIFF).exif(&other);
    let built = builder.build();
    let found = segments_of(&built.bytes);
    assert_eq!(found.exif, Some(exif_block(&built, 0)));
    assert_ne!(exif_block(&built, 0), exif_block(&built, 1));
    assert_eq!(found.frame, baseline(640, 480));
}

#[test]
fn an_exif_segment_behind_jfif_is_found() {
    let mut builder = JpegBuilder::new();
    builder.jfif().exif(&TIFF);
    let built = builder.build();
    let found = segments_of(&built.bytes);
    // After SOI's 2 bytes and the 18 of the JFIF segment.
    assert_eq!(built.exif_tiff(0).start, 2 + 18 + 10);
    assert_eq!(found.exif, Some(exif_block(&built, 0)));
    assert_eq!(found.frame, baseline(640, 480));
}

#[test]
fn an_xmp_segment_is_not_exif() {
    let mut builder = JpegBuilder::new();
    builder.xmp("<x:xmpmeta/>");
    let built = builder.build();
    assert_eq!(
        segments_of(&built.bytes),
        Segments {
            frame: baseline(640, 480),
            exif: None,
            xmp: Some(built.xmp_packet(0)),
            mpf: None,
            photoshop: Vec::new(),
        }
    );
    // XMP first, then Exif: the Exif segment is the one taken.
    builder.exif(&TIFF);
    let built = builder.build();
    assert_eq!(segments_of(&built.bytes).exif, Some(exif_block(&built, 0)));
}

#[test]
fn the_xmp_segment_is_found_before_or_after_the_exif_segment() {
    for xmp_first in [false, true] {
        let mut builder = JpegBuilder::new();
        if xmp_first {
            builder.xmp("<x:xmpmeta/>").exif(&TIFF);
        } else {
            builder.exif(&TIFF).xmp("<x:xmpmeta/>");
        }
        let built = builder.build();
        let found = segments_of(&built.bytes);
        assert_eq!(found.exif, Some(exif_block(&built, 0)), "{xmp_first}");
        let packet = built.xmp_packet(0);
        assert_eq!(found.xmp, Some(packet.clone()), "{xmp_first}");
        // The packet alone, after the identifier, to the segment's end.
        let at = usize::try_from(packet.start).unwrap();
        let end = usize::try_from(packet.end).unwrap();
        assert_eq!(&built.bytes[at..end], b"<x:xmpmeta/>");
        assert_eq!(&built.bytes[at - 29..at], b"http://ns.adobe.com/xap/1.0/\0");
    }
}

#[test]
fn a_second_xmp_segment_is_skipped() {
    let mut builder = JpegBuilder::new();
    builder.xmp("<first/>").exif(&TIFF).xmp("<second/>");
    let built = builder.build();
    let found = segments_of(&built.bytes);
    assert_eq!(found.xmp, Some(built.xmp_packet(0)));
    assert_ne!(built.xmp_packet(0), built.xmp_packet(1));
    assert_eq!(found.exif, Some(exif_block(&built, 0)));
}

#[test]
fn every_photoshop_segment_is_kept_in_file_order_before_or_after_app1() {
    for photoshop_first in [false, true] {
        let mut builder = JpegBuilder::new();
        if photoshop_first {
            builder.photoshop(b"first").exif(&TIFF).xmp("<x:xmpmeta/>");
        } else {
            builder.exif(&TIFF).xmp("<x:xmpmeta/>").photoshop(b"first");
        }
        builder.photoshop(b"second");
        let built = builder.build();
        let found = segments_of(&built.bytes);
        assert_eq!(
            found.photoshop,
            [built.photoshop_resources(0), built.photoshop_resources(1)],
            "{photoshop_first}"
        );
        let at = usize::try_from(found.photoshop[1].start).unwrap();
        assert_eq!(&built.bytes[at..at + 6], b"second");
        assert_eq!(found.exif, Some(exif_block(&built, 0)));
        assert_eq!(found.xmp, Some(built.xmp_packet(0)));
    }
}

#[test]
fn an_app13_segment_without_the_whole_photoshop_identifier_is_not_kept() {
    let mut builder = JpegBuilder::new();
    // The identifier without its zero, another program's, an APP1
    // segment holding it, and the identifier alone, which is kept with
    // no resource.
    builder
        .segment(0xED, b"Photoshop 3.08BIM")
        .segment(0xED, b"Adobe_CM\0")
        .segment(APP1, b"Photoshop 3.0\08BIM")
        .photoshop(b"");
    let built = builder.build();
    let found = segments_of(&built.bytes);
    assert_eq!(found.photoshop, [built.photoshop_resources(0)]);
    assert!(found.photoshop[0].is_empty());
}

#[test]
fn an_app1_segment_without_the_whole_xmp_identifier_is_not_xmp() {
    // Extended XMP, which starts with another URI; the URI without its
    // zero byte, cut short, and with another byte in place of the
    // zero: none is XMP, and each lets an XMP segment after it be
    // taken.
    let extended = b"http://ns.adobe.com/xmp/extension/\0GUID";
    let no_zero = b"http://ns.adobe.com/xap/1.0/<x:xmpmeta/>";
    let short = b"http://ns.adobe.com/xap/1.0";
    let other = b"http://ns.adobe.com/xap/1.0/\x01<x:xmpmeta/>";
    for payload in [&extended[..], no_zero, short, other, b""] {
        let mut builder = JpegBuilder::new();
        builder.segment(0xE1, payload);
        assert_eq!(
            segments_of(&builder.build().bytes).xmp,
            None,
            "{payload:02X?}"
        );
        builder.xmp("<x:xmpmeta/>");
        let built = builder.build();
        assert_eq!(
            segments_of(&built.bytes).xmp,
            Some(built.xmp_packet(0)),
            "{payload:02X?}"
        );
    }
    // The identifier alone is XMP, with an empty packet.
    let mut builder = JpegBuilder::new();
    builder.xmp("");
    let built = builder.build();
    let packet = built.xmp_packet(0);
    assert_eq!(packet.start, packet.end);
    assert_eq!(segments_of(&built.bytes).xmp, Some(packet));
}

#[test]
fn an_app1_segment_without_the_whole_exif_identifier_is_not_exif() {
    // Too short to hold the identifier, then with another byte where
    // its second zero should be; each followed by an Exif segment, which
    // is taken.
    let mut not_exif = b"Exif\0\x01".to_vec();
    not_exif.extend_from_slice(&TIFF);
    for payload in [&b"Exif\0"[..], b"Exif", b"", &not_exif[..]] {
        let mut builder = JpegBuilder::new();
        builder.segment(0xE1, payload).exif(&TIFF);
        let built = builder.build();
        assert_eq!(
            segments_of(&built.bytes).exif,
            Some(exif_block(&built, 0)),
            "{payload:02X?}"
        );
        // Alone, it gives no Exif segment.
        let mut builder = JpegBuilder::new();
        builder.segment(0xE1, payload);
        assert_eq!(
            segments_of(&builder.build().bytes).exif,
            None,
            "{payload:02X?}"
        );
    }
}

#[test]
fn an_exif_segment_with_nothing_after_its_identifier_is_taken() {
    // Its block is empty: the reader of the block finds the TIFF header
    // missing.
    let mut builder = JpegBuilder::new();
    builder.exif(&[]);
    let built = builder.build();
    let tiff = built.exif_tiff(0);
    assert_eq!(tiff.start, tiff.end);
    assert_eq!(
        segments_of(&built.bytes).exif,
        Some(Block::new(tiff.start, tiff))
    );
}

#[test]
fn the_first_mpf_segment_is_found_among_app2_segments() {
    // A color profile first, an APP2 segment of another kind, and a
    // second MPF segment after the first.
    let mut builder = JpegBuilder::new();
    builder.app2(b"ICC_PROFILE\0\x01\x01").app2(&MPF).app2(&MPF);
    let built = builder.build();
    let found = segments_of(&built.bytes);
    let mpf = found.mpf.unwrap();
    assert_eq!(mpf, mpf_block(&built, 1));
    assert_eq!(mpf.base(), built.app2_payload(1).start + 4);
    assert_eq!(mpf.bounds(), &(mpf.base()..mpf.base() + 14));
    let at = usize::try_from(mpf.base()).unwrap();
    assert_eq!(built.bytes[at..at + 4], [b'M', b'M', 0, 42]);
    assert_eq!(found.exif, None);
}

#[test]
fn an_app2_segment_without_the_whole_mpf_identifier_is_not_mpf() {
    for payload in [&b"MPF"[..], b"MPF\x01", b""] {
        let mut builder = JpegBuilder::new();
        builder.app2(payload).app2(&MPF);
        let built = builder.build();
        assert_eq!(
            segments_of(&built.bytes).mpf,
            Some(mpf_block(&built, 1)),
            "{payload:02X?}"
        );
    }
    // The identifier alone is MPF, with an empty block.
    let mut builder = JpegBuilder::new();
    builder.app2(b"MPF\0");
    let built = builder.build();
    let end = built.app2_payload(0).end;
    assert_eq!(
        segments_of(&built.bytes).mpf,
        Some(Block::new(end, end..end))
    );
}

#[test]
fn no_frame_header_gives_no_frame() {
    // The stub's frame header given each marker among the frame markers
    // that is no frame marker: the walk goes on to SOS.
    for marker in [0xC4, 0xC8, 0xCC] {
        let mut builder = JpegBuilder::new();
        builder.exif(&TIFF).frame(640, 480, marker);
        let built = builder.build();
        assert_eq!(
            segments_of(&built.bytes),
            Segments {
                frame: None,
                exif: Some(exif_block(&built, 0)),
                xmp: None,
                mpf: None,
                photoshop: Vec::new(),
            },
            "marker {marker:02X}"
        );
    }
}

#[test]
fn sos_first_gives_nothing() {
    let mut builder = JpegBuilder::new();
    builder.segment(0xDA, &SOS).exif(&TIFF).app2(&MPF);
    assert_eq!(segments_of(&builder.build().bytes), Segments::default());
}

#[test]
fn eoi_before_the_frame_header_keeps_what_came_before() {
    // EOI, then MPF, and EOI followed by two bytes that would make it a
    // 2-byte segment if it had a length: either way the walk ends at
    // EOI.
    for eoi in [&[0xFF, 0xD9][..], &[0xFF, 0xD9, 0x00, 0x02]] {
        let mut builder = JpegBuilder::new();
        builder.exif(&TIFF).raw(eoi).app2(&MPF);
        let built = builder.build();
        assert_eq!(
            segments_of(&built.bytes),
            Segments {
                frame: None,
                exif: Some(exif_block(&built, 0)),
                xmp: None,
                mpf: None,
                photoshop: Vec::new(),
            },
            "{eoi:02X?}"
        );
    }
}

#[test]
fn a_lossless_frame_is_kept_as_found() {
    let mut builder = JpegBuilder::new();
    builder.frame(512, 256, 0xC3);
    let frame = segments_of(&builder.build().bytes).frame.unwrap();
    assert_eq!(
        frame,
        Frame {
            width: 512,
            height: 256,
            precision: 8,
            marker: 0xC3
        }
    );
    assert!(frame.is_lossless());
}

#[test]
fn the_precision_is_the_one_the_frame_header_gives() {
    // A number no process allows is given all the same.
    for precision in [0, 2, 12, 16, 255] {
        let mut payload = frame_payload(100, 50);
        payload[0] = precision;
        let mut builder = JpegBuilder::new();
        builder.segment(0xC3, &payload);
        let bytes = builder.build().bytes;
        let frame = probe_in(&bytes, 0, bytes.len() as u64).unwrap().unwrap();
        assert_eq!((frame.width, frame.height), (100, 50));
        assert_eq!(frame.precision, precision);
    }
}

#[test]
fn only_the_first_frame_header_is_looked_at() {
    // A frame header of 100 by 50 before the main image's: it is the
    // one kept.
    let mut builder = JpegBuilder::new();
    builder.segment(0xC2, &frame_payload(100, 50));
    assert_eq!(
        segments_of(&builder.build().bytes).frame,
        Some(Frame {
            width: 100,
            height: 50,
            precision: 8,
            marker: 0xC2
        })
    );
    // One with a zero side, or too short to hold the size, gives no
    // frame, and the main image's, which has a size, is not taken.
    let short = &frame_payload(100, 50)[..4];
    for payload in [frame_payload(0, 50), frame_payload(100, 0), short.to_vec()] {
        let mut builder = JpegBuilder::new();
        builder.exif(&TIFF).segment(0xC0, &payload);
        let built = builder.build();
        assert_eq!(
            segments_of(&built.bytes),
            Segments {
                frame: None,
                exif: Some(exif_block(&built, 0)),
                xmp: None,
                mpf: None,
                photoshop: Vec::new(),
            },
            "{payload:02X?}"
        );
    }
    // The main image's own with a zero side.
    for (width, height) in [(0, 480), (640, 0)] {
        let mut builder = JpegBuilder::new();
        builder.frame(width, height, 0xC0);
        assert_eq!(segments_of(&builder.build().bytes).frame, None);
    }
}

#[test]
fn the_cap_counts_every_fill_byte_and_marker() {
    // After SOI: `fill` fill bytes, one step each, then the stub's DQT,
    // DHT and frame header, one step each, so the frame header is the
    // step `fill + 3`.
    let at_cap = default_cap() - 3;
    for (fill, found) in [(at_cap, true), (at_cap + 1, false)] {
        let mut builder = JpegBuilder::new();
        builder.fill(fill);
        let built = builder.build();
        let frame = found.then(|| baseline(640, 480)).flatten();
        assert_eq!(segments_of(&built.bytes).frame, frame, "fill {fill}");
        assert_eq!(probe_all(&built.bytes).unwrap(), frame, "fill {fill}");
    }
    // Segments count across what the walk yields: an Exif segment and
    // empty comments, a step each, then the stub's three.
    let comments = default_cap() - 4;
    for (count, found) in [(comments, true), (comments + 1, false)] {
        let mut builder = JpegBuilder::new();
        builder.exif(&TIFF);
        for _ in 0..count {
            builder.segment(0xFE, &[]);
        }
        let built = builder.build();
        let segments = segments_of(&built.bytes);
        assert_eq!(segments.exif, Some(exif_block(&built, 0)), "{count}");
        let frame = found.then(|| baseline(640, 480)).flatten();
        assert_eq!(segments.frame, frame, "{count} comments");
        assert_eq!(probe_all(&built.bytes).unwrap(), frame, "{count}");
    }
}

#[test]
fn a_raised_cap_reads_the_segments_after_many_fill_bytes() {
    // An Exif segment, a step, then `fill` fill bytes, then the stub's
    // DQT, DHT and frame header: the frame header is the step
    // `fill + 4`.
    let fill = default_cap();
    let mut builder = JpegBuilder::new();
    builder.exif(&TIFF);
    builder.fill(fill);
    let built = builder.build();
    let exif = Some(exif_block(&built, 0));
    let cap = u32::try_from(fill + 4).unwrap();
    for (limits, frame) in [
        (Limits::default(), None),
        (Limits::default().with_max_jpeg_markers(cap - 1), None),
        (
            Limits::default().with_max_jpeg_markers(cap),
            baseline(640, 480),
        ),
        (Limits::unlimited(), baseline(640, 480)),
    ] {
        let segments = segments_within(&built.bytes, &limits);
        assert_eq!(segments.exif, exif, "{limits:?}");
        assert_eq!(segments.frame, frame, "{limits:?}");
    }
}

#[test]
fn a_cap_of_zero_reads_no_segment_and_does_not_fail() {
    let built = camera_jpeg();
    let limits = Limits::default().with_max_jpeg_markers(0);
    assert_eq!(segments_within(&built.bytes, &limits), Segments::default());
}

#[test]
fn the_walk_ends_at_the_end_of_an_endless_run_of_fill_bytes() {
    // SOI, then nothing but fill bytes, more than the default cap many
    // times over. Under the largest cap, the walk ends where its range
    // does: at the last byte, whose code would lie past the end.
    let fill = 100 * default_cap();
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(std::iter::repeat_n(0xFF, fill));
    let mut src = Source::new(Cursor::new(&bytes[..])).unwrap();
    let len = src.len();
    let mut walk = Walk::from_soi(&mut src, 0, len, u32::MAX).unwrap().unwrap();
    assert!(walk.next().is_none());
    assert_eq!(walk.pos, len - 1);
    // One step for each fill byte; the last one's ends the walk.
    assert_eq!(walk.steps, u32::try_from(fill).unwrap());
}

#[test]
fn a_file_not_starting_with_soi_and_a_marker_is_no_jpeg_file() {
    let bytes = camera_jpeg().bytes;
    let tiff = [b'I', b'I', 42, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(read_segments(&tiff), None);
    for start in [[0xFF, 0xD8, 0x00], [0xFF, 0xD9, 0xFF], [0x00, 0xD8, 0xFF]] {
        let mut bytes = bytes.clone();
        bytes[..3].copy_from_slice(&start);
        assert_eq!(read_segments(&bytes), None, "{start:02X?}");
    }
    // The same file from its start is one.
    assert!(read_segments(&bytes).is_some());
}

#[test]
fn a_file_shorter_than_soi_and_a_marker_is_no_jpeg_file() {
    // Empty, one byte, and SOI without the marker after it: none is
    // long enough to read the 3 bytes from, and none is an error.
    let bytes = camera_jpeg().bytes;
    for len in 0..3 {
        assert_eq!(read_segments(&bytes[..len]), None, "{len}");
    }
}

#[test]
fn a_failing_reader_is_an_error() {
    let bytes = far_jpeg();
    let mut src = Source::new(FailsFar(Cursor::new(bytes.clone()))).unwrap();
    let err = segments(&mut src, &Limits::default()).expect_err("the reader fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    let mut src = Source::new(FailsFar(Cursor::new(bytes.clone()))).unwrap();
    let len = u64::try_from(bytes.len()).unwrap();
    let err = probe(&mut src, 0, len, &Limits::default()).expect_err("the reader fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    // Read without the failure, the same bytes give the Exif segment.
    assert!(segments_of(&bytes).exif.is_some());
}

#[test]
fn the_walk_ends_after_an_error() {
    let bytes = far_jpeg();
    let mut src = Source::new(FailsFar(Cursor::new(bytes.clone()))).unwrap();
    let len = u64::try_from(bytes.len()).unwrap();
    let mut walk = Walk::from_soi(&mut src, 0, len, Limits::default().max_jpeg_markers())
        .unwrap()
        .unwrap();
    // The two comments, read from the first block.
    for _ in 0..2 {
        assert_eq!(walk.next().unwrap().unwrap().marker, 0xFE);
    }
    let err = walk.next().unwrap().expect_err("the reader fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    assert!(walk.next().is_none());
    assert!(walk.next().is_none());
}

#[test]
fn every_prefix_of_a_file_gives_what_lies_wholly_inside_it() {
    let mut builder = JpegBuilder::new();
    builder
        .jfif()
        .fill(2)
        .exif(&TIFF)
        .marker(0xD0)
        .xmp("<x:xmpmeta/>")
        .app2(&MPF)
        .segment(0xFE, b"a comment")
        .after_eoi(&jpeg_stub(160, 120, 0xC0))
        .pad(16);
    let built = builder.build();
    let whole = segments_of(&built.bytes);
    assert_eq!(whole.frame, baseline(640, 480));
    for cut in 0..=built.bytes.len() {
        let found = read_segments(&built.truncated(cut));
        let cut = u64::try_from(cut).unwrap();
        // What lies inside the prefix is found, as in the whole file,
        // once the prefix holds SOI and a marker.
        let exif = built.exif_tiff(0);
        let expected = (cut >= 3).then(|| Segments {
            frame: (cut >= built.frame_header() + 13)
                .then_some(whole.frame)
                .flatten(),
            exif: (cut >= exif.end).then(|| whole.exif.clone()).flatten(),
            xmp: (cut >= built.xmp_packet(0).end)
                .then(|| whole.xmp.clone())
                .flatten(),
            mpf: (cut >= built.app2_payload(0).end)
                .then(|| whole.mpf.clone())
                .flatten(),
            photoshop: Vec::new(),
        });
        assert_eq!(found, expected, "cut at {cut}");
    }
}

#[test]
fn damaged_files_never_panic() {
    let built = camera_jpeg();
    // The image after the main image's EOI is not walked, so the bytes
    // up to it are the ones to damage.
    let end = usize::try_from(built.after_eoi(0)).unwrap();
    for at in 0..end {
        for value in [0x00, 0xFF, !built.bytes[at]] {
            let mut bytes = built.bytes.clone();
            bytes[at] = value;
            let mut src = Source::new(Cursor::new(&bytes[..])).unwrap();
            segments(&mut src, &Limits::default()).expect("only a reader's failure is an error");
            let _ = probe_all(&bytes);
        }
    }
}
