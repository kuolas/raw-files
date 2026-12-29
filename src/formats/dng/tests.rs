// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::containers::tiff::tags::{
    BITS_PER_SAMPLE, BODY_SERIAL_NUMBER, COLOR_SPACE, COMPRESSION, DATE_TIME_ORIGINAL,
    DNG_BACKWARD_VERSION, DNG_VERSION, EXPOSURE_TIME, IMAGE_LENGTH, IMAGE_WIDTH, LENS_MODEL, MAKE,
    NEW_SUBFILE_TYPE, PHOTOGRAPHIC_SENSITIVITY, PHOTOMETRIC_INTERPRETATION, SAMPLES_PER_PIXEL,
    STRIP_BYTE_COUNTS, STRIP_OFFSETS, TILE_BYTE_COUNTS, TILE_OFFSETS, USER_COMMENT,
};
use crate::containers::tiff::{Block, walk};
use crate::datetime::DateTime;
use crate::entries::Directory;
use crate::error::ErrorKind;
use crate::formats::testing::{Src, file};
use crate::geometry::Size;
use crate::jpeg_stub::{FRAME_HEADER_AT, jpeg_stub};
use crate::metadata::Metadata;
use crate::metadata::camera_settings::CameraSettings;
use crate::metadata::camera_settings::image_quality::ColorSpace;
use crate::preview::PreviewFormat;
use crate::raw_frame::RawFrame;
use crate::testing::{FAR, FailsFar, size};
use crate::tiff_builder::{ASCII, IfdId, LONG, Order, RawValue, TiffBuilder};
use std::io::Cursor;

/// The PhotometricInterpretation of a mask for a part of the picture.
const MASK: u16 = 52527;
/// The same of a depth map.
const DEPTH: u16 = 51177;
const MOSAIC: u16 = 32803;
const LINEAR: u16 = 34892;

/// The role of the directory that `build` describes.
fn role_of(build: impl FnOnce(&mut TiffBuilder, IfdId)) -> Option<Role> {
    let (_, tree) = file(build);
    role(tree.ifd0())
}

/// The role of a directory with the two tags of a role, each in the form the
/// files write.
fn role_by(subfile: u32, photometric: u16) -> Option<Role> {
    role_of(|builder, ifd| {
        builder.long(ifd, NEW_SUBFILE_TYPE, &[subfile]).short(
            ifd,
            PHOTOMETRIC_INTERPRETATION,
            &[photometric],
        );
    })
}

#[test]
fn a_directorys_role_is_what_its_two_tags_say() {
    for (subfile, photometric, expected) in [
        (0, MOSAIC, Some(Role::Raw)),
        (0, LINEAR, Some(Role::Raw)),
        (1, 1, Some(Role::Preview)),
        (1, 2, Some(Role::Preview)),
        (1, 6, Some(Role::Preview)),
        // A smaller copy of the raw data, in the camera's colors.
        (1, LINEAR, None),
        (1, MOSAIC, None),
        // An enhanced image.
        (16, LINEAR, None),
        // Another rendering, to show only on request.
        (0x1_0001, 6, None),
        // Masks and depth maps, 5 and 9 of which have bit 0 set as a
        // preview has.
        (4, 4, None),
        (5, 4, None),
        (8, DEPTH, None),
        (9, DEPTH, None),
        (5, 1, None),
        (9, 1, None),
        (0x1_0004, MASK, None),
        // A rendered picture at the full size is not raw data.
        (0, 2, None),
    ] {
        assert_eq!(
            role_by(subfile, photometric),
            expected,
            "NewSubfileType {subfile}, PhotometricInterpretation {photometric}"
        );
    }
}

#[test]
fn a_missing_new_subfile_type_is_the_full_size() {
    let with = |photometric| {
        role_of(|builder, ifd| {
            builder.short(ifd, PHOTOMETRIC_INTERPRETATION, &[photometric]);
        })
    };
    assert_eq!(with(MOSAIC), Some(Role::Raw));
    assert_eq!(with(6), None);
}

