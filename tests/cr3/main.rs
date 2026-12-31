// SPDX-License-Identifier: GPL-3.0-or-later

//! The CR3 reader from outside the crate, on small files built in code: how a
//! CR3 is told from other files built from boxes, which boxes it lists, which
//! previews, entries and metadata it gives, and what reading its raw data says.
//!
//! Then the real CR3 sample files, when they have been downloaded (see
//! [`support::samples::path`]). Their expected values are in files of their own:
//!
//! - `samples.rs`: the boxes, the previews and the directories;
//! - `metadata.rs`: the metadata.

mod metadata;
mod samples;
#[path = "../support/mod.rs"]
mod support;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::{self, Cursor, Read, Seek, SeekFrom};
use std::rc::Rc;

use metadata::{ASPECT_CROPS, METADATA};
use raw_files::box_types::{canon, extended, iso};
use raw_files::{
    BoxType, CameraFile, CameraState, Directory, ErrorKind, FileBox, FocusPoints, Format, Limits,
    Make, Options, Orientation, PreviewFormat, Rating, RawCompression, Size, Value, Xmp, tags,
};
use samples::SAMPLES;
use support::canon::{rf, structure};
use support::cr3::{
    BoxBuilder, EXIF, FULL_SIZE, MAKER_NOTE, PREVIEW_SIZE, RATING, RAW_SIZE, SMALL_RAW_SIZE,
    SizeForm, THUMBNAIL_SIZE, UNDEFINED, VERSION, XMP, at_mut, bare_tiff, bare_tiff_of, coding,
    coding_mut, cr3, file, first_mut, ftyp, hevc_cr3, place, preview_mut, record, tiff_block,
    timed,
};
use support::jpeg_stub::{jpeg_stub, stub};
use support::samples::{Folder, check_every, check_metadata, check_tables, path, sides};
use support::size_of;
use support::tiff_builder::{Order, TiffBuilder};

/// `boxes` as lines: the type of each, below the one that holds it.
fn lines(boxes: &[FileBox], depth: usize, out: &mut Vec<String>) {
    for file_box in boxes {
        out.push(format!("{}{}", "  ".repeat(depth), file_box.box_type()));
        lines(file_box.children(), depth + 1, out);
    }
}

/// The types of every box of the file `bytes`, one a line.
fn listed(bytes: &[u8]) -> Vec<String> {
    let file = CameraFile::from_bytes(bytes).unwrap();
    let mut out = Vec::new();
    lines(file.boxes(), 0, &mut out);
    out
}

/// A track whose description is `description`, as lines.
const TRACK: &str = "  trak
    tkhd
    mdia
      mdhd
      hdlr
      minf
        vmhd
        dinf
          dref
            url 
        stbl
          stsd
            DESCRIPTION
          stts
          stsc
          stsz
          free
          co64";

/// Every box of the small CR3, with `thumbnail`, `picture` and `preview` as the
/// lines of its three pictures' boxes.
fn expected(thumbnail: &str, picture: &str, preview: &str) -> Vec<String> {
    let raw = "CRAW
              CMP1
              CDI1
                IAD1";
    let tracks = [picture, raw, raw, "CTMD"].map(|name| TRACK.replace("DESCRIPTION", name));
    let text = format!(
        "ftyp
moov
  85c0b687-820f-11e0-8111-f4ce462b6a48
    CNCV
    CCTP
      CCDT
      CCDT
      CCDT
    CTBO
    free
    CMT1
    CMT2
    CMT3
    CMT4
    {thumbnail}
  mvhd
{}
be7acfcb-97a9-42e8-9c71-999491e3afac
eaf42b5e-1c98-4b88-b9fb-b7dc406e4d16
  {preview}
mdat",
        tracks.join("\n")
    );
    text.lines().map(str::to_owned).collect()
}

#[test]
fn a_cr3_opens_as_one_and_lists_its_boxes() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(opened.format(), Format::Cr3);
    let jpeg = "CRAW
              JPEG";
    assert_eq!(listed(&bytes), expected("THMB", jpeg, "PRVW"));
}

#[test]
fn a_cr3_whose_pictures_are_hevc_lists_the_boxes_inside_them() {
    let picture = |kind: &str, indent: &str| {
        let inside = ["CISZ", "hvcC", "IMGD"].map(|name| format!("\n{indent}{name}"));
        format!("{kind}{}", inside.concat())
    };
    let hevc = "CRAW
              HEVC
                GRID";
    assert_eq!(
        listed(&file(&hevc_cr3())),
        expected(&picture("THMB", "      "), hevc, &picture("PRVW", "    "))
    );
}

/// The sizes of the previews of the file `bytes`.
fn preview_sizes(bytes: &[u8]) -> Vec<raw_files::Size> {
    let opened = CameraFile::from_bytes(bytes).unwrap();
    opened.previews().iter().map(|found| found.size()).collect()
}

