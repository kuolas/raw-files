// SPDX-License-Identifier: GPL-3.0-or-later

//! The ARW reader from outside the crate, on files laid out like each
//! generation of Sony's RAW family (see [`support::arw`]): what each opens
//! as, which previews it lists, that none of them is the raw data, what
//! reading one returns, and what metadata it gives, the focus point that
//! the ARW 4 files' MakerNote records among it. Then the real Sony sample
//! files, when they have been downloaded (see [`support::samples::path`]):
//! the previews each gives, and its metadata, every value of it, the focus
//! point and the camera settings among them.
//!
//! The expected values of the real files are in files of their own:
//!
//! - `samples.rs`: the previews of the downloaded samples;
//! - `metadata.rs`: the metadata of the downloaded samples;
//! - `entries.rs`: the directories of the downloaded samples and the counts
//!   of their entries;
//! - `raw.rs`: the raw data of the downloaded samples, as the image it
//!   decodes to or the layout it is refused as.

mod entries;
mod metadata;
mod raw;
mod samples;
#[path = "../support/mod.rs"]
mod support;

use std::io::Cursor;

use entries::ENTRIES;
use metadata::{LARGE_METADATA, METADATA};
use raw::RAW;
use raw_files::{
    CameraFile, CameraSettings, CfaColor, Directory, ErrorKind, Exposure, FocusMode, FocusOrigin,
    FocusPoints, Format, Lens, Limits, Metadata, Options, Orientation, Point, PreviewFormat,
    RawCompression, RawImage, SignedRational, Size, Value,
};
use samples::{LARGE_SAMPLES, SAMPLES};
use support::arw::{
    A100_JPEG, A100_RAW_AS_COUNT, A100_TAG_SIZE, ARW4_FOCUS_CENTER, ARW4_FOCUS_FRAME,
    ARW4_FOCUS_SIZE, ARW4_FULL_SIZE_JPEG, ArwBlobs, IFD0_JPEG, MEDIUM_FULL_SIZE_JPEG, SR2_JPEG,
    SRF_JPEG, THUMBNAIL, a100_file, arq_file, arw2_file, arw4_file, arw4_medium_file, sr2_file,
    srf_file,
};
use support::jpeg_stub::{stub, stub_len};
use support::samples::{
    Folder, Raw, check, check_enciphered, check_entries, check_every, check_metadata,
    check_placeholder_description, check_raw, check_tables, hash_balanced, mosaic, path, sizes,
};
use support::tiff_builder::{BlobId, Built, ORDERS, Order};
use support::{fraction, size_of};

/// The SubIFDs tag, whose value on the A100 is the offset of its raw data.
const SUB_IFDS: u16 = 0x014A;

/// The entries an IFD may have under the default limits.
const DEFAULT_MAX_IFD_ENTRIES: u16 = 1000;

/// Checks that the Sony file `built` opens as ARW, from bytes and from a
/// reader, with exactly the JPEGs `expected`, smallest first: each the
/// stub of its size at its blob's offset. `label` names the file in a
/// failure.
fn assert_previews(built: &Built, expected: &[(BlobId, (u16, u16))], label: &str) {
    let from_bytes = CameraFile::from_bytes(&built.bytes).unwrap();
    let from_reader = CameraFile::from_reader(Cursor::new(built.bytes.clone())).unwrap();
    let expected_sizes: Vec<Size> = expected.iter().map(|&(_, size)| size_of(size)).collect();
    for (how, format, previews) in [
        ("bytes", from_bytes.format(), from_bytes.previews()),
        ("reader", from_reader.format(), from_reader.previews()),
    ] {
        assert_eq!(format, Format::Arw, "{label}, from {how}");
        assert_eq!(sizes(previews), expected_sizes, "{label}, from {how}");
        for (preview, &(blob, _)) in previews.iter().zip(expected) {
            assert_eq!(preview.format(), PreviewFormat::Jpeg, "{label}, from {how}");
            assert_eq!(
                preview.byte_range().start,
                built.blob_offset(blob),
                "{label}, from {how}"
            );
            assert_eq!(preview.byte_len(), stub_len(), "{label}, from {how}");
        }
    }
}

