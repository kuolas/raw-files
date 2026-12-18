// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::containers::tiff::tags::{
    BITS_PER_SAMPLE, CONTRAST, CUSTOM_RENDERED, DNG_PRIVATE_DATA, DNG_VERSION, GAIN_CONTROL,
    JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH, MAKE, MAKER_NOTE, NEW_SUBFILE_TYPE,
    SATURATION, SCENE_CAPTURE_TYPE, SHARPNESS, STRIP_BYTE_COUNTS, STRIP_OFFSETS,
    WHITE_BALANCE as EXIF_WHITE_BALANCE,
};
use crate::containers::tiff::{Block, walk};
use crate::entries::Value;
use crate::formats::makernote::sony::{
    ELECTRONIC_FRONT_CURTAIN, FINE_TUNE, FOCUS_LOCATION, FOCUS_MODE, WHITE_BALANCE,
};
use crate::formats::testing::{Src, file, read};
use crate::geometry::{Point, Size};
use crate::jpeg_stub::jpeg_stub;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::exif_processing::{
    Contrast, GainControl, Saturation, SceneCaptureType, Sharpness,
};
use crate::metadata::camera_settings::focusing::FocusMode;
use crate::metadata::camera_settings::white_balance::{
    WhiteBalance, WhiteBalanceFineTune, WhiteBalanceMode,
};
use crate::metadata::focus::Focus;
use crate::preview::Preview;
use crate::rational::SignedRational;
use crate::testing::size;
use crate::tiff_builder::{BYTE, IfdId, ORDERS, Order, RawValue, TiffBuilder, UNDEFINED};
use crate::tiff_picture::{self, Sample};
use std::io::Cursor;