#[test]
fn a_new_subfile_type_of_one_slong_is_read_and_of_another_shape_gives_no_role() {
    let with = |write: fn(&mut TiffBuilder, IfdId)| {
        role_of(|builder, ifd| {
            builder.short(ifd, PHOTOMETRIC_INTERPRETATION, &[MOSAIC]);
            write(builder, ifd);
        })
    };
    // As HDRMerge writes it.
    let slong = with(|builder, ifd| {
        builder.slong(ifd, NEW_SUBFILE_TYPE, &[0]);
    });
    assert_eq!(slong, Some(Role::Raw));
    let refused: [fn(&mut TiffBuilder, IfdId); 4] = [
        |builder, ifd| {
            builder.slong(ifd, NEW_SUBFILE_TYPE, &[-1]);
        },
        |builder, ifd| {
            builder.slong(ifd, NEW_SUBFILE_TYPE, &[0, 0]);
        },
        |builder, ifd| {
            builder.short(ifd, NEW_SUBFILE_TYPE, &[0, 0]);
        },
        |builder, ifd| {
            builder.byte(ifd, NEW_SUBFILE_TYPE, &[0]);
        },
    ];
    for (index, write) in refused.into_iter().enumerate() {
        assert_eq!(with(write), None, "shape {index}");
    }
}

/// The version of the specification that the raw data of a DNG takes, with
/// DNGVersion and DNGBackwardVersion as given, when it is too new.
fn newer(version: &[u8], backward: Option<&[u8]>) -> Option<[u8; 4]> {
    let (_, tree) = file(|builder, ifd| {
        builder.byte(ifd, DNG_VERSION, version);
        if let Some(backward) = backward {
            builder.byte(ifd, DNG_BACKWARD_VERSION, backward);
        }
    });
    newer_version(tree.ifd0())
}

#[test]
fn only_a_backward_version_above_the_one_followed_is_too_new() {
    let now = &[1, 7, 1, 0][..];
    for (version, backward, expected) in [
        (now, Some(&[1, 4, 0, 0][..]), None),
        (now, Some(now), None),
        (now, Some(&[1, 7, 1, 1]), Some([1, 7, 1, 1])),
        (now, Some(&[1, 8, 0, 0]), Some([1, 8, 0, 0])),
        // A newer file that an older reader may read.
        (&[2, 0, 0, 0], Some(&[1, 4, 0, 0]), None),
        // Without the tag, DNGVersion with its last two numbers zero.
        (&[1, 7, 9, 9], None, None),
        (&[1, 8, 3, 1], None, Some([1, 8, 0, 0])),
        // Five values in each, as file 3214 has them, say nothing, and a
        // DNGBackwardVersion that says nothing is a missing one.
        (&[9, 9, 0, 0, 0], Some(&[9, 9, 0, 0, 0]), None),
        (&[1, 8, 0, 0], Some(&[1, 4, 0, 0, 0]), Some([1, 8, 0, 0])),
    ] {
        assert_eq!(
            newer(version, backward),
            expected,
            "{version:?}, {backward:?}"
        );
    }
}

/// Gives `ifd` what describes an image of `size`, of NewSubfileType `subfile`
/// and PhotometricInterpretation `photometric`.
fn image(builder: &mut TiffBuilder, ifd: IfdId, subfile: u32, photometric: u16, size: Size) {
    builder
        .long(ifd, NEW_SUBFILE_TYPE, &[subfile])
        .long(ifd, IMAGE_WIDTH, &[size.width])
        .long(ifd, IMAGE_LENGTH, &[size.height])
        .short(ifd, PHOTOMETRIC_INTERPRETATION, &[photometric])
        .short(ifd, COMPRESSION, &[1]);
}

/// What the reader gives of the DNG in `file`.
fn parsed((mut src, tree): (Src, Tree)) -> (Src, Parsed) {
    assert!(claims(&mut src, &tree).unwrap());
    let parsed = parse(&mut src, &tree, &Limits::default()).unwrap();
    (src, parsed)
}