#[test]
fn the_arw4_file_opens_as_arw_with_its_three_jpegs_smallest_first() {
    for order in ORDERS {
        let (built, blobs) = arw4_file(order, 1);
        assert_previews(
            &built,
            &[
                (blobs.ifd1_jpeg, THUMBNAIL),
                (blobs.ifd0_jpeg.unwrap(), IFD0_JPEG),
                (blobs.ifd2_jpeg.unwrap(), ARW4_FULL_SIZE_JPEG),
            ],
            &format!("ARW 4, {order:?}"),
        );
    }
}

#[test]
fn an_arw_opens_under_a_jpeg_marker_cap_of_zero_without_its_previews() {
    // Each preview's frame header is found by a walk over its markers,
    // which a cap of 0 stops before the first: every preview is left
    // out, and the file still opens.
    for order in ORDERS {
        let (built, _) = arw4_file(order, 1);
        let default = CameraFile::from_bytes(&built.bytes).unwrap();
        assert!(!default.previews().is_empty(), "{order:?}");
        let options = Options::new().with_limits(Limits::default().with_max_jpeg_markers(0));
        let capped = options.from_bytes(&built.bytes).unwrap();
        assert_eq!(capped.format(), Format::Arw, "{order:?}");
        assert_eq!(capped.previews(), [], "{order:?}");
        assert_eq!(capped.metadata(), default.metadata(), "{order:?}");
    }
}

#[test]
fn the_arw4_file_with_a_medium_raw_opens_with_its_three_jpegs_and_not_the_ycbcr_raw() {
    for order in ORDERS {
        let (built, blobs) = arw4_medium_file(order);
        assert_previews(
            &built,
            &[
                (blobs.ifd1_jpeg, THUMBNAIL),
                (blobs.ifd0_jpeg.unwrap(), IFD0_JPEG),
                (blobs.ifd2_jpeg.unwrap(), MEDIUM_FULL_SIZE_JPEG),
            ],
            &format!("ARW 4 medium, {order:?}"),
        );
    }
}

#[test]
fn the_arw2_file_opens_as_arw_with_its_two_jpegs_smallest_first() {
    for order in ORDERS {
        let (built, blobs) = arw2_file(order, 1);
        assert_previews(
            &built,
            &[
                (blobs.ifd1_jpeg, THUMBNAIL),
                (blobs.ifd0_jpeg.unwrap(), IFD0_JPEG),
            ],
            &format!("ARW 2, {order:?}"),
        );
    }
}

#[test]
fn the_arq_file_opens_as_arw_with_its_two_jpegs_and_not_its_raw_data() {
    for order in ORDERS {
        let (built, blobs) = arq_file(order);
        assert_previews(
            &built,
            &[
                (blobs.ifd1_jpeg, THUMBNAIL),
                (blobs.ifd0_jpeg.unwrap(), IFD0_JPEG),
            ],
            &format!("ARQ, {order:?}"),
        );
    }
}

#[test]
fn the_sr2_file_opens_as_arw_with_its_two_jpegs_smallest_first() {
    for order in ORDERS {
        let (built, blobs) = sr2_file(order);
        assert_previews(
            &built,
            &[
                (blobs.ifd1_jpeg, THUMBNAIL),
                (blobs.ifd0_jpeg.unwrap(), SR2_JPEG),
            ],
            &format!("SR2, {order:?}"),
        );
    }
}

#[test]
fn the_srfs_ifd0_yields_nothing_and_ifd1s_jpeg_is_its_only_preview() {
    for order in ORDERS {
        let (built, blobs) = srf_file(order);
        assert_eq!(blobs.ifd0_jpeg, None);
        assert_previews(
            &built,
            &[(blobs.ifd1_jpeg, SRF_JPEG)],
            &format!("SRF, {order:?}"),
        );
    }
}

#[test]
fn the_a100s_ifd0_preview_is_sized_from_its_frame_header_not_its_tags() {
    for order in ORDERS {
        let (built, blobs) = a100_file(order);
        assert_previews(
            &built,
            &[
                (blobs.ifd1_jpeg, THUMBNAIL),
                (blobs.ifd0_jpeg.unwrap(), A100_JPEG),
            ],
            &format!("A100, {order:?}"),
        );
        let file = CameraFile::from_bytes(&built.bytes).unwrap();
        assert!(
            !sizes(file.previews()).contains(&size_of(A100_TAG_SIZE)),
            "{order:?}"
        );
    }
}