#[test]
fn a_cr3_gives_its_three_jpegs_smallest_first_and_upright() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let sizes = [THUMBNAIL_SIZE, PREVIEW_SIZE, FULL_SIZE];
    assert_eq!(opened.previews().len(), 3);
    for (preview, size) in opened.previews().iter().zip(sizes) {
        assert_eq!(preview.size(), size_of(size));
        assert_eq!(preview.format(), PreviewFormat::Jpeg);
        assert_eq!(preview.orientation(), Orientation::Rotate270);
        assert_eq!(opened.read_preview(preview).unwrap(), stub(size));
    }
    // The metadata says the same, so that the two never disagree.
    assert_eq!(opened.metadata().orientation(), Orientation::Rotate270);
}

/// The size is the frame header's, whatever the box says, and bytes that hold no
/// picture are no preview.
#[test]
fn a_preview_is_measured_from_its_own_bytes() {
    let mut boxes = cr3();
    let thumbnail = at_mut(&mut boxes, &[b"moov", b"uuid", b"THMB"]);
    *thumbnail = support::cr3::thumbnail((320, 240), &stub(THUMBNAIL_SIZE));
    let holder = preview_mut(&mut boxes);
    *holder.child_mut(b"PRVW") = support::cr3::preview(PREVIEW_SIZE, &[0; 200]);
    place(&mut boxes);
    let expected = [THUMBNAIL_SIZE, FULL_SIZE].map(size_of);
    assert_eq!(preview_sizes(&file(&boxes)), expected);
    // A lossless frame is raw data.
    first_mut(&mut boxes, b"mdat").before = jpeg_stub(6000, 4000, 0xC3);
    place(&mut boxes);
    assert_eq!(preview_sizes(&file(&boxes)), [size_of(THUMBNAIL_SIZE)]);
}

/// The full-size picture and the timed metadata are last in the file, so a file cut
/// there loses the one it is cut in, and what follows.
#[test]
fn a_cr3_cut_in_its_data_keeps_what_comes_before() {
    let mut bytes = file(&cr3());
    let sizes = [THUMBNAIL_SIZE, PREVIEW_SIZE, FULL_SIZE].map(size_of);
    for (cut, kept) in [(1, 3), (timed().len(), 2)] {
        bytes.truncate(bytes.len() - cut);
        assert_eq!(preview_sizes(&bytes), sizes[..kept]);
        let opened = CameraFile::from_bytes(&bytes).unwrap();
        assert_eq!(opened.entries().directories(), FOUR);
    }
}

#[test]
fn a_cr3_without_a_sound_first_directory_shows_its_previews_as_stored() {
    let mut damaged = cr3();
    at_mut(&mut damaged, &[b"moov", b"uuid", b"CMT1"]).before = vec![0; 4];
    place(&mut damaged);
    let mut missing = cr3();
    at_mut(&mut missing, &[b"moov", b"uuid", b"CMT1"]).kind = *b"free";
    for boxes in [damaged, missing] {
        let bytes = file(&boxes);
        let opened = CameraFile::from_bytes(&bytes).unwrap();
        assert_eq!(opened.previews().len(), 3);
        for preview in opened.previews() {
            assert_eq!(preview.orientation(), Orientation::NoTransforms);
        }
        assert_eq!(opened.metadata().orientation(), Orientation::NoTransforms);
    }
}

