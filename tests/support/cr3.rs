// SPDX-License-Identifier: GPL-3.0-or-later

//! The builder of files built from boxes, and a small Canon CR3 laid out as
//! the CR3 notes describe one (`docs/formats/cr3/container-and-previews.md`).
//!
//! A [`BoxBuilder`] writes one box, with any of its rules broken: its size in
//! each of the standard's three forms or a size of the test's own, any bytes
//! before and after the boxes inside it. [`cr3`] gives the boxes of the small
//! CR3, which a test changes before [`file()`] writes them. `mdat` holds the
//! full-size picture and then the timed metadata ([`timed`]), and the tables of their
//! tracks say where. A test that moves or changes `mdat` calls [`place`] again.
//!
//! It uses `std` and two files beside it alone, since the unit tests compile it
//! too.

use super::jpeg_stub::stub;
use super::tiff_builder::{Order, TiffBuilder};

/// The 16 bytes of the `uuid` box that is Canon's, inside `moov`.
pub const CANON: [u8; 16] = [
    0x85, 0xC0, 0xB6, 0x87, 0x82, 0x0F, 0x11, 0xE0, 0x81, 0x11, 0xF4, 0xCE, 0x46, 0x2B, 0x6A, 0x48,
];

/// Those of the box that holds the XMP packet.
pub const XMP: [u8; 16] = [
    0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF, 0xAC,
];

/// Those of the box that holds the preview.
pub const PREVIEW: [u8; 16] = [
    0xEA, 0xF4, 0x2B, 0x5E, 0x1C, 0x98, 0x4B, 0x88, 0xB9, 0xFB, 0xB7, 0xDC, 0x40, 0x6E, 0x4D, 0x16,
];

/// The version text of most measured files.
pub const VERSION: &[u8; 30] = b"CanonCR3_001/00.09.00/00.00.00";

/// The width and height of each picture of the small CR3, those of an EOS R8.
pub const THUMBNAIL_SIZE: (u16, u16) = (160, 120);
pub const PREVIEW_SIZE: (u16, u16) = (1620, 1080);
pub const FULL_SIZE: (u16, u16) = (6000, 4000);

/// The width and height of each raw image of the small CR3, those of an EOS R8
/// too: the small one, and the full-size one, which has a border around the
/// picture.
pub const SMALL_RAW_SIZE: (u32, u32) = (1624, 1080);
pub const RAW_SIZE: (u32, u32) = (6188, 4120);

/// The rating in the XMP packet of the small CR3. That of every measured file is
/// 0.
pub const RATING: u8 = 4;

/// The Orientation of the small CR3, in `CMT1`: a quarter turn, as on file 5907
/// of raw.pixls.us.
pub const ORIENTATION: u16 = 8;

/// How the size of a box is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeForm {
    /// The box's own size, in 32 bits.
    Bits32,
    /// The box's own size, in 64 bits after the type.
    Bits64,
    /// This number in the 32 bits, whatever the box's size. A 0 says that the
    /// box runs to the end of the file.
    Stated32(u32),
    /// This number in the 64 bits, whatever the box's size.
    Stated64(u64),
}

/// One box to write.
#[derive(Clone, Debug)]
pub struct BoxBuilder {
    /// Its four characters.
    pub kind: [u8; 4],
    /// The 16 bytes more of a `uuid` box.
    pub extended: Option<[u8; 16]>,
    pub size: SizeForm,
    /// The payload before the boxes inside it: the whole of it in a box that
    /// holds none.
    pub before: Vec<u8>,
    pub children: Vec<BoxBuilder>,
    /// The payload after those boxes.
    pub after: Vec<u8>,
}

impl BoxBuilder {
    /// An empty box of the type `kind`.
    pub fn new(kind: &[u8; 4]) -> Self {
        Self {
            kind: *kind,
            extended: None,
            size: SizeForm::Bits32,
            before: Vec::new(),
            children: Vec::new(),
            after: Vec::new(),
        }
    }

    /// An empty `uuid` box of the type `extended`.
    pub fn uuid(extended: [u8; 16]) -> Self {
        Self {
            extended: Some(extended),
            ..Self::new(b"uuid")
        }
    }

    /// The same box with its size written as `size`.
    pub fn sized(mut self, size: SizeForm) -> Self {
        self.size = size;
        self
    }