/// Every layout of the family, in byte order `order`, with its name.
fn every_layout(order: Order) -> Vec<(&'static str, (Built, ArwBlobs))> {
    vec![
        ("ARW 4", arw4_file(order, 1)),
        ("ARW 4 medium", arw4_medium_file(order)),
        ("ARW 2", arw2_file(order, 1)),
        ("ARQ", arq_file(order)),
        ("SR2", sr2_file(order)),
        ("SRF", srf_file(order)),
        ("A100", a100_file(order)),
    ]
}

#[test]
fn no_preview_starts_at_the_raw_data_of_any_layout() {
    for order in ORDERS {
        for (name, (built, blobs)) in every_layout(order) {
            let file = CameraFile::from_bytes(&built.bytes).unwrap();
            let raw: Vec<u64> = blobs
                .raw
                .iter()
                .map(|&blob| built.blob_offset(blob))
                .collect();
            for preview in file.previews() {
                assert!(
                    !raw.contains(&preview.byte_range().start),
                    "{name}, {order:?}: a preview at {} is raw data",
                    preview.byte_range().start
                );
            }
        }
    }
}

/// Checks that `exposure` is the one the ARW 4 files record, as stored:
/// 1/50 s at f/5.6, 50 mm, 50 mm in 35 mm terms too, and ISO 250, with no
/// compensation; `label` names the file in a failure.
fn assert_the_arw4_exposure(exposure: &Exposure, label: &str) {
    assert_eq!(exposure.iso(), Some(250), "{label}");
    assert_eq!(exposure.exposure_time(), Some(fraction(1, 50)), "{label}");
    assert_eq!(exposure.f_number(), Some(fraction(56, 10)), "{label}");
    assert_eq!(exposure.focal_length(), Some(fraction(500, 10)), "{label}");
    assert_eq!(exposure.focal_length_in_35mm_film(), Some(50), "{label}");
    assert_eq!(
        exposure.exposure_bias(),
        Some(SignedRational {
            numerator: 0,
            denominator: 10,
        }),
        "{label}"
    );
}

/// A size of `width` by `height` pixels.
fn size(width: u32, height: u32) -> Size {
    Size { width, height }
}

/// Checks that `lens` is the one the ARW 4 files record: the model
/// `FE 50mm F2.5 G`, a 50 mm prime at f/2.5, with no make and no serial
/// number; `label` names the file in a failure.
fn assert_the_arw4_lens(lens: &Lens, label: &str) {
    assert_eq!(lens.recorded_make(), None, "{label}");
    assert_eq!(lens.recorded_model(), Some("FE 50mm F2.5 G"), "{label}");
    assert_eq!(lens.serial_number(), None, "{label}");
    assert_eq!(lens.min_focal_length(), Some(fraction(500, 10)), "{label}");
    assert_eq!(lens.max_focal_length(), Some(fraction(500, 10)), "{label}");
    assert_eq!(
        lens.f_number_at_min_focal_length(),
        Some(fraction(25, 10)),
        "{label}"
    );
    assert_eq!(
        lens.f_number_at_max_focal_length(),
        Some(fraction(25, 10)),
        "{label}"
    );
}

/// Checks that `metadata`'s focus is the one the ARW 4 files' MakerNote
/// records: a frame of 7008 by 4672 pixels with the center at (3832, 2102)
/// and an area of 350 by 351, as given, and nothing said about whether
/// focus was confirmed; and that its focus points are that point alone, as
/// the primary, with no number, recorded. The focus is the list's primary by construction, so the
/// checks of the focus check the point. `label` names the file in a
/// failure.
fn assert_the_arw4_focus(metadata: &Metadata, label: &str) {
    let focus = metadata
        .focus_points()
        .and_then(FocusPoints::primary_focus)
        .unwrap_or_else(|| panic!("{label}: no focus point"));
    let (x, y) = ARW4_FOCUS_CENTER;
    let center = Point {
        x: u32::from(x),
        y: u32::from(y),
    };
    assert_eq!(focus.frame(), size_of(ARW4_FOCUS_FRAME), "{label}");
    assert_eq!(focus.center(), center, "{label}");
    assert_eq!(focus.size(), Some(size_of(ARW4_FOCUS_SIZE)), "{label}");
    assert_eq!(focus.in_focus(), None, "{label}");

    let points = metadata
        .focus_points()
        .unwrap_or_else(|| panic!("{label}: no focus points"));
    assert_eq!(points.points().len(), 1, "{label}");
    let primary = points
        .primary()
        .unwrap_or_else(|| panic!("{label}: no primary"));
    assert_eq!(Some(&primary), points.points().first(), "{label}");
    assert_eq!(primary.number(), None, "{label}");
    assert_eq!(points.origin(), FocusOrigin::Recorded, "{label}");
}