/// The decoder's configuration of an HEVC picture lies in another box.
#[test]
fn a_cr3_whose_pictures_are_hevc_opens_and_gives_no_preview() {
    let bytes = file(&hevc_cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(opened.format(), Format::Cr3);
    assert!(opened.previews().is_empty());
    assert_eq!(opened.metadata().orientation(), Orientation::Rotate270);
}

/// Every entry of the file `bytes`: its directory, its tag and its value, read
/// from the file.
fn entries(bytes: &[u8]) -> Vec<(Directory, u16, Value)> {
    let opened = CameraFile::from_bytes(bytes).unwrap();
    let read = |entry| opened.read_value(entry).unwrap();
    let listed = opened.entries().iter();
    listed
        .map(|entry| (entry.directory(), entry.tag(), read(entry)))
        .collect()
}

/// The directories of the four boxes, which have the names of a NEF's.
const FOUR: [Directory; 4] = [
    Directory::Ifd(0),
    Directory::Exif,
    Directory::Gps,
    Directory::MakerNote,
];

/// Those of the timed metadata, which every file measured has.
const TIMED: [Directory; 4] = [
    Directory::TimedExif(7),
    Directory::TimedMakerNote(7),
    Directory::TimedMakerNote(8),
    Directory::TimedMakerNote(9),
];

/// The four directories of the boxes have the names and the order that a NEF's have,
/// though the MakerNote's box comes before the GPS one. The timed metadata's come
/// after them. Each lists its entries as the file does.
#[test]
fn a_cr3_lists_the_entries_of_its_directories() {
    let bytes = file(&cr3());
    let text = |text: &[u8]| Value::Ascii(text.to_vec());
    let rational = |values: &[(u32, u32)]| {
        let fractions = values
            .iter()
            .map(|&(over, under)| support::fraction(over, under));
        Value::Rational(fractions.collect())
    };
    let (width, height) = FULL_SIZE;
    let expected = [
        (Directory::Ifd(0), 0x010F, text(b"Canon\0")),
        (Directory::Ifd(0), 0x0110, text(b"Canon EOS R8\0")),
        (Directory::Ifd(0), 0x0112, Value::Short(vec![8])),
        (Directory::Exif, 0x829A, rational(&[(1, 250)])),
        (Directory::Exif, 0x829D, rational(&[(8, 1)])),
        (Directory::Exif, 0x8827, Value::Short(vec![200])),
        (Directory::Exif, 0x9003, text(b"2026:12:29 10:20:30\0")),
        (Directory::Exif, 0xA002, Value::Short(vec![width])),
        (Directory::Exif, 0xA003, Value::Short(vec![height])),
        (
            Directory::Exif,
            0xA432,
            rational(&[(24, 1), (105, 1), (0, 1), (0, 1)]),
        ),
        (Directory::Exif, 0xA434, text(b"RF24-105mm F4-7.1 IS STM\0")),
        (Directory::Gps, 0x0000, Value::Byte(vec![2, 3, 0, 0])),
        (Directory::MakerNote, 0x0026, Value::Short(vec![8, 0, 1, 1])),
        (Directory::MakerNote, 0x0010, Value::Long(vec![0x8000_0487])),
        (Directory::MakerNote, 0x0001, Value::Short(vec![6, 0, 0])),
        (TIMED[0], 0xA406, Value::Short(vec![0])),
        (TIMED[1], 0x0001, Value::Short(vec![6, 0, 0])),
        (TIMED[1], 0x0026, Value::Short(vec![8, 0, 1, 1])),
        (TIMED[2], 0x4001, Value::Short(vec![1, 2, 3, 4])),
        (TIMED[2], 0x4005, Value::Short(vec![5])),
        (TIMED[2], 0x000D, Value::Short(vec![9, 9, 9])),
        (TIMED[3], 0x4015, Value::Short(vec![7, 7, 7])),
        (TIMED[3], 0x4033, Value::Short(vec![1])),
        (TIMED[3], 0x402E, Value::Short(vec![2, 2])),
    ];
    assert_eq!(entries(&bytes), expected);

    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let listed = opened.entries();
    let names = [
        "IFD0",
        "Exif",
        "GPS",
        "MakerNote",
        "Timed Exif 7",
        "Timed MakerNote 7",
        "Timed MakerNote 8",
        "Timed MakerNote 9",
    ];
    let shown: Vec<_> = listed
        .directories()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(shown, names);
    assert!(listed.skipped_directories().is_empty());
    let taken = listed.entry(Directory::Exif, tags::exif::DATE_TIME_ORIGINAL);
    let taken = taken.unwrap();
    assert_eq!(taken.name(), Some("DateTimeOriginal"));
    // The range is one of the file, not of the box.
    let range = taken.byte_range().unwrap();
    let range = usize::try_from(range.start).unwrap()..usize::try_from(range.end).unwrap();
    assert_eq!(&bytes[range], b"2026:12:29 10:20:30\0");
    // No standard names the tags of a MakerNote.
    for directory in [Directory::MakerNote, TIMED[1], TIMED[2], TIMED[3]] {
        let mut entries = listed.in_directory(directory).iter();
        assert!(entries.all(|entry| entry.name().is_none()));
    }
    let scene = listed.entry(TIMED[0], tags::exif::SCENE_CAPTURE_TYPE);
    assert_eq!(scene.unwrap().name(), Some("SceneCaptureType"));
}

/// The small CR3 with `structure` in place of one of its timed directories, that of
/// the record of type 8.
fn with_timed_structure(structure: &[u8]) -> Vec<u8> {
    let mut boxes = cr3();
    let records = [
        record(7, &tiff_block(EXIF, &bare_tiff(&[(0xA406, &[0])]))),
        record(8, &tiff_block(MAKER_NOTE, structure)),
        record(9, &tiff_block(MAKER_NOTE, &bare_tiff(&[(0x4015, &[7])]))),
    ];
    first_mut(&mut boxes, b"mdat").after = records.concat();
    place(&mut boxes);
    file(&boxes)
}

/// Each costs its own directory, as a damaged box does.
#[test]
fn a_damaged_structure_of_the_timed_metadata_costs_its_directory_alone() {
    // Long enough for the four entries that an offset of 4 would find.
    let sound = bare_tiff(&[
        (0x4001, &[1]),
        (0x4005, &[2]),
        (0x000D, &[3]),
        (0x404B, &[4]),
    ]);
    // No header, a directory past the block, one inside the header, one cut short,
    // and nothing at all.
    for damage in [
        |structure: &mut Vec<u8>| structure[0] = b'X',
        |structure: &mut Vec<u8>| structure[4] = 0xFF,
        |structure: &mut Vec<u8>| structure[4] = 4,
        |structure: &mut Vec<u8>| structure.truncate(12),
        |structure: &mut Vec<u8>| structure.clear(),
    ] {
        let mut structure = sound.clone();
        damage(&mut structure);
        let bytes = with_timed_structure(&structure);
        let opened = CameraFile::from_bytes(&bytes).unwrap();
        let left = [&FOUR[..], &[TIMED[0], TIMED[3]]].concat();
        assert_eq!(opened.entries().directories(), left);
        assert!(opened.entries().skipped_directories().is_empty());
        assert_eq!(opened.previews().len(), 3);
    }
}

/// A value past the end of its block is left out, though its record and the file go
/// on. The bytes after the last entry are its value's, and no offset of a directory.
#[test]
fn a_value_of_the_timed_metadata_lies_inside_its_block() {
    let values: &[u16] = &[10, 0, 0, 0];
    let mut structure = bare_tiff(&[(0x4005, &[5]), (0x4001, values)]);
    let bytes = with_timed_structure(&structure);
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let entry = opened.entries().entry(TIMED[2], 0x4001).unwrap();
    assert_eq!(
        opened.read_value(&entry).unwrap(),
        Value::Short(values.to_vec())
    );
    assert_eq!(opened.entries().directories().len(), 7);
    structure.pop();
    let bytes = with_timed_structure(&structure);
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let entries = opened.entries();
    let kept = entries
        .in_directory(TIMED[2])
        .iter()
        .map(|entry| entry.tag());
    assert!(kept.eq([0x4005]));
    assert_eq!(entries.skipped_entries(TIMED[2]), 1);
}

/// A reader that notes where each read starts.
struct Noting {
    inner: Cursor<Vec<u8>>,
    starts: Rc<RefCell<Vec<u64>>>,
}

impl Read for Noting {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.starts.borrow_mut().push(self.inner.position());
        self.inner.read(buf)
    }
}