    /// The same box with `bytes` as its payload, before any box inside it.
    pub fn with(mut self, bytes: &[u8]) -> Self {
        self.before = bytes.to_vec();
        self
    }

    /// The same box with `children` after the boxes already inside it.
    pub fn holding(mut self, children: impl IntoIterator<Item = BoxBuilder>) -> Self {
        self.children.extend(children);
        self
    }

    /// The first box of the type `kind` inside this one, to change.
    ///
    /// Panics when there is none: a mistake in the test.
    pub fn child_mut(&mut self, kind: &[u8; 4]) -> &mut BoxBuilder {
        first_mut(&mut self.children, kind)
    }

    /// How many boxes this one is, those inside it included.
    pub fn count(&self) -> usize {
        1 + self.children.iter().map(BoxBuilder::count).sum::<usize>()
    }

    /// The bytes of the box, with those inside it.
    pub fn bytes(&self) -> Vec<u8> {
        let mut payload = self.before.clone();
        for child in &self.children {
            payload.extend(child.bytes());
        }
        payload.extend(&self.after);
        let long = matches!(self.size, SizeForm::Bits64 | SizeForm::Stated64(_));
        let header = 8 + if long { 8 } else { 0 } + self.extended.map_or(0, |bytes| bytes.len());
        let len = header + payload.len();
        let short = match self.size {
            SizeForm::Bits32 => u32::try_from(len).unwrap(),
            SizeForm::Stated32(size) => size,
            SizeForm::Bits64 | SizeForm::Stated64(_) => 1,
        };
        let mut bytes = short.to_be_bytes().to_vec();
        bytes.extend(self.kind);
        match self.size {
            SizeForm::Bits64 => bytes.extend(u64::try_from(len).unwrap().to_be_bytes()),
            SizeForm::Stated64(size) => bytes.extend(size.to_be_bytes()),
            SizeForm::Bits32 | SizeForm::Stated32(_) => {}
        }
        bytes.extend(self.extended.iter().flatten());
        bytes.extend(payload);
        bytes
    }
}

/// The first box of the type `kind` among `boxes`, to change.
///
/// Panics when there is none: a mistake in the test.
pub fn first_mut<'a>(boxes: &'a mut [BoxBuilder], kind: &[u8; 4]) -> &'a mut BoxBuilder {
    boxes
        .iter_mut()
        .find(|found| found.kind == *kind)
        .unwrap_or_else(|| panic!("no box {}", String::from_utf8_lossy(kind)))
}

/// The bytes of `boxes`, one after the other: a file.
pub fn file(boxes: &[BoxBuilder]) -> Vec<u8> {
    boxes.iter().flat_map(BoxBuilder::bytes).collect()
}

/// The `ftyp` box of a file of the brand `brand`, as a CR3 has it.
pub fn ftyp(brand: &[u8; 4]) -> BoxBuilder {
    let mut payload = brand.to_vec();
    payload.extend([0, 0, 0, 1]);
    payload.extend(brand);
    payload.extend(b"isom");
    BoxBuilder::new(b"ftyp").with(&payload)
}

/// The boxes at `path`, each inside the one before it, to change the last.
///
/// Panics when one is not there: a mistake in the test.
pub fn at_mut<'a>(boxes: &'a mut [BoxBuilder], path: &[&[u8; 4]]) -> &'a mut BoxBuilder {
    let (first, rest) = path.split_first().expect("a path");
    rest.iter()
        .fold(first_mut(boxes, first), |found, kind| found.child_mut(kind))
}

/// The box with the tables of the first track of `boxes`, to change.
pub fn tables_mut(boxes: &mut [BoxBuilder]) -> &mut BoxBuilder {
    at_mut(boxes, &[b"moov", b"trak", b"mdia", b"minf", b"stbl"])
}

/// The box that holds the preview of `boxes`, to change.
pub fn preview_mut(boxes: &mut [BoxBuilder]) -> &mut BoxBuilder {
    boxes
        .iter_mut()
        .find(|found| found.extended == Some(PREVIEW))
        .expect("the preview's box")
}