#[test]
fn the_arw4_file_gives_every_value_its_fixture_records() {
    for order in ORDERS {
        for (value, orientation) in [(8, Orientation::Rotate270), (1, Orientation::NoTransforms)] {
            let label = format!("{order:?}, Orientation {value}");
            let (built, _) = arw4_file(order, value);
            let file = CameraFile::from_reader(Cursor::new(built.bytes)).unwrap();
            let metadata = file.metadata();
            assert_eq!(metadata.camera().recorded_make(), Some("SONY"), "{label}");
            assert_eq!(
                metadata.camera().recorded_model(),
                Some("ILCE-7M4"),
                "{label}"
            );
            assert_eq!(metadata.software(), Some("ILCE-7M4 v2.00"), "{label}");
            // Like the sample it copies, the file records no serial number.
            assert_eq!(metadata.camera().serial_number(), None, "{label}");
            let time = metadata.capture_time().unwrap();
            assert_eq!(time.to_string(), "2023-10-19T16:13:48.776+02:00", "{label}");
            assert_eq!(time.nanosecond(), 776_000_000, "{label}");
            assert_eq!(time.offset_minutes(), Some(120), "{label}");
            assert_eq!(metadata.orientation(), orientation, "{label}");
            assert_the_arw4_exposure(metadata.exposure(), &label);
            assert_the_arw4_lens(metadata.lens(), &label);
            // The raw SubIFD's SonyRawImageSize, not its ImageWidth and
            // ImageLength, which are padded to whole tiles, and its default
            // crop, which lies inside it.
            assert_eq!(metadata.raw_size(), Some(size(7032, 4688)), "{label}");
            assert_eq!(metadata.image_size(), Some(size(7008, 4672)), "{label}");
            // From the MakerNote, in the stored orientation whatever the
            // Orientation says.
            assert_the_arw4_focus(metadata, &label);
            // No layout: raw-files has no table of the ILCE-7M4's points.
            assert_eq!(metadata.focus_layout(), None, "{label}");
            // The fixture writes no settings tag but FocusMode, 3, AF-C,
            // so the settings are the empty record with that focus mode and
            // the raw IFD's 14 bits, compressed losslessly, its Compression 7.
            assert_eq!(
                metadata.camera_settings(),
                &CameraSettings::default()
                    .with_focus_mode(FocusMode::Continuous)
                    .with_raw_bit_depth(14)
                    .with_raw_compression(RawCompression::Lossless),
                "{label}"
            );
            for preview in file.previews() {
                assert_eq!(preview.orientation(), orientation, "{label}");
            }
        }
    }
}