#[test]
fn the_first_directory_of_raw_data_gives_the_raw_size_whatever_the_others_sizes() {
    let (_, parsed) = parsed(file(|builder, ifd0| {
        let (enhanced, first, second) = (builder.ifd(), builder.ifd(), builder.ifd());
        builder
            .byte(ifd0, DNG_VERSION, &[1, 4, 0, 0])
            .subifds(ifd0, &[enhanced, first, second]);
        image(builder, enhanced, 16, LINEAR, size(400, 300));
        image(builder, first, 0, MOSAIC, size(40, 30));
        image(builder, second, 0, MOSAIC, size(80, 60));
    }));
    assert_eq!(parsed.metadata.raw_size, Some(size(40, 30)));
    assert_eq!(parsed.metadata.image_size, Some(size(40, 30)));
}

#[test]
fn every_directory_of_raw_data_with_a_size_is_a_raw_frame_in_the_walks_order() {
    let (_, parsed) = parsed(file(|builder, ifd0| {
        // A chain of directories with SubIFDs, as a pixel shift file has it.
        // The walk gives a directory's SubIFDs before the next of the chain.
        let second = builder.ifd();
        let [first_raw, enhanced, damaged, second_raw] = [0; 4].map(|_| builder.ifd());
        builder
            .byte(ifd0, DNG_VERSION, &[1, 4, 0, 0])
            .next(ifd0, Some(second))
            .subifds(ifd0, &[first_raw, enhanced])
            .subifds(second, &[damaged, second_raw]);
        image(builder, second, 0, LINEAR, size(20, 10));
        image(builder, first_raw, 0, MOSAIC, size(40, 30));
        image(builder, enhanced, 16, LINEAR, size(40, 30));
        image(builder, damaged, 0, MOSAIC, size(40, 0));
        image(builder, second_raw, 0, MOSAIC, size(40, 30));
    }));
    let raw = parsed.raw.unwrap();
    let given: Vec<_> = raw
        .frames()
        .iter()
        .map(|frame| (frame.directory().unwrap(), frame.size()))
        .collect();
    assert_eq!(
        given,
        [
            (Directory::SubIfd(0), size(40, 30)),
            (Directory::Ifd(1), size(20, 10)),
            (Directory::SubIfd(3), size(40, 30)),
        ]
    );
    // In the order of the entries' directories, and by their names.
    let directories = parsed.entries.directories();
    let places = given
        .iter()
        .map(|(directory, _)| directories.iter().position(|listed| listed == directory));
    assert!(places.clone().all(|place| place.is_some()));
    assert!(places.is_sorted());
}

#[test]
fn a_directory_of_raw_data_without_a_size_is_passed_over_for_the_next() {
    // As the largest raw directory's is found in the other raw formats: a
    // damaged one does not hide the sound ones of a file with several.
    let (_, parsed) = parsed(file(|builder, ifd0| {
        let (damaged, sound) = (builder.ifd(), builder.ifd());
        builder
            .byte(ifd0, DNG_VERSION, &[1, 4, 0, 0])
            .subifds(ifd0, &[damaged, sound]);
        image(builder, damaged, 0, MOSAIC, size(0, 30));
        image(builder, sound, 0, MOSAIC, size(80, 60));
    }));
    assert_eq!(parsed.metadata.raw_size, Some(size(80, 60)));
}

#[test]
fn raw_data_that_takes_a_newer_reader_is_refused_by_its_version_with_or_without_a_directory() {
    for with_directory in [true, false] {
        let (mut src, parsed) = parsed(file(|builder, ifd0| {
            builder
                .ascii(ifd0, MAKE, "Canon")
                .byte(ifd0, DNG_VERSION, &[1, 9, 0, 0])
                .byte(ifd0, DNG_BACKWARD_VERSION, &[1, 8, 0, 0]);
            if with_directory {
                image(builder, ifd0, 0, MOSAIC, size(40, 30));
            }
        }));
        assert_eq!(
            parsed.metadata.camera.recorded_make.as_deref(),
            Some("Canon")
        );
        let raw = parsed.raw.unwrap();
        let limits = Limits::default();
        let mut errors = vec![raw.read(&mut src, &limits).unwrap_err()];
        // Its raw frame is listed all the same, as its size is given.
        assert_eq!(raw.frames().len(), usize::from(with_directory));
        for frame in raw.frames() {
            errors.push(raw.read_frame(&mut src, frame, &limits).unwrap_err());
        }
        for error in errors {
            assert_eq!(error.kind(), ErrorKind::Unsupported);
            assert_eq!(
                error.to_string(),
                "the raw data takes a reader of DNG 1.8.0.0, and this version reads up to \
                 DNG 1.7.1.0"
            );
        }
        // Another file's frame is that, whatever version this file takes.
        let foreign = RawFrame::new(size(1, 1), Some(Directory::Ifd(0)));
        let error = raw.read_frame(&mut src, &foreign, &limits).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Malformed);
    }
}