impl Seek for Noting {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

/// The bytes of the CameraInfo of an EOS R8, the body of the small CR3, whose
/// temperature is that of [`rf`]. It holds the shutter count 149.
fn camera_info() -> Vec<u8> {
    let mut info = vec![0; 4608];
    info[3058] = 153;
    info[3369] = 149;
    info
}

/// The small CR3 with the MakerNote [`rf`] and `records` as its timed metadata.
fn with_timed(records: &[Vec<u8>]) -> Vec<BoxBuilder> {
    let mut boxes = cr3();
    at_mut(&mut boxes, &[b"moov", b"uuid", b"CMT3"]).before = structure(rf);
    first_mut(&mut boxes, b"mdat").after = records.concat();
    place(&mut boxes);
    boxes
}

/// CameraInfo has the count in the timed metadata, in the directory of record type 8, as
/// on every measured file. Nowhere else is it read.
#[test]
fn the_shutter_count_comes_from_the_timed_metadata() {
    let count = |boxes: &[BoxBuilder]| {
        let bytes = file(boxes);
        let opened = CameraFile::from_bytes(&bytes).unwrap();
        let state = opened.metadata().camera_state();
        assert_eq!(state.camera_temperature(), Some(25));
        assert_eq!(state.mechanical_shutter_count(), None);
        state.shutter_count()
    };
    let info = tiff_block(
        MAKER_NOTE,
        &bare_tiff_of(&[(0x000D, UNDEFINED, &camera_info())]),
    );
    assert_eq!(count(&with_timed(&[record(8, &info)])), Some(149));
    for kind in [7, 9] {
        assert_eq!(count(&with_timed(&[record(kind, &info)])), None, "{kind}");
    }
    assert_eq!(count(&with_timed(&[])), None);
    // Five measured files have one in the box of the MakerNote too.
    let mut boxes = with_timed(&[]);
    at_mut(&mut boxes, &[b"moov", b"uuid", b"CMT3"]).before = structure(|tiff, ifd| {
        rf(tiff, ifd);
        tiff.undefined(ifd, 0x000D, &camera_info());
    });
    place(&mut boxes);
    assert_eq!(count(&boxes), None);
}

/// The timed metadata fills three of the four blocks of the cache on some files. It
/// is read last, so that no block is read twice.
#[test]
fn opening_a_cr3_reads_no_block_twice() {
    const BLOCK: usize = 64 * 1024;
    let mut boxes = cr3();
    // The packet, the preview and the data each start in a block of their own.
    for index in [2, 4, 6] {
        boxes.insert(index, BoxBuilder::new(b"free").with(&vec![0; BLOCK]));
    }
    // The shutter count is read after every directory.
    at_mut(&mut boxes, &[b"moov", b"uuid", b"CMT3"]).before = structure(rf);
    let directory = bare_tiff(&[(0x4001, &[1, 2, 3, 4])]);
    let long = [directory.clone(), vec![0; BLOCK]].concat();
    let info = bare_tiff_of(&[(0x000D, UNDEFINED, &camera_info())]);
    let info = [info, vec![0; BLOCK]].concat();
    let records = [
        record(7, &tiff_block(MAKER_NOTE, &long)),
        record(8, &tiff_block(MAKER_NOTE, &info)),
        record(9, &tiff_block(MAKER_NOTE, &directory)),
    ];
    first_mut(&mut boxes, b"mdat").after = records.concat();
    place(&mut boxes);
    let starts = Rc::new(RefCell::new(Vec::new()));
    let reader = Noting {
        inner: Cursor::new(file(&boxes)),
        starts: Rc::clone(&starts),
    };
    let opened = CameraFile::from_reader(reader).unwrap();
    assert_eq!(
        opened.entries().directories(),
        [&FOUR[..], &TIMED[1..]].concat()
    );
    assert_eq!(opened.previews().len(), 3);
    assert!(opened.metadata().xmp().is_some());
    assert_eq!(opened.metadata().camera_state().shutter_count(), Some(149));
    let read = starts.borrow();
    let blocks: BTreeSet<_> = read.iter().collect();
    assert!(blocks.len() >= 6, "{read:?}");
    assert_eq!(blocks.len(), read.len(), "{read:?}");
}

/// Each block costs its own directory, and nothing says that one was skipped: no
/// directory leads to it.
#[test]
fn a_damaged_block_costs_its_directory_alone() {
    let four = [
        (b"CMT1", Directory::Ifd(0)),
        (b"CMT2", Directory::Exif),
        (b"CMT4", Directory::Gps),
        (b"CMT3", Directory::MakerNote),
    ];
    for (kind, lost) in four {
        let left = four.map(|(_, name)| name);
        let left = left.into_iter().filter(|&name| name != lost);
        let left: Vec<_> = left.chain(TIMED).collect();
        // No header, a directory past the box, one inside the header, which would
        // have entries, and one cut short.
        for damage in [
            |block: &mut Vec<u8>| block[0] = b'X',
            |block: &mut Vec<u8>| block[4] = 0xFF,
            |block: &mut Vec<u8>| block[4] = 4,
            |block: &mut Vec<u8>| block.truncate(12),
        ] {
            let mut boxes = cr3();
            damage(&mut at_mut(&mut boxes, &[b"moov", b"uuid", kind]).before);
            place(&mut boxes);
            let bytes = file(&boxes);
            let opened = CameraFile::from_bytes(&bytes).unwrap();
            assert_eq!(opened.entries().directories(), left);
            assert!(opened.entries().skipped_directories().is_empty());
            assert_eq!(opened.previews().len(), 3);
        }
    }
}

/// A value past the end of its box is left out, though the file goes on.
#[test]
fn a_value_lies_inside_the_box_of_its_directory() {
    let mut boxes = cr3();
    at_mut(&mut boxes, &[b"moov", b"uuid", b"CMT2"])
        .before
        .pop();
    place(&mut boxes);
    let bytes = file(&boxes);
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let exif: Vec<_> = opened.entries().in_directory(Directory::Exif).to_vec();
    let kept = exif.iter().map(|entry| entry.tag());
    assert_eq!(exif.len(), 7);
    assert!(kept.eq([0x829A, 0x829D, 0x8827, 0x9003, 0xA002, 0xA003, 0xA432]));
    assert_eq!(opened.entries().skipped_entries(Directory::Exif), 1);
    // The lens's name is what was cut. The rest of Exif's metadata is given.
    let lens = opened.metadata().lens();
    assert_eq!(lens.recorded_model(), None);
    assert!(lens.min_focal_length().is_some());
}

/// What a block costs when it cannot be read: which of the camera, the exposure,
/// the position and the sizes are left.
fn values_left(boxes: &[BoxBuilder]) -> [bool; 4] {
    let bytes = file(boxes);
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let metadata = opened.metadata();
    assert_eq!(
        metadata.raw_size().is_some(),
        metadata.image_size().is_some()
    );
    [
        metadata.camera().make().is_some(),
        metadata.exposure().exposure_time().is_some(),
        metadata.location().is_some(),
        metadata.image_size().is_some(),
    ]
}

/// The small CR3 with a position. No public file has one.
fn located() -> Vec<BoxBuilder> {
    let mut boxes = cr3();
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    tiff.byte(ifd, 0x0000, &[2, 3, 0, 0])
        .ascii(ifd, 0x0001, "N")
        .rational(ifd, 0x0002, &[(48, 1), (51, 1), (30, 1)])
        .ascii(ifd, 0x0003, "E")
        .rational(ifd, 0x0004, &[(2, 1), (17, 1), (40, 1)]);
    at_mut(&mut boxes, &[b"moov", b"uuid", b"CMT4"]).before = tiff.build().bytes;
    place(&mut boxes);
    boxes
}

/// Every value comes from the box that holds it, by the rules that every format
/// is read by.
#[test]
fn a_cr3_gives_what_its_standard_tags_record() {
    let bytes = file(&located());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let metadata = opened.metadata();
    assert_eq!(metadata.camera().make(), Some(Make::Canon));
    assert_eq!(metadata.camera().recorded_make(), Some("Canon"));
    assert_eq!(metadata.camera().recorded_model(), Some("Canon EOS R8"));
    assert_eq!(metadata.orientation(), Orientation::Rotate270);
    let taken = metadata.capture_time().unwrap().to_string();
    assert_eq!(taken, "2026-12-29T10:20:30");
    let exposure = metadata.exposure();
    assert_eq!(exposure.exposure_time(), Some(support::fraction(1, 250)));
    assert_eq!(exposure.f_number(), Some(support::fraction(8, 1)));
    assert_eq!(exposure.iso(), Some(200));
    let lens = metadata.lens();
    assert_eq!(lens.recorded_model(), Some("RF24-105mm F4-7.1 IS STM"));
    assert_eq!(lens.min_focal_length(), Some(support::fraction(24, 1)));
    assert_eq!(lens.max_focal_length(), Some(support::fraction(105, 1)));
    // An f-number of 0/1 is no f-number.
    assert_eq!(lens.f_number_at_min_focal_length(), None);
    assert_eq!(lens.f_number_at_max_focal_length(), None);
    assert!(metadata.location().is_some());
    // Exif has no SceneCaptureType here, and the timed one does not stand in for it.
    assert_eq!(metadata.camera_settings().scene_capture_type(), None);
    // Nothing is read from the MakerNote, and there is no IIM block to read.
    assert_eq!(metadata.camera_state(), &CameraState::default());
    assert!(
        metadata
            .focus_points()
            .and_then(FocusPoints::primary_focus)
            .is_none()
            && metadata.iim().is_none()
    );
}

/// The image size is Exif's, and the raw size the third track's, whose border is
/// not part of the picture.
#[test]
fn a_cr3_gives_the_size_of_its_picture_and_of_its_raw_data() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let metadata = opened.metadata();
    assert_eq!(metadata.image_size(), Some(size_of(FULL_SIZE)));
    assert_eq!(metadata.raw_size(), Some(raw_size()));
}

