// SPDX-License-Identifier: GPL-3.0-or-later

//! The CR3 reader from outside the crate, on small files built in code: how a
//! CR3 is told from other files built from boxes, which boxes it lists, and
//! what reading one gives.

#[path = "../support/mod.rs"]
mod support;

use raw_files::box_types::{canon, extended, iso};
use raw_files::{BoxType, CameraFile, ErrorKind, FileBox, Format, Limits, Metadata, Options};
use support::cr3::{BoxBuilder, SizeForm, VERSION, cr3, file, first_mut, ftyp, hevc_cr3};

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

/// The raw data is there, so no answer says that there is none.
#[test]
fn a_cr3_gives_nothing_beside_its_boxes_and_says_what_its_raw_data_is() {
    let bytes = file(&cr3());
    let opened = CameraFile::from_bytes(&bytes).unwrap();
    assert!(opened.previews().is_empty());
    assert!(opened.entries().is_empty());
    assert_eq!(*opened.metadata(), Metadata::default());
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
    let data = of_file(BoxType::new(*b"mdat"));
    assert_eq!(opened.read_box(data).unwrap(), [0xAA; 32]);
    let (whole, payload) = (data.byte_range(), data.payload_range());
    assert_eq!(payload.start - whole.start, 16);
    assert_eq!(whole.end, u64::try_from(bytes.len()).unwrap());
    let range = usize::try_from(payload.start).unwrap()..usize::try_from(payload.end).unwrap();
    assert_eq!(bytes[range], [0xAA; 32]);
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
    let opened = open(32);
    let data = opened.boxes().last().unwrap();
    assert_eq!(opened.read_box(data).unwrap().len(), 32);
    // The box is listed under any cap, and its error says where the bytes are.
    let opened = open(31);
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