/// The box with the tables of the timed metadata's track of `boxes`, to change.
///
/// Panics when there is no such track: a mistake in the test.
pub fn timed_tables_mut(boxes: &mut [BoxBuilder]) -> &mut BoxBuilder {
    first_mut(boxes, b"moov")
        .children
        .iter_mut()
        .filter(|found| found.kind == *b"trak")
        .map(|track| {
            [b"mdia", b"minf", b"stbl"]
                .into_iter()
                .fold(track, BoxBuilder::child_mut)
        })
        .find(|tables| {
            let mut inside = tables.children.iter();
            let described = inside.find(|found| found.kind == *b"stsd");
            described.is_some_and(|stsd| stsd.children[0].kind == *b"CTMD")
        })
        .expect("the timed metadata's track")
}

/// Where the payload of the box `kind` of the file starts, when `boxes` are
/// written.
pub fn payload_at(boxes: &[BoxBuilder], kind: &[u8; 4]) -> u64 {
    let index = boxes.iter().position(|found| found.kind == *kind).unwrap();
    let found = &boxes[index];
    let payload = found.before.len() + file(&found.children).len() + found.after.len();
    let header = found.bytes().len() - payload;
    u64::try_from(file(&boxes[..index]).len() + header).unwrap()
}

/// Makes the tables say where `mdat` has the sample of two tracks: what is in its
/// `before` is the first track's, and what is in its `after` the timed metadata.
pub fn place(boxes: &mut [BoxBuilder]) {
    let offset = payload_at(boxes, b"mdat");
    let data = first_mut(boxes, b"mdat");
    let [picture, timed] = [&data.before, &data.after].map(|bytes| bytes.len());
    let after = offset + u64::try_from(picture).unwrap();
    sample_at(tables_mut(boxes), offset, picture);
    sample_at(timed_tables_mut(boxes), after, timed);
}

/// Makes `tables` say that the one sample of their track is the `len` bytes at
/// `offset`.
pub fn sample_at(tables: &mut BoxBuilder, offset: u64, len: usize) {
    *tables.child_mut(b"stsz") = sizes(u32::try_from(len).unwrap());
    *tables.child_mut(b"co64") = offsets(offset);
}

/// `stsz` with a list of one size.
fn sizes(len: u32) -> BoxBuilder {
    BoxBuilder::new(b"stsz").with(&words(&[0, 0, 1, len]))
}

/// `co64` with one offset.
fn offsets(offset: u64) -> BoxBuilder {
    BoxBuilder::new(b"co64").with(&[words(&[0, 1]), offset.to_be_bytes().to_vec()].concat())
}

/// `values` as a box stores numbers of 32 bits.
pub fn words(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_be_bytes())
        .collect()
}

/// `THMB` of version 0, with the JPEG `jpeg` of the size `size`.
pub fn thumbnail(size: (u16, u16), jpeg: &[u8]) -> BoxBuilder {
    let mut payload = vec![0; 4];
    payload.extend(size.0.to_be_bytes());
    payload.extend(size.1.to_be_bytes());
    payload.extend(u32::try_from(jpeg.len()).unwrap().to_be_bytes());
    payload.extend([0, 1, 0, 0]);
    payload.extend(jpeg);
    BoxBuilder::new(b"THMB").with(&payload)
}

/// `PRVW` of version 0, with the JPEG `jpeg` of the size `size`.
pub fn preview(size: (u16, u16), jpeg: &[u8]) -> BoxBuilder {
    let mut payload = vec![0, 0, 0, 0, 0, 1];
    payload.extend(size.0.to_be_bytes());
    payload.extend(size.1.to_be_bytes());
    payload.extend([0, 1]);
    payload.extend(u32::try_from(jpeg.len()).unwrap().to_be_bytes());
    payload.extend(jpeg);
    BoxBuilder::new(b"PRVW").with(&payload)
}

/// The TIFF structure of `CMT1`, which stands for IFD0.
pub fn cmt1() -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    tiff.ascii(ifd, 0x010F, "Canon")
        .ascii(ifd, 0x0110, "Canon EOS R8")
        .short(ifd, 0x0112, &[ORIENTATION]);
    tiff.build().bytes
}