/// The size of the full-size raw image of the small CR3.
fn raw_size() -> Size {
    let (width, height) = RAW_SIZE;
    Size { width, height }
}

#[test]
fn a_block_that_is_missing_or_damaged_costs_its_own_values_alone() {
    assert_eq!(values_left(&located()), [true; 4]);
    for (kind, left) in [
        (b"CMT1", [false, true, true, true]),
        (b"CMT2", [true, false, true, false]),
        (b"CMT3", [true; 4]),
        (b"CMT4", [true, true, false, true]),
    ] {
        for damage in [
            |block: &mut BoxBuilder| block.kind = *b"free",
            |block: &mut BoxBuilder| block.before.truncate(12),
            |block: &mut BoxBuilder| block.before.clear(),
        ] {
            let mut boxes = located();
            damage(at_mut(&mut boxes, &[b"moov", b"uuid", kind]));
            place(&mut boxes);
            assert_eq!(values_left(&boxes), left, "{kind:?}");
        }
    }
}

#[test]
fn a_cr3_gives_its_packet_and_the_rating_in_it() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let rating = opened.metadata().xmp().and_then(Xmp::rating);
    let stars = support::fraction(u32::from(RATING), 1);
    assert_eq!(rating, Some(Rating::Stars(stars)));
    // One that is no XMP, an empty one and none at all cost nothing else.
    for damage in [
        |found: &mut BoxBuilder| found.before = b"no packet".to_vec(),
        |found: &mut BoxBuilder| found.before.clear(),
        |found: &mut BoxBuilder| found.extended = Some([0; 16]),
    ] {
        let mut boxes = cr3();
        let of_xmp = |found: &&mut BoxBuilder| found.extended == Some(XMP);
        damage(boxes.iter_mut().find(of_xmp).unwrap());
        place(&mut boxes);
        let bytes = file(&boxes);
        let opened = CameraFile::from_bytes(&bytes).unwrap();
        assert!(opened.metadata().xmp().is_none());
        assert_eq!(opened.metadata().camera().make(), Some(Make::Canon));
        assert_eq!(opened.previews().len(), 3);
    }
}

