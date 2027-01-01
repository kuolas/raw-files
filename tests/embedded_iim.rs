// SPDX-License-Identifier: GPL-3.0-or-later

//! The IPTC block a camera file embeds, through the public API: where each
//! format holds it, which copy stands, and what gives none.

mod support;

use std::io::Cursor;

use raw_files::{CameraFile, Directory, Format, Iim, Limits, Options, datasets};
use support::cr2::MARK;
use support::jpeg_builder::JpegBuilder;
use support::tiff_builder::{Order, TiffBuilder};

/// The Make tag: the camera's manufacturer, as text.
const MAKE: u16 = 0x010F;

/// IFD0's tag for the IIM block (XMP Part 3, Table 12).
const IPTC: u16 = 0x83BB;

/// IFD0's tag for Photoshop's image resources (XMP Part 3, Table 12).
const PHOTOSHOP: u16 = 0x8649;

/// The raw formats, each with a Make that its reader claims.
const RAW_MAKES: [(Format, &str); 4] = [
    (Format::Nef, "NIKON CORPORATION"),
    (Format::Arw, "SONY"),
    (Format::Dng, DNG_MAKE),
    (Format::Cr2, CR2_MAKE),
];

/// The Make of the CR2 files the tests build. It is the header that makes them CR2
/// files, whatever their Make.
const CR2_MAKE: &str = "Canon";

/// The Make of the DNG files the tests build. It is DNGVersion that makes
/// them DNG files, whatever their Make.
const DNG_MAKE: &str = "Leica Camera AG";

/// IFD0's tag for the version of the DNG specification.
const DNG_VERSION: u16 = 0xC612;