#[test]
fn every_layout_gives_the_metadata_its_fixture_records() {
    let arw4_time = Some("2023-10-19T16:13:48.776+02:00");
    // Each layout's name, model, software, capture time, whether it
    // records an exposure, a lens and a focus point, its raw size and
    // image size, and the raw bit depth and compression its raw IFD
    // records. The ARW 2 layout's Compression, 32767, names one only when
    // its data has the size of a layout, which the built strip does not.
    // The medium file's MakerNote is the lossless file's, so its focus
    // point is too, in the full-size frame.
    let expected = [
        (
            "ARW 4",
            "ILCE-7M4",
            Some("ILCE-7M4 v2.00"),
            arw4_time,
            true,
            // Without the padding of the tiles, then the default crop.
            Some(size(7032, 4688)),
            Some(size(7008, 4672)),
            Some(14),
            Some(RawCompression::Lossless),
        ),
        (
            "ARW 4 medium",
            "ILCE-7M4",
            Some("ILCE-7M4 v2.00"),
            arw4_time,
            true,
            Some(size(4624, 3080)),
            Some(size(4608, 3072)),
            None,
            Some(RawCompression::Lossless),
        ),
        (
            "ARW 2",
            "SLT-A99V",
            Some("SLT-A99V v1.02"),
            None,
            false,
            Some(size(6024, 4024)),
            Some(size(6024, 4024)),
            Some(12),
            None,
        ),
        (
            "ARQ",
            "ILCE-7RM3",
            Some("ILCE-7RM3 v3.00"),
            None,
            false,
            Some(size(8000, 5320)),
            Some(size(8000, 5320)),
            None,
            Some(RawCompression::Uncompressed),
        ),
        (
            "SR2",
            "DSC-R1",
            None,
            None,
            false,
            Some(size(3984, 2608)),
            Some(size(3984, 2608)),
            Some(14),
            Some(RawCompression::Uncompressed),
        ),
        // IFD0 is the raw data, by its 14-bit samples.
        (
            "SRF",
            "DSC-F828",
            None,
            None,
            false,
            Some(size(3360, 2460)),
            Some(size(3360, 2460)),
            None,
            Some(RawCompression::Uncompressed),
        ),
        // Its Make is `SONY` and eleven spaces, which are padding. Its
        // SubIFD pointer leads to no IFD, and its IFDs are previews, so no
        // IFD describes the raw data, whatever size IFD0's tags declare.
        (
            "A100",
            "DSLR-A100",
            Some("DSLR-A100 v1.04"),
            None,
            false,
            None,
            None,
            None,
            None,
        ),
    ];
    for order in ORDERS {
        let layouts = every_layout(order);
        assert_eq!(layouts.len(), expected.len());
        for (
            (name, (built, _)),
            (
                expected_name,
                model,
                software,
                time,
                has_exposure_lens_and_focus,
                raw_size,
                image_size,
                raw_bit_depth,
                raw_compression,
            ),
        ) in layouts.into_iter().zip(expected)
        {
            assert_eq!(name, expected_name);
            let label = format!("{name}, {order:?}");
            let file = CameraFile::from_bytes(&built.bytes).unwrap();
            assert_eq!(file.format(), Format::Arw, "{label}");
            let metadata = file.metadata();
            assert_eq!(metadata.camera().recorded_make(), Some("SONY"), "{label}");
            assert_eq!(metadata.camera().recorded_model(), Some(model), "{label}");
            assert_eq!(metadata.software(), software, "{label}");
            assert_eq!(metadata.camera().serial_number(), None, "{label}");
            assert_eq!(
                metadata.capture_time().map(|t| t.to_string()).as_deref(),
                time,
                "{label}"
            );
            if has_exposure_lens_and_focus {
                assert_the_arw4_exposure(metadata.exposure(), &label);
                assert_the_arw4_lens(metadata.lens(), &label);
                assert_the_arw4_focus(metadata, &label);
            } else {
                assert_eq!(metadata.exposure(), &Exposure::default(), "{label}");
                assert_eq!(metadata.lens(), &Lens::default(), "{label}");
                assert_eq!(metadata.focus_points(), None, "{label}");
                assert_eq!(metadata.focus_points(), None, "{label}");
            }
            assert_eq!(metadata.raw_size(), raw_size, "{label}");
            assert_eq!(metadata.image_size(), image_size, "{label}");
            // No layout of autofocus points: raw-files has no table of a
            // Sony body's points.
            assert_eq!(metadata.focus_layout(), None, "{label}");
            // No layout writes a settings tag but the ARW 4 MakerNote's
            // FocusMode, 3, AF-C, on the layouts that carry it, beside the
            // raw IFD's BitsPerSample and Compression.
            let settings = match has_exposure_lens_and_focus {
                true => CameraSettings::default().with_focus_mode(FocusMode::Continuous),
                false => CameraSettings::default(),
            };
            let settings = match raw_bit_depth {
                Some(bits) => settings.with_raw_bit_depth(bits),
                None => settings,
            };
            let settings = match raw_compression {
                Some(compression) => settings.with_raw_compression(compression),
                None => settings,
            };
            assert_eq!(metadata.camera_settings(), &settings, "{label}");
            // Every layout is built upright, and the SRF has no
            // Orientation at all; the previews agree.
            assert_eq!(metadata.orientation(), Orientation::NoTransforms, "{label}");
            assert!(!file.previews().is_empty(), "{label}");
            for preview in file.previews() {
                assert_eq!(preview.orientation(), metadata.orientation(), "{label}");
            }
        }
    }
}