/// The raw data is there, so no answer says that there is none.
#[test]
fn a_cr3_lists_its_raw_data_and_says_what_it_is() {
    for (levels, name, compression) in [
        (0, "lossless CRX", Some(RawCompression::Lossless)),
        (3, "lossy CRX", Some(RawCompression::Lossy)),
        (1, "CRX", None),
    ] {
        let mut boxes = cr3();
        *coding_mut(&mut boxes, 2) = coding(RAW_SIZE, levels);
        let bytes = file(&boxes);
        let opened = CameraFile::from_bytes(&bytes).unwrap();
        assert!(opened.format().is_raw());
        let settings = opened.metadata().camera_settings();
        assert_eq!(settings.raw_compression(), compression);
        assert_eq!(settings.raw_bit_depth(), None);
        let frames = opened.raw_frames();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].size(), raw_size());
        assert_eq!(frames[0].directory(), None);
        let expected = format!(
            "the raw data is {name}, the compression of Canon's CR3 files, which this version \
             does not decode"
        );
        for err in [
            opened.read_raw_image().unwrap_err(),
            opened.read_raw_frame(&frames[0]).unwrap_err(),
        ] {
            assert_eq!(err.kind(), ErrorKind::Unsupported);
            assert_eq!(err.to_string(), expected);
        }
    }
}

/// A raw image that does not hold the picture is damage. The file then gives no
/// raw size, and its raw data is refused as before.
#[test]
fn a_cr3_with_no_sound_raw_size_lists_no_frame() {
    let whole = file(&cr3());
    let whole = CameraFile::from_bytes(&whole).unwrap();
    let mut boxes = cr3();
    *coding_mut(&mut boxes, 2) = coding(SMALL_RAW_SIZE, 0);
    let bytes = file(&boxes);
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(opened.metadata().raw_size(), None);
    assert_eq!(opened.metadata().image_size(), Some(size_of(FULL_SIZE)));
    assert!(opened.raw_frames().is_empty());
    let err = opened.read_raw_image().unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Unsupported);
    assert!(err.to_string().contains(" is CRX, "), "{err}");
    let settings = opened.metadata().camera_settings();
    assert_eq!(settings.raw_compression(), None);
    // A frame of another file is not this one's.
    let err = opened.read_raw_frame(&whole.raw_frames()[0]).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Malformed);
}