/// The TIFF structure of `CMT2`, which stands for the Exif IFD. The f-numbers of
/// its LensSpecification are zero, as on every measured file.
pub fn cmt2() -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    let (width, height) = FULL_SIZE;
    tiff.rational(ifd, 0x829A, &[(1, 250)])
        .rational(ifd, 0x829D, &[(8, 1)])
        .short(ifd, 0x8827, &[200])
        .ascii(ifd, 0x9003, "2026:12:29 10:20:30")
        .short(ifd, 0xA002, &[width])
        .short(ifd, 0xA003, &[height])
        .rational(ifd, 0xA432, &[(24, 1), (105, 1), (0, 1), (0, 1)])
        .ascii(ifd, 0xA434, "RF24-105mm F4-7.1 IS STM");
    tiff.build().bytes
}

/// The TIFF structure of `CMT3`, Canon's MakerNote. Its entries are not in the
/// order of their tags, as on 32 measured files.
pub fn cmt3() -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    tiff.unsorted(ifd)
        .short(ifd, 0x0026, &[8, 0, 1, 1])
        .long(ifd, 0x0010, &[0x8000_0487])
        .short(ifd, 0x0001, &[6, 0, 0]);
    tiff.build().bytes
}

/// The TIFF structure of `CMT4`, which stands for the GPS IFD. It has the one tag
/// that every measured file has.
pub fn cmt4() -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    tiff.byte(ifd, 0x0000, &[2, 3, 0, 0]);
    tiff.build().bytes
}

/// The timed metadata: a record of each type that every measured file has, in their
/// order. The directories have some of the tags that files show, not in the order of
/// their numbers in types 8 and 9, as there.
pub fn timed() -> Vec<u8> {
    let exif = tiff_block(EXIF, &bare_tiff(&[(0xA406, &[0])]));
    let settings = [(0x0001, &[6, 0, 0][..]), (0x0026, &[8, 0, 1, 1])];
    let settings = tiff_block(MAKER_NOTE, &bare_tiff(&settings));
    let color = [
        (0x4001, &[1, 2, 3, 4][..]),
        (0x4005, &[5]),
        (0x000D, &[9, 9, 9]),
    ];
    let color = tiff_block(MAKER_NOTE, &bare_tiff(&color));
    let lens = [(0x4015, &[7, 7, 7][..]), (0x4033, &[1]), (0x402E, &[2, 2])];
    let lens = tiff_block(MAKER_NOTE, &bare_tiff(&lens));
    [
        record(1, &[0; 12]),
        record(3, &[0; 4]),
        record(4, &[0; 12]),
        record(5, &[0; 20]),
        record(7, &[exif, settings].concat()),
        record(8, &color),
        record(9, &lens),
    ]
    .concat()
}

/// The tag of a block of the timed metadata that holds an Exif directory.
pub const EXIF: u32 = 0x8769;

/// That of one that holds a MakerNote directory.
pub const MAKER_NOTE: u32 = 0x927C;

/// A record of the timed metadata of the type `kind`, with `content`.
pub fn record(kind: u16, content: &[u8]) -> Vec<u8> {
    let mut bytes = u32::try_from(12 + content.len())
        .unwrap()
        .to_le_bytes()
        .to_vec();
    bytes.extend(kind.to_le_bytes());
    let holds_blocks = u8::from((7..=9).contains(&kind));
    bytes.extend([holds_blocks, holds_blocks, 0, 0, 0, 0]);
    bytes.extend(content);
    bytes
}

/// A block of a record, with the TIFF structure `tiff` under `tag`.
pub fn tiff_block(tag: u32, tiff: &[u8]) -> Vec<u8> {
    let len = u32::try_from(8 + tiff.len()).unwrap();
    [&len.to_le_bytes()[..], &tag.to_le_bytes(), tiff].concat()
}

/// A TIFF structure of one directory, as a block of the timed metadata holds it: no
/// offset of a next directory follows its entries, but the values that do not fit in
/// them. `entries` are the tags, in the file's order, each with its values of type
/// SHORT.
pub fn bare_tiff(entries: &[(u16, &[u16])]) -> Vec<u8> {
    let bytes = |shorts: &[u16]| {
        shorts
            .iter()
            .flat_map(|short| short.to_le_bytes())
            .collect()
    };
    let entries: Vec<(u16, Vec<u8>)> = entries.iter().map(|&(tag, of)| (tag, bytes(of))).collect();
    let entries: Vec<_> = entries
        .iter()
        .map(|(tag, value)| (*tag, SHORT, &value[..]))
        .collect();
    bare_tiff_of(&entries)
}