#[test]
fn orientation_8_gives_rotate270_on_every_preview_of_the_arw2_and_arw4_files() {
    for order in ORDERS {
        for (name, (built, _)) in [
            ("ARW 2", arw2_file(order, 8)),
            ("ARW 4", arw4_file(order, 8)),
        ] {
            let file = CameraFile::from_bytes(&built.bytes).unwrap();
            assert!(!file.previews().is_empty(), "{name}, {order:?}");
            for preview in file.previews() {
                assert_eq!(
                    preview.orientation(),
                    Orientation::Rotate270,
                    "{name}, {order:?}"
                );
            }
        }
    }
}

#[test]
fn the_largest_preview_is_ifd2s_on_the_arw4_file_and_ifd0s_on_the_arw2_file() {
    for order in ORDERS {
        let (built, blobs) = arw4_file(order, 1);
        let largest = CameraFile::from_bytes(&built.bytes)
            .unwrap()
            .largest_preview()
            .unwrap();
        assert_eq!(
            largest.byte_range().start,
            built.blob_offset(blobs.ifd2_jpeg.unwrap()),
            "{order:?}"
        );

        let (built, blobs) = arw2_file(order, 1);
        let largest = CameraFile::from_bytes(&built.bytes)
            .unwrap()
            .largest_preview()
            .unwrap();
        assert_eq!(
            largest.byte_range().start,
            built.blob_offset(blobs.ifd0_jpeg.unwrap()),
            "{order:?}"
        );
    }
}

#[test]
fn a_preview_at_least_2000_by_1500_on_the_arw4_file_is_ifd2s() {
    let (built, blobs) = arw4_file(Order::Little, 1);
    let file = CameraFile::from_bytes(&built.bytes).unwrap();
    let box_2000_by_1500 = Size {
        width: 2000,
        height: 1500,
    };
    let preview = file.preview_at_least(box_2000_by_1500).unwrap();
    assert_eq!(preview.size(), size_of(ARW4_FULL_SIZE_JPEG));
    assert_eq!(
        preview.byte_range().start,
        built.blob_offset(blobs.ifd2_jpeg.unwrap())
    );
}

#[test]
fn reading_the_largest_preview_returns_exactly_the_stubs_bytes() {
    for order in ORDERS {
        let (built, _) = arw4_file(order, 1);
        let file = CameraFile::from_reader(Cursor::new(built.bytes)).unwrap();
        let largest = file.largest_preview().unwrap();
        let bytes = file.read_preview(&largest).unwrap();
        assert_eq!(bytes, stub(ARW4_FULL_SIZE_JPEG), "{order:?}");
    }
}

/// The 16-bit number at `at` of `bytes`, in byte order `order`.
fn u16_at(bytes: &[u8], at: usize, order: Order) -> u16 {
    let pair = [bytes[at], bytes[at + 1]];
    match order {
        Order::Little => u16::from_le_bytes(pair),
        Order::Big => u16::from_be_bytes(pair),
    }
}