#[test]
fn a_box_is_found_by_its_type_and_read() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let of_file = |box_type: BoxType| opened.first_box(box_type).unwrap();
    let canon_box = of_file(iso::MOOV)
        .first_child(extended::CANON)
        .expect("Canon's box");
    // Canon's box is inside `moov`, and is none of the file's own.
    assert_eq!(opened.first_box(extended::CANON), None);
    let version = canon_box.first_child(canon::CNCV).unwrap();
    assert_eq!(opened.read_box(version).unwrap(), VERSION);

    // `mdat` has its size in 64 bits, which its payload leaves out.
    let data_bytes = [stub(FULL_SIZE), timed()].concat();
    let data = of_file(BoxType::Compact(*b"mdat"));
    assert_eq!(opened.read_box(data).unwrap(), data_bytes);
    let (whole, payload) = (data.byte_range(), data.payload_range());
    assert_eq!(payload.start - whole.start, 16);
    assert_eq!(data.payload_len(), payload.end - payload.start);
    assert_eq!(usize::try_from(data.payload_len()), Ok(data_bytes.len()));
    assert_eq!(whole.end, u64::try_from(bytes.len()).unwrap());
    let range = usize::try_from(payload.start).unwrap()..usize::try_from(payload.end).unwrap();
    assert_eq!(bytes[range], data_bytes);
}

#[test]
fn a_box_is_read_up_to_the_cap_and_refused_past_it() {
    let bytes = file(&cr3());
    let open = |cap| {
        let limits = Limits::default().with_max_box_bytes(cap);
        Options::new()
            .with_limits(limits)
            .from_bytes(&bytes)
            .unwrap()
    };
    let len = stub(FULL_SIZE).len() + timed().len();
    let cap = u64::try_from(len).unwrap();
    let opened = open(cap);
    let data = opened.boxes().last().unwrap();
    assert_eq!(opened.read_box(data).unwrap().len(), len);
    // The box is listed under any cap, and its error says where the bytes are.
    let opened = open(cap - 1);
    let data = opened.boxes().last().unwrap();
    let err = opened.read_box(data).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    assert_eq!(err.offset(), Some(data.payload_range().start));
    assert!(err.to_string().contains("max_box_bytes"), "{err}");
}

#[test]
fn a_box_of_a_longer_file_is_refused_as_malformed() {
    let mut longer = cr3();
    longer.push(BoxBuilder::new(b"free").with(&[0; 8]));
    let longer = file(&longer);
    let longer = CameraFile::from_bytes(&longer).unwrap();
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let err = opened.read_box(longer.boxes().last().unwrap()).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Malformed);
}

/// A movie can have more boxes than the cap. It is of no known format, and no
/// limit says otherwise.
#[test]
fn a_file_of_boxes_that_is_no_cr3_is_of_unknown_format() {
    let many = |brand| {
        let boxes = (0..=Limits::default().max_boxes()).map(|_| BoxBuilder::new(b"moof"));
        let mut movie = vec![ftyp(brand)];
        movie.extend(boxes);
        file(&movie)
    };
    let mut raw_movie = cr3();
    first_mut(&mut raw_movie, b"moov")
        .child_mut(b"uuid")
        .child_mut(b"CNCV")
        .before = b"CanonCRM_001/00.09.00/00.00.00".to_vec();
    let mut damaged = cr3();
    first_mut(&mut damaged, b"moov").size = SizeForm::Stated32(u32::MAX);
    for bytes in [
        many(b"isom"),
        many(b"heic"),
        many(b"crx "),
        file(&raw_movie),
        file(&damaged),
        b"\0\0\0\x08ftyp".to_vec(),
    ] {
        let err = CameraFile::from_bytes(&bytes).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
        assert_eq!(err.offset(), None);
        assert_eq!(
            err.to_string(),
            "the file is built from boxes, as an MP4 or a HEIF file is, but does not give both \
             the brand and the version text of a CR3"
        );
    }
}

#[test]
fn a_file_that_is_not_built_from_boxes_lists_none() {
    let jpeg = support::jpeg_builder::JpegBuilder::new().build().bytes;
    let nef = support::nef::z9_file(support::tiff_builder::Order::Little, 1).bytes;
    for bytes in [jpeg, nef] {
        assert!(CameraFile::from_bytes(&bytes).unwrap().boxes().is_empty());
    }
}

/// The count takes every depth, and no box is shown.
#[test]
fn the_handle_shows_how_many_boxes_it_lists() {
    let bytes = file(&cr3());
    let shown = format!("{:?}", CameraFile::from_bytes(&bytes).unwrap());
    let count = listed(&bytes).len();
    assert!(shown.contains(&format!("boxes: {count},")), "{shown}");
    assert!(!shown.contains("moov"), "{shown}");
}