#[test]
fn a_dng_with_no_directory_of_raw_data_opens_and_its_raw_data_is_malformed() {
    let (mut src, parsed) = parsed(file(|builder, ifd0| {
        builder.byte(ifd0, DNG_VERSION, &[1, 4, 0, 0]);
    }));
    assert_eq!(parsed.metadata.raw_size, None);
    let raw = parsed.raw.unwrap();
    let error = raw.read(&mut src, &Limits::default()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Malformed);
}

/// The metadata of a DNG whose IFD0 holds what `in_ifd0` adds, with an Exif
/// IFD that holds what `in_exif` adds, when there is one.
fn exif_metadata(
    in_ifd0: impl FnOnce(&mut TiffBuilder, IfdId),
    in_exif: Option<fn(&mut TiffBuilder, IfdId)>,
) -> Metadata {
    let (_, parsed) = parsed(file(|builder, ifd0| {
        builder.byte(ifd0, DNG_VERSION, &[1, 4, 0, 0]);
        in_ifd0(builder, ifd0);
        if let Some(in_exif) = in_exif {
            let exif = builder.ifd();
            builder.exif(ifd0, exif);
            in_exif(builder, exif);
        }
    }));
    parsed.metadata
}

/// One tag of each reader of Exif's tags: an exposure, a lens, a time, a
/// setting, a serial number and a text.
fn exif_tags(builder: &mut TiffBuilder, ifd: IfdId) {
    builder
        .rational(ifd, EXPOSURE_TIME, &[(1, 250)])
        .ascii(ifd, LENS_MODEL, "50mm")
        .ascii(ifd, DATE_TIME_ORIGINAL, "2017:03:16 15:24:07")
        .short(ifd, COLOR_SPACE, &[1])
        .ascii(ifd, BODY_SERIAL_NUMBER, "12")
        .undefined(ifd, USER_COMMENT, b"ASCII\0\0\0Dawn");
}

#[test]
fn exifs_tags_are_read_from_ifd0_with_or_without_an_exif_ifd() {
    for in_exif in [
        None,
        // An Exif IFD that holds another tag alone.
        Some(
            (|builder, exif| {
                builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[200]);
            }) as fn(&mut TiffBuilder, IfdId),
        ),
    ] {
        let metadata = exif_metadata(exif_tags, in_exif);
        assert_eq!(
            metadata.exposure.exposure_time.map(|time| time.to_string()),
            Some("1/250".to_owned())
        );
        assert_eq!(metadata.exposure.iso, in_exif.map(|_| 200));
        assert_eq!(metadata.lens.recorded_model.as_deref(), Some("50mm"));
        assert_eq!(
            metadata.capture_time,
            DateTime::from_exif(b"2017:03:16 15:24:07", None, None)
        );
        assert_eq!(metadata.camera_settings.color_space, Some(ColorSpace::Srgb));
        assert_eq!(metadata.camera.serial_number.as_deref(), Some("12"));
        assert_eq!(metadata.authorship.comment(), Some("Dawn"));
    }
}

#[test]
fn the_exif_ifds_own_tag_stands_before_ifd0s() {
    let iso = |in_exif| {
        exif_metadata(
            |builder, ifd0| {
                builder.short(ifd0, PHOTOGRAPHIC_SENSITIVITY, &[100]);
            },
            Some(in_exif),
        )
        .exposure
        .iso
    };
    let recorded = iso(|builder, exif| {
        builder.short(exif, PHOTOGRAPHIC_SENSITIVITY, &[200]);
    });
    assert_eq!(recorded, Some(200));
    // Even where it cannot be used.
    let another_type = iso(|builder, exif| {
        builder.ascii(exif, PHOTOGRAPHIC_SENSITIVITY, "200");
    });
    assert_eq!(another_type, None);
    // One whose value lies past the end of the file is no entry.
    let damaged = iso(|builder, exif| {
        builder.raw(
            exif,
            PHOTOGRAPHIC_SENSITIVITY,
            LONG,
            2,
            RawValue::Offset(u32::MAX),
        );
    });
    assert_eq!(damaged, Some(100));
}