/// The 32-bit number at `at` of `bytes`, in byte order `order`.
fn u32_at(bytes: &[u8], at: usize, order: Order) -> u32 {
    let quad = [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
    match order {
        Order::Little => u32::from_le_bytes(quad),
        Order::Big => u32::from_be_bytes(quad),
    }
}

/// Whether `typ` is one of the field types TIFF defines, 1 to 13.
fn is_tiff_type(typ: u16) -> bool {
    (1..=13).contains(&typ)
}

#[test]
fn the_a100s_subifd_pointer_leads_to_bytes_that_are_not_an_ifd() {
    // The fixture is what it claims: read as the walk reads it, the target
    // of IFD0's SubIFDs tag is an IFD of more entries than the default cap
    // allows, whose table lies inside the file and whose every entry has a
    // field type no TIFF defines.
    for order in ORDERS {
        let (built, _) = a100_file(order);
        let bytes = &built.bytes;
        let ifd0 = usize::try_from(u32_at(bytes, 4, order)).unwrap();
        let entries = usize::from(u16_at(bytes, ifd0, order));
        let pointer = (0..entries)
            .map(|i| ifd0 + 2 + 12 * i)
            .find(|&entry| u16_at(bytes, entry, order) == SUB_IFDS)
            .map(|entry| u32_at(bytes, entry + 8, order))
            .expect("IFD0 has a SubIFDs tag");
        let at = usize::try_from(pointer).unwrap();

        let count = u16_at(bytes, at, order);
        assert_eq!(count, A100_RAW_AS_COUNT, "{order:?}");
        assert!(count > DEFAULT_MAX_IFD_ENTRIES, "{order:?}");
        let table_end = at + 2 + 12 * usize::from(count) + 4;
        assert!(table_end <= bytes.len(), "{order:?}");
        for i in 0..usize::from(count) {
            let typ = u16_at(bytes, at + 2 + 12 * i + 2, order);
            assert!(!is_tiff_type(typ), "{order:?}: entry {i} has type {typ}");
        }

        // And the walk leaves it out: the file opens, with its two JPEGs,
        // and the raw view lists the link, refused for its count.
        let file = CameraFile::from_bytes(bytes).unwrap();
        assert_eq!(file.format(), Format::Arw, "{order:?}");
        assert_eq!(file.previews().len(), 2, "{order:?}");
        let skipped = file.entries().skipped_directories();
        let first = skipped.first().expect("a directory left out");
        assert_eq!(first.parent(), Directory::Ifd(0), "{order:?}");
        assert_eq!(first.tag(), Some(SUB_IFDS), "{order:?}");
        assert_eq!(first.offset(), Some(u64::from(pointer)), "{order:?}");
        assert_eq!(first.kind(), ErrorKind::LimitExceeded, "{order:?}");
    }
}

#[test]
fn every_sony_sample_opens_with_the_previews_the_notes_predict() {
    check_every(
        SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Arw, Folder::Samples),
    );
}

#[test]
fn the_arq_sample_opens_with_the_two_previews_of_its_pixel_shift_frame() {
    check_every(
        LARGE_SAMPLES,
        |sample| sample.file,
        |sample| check(sample, Format::Arw, Folder::Samples),
    );
}

#[test]
fn the_older_bodies_placeholder_is_recorded_and_gives_no_description() {
    // The public samples among the 23 public ARW files the ARW notes
    // (section 9.8) list as writing it.
    let names = [
        "sony-dslr-a100.arw",
        "sony-dslr-a200.arw",
        "sony-dslr-a700.arw",
        "sony-dslr-a900.arw",
        "sony-nex-5.arw",
        "sony-slt-a55.arw",
    ];
    check_every(
        &names,
        |name| name,
        |name| check_placeholder_description(name, Format::Arw),
    );
}

#[test]
fn every_sony_sample_gives_its_metadata() {
    check_every(
        METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Arw, Folder::Samples),
    );
}

#[test]
fn the_arq_sample_gives_the_metadata_of_its_pixel_shift_frame() {
    check_every(
        LARGE_METADATA,
        |expected| expected.file,
        |expected| check_metadata(expected, Format::Arw, Folder::Samples),
    );
}

#[test]
fn the_hasselblad_lunar_sample_opens_as_a_sony_file() {
    // The Lunar is a Sony NEX-7 sold under Hasselblad's name. Its Make is
    // not Sony's, so it is the one sample the reader claims by its other
    // rule: a Hasselblad Make with Sony's private pointer in the four-byte
    // shape Sony writes it, in a file that is not a DNG, which every reader
    // refuses first. The loop above covers it too; this test names that
    // rule.
    let lunar = SAMPLES
        .iter()
        .find(|sample| sample.file == "hasselblad-lunar.arw")
        .unwrap();
    check(lunar, Format::Arw, Folder::Samples);
}