/// The bytes of a dataset numbered `number` in record 2, holding `text`.
fn dataset(number: u8, text: &str) -> Vec<u8> {
    let mut bytes = vec![0x1C, 2, number];
    bytes.extend_from_slice(&u16::try_from(text.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(text.as_bytes());
    bytes
}

/// A block declaring UTF-8, with the title `title` and two keywords, of
/// an even length: an odd one gets a NUL of padding, as files write it.
fn block(title: &str) -> Vec<u8> {
    let mut bytes = vec![0x1C, 1, 90, 0, 3, 0x1B, 0x25, 0x47];
    bytes.extend(dataset(5, title));
    bytes.extend(dataset(25, "harbor"));
    bytes.extend(dataset(25, "sunrise"));
    if bytes.len() % 2 == 1 {
        bytes.push(0);
    }
    bytes
}

/// What [`block`] gives.
fn expected(title: &str) -> Iim {
    Iim::default()
        .with_dataset(datasets::CODED_CHARACTER_SET, *b"\x1B\x25\x47")
        .with_dataset(datasets::OBJECT_NAME, title)
        .with_dataset(datasets::KEYWORDS, "harbor")
        .with_dataset(datasets::KEYWORDS, "sunrise")
}

/// A Photoshop image resource of type `8BIM`, numbered `number`, with no
/// name, holding `data`, padded to an even length.
fn resource(number: u16, data: &[u8]) -> Vec<u8> {
    let mut bytes = b"8BIM".to_vec();
    bytes.extend_from_slice(&number.to_be_bytes());
    bytes.extend_from_slice(&[0, 0]);
    bytes.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(data);
    if data.len() % 2 == 1 {
        bytes.push(0);
    }
    bytes
}

/// A resource list as editors write it: a resource before the block,
/// resource 1028 holding `iim`, and Photoshop's digest of it after.
fn resources(iim: &[u8]) -> Vec<u8> {
    [
        resource(1005, &[0; 16]),
        resource(1028, iim),
        resource(1061, &[0xAB; 16]),
    ]
    .concat()
}

/// The title of the block a file gives, from its IPTC Core values.
fn title(file: &CameraFile<Cursor<Vec<u8>>>) -> Option<String> {
    let title = file.metadata().iim()?.iptc_core().title()?;
    Some(title.default_text().to_owned())
}

/// `bytes` as LONGs in a little-endian file, padded with NULs to a
/// multiple of four bytes, so that the file stores them as they are.
fn longs(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(4)
        .map(|chunk| {
            let mut word = [0; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            u32::from_le_bytes(word)
        })
        .collect()
}

/// The type in which a test writes a tag's bytes.
#[derive(Clone, Copy, Debug)]
enum Type {
    Byte,
    Undefined,
    Long,
    Ascii,
    Short,
}

/// A little-endian TIFF file whose IFD0 holds the Make `make`, a DNGVersion
/// for [`DNG_MAKE`], with Canon's header for [`CR2_MAKE`], and each of `values`: a tag and its bytes, written as `Type`.
fn tiff(make: &str, values: &[(u16, Type, &[u8])]) -> Vec<u8> {
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = builder.ifd();
    builder.ascii(ifd0, MAKE, make);
    if make == DNG_MAKE {
        builder.byte(ifd0, DNG_VERSION, &[1, 4, 0, 0]);
    }
    if make == CR2_MAKE {
        builder.after_header(&MARK, Some(ifd0));
    }
    for &(tag, typ, bytes) in values {
        match typ {
            Type::Byte => builder.byte(ifd0, tag, bytes),
            Type::Undefined => builder.undefined(ifd0, tag, bytes),
            Type::Long => builder.long(ifd0, tag, &longs(bytes)),
            Type::Ascii => builder.ascii(ifd0, tag, &String::from_utf8_lossy(bytes)),
            Type::Short => {
                let shorts: Vec<u16> = bytes.iter().map(|&b| u16::from(b)).collect();
                builder.short(ifd0, tag, &shorts)
            }
        };
    }
    builder.build().bytes
}

fn open(bytes: Vec<u8>) -> CameraFile<Cursor<Vec<u8>>> {
    CameraFile::from_reader(Cursor::new(bytes)).expect("the file opens")
}

/// `bytes` opened with `cap` as the cap on one value.
fn open_capped(bytes: &[u8], cap: u64) -> CameraFile<Cursor<Vec<u8>>> {
    Options::new()
        .with_limits(Limits::default().with_max_value_bytes(cap))
        .from_reader(Cursor::new(bytes.to_vec()))
        .expect("the file opens")
}

#[test]
fn a_raw_files_block_of_type_undefined_byte_or_long_is_given() {
    for (format, make) in RAW_MAKES {
        for typ in [Type::Undefined, Type::Byte, Type::Long] {
            let file = open(tiff(make, &[(IPTC, typ, &block("Le Havre"))]));
            assert_eq!(file.format(), format);
            let what = format!("{make} {typ:?}");
            assert_eq!(file.metadata().iim(), Some(&expected("Le Havre")), "{what}");
            assert_eq!(title(&file).as_deref(), Some("Le Havre"), "{what}");
            assert!(file.entries().entry(Directory::Ifd(0), IPTC).is_some());
        }
    }
}

#[test]
fn a_block_of_another_type_gives_none() {
    for (_, make) in RAW_MAKES {
        for typ in [Type::Ascii, Type::Short] {
            let file = open(tiff(make, &[(IPTC, typ, &block("Le Havre"))]));
            assert_eq!(file.metadata().iim(), None, "{make} {typ:?}");
            assert_eq!(file.metadata().camera().recorded_make(), Some(make));
        }
    }
}

#[test]
fn photoshops_resources_give_the_block_when_the_iptc_tag_does_not() {
    for (_, make) in RAW_MAKES {
        let list = resources(&block("from 0x8649"));
        for typ in [Type::Undefined, Type::Byte, Type::Long] {
            let file = open(tiff(make, &[(PHOTOSHOP, typ, &list)]));
            assert_eq!(
                title(&file).as_deref(),
                Some("from 0x8649"),
                "{make} {typ:?}"
            );
        }
        // 0x83BB stands where both hold a block.
        let both = tiff(
            make,
            &[
                (IPTC, Type::Undefined, &block("from 0x83BB")),
                (PHOTOSHOP, Type::Undefined, &list),
            ],
        );
        assert_eq!(title(&open(both)).as_deref(), Some("from 0x83BB"), "{make}");
        // A 0x83BB of another type counts as none.
        let short = tiff(
            make,
            &[
                (IPTC, Type::Short, &block("from 0x83BB")),
                (PHOTOSHOP, Type::Undefined, &list),
            ],
        );
        assert_eq!(
            title(&open(short)).as_deref(),
            Some("from 0x8649"),
            "{make}"
        );
        // Resources without a block give none.
        let without = [resource(1005, &[0; 16]), resource(1061, &[0xAB; 16])].concat();
        let file = open(tiff(make, &[(PHOTOSHOP, Type::Undefined, &without)]));
        assert_eq!(file.metadata().iim(), None, "{make}");
    }
}

#[test]
fn a_damaged_block_gives_none_and_stays_an_entry() {
    for (_, make) in RAW_MAKES {
        let mut damaged = block("Le Havre");
        // The second dataset's tag marker.
        damaged[8] = 0x1D;
        assert!(Iim::from_bytes(&damaged).is_err());
        let file = open(tiff(make, &[(IPTC, Type::Undefined, &damaged)]));
        assert_eq!(file.metadata().iim(), None, "{make}");
        assert_eq!(file.metadata().camera().recorded_make(), Some(make));
        let entry = file.entries().entry(Directory::Ifd(0), IPTC).unwrap();
        let value = file.read_value(&entry).unwrap();
        assert_eq!(value.as_bytes(), Some(&damaged[..]), "{make}");
        // A damaged 0x83BB does not fall back on 0x8649.
        let list = resources(&block("from 0x8649"));
        let both = tiff(
            make,
            &[
                (IPTC, Type::Undefined, &damaged),
                (PHOTOSHOP, Type::Undefined, &list),
            ],
        );
        assert_eq!(open(both).metadata().iim(), None, "{make}");
    }
}

#[test]
fn a_block_longer_than_the_cap_on_one_value_gives_none() {
    for (_, make) in RAW_MAKES {
        let block = block("Le Havre");
        let bytes = tiff(make, &[(IPTC, Type::Undefined, &block)]);
        let len = u64::try_from(block.len()).unwrap();
        assert_eq!(
            open_capped(&bytes, len).metadata().iim(),
            Some(&expected("Le Havre"))
        );
        assert_eq!(open_capped(&bytes, len - 1).metadata().iim(), None);
    }
}

/// The bytes of an Exif segment's TIFF structure whose IFD0 holds the Make
/// `make`.
fn exif(make: &str) -> Vec<u8> {
    tiff(make, &[])
}

#[test]
fn a_jpegs_block_is_given_before_or_after_its_exif_and_xmp_segments() {
    for photoshop_first in [false, true] {
        let mut builder = JpegBuilder::new();
        let list = resources(&block("Le Havre"));
        if photoshop_first {
            builder
                .photoshop(&list)
                .exif(&exif("Canon"))
                .xmp("<x:xmpmeta/>");
        } else {
            builder
                .exif(&exif("Canon"))
                .xmp("<x:xmpmeta/>")
                .photoshop(&list);
        }
        let file = open(builder.build().bytes);
        assert_eq!(file.format(), Format::Jpeg);
        assert_eq!(
            file.metadata().iim(),
            Some(&expected("Le Havre")),
            "{photoshop_first}"
        );
        assert_eq!(file.metadata().camera().recorded_make(), Some("Canon"));
    }
}

#[test]
fn a_jpegs_resources_split_over_two_segments_are_joined() {
    let list = resources(&block("Le Havre"));
    // Where resource 1028 starts and ends in the list: after the first
    // resource, of 12 + 16 bytes.
    let (start, end) = (28, 28 + 12 + block("Le Havre").len());
    // Split before 1028, so that it lies whole in the second segment;
    // inside its header; inside its data; and in its last byte.
    for cut in [start, start + 6, start + 20, end - 1] {
        let mut builder = JpegBuilder::new();
        builder
            .exif(&exif("NIKON CORPORATION"))
            .photoshop(&list[..cut])
            .photoshop(&list[cut..]);
        let file = open(builder.build().bytes);
        assert_eq!(file.metadata().iim(), Some(&expected("Le Havre")), "{cut}");
    }
    // Another segment between the two parts changes nothing.
    let mut builder = JpegBuilder::new();
    builder
        .photoshop(&list[..start + 20])
        .exif(&exif("NIKON CORPORATION"))
        .photoshop(&list[start + 20..]);
    assert_eq!(
        title(&open(builder.build().bytes)).as_deref(),
        Some("Le Havre")
    );
}

#[test]
fn a_jpeg_with_two_blocks_gives_the_first() {
    // Each segment a whole resource list of its own, the second the
    // fuller, as a program that appended one leaves them.
    let mut builder = JpegBuilder::new();
    builder
        .photoshop(&resources(&block("first")))
        .exif(&exif("SONY"))
        .photoshop(&resources(&block("second, the fuller one")));
    let file = open(builder.build().bytes);
    assert_eq!(title(&file).as_deref(), Some("first"));
    // A first segment without a block lets the second's be found.
    let mut builder = JpegBuilder::new();
    builder
        .photoshop(&resource(1005, &[0; 16]))
        .photoshop(&resources(&block("second")));
    assert_eq!(
        title(&open(builder.build().bytes)).as_deref(),
        Some("second")
    );
}

#[test]
fn a_second_segments_own_list_is_found_after_a_first_without_a_block() {
    // Each segment a whole list, the first with no block: ended by NUL
    // padding, or by data of odd length without its last pad. Joined, the
    // second list starts where the first list's walk does not expect a
    // resource.
    let mut padded = resource(1005, &[0; 4]);
    padded.extend_from_slice(&[0, 0]);
    let mut unpadded = resource(1005, &[0; 3]);
    assert_eq!(unpadded.pop(), Some(0));
    for (what, first) in [("padded", padded), ("unpadded", unpadded)] {
        let mut builder = JpegBuilder::new();
        builder
            .exif(&exif("SONY"))
            .photoshop(&first)
            .photoshop(&resources(&block("second")));
        let file = open(builder.build().bytes);
        assert_eq!(title(&file).as_deref(), Some("second"), "{what}");
    }
}

#[test]
fn a_jpegs_damaged_resources_or_block_give_none_and_the_rest_of_the_metadata() {
    // The first resource's length runs past the end of the list.
    let mut list = resources(&block("Le Havre"));
    list[8..12].copy_from_slice(&u32::MAX.to_be_bytes());
    let mut damaged_block = block("Le Havre");
    damaged_block[8] = 0x1D;
    for list in [list, resources(&damaged_block)] {
        let mut builder = JpegBuilder::new();
        builder.exif(&exif("NIKON CORPORATION")).photoshop(&list);
        let file = open(builder.build().bytes);
        assert_eq!(file.metadata().iim(), None);
        assert_eq!(
            file.metadata().camera().recorded_make(),
            Some("NIKON CORPORATION")
        );
        assert_eq!(file.previews().len(), 1);
    }
}

#[test]
fn a_jpegs_joined_resources_longer_than_the_cap_on_one_value_give_none() {
    let list = resources(&block("Le Havre"));
    let mut builder = JpegBuilder::new();
    builder.photoshop(&list[..30]).photoshop(&list[30..]);
    let bytes = builder.build().bytes;
    let len = u64::try_from(list.len()).unwrap();
    assert_eq!(
        open_capped(&bytes, len).metadata().iim(),
        Some(&expected("Le Havre"))
    );
    assert_eq!(open_capped(&bytes, len - 1).metadata().iim(), None);
}

#[test]
fn a_block_in_a_jpegs_exif_segment_is_not_read() {
    // IFD0 of the Exif segment holds both tags, which XMP Part 3 says it
    // should not: a JPEG's block is its APP13 segments' alone.
    let list = resources(&block("from 0x8649"));
    let ifd0 = tiff(
        "NIKON CORPORATION",
        &[
            (IPTC, Type::Undefined, &block("from 0x83BB")),
            (PHOTOSHOP, Type::Undefined, &list),
        ],
    );
    let mut builder = JpegBuilder::new();
    builder.exif(&ifd0);
    assert_eq!(open(builder.build().bytes).metadata().iim(), None);
    builder.photoshop(&resources(&block("from APP13")));
    assert_eq!(
        title(&open(builder.build().bytes)).as_deref(),
        Some("from APP13")
    );
}

#[test]
fn a_file_without_a_block_gives_none() {
    for (_, make) in RAW_MAKES {
        assert_eq!(open(tiff(make, &[])).metadata().iim(), None, "{make}");
    }
    let mut builder = JpegBuilder::new();
    builder.exif(&exif("Canon"));
    assert_eq!(open(builder.build().bytes).metadata().iim(), None);
}