/// Whether the ARW reader claims the file that `build` describes.
fn claimed(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> bool {
    let (mut src, tree) = file(build);
    claims(&mut src, &tree).unwrap()
}

/// Whether the ARW reader claims a file whose Make is `make`, as ASCII.
fn claimed_make(make: &str) -> bool {
    claimed(|builder, ifd| {
        builder.ascii(ifd, MAKE, make);
    })
}

/// The pointer to Sony's private directory as Sony writes it: four
/// bytes holding a little-endian offset.
const PRIVATE_POINTER: [u8; 4] = [0x00, 0x10, 0x00, 0x00];

/// Whether the ARW reader claims a file whose Make is `make`, with
/// Sony's private pointer in IFD0 and no DNG version.
fn claimed_make_with_pointer(make: &str) -> bool {
    claimed(|builder, ifd| {
        builder
            .ascii(ifd, MAKE, make)
            .byte(ifd, DNG_PRIVATE_DATA, &PRIVATE_POINTER);
    })
}

#[test]
fn the_make_of_a_sony_body_is_claimed() {
    assert!(claimed_make("SONY"));
}

#[test]
fn the_make_of_the_a100_padded_with_spaces_is_claimed() {
    // Eleven spaces after the name; the builder adds the NUL that makes
    // the value sixteen bytes.
    assert!(claimed_make("SONY           "));
}

#[test]
fn a_make_of_type_utf8_is_claimed() {
    // Exif 3.1 gives the Make as "ASCII or UTF-8".
    assert!(claimed(|builder, ifd| {
        builder.utf8(ifd, MAKE, "SONY");
    }));
}

#[test]
fn a_hasselblad_make_with_sonys_private_pointer_is_claimed() {
    assert!(claimed_make_with_pointer("HASSELBLAD"));
}

#[test]
fn a_hasselblad_make_in_mixed_case_with_the_pointer_is_claimed() {
    assert!(claimed_make_with_pointer("Hasselblad"));
}

#[test]
fn a_hasselblad_make_without_the_pointer_is_not_claimed() {
    assert!(!claimed_make("HASSELBLAD"));
}

#[test]
fn a_hasselblad_make_with_eight_bytes_of_private_data_is_not_claimed() {
    // A DNG's private data block, of a length Sony never writes.
    assert!(!claimed(|builder, ifd| {
        builder
            .ascii(ifd, MAKE, "HASSELBLAD")
            .byte(ifd, DNG_PRIVATE_DATA, &[0; 8]);
    }));
}

#[test]
fn a_hasselblad_make_with_a_pointer_of_type_undefined_is_not_claimed() {
    // Four bytes, as Sony's pointer, but not of Sony's type BYTE.
    assert!(!claimed(|builder, ifd| {
        builder.ascii(ifd, MAKE, "HASSELBLAD");
        builder.undefined(ifd, DNG_PRIVATE_DATA, &PRIVATE_POINTER);
    }));
}

#[test]
fn a_hasselblad_make_with_the_pointer_and_a_dng_version_is_not_claimed() {
    assert!(!claimed(|builder, ifd| {
        builder
            .ascii(ifd, MAKE, "HASSELBLAD")
            .byte(ifd, DNG_VERSION, &[1, 4, 0, 0])
            .byte(ifd, DNG_PRIVATE_DATA, &PRIVATE_POINTER);
    }));
}

#[test]
fn the_make_of_a_nikon_body_is_not_claimed() {
    assert!(!claimed_make("NIKON CORPORATION"));
}

#[test]
fn the_make_of_another_manufacturer_is_not_claimed() {
    assert!(!claimed_make("Canon"));
}

#[test]
fn a_dng_from_a_sony_camera_is_not_claimed() {
    // As Adobe's converter writes it: Sony's Make, a DNG version and a
    // private data block.
    assert!(!claimed(|builder, ifd| {
        builder
            .ascii(ifd, MAKE, "SONY")
            .byte(ifd, DNG_VERSION, &[1, 4, 0, 0])
            .byte(ifd, DNG_PRIVATE_DATA, &[0; 32]);
    }));
}

/// Whether the ARW reader claims the Exif standard's sample
/// uncompressed file under the Make `make`, once `change` has changed
/// it.
fn claimed_picture(make: &str, change: impl FnOnce(&mut Sample)) -> bool {
    let mut picture = tiff_picture::sample(make, "Example");
    change(&mut picture);
    let (mut src, tree) = read(picture.bytes());
    claims(&mut src, &tree).unwrap()
}

#[test]
fn a_tiff_picture_from_a_sony_camera_is_not_claimed() {
    // The picture itself in IFD0, under Sony's Make.
    assert!(!claimed_picture("SONY", |_| {}));
}

#[test]
fn a_tiff_picture_with_a_hasselblad_make_and_the_pointer_is_not_claimed() {
    // The second way into the claim ends the same way.
    assert!(!claimed_picture("HASSELBLAD", |picture| {
        picture
            .builder
            .byte(picture.ifd0, DNG_PRIVATE_DATA, &PRIVATE_POINTER);
    }));
}

#[test]
fn a_file_whose_first_ifd_is_a_reduced_copy_is_claimed() {
    // The same files with the mark IFD0 has in an ARW: it says it is a
    // copy.
    assert!(claimed_picture("SONY", |picture| {
        picture.builder.long(picture.ifd0, NEW_SUBFILE_TYPE, &[1]);
    }));
    assert!(claimed_picture("HASSELBLAD", |picture| {
        picture
            .builder
            .long(picture.ifd0, NEW_SUBFILE_TYPE, &[1])
            .byte(picture.ifd0, DNG_PRIVATE_DATA, &PRIVATE_POINTER);
    }));
}

#[test]
fn a_file_whose_first_ifd_holds_14_bit_samples_or_no_strips_is_claimed() {
    // An SRF's IFD0 holds its raw data: 14-bit samples, and no strips.
    // Each of the two alone makes the file no picture.
    assert!(claimed_picture("SONY", |picture| {
        let ifd0 = picture.ifd0;
        picture
            .builder
            .remove(ifd0, BITS_PER_SAMPLE)
            .short(ifd0, BITS_PER_SAMPLE, &[14, 14, 14]);
    }));
    assert!(claimed_picture("SONY", |picture| {
        let ifd0 = picture.ifd0;
        picture
            .builder
            .remove(ifd0, STRIP_OFFSETS)
            .remove(ifd0, STRIP_BYTE_COUNTS);
    }));
}

#[test]
fn a_claimed_file_without_a_jpeg_has_no_previews() {
    let (mut src, tree) = file(|builder, ifd| {
        builder.ascii(ifd, MAKE, "SONY");
    });
    assert!(claims(&mut src, &tree).unwrap());
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    assert!(parsed.previews.is_empty());
}

/// The focus point that parsing a Sony file gives, when its Exif IFD
/// holds a MakerNote whose IFD, after `prefix`, records the ILCE-9's
/// autofocus point, FocusMode 3 (AF-C) and its FocusLocation (public
/// sample 1541); the file must be claimed.
fn parsed_focus(prefix: &[u8]) -> Option<Focus> {
    let (mut src, tree) = file(|builder, ifd| {
        let exif = builder.ifd();
        let makernote = builder.ifd();
        builder.ascii(ifd, MAKE, "SONY").exif(ifd, exif);
        builder
            .prefix(makernote, prefix)
            .byte(makernote, FOCUS_MODE, &[3])
            .short(makernote, FOCUS_LOCATION, &[6000, 4000, 2662, 2000]);
        builder.undefined_ifd(exif, MAKER_NOTE, makernote);
    });
    assert!(claims(&mut src, &tree).unwrap());
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    parsed.metadata.focus()
}

#[test]
fn the_focus_point_is_read_from_the_makernote() {
    let focus = parsed_focus(b"").expect("a focus point");
    let frame = Size {
        width: 6000,
        height: 4000,
    };
    assert_eq!(focus.frame(), frame);
    assert_eq!(focus.center(), Point { x: 2662, y: 2000 });
    assert_eq!(focus.size(), None);
    assert_eq!(focus.in_focus(), None);
}

#[test]
fn a_makernote_that_holds_no_sony_directory_gives_no_focus_point() {
    // The same IFD after the start of an Olympus-format MakerNote.
    assert_eq!(parsed_focus(b"SONY PI\0"), None);
}

#[test]
fn a_file_without_a_makernote_gives_no_focus_point() {
    let (mut src, tree) = file(|builder, ifd| {
        let exif = builder.ifd();
        builder.ascii(ifd, MAKE, "SONY").exif(ifd, exif);
        builder.undefined(exif, 0x9000, b"0232");
    });
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    assert_eq!(parsed.metadata.focus(), None);
}

#[test]
fn the_camera_settings_are_read_from_the_makernote() {
    // Exif's auto white balance, and a MakerNote that records the
    // underwater setting, which Exif calls auto, a shift of two steps
    // towards amber and three towards magenta, and the electronic front
    // curtain on.
    let (mut src, tree) = file(|builder, ifd| {
        let exif = builder.ifd();
        let makernote = builder.ifd();
        builder.ascii(ifd, MAKE, "SONY").exif(ifd, exif);
        builder.short(exif, EXIF_WHITE_BALANCE, &[0]);
        builder
            .long(makernote, WHITE_BALANCE, &[128])
            .slong(makernote, FINE_TUNE, &[2, 3])
            .long(makernote, ELECTRONIC_FRONT_CURTAIN, &[1]);
        builder.undefined_ifd(exif, MAKER_NOTE, makernote);
    });
    assert!(claims(&mut src, &tree).unwrap());
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    let step = |n| SignedRational::new(n, 1).unwrap();
    let white_balance = WhiteBalance::default()
        .with_mode(WhiteBalanceMode::Underwater)
        .with_fine_tune(WhiteBalanceFineTune::new(step(-2), step(3)));
    let expected = CameraSettings::default()
        .with_white_balance(white_balance)
        .with_electronic_front_curtain_setting(true);
    assert_eq!(parsed.metadata.camera_settings(), &expected);
}

#[test]
fn the_standard_processing_values_stand_beside_the_makernotes_settings() {
    // Exif's six values of how the camera processed the picture beside
    // a MakerNote whose FocusMode says AF-C: the MakerNote's reader adds
    // its setting and leaves Exif's values as they are.
    let (mut src, tree) = file(|builder, ifd| {
        let exif = builder.ifd();
        let makernote = builder.ifd();
        builder
            .ascii(ifd, MAKE, "SONY")
            .exif(ifd, exif)
            .short(exif, CONTRAST, &[2])
            .short(exif, SATURATION, &[1])
            .short(exif, SHARPNESS, &[1])
            .short(exif, SCENE_CAPTURE_TYPE, &[2])
            .short(exif, CUSTOM_RENDERED, &[0])
            .short(exif, GAIN_CONTROL, &[3])
            .byte(makernote, FOCUS_MODE, &[3])
            .undefined_ifd(exif, MAKER_NOTE, makernote);
    });
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    let expected = CameraSettings::default()
        .with_focus_mode(FocusMode::Continuous)
        .with_contrast(Contrast::Hard)
        .with_saturation(Saturation::Low)
        .with_sharpness(Sharpness::Soft)
        .with_scene_capture_type(SceneCaptureType::Portrait)
        .with_custom_rendered(false)
        .with_gain_control(GainControl::LowGainDown);
    assert_eq!(parsed.metadata.camera_settings(), &expected);
}

#[test]
fn the_entries_are_those_of_every_directory_of_the_tree() {
    let (mut src, tree) = file(|builder, ifd0| {
        let (exif, gps) = (builder.ifd(), builder.ifd());
        builder
            .ascii(ifd0, MAKE, "SONY")
            .exif(ifd0, exif)
            .gps(ifd0, gps)
            .short(exif, 0x9207, &[5])
            .byte(gps, 0x0000, &[2, 3, 0, 0]);
    });
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    let entries = &parsed.entries;
    assert_eq!(
        entries.directories(),
        [Directory::Ifd(0), Directory::Exif, Directory::Gps]
    );
    assert!(entries.entry(Directory::Ifd(0), MAKE).is_some());
    assert!(entries.entry(Directory::Exif, 0x9207).is_some());
    assert!(entries.entry(Directory::Gps, 0x0000).is_some());
}

/// The SR2Private tags the tests give the private directory: where the
/// SR2SubIFD lies, its length and its key, as Sony writes them.
const SR2_SUB_IFD_OFFSET: u16 = 0x7200;
const SR2_SUB_IFD_LENGTH: u16 = 0x7201;
const SR2_SUB_IFD_KEY: u16 = 0x7221;

/// Where the tests' pointer to Sony's private directory leads.
#[derive(Clone, Copy, Debug)]
enum Target {
    /// The private directory.
    Private,
    /// The start of a Minolta MRW block, as on the DSLR-A100: its first
    /// two bytes, `\0M`, read as an entry count, announce 19,712 or 77
    /// entries. Zeros follow, entries of type 0, which TIFF does not
    /// define, far enough for either table, so that only the limits,
    /// or the entries' types, refuse it.
    Mrw,
    /// This offset.
    At(u32),
}

/// A Sony file in byte order `order` whose IFD0 points, with Sony's
/// four bytes, at `target`, and holds a private directory with the
/// SR2SubIFD's offset, length and key; and whose Exif IFD holds a
/// headerless MakerNote of one entry. A source of it, and its tree.
fn with_private(order: Order, target: Target) -> (Src, Tree) {
    with_private_typed(order, target, BYTE)
}

/// As [`with_private`], with a pointer of type `typ`, four bytes long.
fn with_private_typed(order: Order, target: Target, typ: u16) -> (Src, Tree) {
    let mut builder = TiffBuilder::new(order);
    let (ifd0, exif, makernote, private) =
        (builder.ifd(), builder.ifd(), builder.ifd(), builder.ifd());
    builder.ascii(ifd0, MAKE, "SONY").exif(ifd0, exif);
    builder.short(makernote, FOCUS_MODE, &[3]);
    builder.undefined_ifd(exif, MAKER_NOTE, makernote);
    builder
        .long(private, SR2_SUB_IFD_OFFSET, &[0x0001_0000])
        .long(private, SR2_SUB_IFD_LENGTH, &[56_958])
        .undefined(private, SR2_SUB_IFD_KEY, &[0x11, 0x22, 0x33, 0x44]);
    let mrw = builder.blob(&[b"\0MRM".as_slice(), &[0; 19_712 * 12 + 4]].concat());
    // The pointer's four bytes move nothing, so a copy with a stand-in
    // gives where the private directory and the MRW block lie.
    let mut probe = builder.clone();
    probe.byte(ifd0, DNG_PRIVATE_DATA, &[0; 4]);
    let layout = probe.build();
    let at = match target {
        Target::Private => u32::try_from(layout.ifd_offset(private)).unwrap(),
        Target::Mrw => u32::try_from(layout.blob_offset(mrw)).unwrap(),
        Target::At(at) => at,
    };
    builder.raw(
        ifd0,
        DNG_PRIVATE_DATA,
        typ,
        4,
        RawValue::Inline(order.u32(at)),
    );
    let mut src = Source::new(Cursor::new(builder.build().bytes)).unwrap();
    let block = Block::file(src.len());
    let tree = walk(&mut src, &block, &Limits::default()).unwrap();
    (src, tree)
}

#[test]
fn the_makernote_ifd_and_the_private_directory_follow_the_trees() {
    for order in ORDERS {
        let (mut src, tree) = with_private(order, Target::Private);
        assert!(claims(&mut src, &tree).unwrap(), "{order:?}");
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let entries = &parsed.entries;
        assert_eq!(
            entries.directories(),
            [
                Directory::Ifd(0),
                Directory::Exif,
                Directory::MakerNote,
                Directory::Private
            ],
            "{order:?}"
        );
        let tags: Vec<u16> = entries
            .in_directory(Directory::Private)
            .iter()
            .map(crate::Entry::tag)
            .collect();
        assert_eq!(
            tags,
            [SR2_SUB_IFD_OFFSET, SR2_SUB_IFD_LENGTH, SR2_SUB_IFD_KEY],
            "{order:?}"
        );
        assert_eq!(entries.skipped_entries(Directory::Private), 0, "{order:?}");
        // The key's bytes, as recorded; the SR2SubIFD is not parsed.
        let key = entries.entry(Directory::Private, SR2_SUB_IFD_KEY).unwrap();
        assert_eq!(
            key.read(&mut src, 64).unwrap(),
            Value::Undefined(vec![0x11, 0x22, 0x33, 0x44]),
            "{order:?}"
        );
        let offset = entries.entry(Directory::Private, SR2_SUB_IFD_OFFSET);
        let offset = offset.unwrap().read(&mut src, 64).unwrap();
        assert_eq!(offset, Value::Long(vec![0x0001_0000]), "{order:?}");
    }
}

#[test]
fn a_pointer_that_leads_to_no_ifd_gives_no_private_directory_alone() {
    // The MRW block, under the default limits and none; an offset past
    // the end of the file. The MakerNote is listed all the same, and
    // the private directory is listed as skipped, with the cause. Read
    // little-endian, the block counts 19,712 entries, over the default
    // cap; big-endian, 77, whose types TIFF does not define.
    for order in ORDERS {
        let mrw_kind = match order {
            Order::Little => ErrorKind::LimitExceeded,
            Order::Big => ErrorKind::Malformed,
        };
        for (target, limits, kind) in [
            (Target::Mrw, Limits::default(), mrw_kind),
            (Target::Mrw, Limits::unlimited(), ErrorKind::Malformed),
            (
                Target::At(u32::MAX),
                Limits::default(),
                ErrorKind::Malformed,
            ),
        ] {
            let (mut src, tree) = with_private(order, target);
            let parsed = parse(&mut src, &tree, &limits).unwrap();
            let what = format!("{order:?}, {target:?}, {limits:?}");
            assert_eq!(
                parsed.entries.directories(),
                [Directory::Ifd(0), Directory::Exif, Directory::MakerNote],
                "{what}"
            );
            let focus_mode = parsed.entries.entry(Directory::MakerNote, FOCUS_MODE);
            assert!(focus_mode.is_some(), "{what}");
            let [skipped] = parsed.entries.skipped_directories() else {
                panic!("{what}: {:?}", parsed.entries.skipped_directories());
            };
            assert_eq!(skipped.parent(), Directory::Ifd(0), "{what}");
            assert_eq!(skipped.tag(), Some(DNG_PRIVATE_DATA), "{what}");
            assert_eq!(skipped.kind(), kind, "{what}");
            let at = match target {
                Target::At(at) => u64::from(at),
                _ => skipped.offset().expect("the MRW block's position"),
            };
            assert_eq!(skipped.offset(), Some(at), "{what}");
        }
    }
}

#[test]
fn a_sound_private_directory_or_none_lists_no_skipped_directory() {
    for order in ORDERS {
        let (mut src, tree) = with_private(order, Target::Private);
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        assert_eq!(parsed.entries.skipped_directories(), [], "{order:?}");
    }
}

#[test]
fn a_pointer_not_in_sonys_shape_is_not_followed() {
    // Four bytes that lead to the private directory, but of type
    // UNDEFINED, not BYTE.
    for order in ORDERS {
        let (mut src, tree) = with_private_typed(order, Target::Private, UNDEFINED);
        let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
        let found = parsed.entries.directories();
        assert!(!found.contains(&Directory::Private), "{order:?}");
        assert!(found.contains(&Directory::MakerNote), "{order:?}");
    }
}

/// Adds a stub JPEG of `width` by `height` to the file, and points
/// `ifd`'s JPEGInterchangeFormat and JPEGInterchangeFormatLength at it.
fn jpeg(builder: &mut TiffBuilder, ifd: IfdId, width: u16, height: u16) {
    let blob = builder.blob(&jpeg_stub(width, height, 0xC0));
    builder.long_blob(ifd, JPEG_INTERCHANGE_FORMAT, blob);
    builder.long_blob_len(ifd, JPEG_INTERCHANGE_FORMAT_LENGTH, blob);
}

#[test]
fn parse_finds_the_jpegs_of_ifd0_and_of_ifd2_along_the_chain() {
    // IFD0 → IFD1 → IFD2, as Sony's newer bodies write them; IFD1
    // holds no JPEG here, so only the chain reaches IFD2's.
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = builder.ifd();
    let (ifd1, ifd2) = (builder.ifd(), builder.ifd());
    builder.ascii(ifd0, MAKE, "SONY");
    jpeg(&mut builder, ifd0, 1616, 1080);
    builder.long(ifd1, NEW_SUBFILE_TYPE, &[1]);
    jpeg(&mut builder, ifd2, 7008, 4672);
    builder.next(ifd0, Some(ifd1)).next(ifd1, Some(ifd2));
    let mut src = Source::new(Cursor::new(builder.build().bytes)).unwrap();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();

    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    let sizes: Vec<Size> = parsed.previews.iter().map(Preview::size).collect();
    assert_eq!(sizes, [size(1616, 1080), size(7008, 4672)]);
}