#[test]
fn the_sample_list_and_every_table_name_the_same_sony_files() {
    // The list is compiled in, so this runs without any download.
    let previews: Vec<(&str, &str)> = SAMPLES
        .iter()
        .map(|sample| (sample.file, "normal"))
        .chain(LARGE_SAMPLES.iter().map(|sample| (sample.file, "large")))
        .collect();
    let metadata: Vec<(&str, &str)> = METADATA
        .iter()
        .map(|expected| (expected.file, "normal"))
        .chain(
            LARGE_METADATA
                .iter()
                .map(|expected| (expected.file, "large")),
        )
        .collect();
    // One table of entries, and one of raw data, for both tiers, each file
    // under its own.
    let large = |file| LARGE_SAMPLES.iter().any(|sample| sample.file == file);
    let tiered = |file| (file, if large(file) { "large" } else { "normal" });
    let entries = ENTRIES
        .iter()
        .map(|expected| tiered(expected.file))
        .collect();
    let raw = RAW.iter().map(|expected| tiered(expected.file)).collect();
    check_tables(
        "arw",
        &[
            ("previews", previews),
            ("metadata", metadata),
            ("entries", entries),
            ("raw data", raw),
        ],
    );
}

#[test]
fn every_sony_samples_raw_data_reads_or_is_refused() {
    check_every(RAW, |expected| expected.file, check_raw);
}

#[test]
fn a_file_with_every_level_is_balanced_as_it_is_read() {
    let Some(mosaic) = mosaic("sony-ilce-9-uncompressed.arw") else {
        return;
    };
    let white = mosaic.white_balance_gains().unwrap();
    let balanced = mosaic.balanced(&white, &Limits::default()).unwrap();
    assert_eq!(balanced.size(), mosaic.size());
    assert_eq!(balanced.default_crop(), mosaic.default_crop());
    // Worked out apart from raw-files, from the samples that LibRaw 0.22.3's
    // `unprocessed_raw` writes for the file.
    let hash = hash_balanced(balanced.samples());
    assert_eq!(hash, 0xe351_83ff_004f_e98e, "{hash:#018x}");
}

#[test]
fn a_samples_plain_levels_are_the_ones_read_from_the_encrypted_directory() {
    // Files from version 2.3.3 of Sony's format on hold both, the plain
    // copies in the directory of the raw data.
    let levels = |file: &CameraFile<_>, tag| {
        let entry = file.entries().entry(Directory::SubIfd(0), tag)?;
        Some(match file.read_value(&entry).unwrap() {
            Value::Short(levels) => levels.iter().map(|&n| f32::from(n)).collect(),
            Value::SShort(levels) => levels.iter().map(|&n| f32::from(n)).collect::<Vec<_>>(),
            other => panic!("{tag:#06X}: {other:?}"),
        })
    };
    check_every(
        RAW,
        |expected| expected.file,
        |expected| {
            let (Raw::Mosaic(_), Some(path)) = (&expected.raw, path(expected.file)) else {
                return;
            };
            let file = CameraFile::open(path).unwrap();
            let (black, balance) = (levels(&file, 0x7310), levels(&file, 0x7313));
            let Ok(Some(RawImage::Mosaic(mosaic))) = file.read_raw_image() else {
                panic!("no mosaic");
            };
            assert_eq!(black.is_some(), balance.is_some());
            // The files with the plain copies are those with a white level.
            assert_eq!(black.is_some(), mosaic.recorded_white_level().is_some());
            let (Some(black), Some(balance)) = (black, balance) else {
                return;
            };
            let recorded = mosaic.recorded_black_levels().unwrap();
            assert_eq!(recorded.levels(), black);
            let gains = mosaic.white_balance_gains().unwrap();
            assert_eq!(gains.gain(CfaColor::Red), Some(balance[0] / balance[1]));
            assert_eq!(gains.gain(CfaColor::Blue), Some(balance[3] / balance[1]));
        },
    );
}

#[test]
fn every_samples_entries_are_its_directories_with_their_counts() {
    check_every(ENTRIES, |expected| expected.file, check_entries);
}

#[test]
fn an_enciphered_record_is_given_byte_for_byte() {
    // Tag 0x9050, which Sony enciphers whole by its substitution cipher.
    if let Some(bytes) = check_enciphered("sony-ilce-7m4-lossless-l.arw", 0x9050) {
        assert!(!bytes.is_empty());
    }
}