/// Boxes of eight bytes, each around the next, in a file that is no CR3. The
/// boxes are dropped before the error reaches the caller.
#[test]
fn a_file_of_boxes_nested_without_a_cap_is_refused_and_not_a_crash() {
    const DEPTH: u32 = 100_000;
    let mut bytes = ftyp(b"crx ").bytes();
    for level in (1..=DEPTH).rev() {
        bytes.extend((level * 8).to_be_bytes());
        bytes.extend(b"moov");
    }
    let options = Options::new().with_limits(Limits::unlimited());
    let err = options.from_bytes(&bytes).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnknownFormat);
}

/// How many boxes `boxes` lists at every depth, and how deep they nest.
fn count_and_depth(boxes: &[FileBox]) -> (usize, usize) {
    let mut total = (0, 0);
    for file_box in boxes {
        let (count, depth) = count_and_depth(file_box.children());
        total = (total.0 + 1 + count, total.1.max(1 + depth));
    }
    total
}

/// Each box is read too, up to the cap, which only `mdat` passes.
#[test]
fn every_cr3_sample_lists_the_boxes_it_holds() {
    check_every(
        SAMPLES,
        |expected| expected.file,
        |expected| {
            let Some(path) = path(expected.file) else {
                return;
            };
            let opened = CameraFile::open(path).unwrap();
            assert_eq!(opened.format(), Format::Cr3);
            assert_eq!(
                count_and_depth(opened.boxes()),
                (expected.count, expected.depth)
            );
            let of_file: Vec<_> = opened
                .boxes()
                .iter()
                .map(|found| {
                    let bytes = found.byte_range();
                    (found.box_type(), bytes.start, bytes.end)
                })
                .collect();
            assert_eq!(of_file, expected.of_file);
            for found in opened.boxes() {
                let read = opened.read_box(found);
                let is_data = found.box_type() == BoxType::Compact(*b"mdat");
                assert_eq!(read.is_err(), is_data, "{}", found.box_type());
            }
        },
    );
}

#[test]
fn every_cr3_sample_gives_its_metadata() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Cr3, Folder::Samples),
    );
}

/// The sixteen have three crops of an aspect ratio. The picture of each is whole.
#[test]
fn every_cr3_sample_gives_the_crop_of_its_aspect_ratio() {
    for (file, _) in ASPECT_CROPS {
        assert!(METADATA.iter().any(|row| row.file == *file), "{file}");
    }
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| {
            let Some(path) = path(expected.file) else {
                return;
            };
            let opened = CameraFile::open(path).unwrap();
            let crop = opened.metadata().aspect_crop().map(sides);
            let row = ASPECT_CROPS.iter().find(|(file, _)| *file == expected.file);
            assert_eq!(crop, row.map(|&(_, sides)| sides), "{}", expected.file);
        },
    );
}

/// The full-size raw image is the one raw frame, and reading it is refused.
#[test]
fn every_cr3_sample_lists_its_raw_frame_and_refuses_it() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| {
            let Some(path) = path(expected.file) else {
                return;
            };
            let opened = CameraFile::open(path).unwrap();
            let sizes = opened.raw_frames().iter().map(|frame| {
                let size = frame.size();
                (size.width, size.height)
            });
            assert!(sizes.eq(expected.raw_size));
            let err = opened.read_raw_image().unwrap_err();
            assert_eq!(err.kind(), ErrorKind::Unsupported);
        },
    );
}

#[test]
fn every_cr3_sample_gives_its_previews_and_its_entries() {
    check_every(
        SAMPLES,
        |expected| expected.file,
        |expected| {
            let Some(path) = path(expected.file) else {
                return;
            };
            let opened = CameraFile::open(path).unwrap();
            let previews: Vec<_> = opened
                .previews()
                .iter()
                .map(|found| {
                    let (bytes, size) = (found.byte_range(), found.size());
                    (bytes.start, bytes.end, size.width, size.height)
                })
                .collect();
            assert_eq!(previews, expected.previews);
            for preview in opened.previews() {
                assert_eq!(preview.orientation().to_exif(), expected.orientation);
                let jpeg = opened.read_preview(preview).unwrap();
                assert!(jpeg.starts_with(&[0xFF, 0xD8]) && jpeg.ends_with(&[0xFF, 0xD9]));
            }
            assert_eq!(
                opened.metadata().orientation().to_exif(),
                expected.orientation
            );
            let entries = opened.entries();
            assert_eq!(entries.directories(), [FOUR, TIMED].concat());
            for (names, counts) in [(FOUR, expected.entries), (TIMED, expected.timed)] {
                assert_eq!(names.map(|name| entries.in_directory(name).len()), counts);
                assert_eq!(names.map(|name| entries.skipped_entries(name)), [0; 4]);
            }
            for entry in entries {
                assert!(opened.read_value(entry).is_ok(), "{entry:?}");
            }
        },
    );
}

#[test]
fn the_sample_list_and_the_tables_name_the_same_cr3_files() {
    // The list is compiled in, so this runs without any download.
    let files = SAMPLES.iter().map(|row| (row.file, "normal")).collect();
    let metadata = METADATA.iter().map(|row| (row.file, "normal")).collect();
    check_tables("cr3", &[("samples", files), ("metadata", metadata)]);
}