/// The type of a SHORT, and that of UNDEFINED bytes.
pub const SHORT: u16 = 3;
pub const UNDEFINED: u16 = 7;

/// The same, where each entry has the type [`SHORT`] or [`UNDEFINED`] and its value as
/// bytes.
pub fn bare_tiff_of(entries: &[(u16, u16, &[u8])]) -> Vec<u8> {
    let mut bytes = b"II*\0\x08\0\0\0".to_vec();
    bytes.extend(u16::try_from(entries.len()).unwrap().to_le_bytes());
    let mut values = Vec::new();
    let values_at = bytes.len() + 12 * entries.len();
    for &(tag, field_type, value) in entries {
        let size = if field_type == SHORT { 2 } else { 1 };
        let count = u32::try_from(value.len() / size).unwrap();
        let mut value = value.to_vec();
        if value.len() > 4 {
            let at = u32::try_from(values_at + values.len()).unwrap();
            values.append(&mut value);
            value = at.to_le_bytes().to_vec();
        }
        value.resize(4, 0);
        bytes.extend(tag.to_le_bytes());
        bytes.extend(field_type.to_le_bytes());
        bytes.extend(count.to_le_bytes());
        bytes.extend(value);
    }
    [bytes, values].concat()
}

/// An XMP packet with the one property that every measured file has.
pub fn packet(rating: u8) -> Vec<u8> {
    format!(
        "<?xpacket begin='\u{feff}' id='W5M0MpCehiHzreSzNTczkc9d'?>\
         <x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\
         <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
         <rdf:Description rdf:about=\"\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\">\
         <xmp:Rating>{rating}</xmp:Rating></rdf:Description></rdf:RDF></x:xmpmeta>\
         {}<?xpacket end='w'?>",
        " ".repeat(64)
    )
    .into_bytes()
}

/// `CMP1` of a raw image of the size `size`, compressed with `levels` wavelet
/// levels: 0 in a RAW file, and 3 in a C-RAW one.
pub fn coding(size: (u32, u32), levels: u8) -> BoxBuilder {
    let mut payload = vec![0xFF, 0, 0, 0x30, 1, 0, 0, 0];
    // The size of the image, then that of a tile, which is the whole of it.
    payload.extend(words(&[size.0, size.1, size.0, size.1]));
    // 14 bits a sample, four planes, and the levels.
    payload.extend([14, 0x40, levels, 0]);
    payload.resize(52, 0);
    BoxBuilder::new(b"CMP1").with(&payload)
}

/// The box `CMP1` of the track `index` of `boxes`, counted from 0, to change.
pub fn coding_mut(boxes: &mut [BoxBuilder], index: usize) -> &mut BoxBuilder {
    first_mut(boxes, b"moov")
        .children
        .iter_mut()
        .filter(|found| found.kind == *b"trak")
        .nth(index)
        .expect("the track")
        .child_mut(b"mdia")
        .child_mut(b"minf")
        .child_mut(b"stbl")
        .child_mut(b"stsd")
        .child_mut(b"CRAW")
        .child_mut(b"CMP1")
}

/// The boxes of a small CR3: those of the 104 measured files whose pictures
/// are JPEGs, in their order, with four tracks.
///
/// A box whose payload no reader reads holds a few zeros in its place.
pub fn cr3() -> Vec<BoxBuilder> {
    let zeros = |kind: &[u8; 4]| BoxBuilder::new(kind).with(&[0; 4]);
    let canon = BoxBuilder::uuid(CANON).holding([
        BoxBuilder::new(b"CNCV").with(VERSION),
        BoxBuilder::new(b"CCTP").with(&[0; 12]).holding([
            zeros(b"CCDT"),
            zeros(b"CCDT"),
            zeros(b"CCDT"),
        ]),
        zeros(b"CTBO"),
        zeros(b"free"),
        BoxBuilder::new(b"CMT1").with(&cmt1()),
        BoxBuilder::new(b"CMT2").with(&cmt2()),
        BoxBuilder::new(b"CMT3").with(&cmt3()),
        BoxBuilder::new(b"CMT4").with(&cmt4()),
        thumbnail(THUMBNAIL_SIZE, &stub(THUMBNAIL_SIZE)),
    ]);
    let raw = |size| [coding(size, 0), rectangles()];
    let movie = BoxBuilder::new(b"moov").holding([
        canon,
        zeros(b"mvhd"),
        track(craw([zeros(b"JPEG")])),
        track(craw(raw(SMALL_RAW_SIZE))),
        track(craw(raw(RAW_SIZE))),
        track(BoxBuilder::new(b"CTMD").with(&DESCRIPTION)),
    ]);
    let mut data = BoxBuilder::new(b"mdat")
        .sized(SizeForm::Bits64)
        .with(&stub(FULL_SIZE));
    data.after = timed();
    let mut boxes = vec![
        ftyp(b"crx "),
        movie,
        BoxBuilder::uuid(XMP).with(&packet(RATING)),
        BoxBuilder::uuid(PREVIEW)
            .with(&[0, 0, 0, 0, 0, 0, 0, 1])
            .holding([preview(PREVIEW_SIZE, &stub(PREVIEW_SIZE))]),
        data,
    ];
    place(&mut boxes);
    boxes
}

