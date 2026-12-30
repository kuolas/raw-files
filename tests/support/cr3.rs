// SPDX-License-Identifier: GPL-3.0-or-later

//! The builder of files built from boxes, and a small Canon CR3 laid out as
//! the CR3 notes describe one (`docs/formats/cr3/container-and-previews.md`).
//!
//! A [`BoxBuilder`] writes one box, with any of its rules broken: its size in
//! each of the standard's three forms or a size of the test's own, any bytes
//! before and after the boxes inside it. [`cr3`] gives the boxes of the small
//! CR3, which a test changes before [`file()`] writes them.
//!
//! It uses `std` alone, since the unit tests compile it too.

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
        zeros(b"CMT1"),
        zeros(b"CMT2"),
        zeros(b"CMT3"),
        zeros(b"CMT4"),
        BoxBuilder::new(b"THMB").with(&[0; 16]),
    ]);
    let raw = || [zeros(b"CMP1"), rectangles()];
    let movie = BoxBuilder::new(b"moov").holding([
        canon,
        zeros(b"mvhd"),
        track(craw([zeros(b"JPEG")])),
        track(craw(raw())),
        track(craw(raw())),
        track(zeros(b"CTMD")),
    ]);
    vec![
        ftyp(b"crx "),
        movie,
        BoxBuilder::uuid(XMP).with(b"<x/>"),
        BoxBuilder::uuid(PREVIEW)
            .with(&[0, 0, 0, 0, 0, 0, 0, 1])
            .holding([BoxBuilder::new(b"PRVW").with(&[0; 16])]),
        BoxBuilder::new(b"mdat")
            .sized(SizeForm::Bits64)
            .with(&[0xAA; 32]),
    ]
}

/// The boxes of a small CR3 whose pictures are HEVC, as on six measured files:
/// `THMB` and `PRVW` are of version 1 and hold boxes, and so does the `HEVC`
/// box of the first track.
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
    let movie = first_mut(&mut boxes, b"moov");
    *movie.child_mut(b"uuid").child_mut(b"THMB") = picture(b"THMB");
    *movie
        .child_mut(b"trak")
        .child_mut(b"mdia")
        .child_mut(b"minf")
        .child_mut(b"stbl")
        .child_mut(b"stsd")
        .child_mut(b"CRAW")
        .child_mut(b"JPEG") = BoxBuilder::new(b"HEVC")
        .with(&[0; 4])
        .holding([BoxBuilder::new(b"GRID").with(&[0; 16])]);
    let preview = boxes
        .iter_mut()
        .find(|found| found.extended == Some(PREVIEW))
        .expect("the preview's box");
    *preview.child_mut(b"PRVW") = picture(b"PRVW");
    boxes
}

/// `CDI1`, which holds one box after its version and flags.
fn rectangles() -> BoxBuilder {
    BoxBuilder::new(b"CDI1")
        .with(&[0; 4])
        .holding([BoxBuilder::new(b"IAD1").with(&[0; 4])])
}

/// The description of a picture's track, which holds `boxes`.
fn craw(boxes: impl IntoIterator<Item = BoxBuilder>) -> BoxBuilder {
    BoxBuilder::new(b"CRAW").with(&[0; 82]).holding(boxes)
}

/// A track whose data `description` describes.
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
        zeros(b"stsz"),
        zeros(b"free"),
        zeros(b"co64"),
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