/// The settings of a DNG whose IFD0 describes raw data and holds what `storage`
/// adds of how it is stored.
fn raw_settings(storage: impl FnOnce(&mut TiffBuilder, IfdId)) -> CameraSettings {
    let (_, parsed) = parsed(file(|builder, ifd0| {
        builder
            .byte(ifd0, DNG_VERSION, &[1, 4, 0, 0])
            .long(ifd0, NEW_SUBFILE_TYPE, &[0])
            .long(ifd0, IMAGE_WIDTH, &[40])
            .long(ifd0, IMAGE_LENGTH, &[30])
            .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[LINEAR]);
        storage(builder, ifd0);
    }));
    parsed.metadata.camera_settings
}

#[test]
fn the_raw_bit_depth_is_the_one_all_samples_of_a_pixel_have() {
    let depth = |bits: &[u16]| {
        raw_settings(|builder, ifd0| {
            builder.short(ifd0, BITS_PER_SAMPLE, bits);
        })
        .raw_bit_depth
    };
    assert_eq!(depth(&[14]), Some(14));
    assert_eq!(depth(&[16, 16]), Some(16));
    assert_eq!(depth(&[12, 12, 12]), Some(12));
    // One differs, whichever it is.
    assert_eq!(depth(&[12, 12, 14]), None);
    assert_eq!(depth(&[14, 12, 12]), None);
    assert_eq!(depth(&[0]), None);
    assert_eq!(depth(&[0, 0, 0]), None);
    // Of another type, and missing.
    let long = raw_settings(|builder, ifd0| {
        builder.long(ifd0, BITS_PER_SAMPLE, &[14]);
    });
    assert_eq!(long.raw_bit_depth, None);
    assert_eq!(raw_settings(|_, _| {}).raw_bit_depth, None);
}

#[test]
fn a_compression_of_one_meaning_gives_it() {
    let compression = |code| {
        raw_settings(|builder, ifd0| {
            builder.short(ifd0, COMPRESSION, &[code]);
        })
        .raw_compression
    };
    assert_eq!(compression(1), Some(RawCompression::Uncompressed));
    assert_eq!(compression(8), Some(RawCompression::Lossless));
    assert_eq!(compression(34892), Some(RawCompression::Lossy));
    // VC-5, JPEG XL, and Nikon's and Sony's own codes.
    for code in [9, 52546, 34713, 32767] {
        assert_eq!(compression(code), None, "{code}");
    }
    assert_eq!(raw_settings(|_, _| {}).raw_compression, None);
}

/// The compression of raw data whose Compression is 7, stored in two pieces,
/// `first` and then a stream with loss, with the lists in the tags
/// `offsets` and `lengths`.
fn jpeg_compression(first: &[u8], [offsets, lengths]: [u16; 2]) -> Option<RawCompression> {
    let second = jpeg_stub(40, 30, 0xC2);
    let length = |piece: &[u8]| u32::try_from(piece.len()).unwrap();
    raw_settings(|builder, ifd0| {
        builder.blob_at(4096, first);
        builder.blob_at(8192, &second);
        builder
            .short(ifd0, COMPRESSION, &[7])
            .long(ifd0, offsets, &[4096, 8192])
            .long(ifd0, lengths, &[length(first), length(&second)]);
    })
    .raw_compression
}