/// The boxes of a small CR3 whose pictures are HEVC, as on six measured files:
/// `THMB` and `PRVW` are of version 1 and hold boxes, and so does the `HEVC`
/// box of the first track. The coded pictures are a few bytes in their place.
pub fn hevc_cr3() -> Vec<BoxBuilder> {
    let mut boxes = cr3();
    let picture = |kind: &[u8; 4]| {
        let mut before = [0; 16];
        before[0] = 1;
        BoxBuilder::new(kind).with(&before).holding([
            BoxBuilder::new(b"CISZ").with(&[0; 12]),
            BoxBuilder::new(b"hvcC").with(&[0; 4]),
            BoxBuilder::new(b"IMGD").with(&[0; 4]),
        ])
    };
    *at_mut(&mut boxes, &[b"moov", b"uuid", b"THMB"]) = picture(b"THMB");
    *preview_mut(&mut boxes).child_mut(b"PRVW") = picture(b"PRVW");
    let coded = tables_mut(&mut boxes).child_mut(b"stsd").child_mut(b"CRAW");
    *coded.child_mut(b"JPEG") = BoxBuilder::new(b"HEVC")
        .with(&[0; 4])
        .holding([BoxBuilder::new(b"GRID").with(&[0; 16])]);
    first_mut(&mut boxes, b"mdat").before = vec![0xAA; 32];
    place(&mut boxes);
    boxes
}

/// `CDI1`, which holds one box after its version and flags.
fn rectangles() -> BoxBuilder {
    BoxBuilder::new(b"CDI1")
        .with(&[0; 4])
        .holding([BoxBuilder::new(b"IAD1").with(&[0; 4])])
}

/// The first bytes of every description of a track: six reserved, then the number
/// of the entry of `dref` that says where the data is.
const DESCRIPTION: [u8; 8] = [0, 0, 0, 0, 0, 0, 0, 1];

/// The description of a picture's track, which holds `boxes`.
fn craw(boxes: impl IntoIterator<Item = BoxBuilder>) -> BoxBuilder {
    let mut fields = DESCRIPTION.to_vec();
    fields.resize(82, 0);
    BoxBuilder::new(b"CRAW").with(&fields).holding(boxes)
}

/// A track whose data `description` describes, with one empty sample.
fn track(description: BoxBuilder) -> BoxBuilder {
    let zeros = |kind: &[u8; 4]| BoxBuilder::new(kind).with(&[0; 4]);
    let one = [0, 0, 0, 0, 0, 0, 0, 1];
    let place = BoxBuilder::new(b"dinf").holding([BoxBuilder::new(b"dref")
        .with(&one)
        .holding([BoxBuilder::new(b"url ").with(&[0, 0, 0, 1])])]);
    let tables = BoxBuilder::new(b"stbl").holding([
        BoxBuilder::new(b"stsd").with(&one).holding([description]),
        zeros(b"stts"),
        zeros(b"stsc"),
        sizes(0),
        zeros(b"free"),
        offsets(0),
    ]);
    BoxBuilder::new(b"trak").holding([
        zeros(b"tkhd"),
        BoxBuilder::new(b"mdia").holding([
            zeros(b"mdhd"),
            zeros(b"hdlr"),
            BoxBuilder::new(b"minf").holding([zeros(b"vmhd"), place, tables]),
        ]),
    ])
}
