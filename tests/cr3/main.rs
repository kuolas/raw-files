// SPDX-License-Identifier: GPL-3.0-or-later

//! The CR3 reader from outside the crate, on small files built in code: how a
//! CR3 is told from other files built from boxes, which boxes it lists, which
//! previews and entries it gives, and what reading its raw data says.

#[path = "../support/mod.rs"]
mod support;

use raw_files::box_types::{canon, extended, iso};
use raw_files::{
    BoxType, CameraFile, Directory, ErrorKind, FileBox, Format, Limits, Metadata, Options,
    Orientation, PreviewFormat, Value, tags,
};
use support::cr3::{
    BoxBuilder, FULL_SIZE, PREVIEW_SIZE, SizeForm, THUMBNAIL_SIZE, VERSION, at_mut, cr3, file,
    first_mut, ftyp, hevc_cr3, place, preview_mut,
};
use support::jpeg_stub::{jpeg_stub, stub};
use support::size_of;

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
  uuid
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
uuid
uuid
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

/// The picture data is last in the file, so a file cut there loses the full-size
/// picture alone.
#[test]
fn a_cr3_cut_in_its_picture_data_keeps_the_other_previews() {
    let mut bytes = file(&cr3());
    bytes.pop();
    let expected = [THUMBNAIL_SIZE, PREVIEW_SIZE].map(size_of);
    assert_eq!(preview_sizes(&bytes), expected);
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
        assert_eq!(*opened.metadata(), Metadata::default());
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

/// The directories have the names and the order that a NEF's have, though the
/// MakerNote's box comes before the GPS one. Each lists its entries as the file
/// does.
#[test]
fn a_cr3_lists_the_entries_of_its_four_directories() {
    let bytes = file(&cr3());
    let text = |text: &[u8]| Value::Ascii(text.to_vec());
    let exposure = support::fraction(1, 250);
    let expected = [
        (Directory::Ifd(0), 0x010F, text(b"Canon\0")),
        (Directory::Ifd(0), 0x0110, text(b"Canon EOS R8\0")),
        (Directory::Ifd(0), 0x0112, Value::Short(vec![8])),
        (Directory::Exif, 0x829A, Value::Rational(vec![exposure])),
        (Directory::Exif, 0x9003, text(b"2026:12:29 10:20:30\0")),
        (Directory::Gps, 0x0000, Value::Byte(vec![2, 3, 0, 0])),
        (Directory::MakerNote, 0x0026, Value::Short(vec![8, 0, 1, 1])),
        (Directory::MakerNote, 0x0010, Value::Long(vec![0x8000_0487])),
        (Directory::MakerNote, 0x0001, Value::Short(vec![6, 0, 0])),
    ];
    assert_eq!(entries(&bytes), expected);

    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let listed = opened.entries();
    let names = ["IFD0", "Exif", "GPS", "MakerNote"];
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
    let makernote = listed.in_directory(Directory::MakerNote);
    assert!(makernote.iter().all(|entry| entry.name().is_none()));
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
        let left: Vec<_> = left.into_iter().filter(|&name| name != lost).collect();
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
    assert_eq!(exif.len(), 1);
    assert_eq!(exif[0].tag(), tags::exif::EXPOSURE_TIME);
    assert_eq!(opened.entries().skipped_entries(Directory::Exif), 1);
}

/// The raw data is there, so no answer says that there is none.
#[test]
fn a_cr3_says_what_its_raw_data_is() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    assert!(opened.format().is_raw());
    assert!(opened.raw_frames().is_empty());
    let err = opened.read_raw_image().unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Unsupported);
    assert_eq!(
        err.to_string(),
        "the raw data is CRX, the compression of Canon's CR3 files, which this version does \
         not decode"
    );
}

#[test]
fn a_box_is_found_by_its_type_and_read() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    let of_file = |box_type: BoxType| {
        let mut boxes = opened.boxes().iter();
        boxes.find(|found| found.box_type() == box_type).unwrap()
    };
    let canon_box = of_file(iso::MOOV)
        .child(iso::UUID)
        .filter(|found| found.extended_type() == Some(extended::CANON))
        .expect("Canon's box");
    let version = canon_box.child(canon::CNCV).unwrap();
    assert_eq!(opened.read_box(version).unwrap(), VERSION);

    // `mdat` has its size in 64 bits, which its payload leaves out.
    let picture = stub(FULL_SIZE);
    let data = of_file(BoxType::new(*b"mdat"));
    assert_eq!(opened.read_box(data).unwrap(), picture);
    let (whole, payload) = (data.byte_range(), data.payload_range());
    assert_eq!(payload.start - whole.start, 16);
    assert_eq!(whole.end, u64::try_from(bytes.len()).unwrap());
    let range = usize::try_from(payload.start).unwrap()..usize::try_from(payload.end).unwrap();
    assert_eq!(bytes[range], picture);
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
    let len = stub(FULL_SIZE).len();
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