#[test]
fn the_first_streams_frame_header_tells_lossless_jpeg_from_lossy() {
    for lists in [
        [STRIP_OFFSETS, STRIP_BYTE_COUNTS],
        [TILE_OFFSETS, TILE_BYTE_COUNTS],
    ] {
        for (marker, expected) in [
            (0xC3, RawCompression::Lossless),
            // The baseline process, and the 12-bit one of the Blackmagic
            // files.
            (0xC0, RawCompression::Lossy),
            (0xC1, RawCompression::Lossy),
        ] {
            assert_eq!(
                jpeg_compression(&jpeg_stub(40, 30, marker), lists),
                Some(expected),
                "{marker:#X} in {lists:?}"
            );
        }
        // No JPEG, and a stream cut off before its frame header.
        assert_eq!(jpeg_compression(&[0x55; 64], lists), None);
        let cut = &jpeg_stub(40, 30, 0xC3)[..FRAME_HEADER_AT];
        assert_eq!(jpeg_compression(cut, lists), None);
    }
}

#[test]
fn jpeg_raw_data_that_cannot_be_reached_has_no_compression() {
    // No lists, one without the other, and a strip past the end of the file.
    let without = |tags: &[(u16, u32)]| {
        raw_settings(|builder, ifd0| {
            builder.short(ifd0, COMPRESSION, &[7]);
            for &(tag, number) in tags {
                builder.long(ifd0, tag, &[number]);
            }
        })
        .raw_compression
    };
    assert_eq!(without(&[]), None);
    assert_eq!(without(&[(STRIP_OFFSETS, 8)]), None);
    assert_eq!(without(&[(STRIP_BYTE_COUNTS, 8)]), None);
    assert_eq!(
        without(&[(STRIP_OFFSETS, u32::MAX), (STRIP_BYTE_COUNTS, u32::MAX)]),
        None
    );
}

/// The sizes of the previews of a DNG whose IFD0 describes 4 by 2 pixels in
/// RGB, uncompressed, with `bits` as its BitsPerSample, stored in `length`
/// bytes.
fn pixels(bits: &[u16], length: usize) -> Vec<(PreviewFormat, Size)> {
    let (_, parsed) = parsed(file(|builder, ifd0| {
        image(builder, ifd0, 1, 2, size(4, 2));
        let strip = builder.blob(&vec![0x40; length]);
        builder
            .byte(ifd0, DNG_VERSION, &[1, 4, 0, 0])
            .short(ifd0, BITS_PER_SAMPLE, bits)
            .short(ifd0, SAMPLES_PER_PIXEL, &[3])
            .long_blob(ifd0, STRIP_OFFSETS, strip)
            .long_blob_len(ifd0, STRIP_BYTE_COUNTS, strip);
    }));
    parsed
        .previews
        .iter()
        .map(|preview| (preview.format(), preview.size()))
        .collect()
}

#[test]
fn the_length_of_the_pixels_stands_for_a_wrong_bits_per_sample() {
    let preview = [(PreviewFormat::Rgb8, size(4, 2))];
    // The right one, and the two wrong ones of the files.
    for bits in [[8, 8, 8], [8, 0, 8], [17249, 28271, 28192]] {
        assert_eq!(pixels(&bits, 24), preview, "{bits:?}");
        // Of another length, they are not 3 bytes a pixel.
        assert_eq!(pixels(&bits, 23), [], "{bits:?}");
        assert_eq!(pixels(&bits, 48), [], "{bits:?}");
    }
    // Another depth, stated as the specification has it, rules them out.
    for depth in [9, 16, 32] {
        assert_eq!(pixels(&[depth; 3], 24), [], "{depth}");
    }
    // So does another count of values.
    assert_eq!(pixels(&[8], 24), []);
    assert_eq!(pixels(&[8; 4], 24), []);
}

#[test]
fn a_failure_of_the_reader_is_its_error() {
    // The Make lies past the block the walk read.
    let far = u32::try_from(FAR).unwrap();
    let mut builder = TiffBuilder::new(Order::Little);
    let ifd0 = builder.ifd();
    builder.pad_to(FAR + 8);
    builder
        .byte(ifd0, DNG_VERSION, &[1, 4, 0, 0])
        .raw(ifd0, MAKE, ASCII, 8, RawValue::Offset(far));
    let mut src = Source::new(FailsFar(Cursor::new(builder.build().bytes))).unwrap();
    let block = Block::file(src.len());
    let tree = walk(&mut src, &block, &Limits::default()).unwrap();
    let error = parse(&mut src, &tree, &Limits::default()).err().unwrap();
    assert_eq!(error.kind(), ErrorKind::Io);
}
