// SPDX-License-Identifier: GPL-3.0-or-later

use super::testing::{self, Src};
use super::*;
use crate::containers::tiff::tags::{
    BITS_PER_SAMPLE, COMPRESSION, IMAGE_LENGTH, IMAGE_WIDTH, NEW_SUBFILE_TYPE,
    PHOTOMETRIC_INTERPRETATION, PIXEL_X_DIMENSION, PIXEL_Y_DIMENSION, SAMPLES_PER_PIXEL,
    STRIP_OFFSETS, TILE_WIDTH,
};
use crate::containers::tiff::tags::{DNG_PRIVATE_DATA, MAKER_NOTE, MODEL, ORIENTATION};
use crate::containers::tiff::tags::{JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH};
use crate::containers::tiff::{Block, walk, walk_file};
use crate::error::{Error, ErrorKind};
use crate::formats::makernote::sony;
use crate::geometry::{Point, Size};
use crate::io::BLOCK_SIZE;
use crate::jpeg_builder::JpegBuilder;
use crate::jpeg_stub::jpeg_stub;
use crate::metadata::focus::FocusLayout;
use crate::orientation::Orientation;
use crate::preview::PreviewFormat;
use crate::testing::{FAR, FailsFar};
use crate::tiff_builder::{ASCII, IfdId, ORDERS, Order, RawValue, SHORT, TiffBuilder};
use crate::tiff_picture::{self, Sample};
use std::cell::RefCell;
use std::io::{Cursor, SeekFrom};
use std::rc::Rc;

/// A one-IFD TIFF file whose Make is `make`, read into a source and a
/// tree.
fn file(make: &str) -> (Src, Tree) {
    testing::file(|builder, ifd| {
        builder.ascii(ifd, MAKE, make);
    })
}

fn yes(_: &mut Src, _: &Tree) -> Result<bool> {
    Ok(true)
}

fn no(_: &mut Src, _: &Tree) -> Result<bool> {
    Ok(false)
}

fn fails(_: &mut Src, _: &Tree) -> Result<bool> {
    Err(Error::malformed("claims failed", 3))
}

/// Claims a file whose Make is "Nikon", reading the tag's value through
/// the source, as a real format does.
fn nikon(src: &mut Src, tree: &Tree) -> Result<bool> {
    Ok(tree.ifd0().ascii(src, MAKE)?.as_deref() == Some("Nikon"))
}

/// One preview, its offset `offset`, so that each spec's result can be
/// told apart.
fn one_preview(offset: u64) -> Parsed {
    Parsed {
        previews: vec![Preview::new(
            offset,
            1,
            Size {
                width: 1,
                height: 1,
            },
            PreviewFormat::Jpeg,
            Orientation::NoTransforms,
        )],
        metadata: Metadata::default(),
        entries: Entries::new(),
        cipher: Cipher::None,
        raw: None,
    }
}

fn parse_1(_: &mut Src, _: &Tree, _: &Limits) -> Result<Parsed> {
    Ok(one_preview(1))
}

fn parse_2(_: &mut Src, _: &Tree, _: &Limits) -> Result<Parsed> {
    Ok(one_preview(2))
}

fn parse_fails(_: &mut Src, _: &Tree, _: &Limits) -> Result<Parsed> {
    Err(Error::unsupported("parse failed"))
}

fn spec(
    claims: fn(&mut Src, &Tree) -> Result<bool>,
    parse: fn(&mut Src, &Tree, &Limits) -> Result<Parsed>,
) -> FormatSpec<Cursor<Vec<u8>>, Tree> {
    FormatSpec {
        format: Format::Nef,
        claims,
        parse,
    }
}

/// The offset of the one preview the first claim found, naming the
/// spec that read the file; `None` when no spec claimed it.
fn detected(specs: &[FormatSpec<Cursor<Vec<u8>>, Tree>], make: &str) -> Result<Option<u64>> {
    let (mut src, tree) = file(make);
    let found = first_claim(specs, &mut src, &tree, &Limits::default())?;
    Ok(found.map(|(format, parsed)| {
        assert_eq!(format, Format::Nef);
        parsed.previews[0].byte_range().start
    }))
}

/// The formats of `specs`, in order.
fn formats<S>(specs: &[FormatSpec<Cursor<Vec<u8>>, S>]) -> Vec<Format> {
    specs.iter().map(|spec| spec.format).collect()
}

#[test]
fn every_format_is_in_one_containers_list_in_the_order_of_format_all() {
    let lists = [
        formats(&tiff_specs::<Cursor<Vec<u8>>>()),
        formats(&jpeg_specs()),
        formats(&box_specs()),
    ];
    for format in Format::all() {
        let holding = lists.iter().filter(|list| list.contains(format)).count();
        assert_eq!(holding, 1, "{format:?} is in {holding} lists");
    }
    // Each list holds a format once, in the order of `Format::all`.
    for list in &lists {
        let in_order: Vec<Format> = Format::all()
            .iter()
            .copied()
            .filter(|format| list.contains(format))
            .collect();
        assert_eq!(*list, in_order);
    }
}

/// The format detected in the one-IFD TIFF file whose Make is `make`.
fn detected_in_tiff(make: &str) -> Result<Format> {
    let (mut src, tree) = file(make);
    let structure = Structure::Tiff(tree);
    detect(&mut src, &structure, &Limits::default()).map(|(format, _)| format)
}

#[test]
fn each_vendors_tiff_file_is_detected_as_its_format() {
    assert_eq!(detected_in_tiff("SONY").unwrap(), Format::Arw);
    assert_eq!(detected_in_tiff("NIKON CORPORATION").unwrap(), Format::Nef);
}

#[test]
fn a_tiff_file_no_format_claims_is_of_unknown_format() {
    let err = detected_in_tiff("Canon").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
    assert_eq!(err.offset(), None, "{err:?}");
    assert_eq!(
        err.to_string(),
        "the file is a TIFF file, but not of a format this version recognizes"
    );
}

#[test]
fn a_tiff_file_of_the_64_bit_form_is_a_dng_or_of_unknown_format() {
    // The Exif standard's sample picture and each vendor's Make, which would be
    // claimed in the 32-bit form.
    for make in ["SONY", "NIKON CORPORATION", "Canon"] {
        for order in ORDERS {
            for version in [None, Some([1, 4, 0, 0])] {
                let mut builder = TiffBuilder::big(order);
                let ifd = builder.ifd();
                builder
                    .ascii(ifd, MAKE, make)
                    .long(ifd, IMAGE_WIDTH, &[1])
                    .long(ifd, IMAGE_LENGTH, &[1])
                    .short(ifd, BITS_PER_SAMPLE, &[8, 8, 8])
                    .short(ifd, PHOTOMETRIC_INTERPRETATION, &[2])
                    .short(ifd, SAMPLES_PER_PIXEL, &[3])
                    .long8(ifd, STRIP_OFFSETS, &[16]);
                if let Some(version) = version {
                    builder.byte(ifd, DNG_VERSION, &version);
                }
                let bytes = builder.build().bytes;
                let mut src = Source::new(Cursor::new(bytes)).unwrap();
                let tree = walk_file(&mut src, &Limits::default()).unwrap();
                let is_picture = is_picture(&mut src, &tree).unwrap();
                assert_eq!(is_picture, version.is_none(), "a picture but for its form");
                let found = detect(&mut src, &Structure::Tiff(tree), &Limits::default());
                if version.is_some() {
                    assert_eq!(found.unwrap().0, Format::Dng, "{make} {order:?}");
                    continue;
                }
                let Err(err) = found else {
                    panic!("no format has the form but DNG: {make} {order:?}");
                };
                assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
                assert!(err.to_string().contains("BigTIFF"), "{err}");
            }
        }
    }
}

#[test]
fn a_jpeg_file_no_format_claims_is_of_unknown_format() {
    let mut src = Source::new(Cursor::new(Vec::new())).unwrap();
    let structure = Structure::Jpeg(Segments::default());
    let Err(err) = detect(&mut src, &structure, &Limits::default()) else {
        panic!("a format claimed a JPEG file");
    };
    assert_eq!(err.kind(), ErrorKind::UnknownFormat, "{err:?}");
    assert_eq!(err.offset(), None, "{err:?}");
    assert_eq!(
        err.to_string(),
        "the file is a JPEG file, but holds no frame header that gives the picture's size \
             and is not lossless"
    );
}

#[test]
fn a_jpeg_file_that_holds_a_picture_is_detected_as_jpeg() {
    let bytes = JpegBuilder::new().build().bytes;
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let structure = Structure::read(&mut src, BRANDS, &Limits::default()).unwrap();
    let (format, _) = detect(&mut src, &structure, &Limits::default()).unwrap();
    assert_eq!(format, Format::Jpeg);
}

#[test]
fn the_first_spec_that_claims_the_file_reads_it() {
    let specs = [
        spec(no, parse_fails),
        spec(yes, parse_1),
        spec(yes, parse_2),
    ];
    assert_eq!(detected(&specs, "Nikon").unwrap(), Some(1));
}

#[test]
fn a_spec_after_the_claiming_one_is_not_consulted() {
    let specs = [spec(yes, parse_1), spec(fails, parse_2)];
    assert_eq!(detected(&specs, "Nikon").unwrap(), Some(1));
}

#[test]
fn no_claim_is_none() {
    let specs = [spec(no, parse_1), spec(no, parse_2)];
    assert_eq!(detected(&specs, "Nikon").unwrap(), None);
}

#[test]
fn a_claim_reads_tag_values_through_the_source() {
    let specs = [spec(nikon, parse_1), spec(yes, parse_2)];
    assert_eq!(detected(&specs, "Nikon").unwrap(), Some(1));
    assert_eq!(detected(&specs, "Canon").unwrap(), Some(2));
}

#[test]
fn an_error_from_a_claim_stops_detection() {
    let specs = [spec(fails, parse_1), spec(yes, parse_2)];
    let err = detected(&specs, "Nikon").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Malformed);
    assert_eq!(err.offset(), Some(3));
}

#[test]
fn an_error_from_the_claiming_parse_is_the_result() {
    let specs = [spec(yes, parse_fails), spec(yes, parse_2)];
    let err = detected(&specs, "Nikon").unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Unsupported);
}

#[test]
fn a_dng_is_claimed_by_the_dng_reader_alone_whatever_its_make() {
    let specs = tiff_specs::<Cursor<Vec<u8>>>();
    for make in ["SONY", "NIKON CORPORATION", "HASSELBLAD", "Canon"] {
        // As Adobe's converter writes it: the camera's Make, a DNG
        // version and a private data block far longer than Sony's
        // four-byte pointer.
        let (mut src, tree) = testing::file(|builder, ifd| {
            builder
                .ascii(ifd, MAKE, make)
                .byte(ifd, DNG_VERSION, &[1, 4, 0, 0])
                .byte(ifd, DNG_PRIVATE_DATA, &[0; 32]);
        });
        assert!(is_dng(&tree), "{make}");
        for spec in &specs {
            let claimed = (spec.claims)(&mut src, &tree).unwrap();
            assert_eq!(
                claimed,
                spec.format == Format::Dng,
                "{make}: {:?}",
                spec.format
            );
        }
        let (format, _) = detect(&mut src, &Structure::Tiff(tree), &Limits::default()).unwrap();
        assert_eq!(format, Format::Dng, "{make}");
    }
}

/// Whether [`is_picture`] takes the Exif standard's sample file for a
/// picture, once `change` has changed it.
fn picture_after(change: impl FnOnce(&mut Sample)) -> bool {
    let mut sample = tiff_picture::sample("DSCompany", "Example");
    change(&mut sample);
    let (mut src, tree) = testing::read(sample.bytes());
    is_picture(&mut src, &tree).unwrap()
}

/// A SubIFD of `parent` in `sample`'s file, the only one, which holds
/// what `build` gives it.
fn subifd(sample: &mut Sample, parent: IfdId, build: impl FnOnce(&mut TiffBuilder, IfdId)) {
    let sub = sample.builder.ifd();
    sample.builder.subifds(parent, &[sub]);
    build(&mut sample.builder, sub);
}

/// The PhotometricInterpretation of a color filter array, raw data.
const CFA: u16 = 32803;

#[test]
fn the_standards_sample_file_is_a_picture() {
    assert!(picture_after(|_| {}));
    // The same file in YCbCr: the test reads no other tag of a YCbCr
    // image than its PhotometricInterpretation.
    assert!(picture_after(|sample| {
        let ifd0 = sample.ifd0;
        sample
            .builder
            .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
            .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[6]);
    }));
    // With the NewSubfileType an editor writes, the full-resolution
    // image, which says raw data in a raw file.
    assert!(picture_after(|sample| {
        sample.builder.long(sample.ifd0, NEW_SUBFILE_TYPE, &[0]);
    }));
}

#[test]
fn a_picture_is_one_whatever_its_make() {
    for make in ["NIKON CORPORATION", "SONY", "HASSELBLAD", "Canon", ""] {
        let sample = tiff_picture::sample(make, "Example");
        let (mut src, tree) = testing::read(sample.bytes());
        assert!(is_picture(&mut src, &tree).unwrap(), "{make}");
    }
}

#[test]
fn a_dng_is_no_picture() {
    // Point 1. A DNG may keep an 8-bit RGB image in IFD0.
    assert!(!picture_after(|sample| {
        sample.builder.byte(sample.ifd0, DNG_VERSION, &[1, 4, 0, 0]);
    }));
}

#[test]
fn a_first_ifd_that_describes_no_picture_makes_no_picture() {
    // Point 2, one tag at a time; the finder's tests go through every
    // tag and shape.
    type Change = fn(&mut TiffBuilder, IfdId);
    let changes: [(&str, Change); 7] = [
        ("a reduced copy, as IFD0 of a NEF", |builder, ifd0| {
            builder.long(ifd0, NEW_SUBFILE_TYPE, &[1]);
        }),
        ("12-bit samples", |builder, ifd0| {
            samples(builder, ifd0, &[12, 12, 12]);
        }),
        ("samples of two widths", |builder, ifd0| {
            samples(builder, ifd0, &[16, 16, 8]);
        }),
        ("five samples more than its colors", |builder, ifd0| {
            samples(builder, ifd0, &[8; 8]);
        }),
        (
            "grayscale in tiles, as a Leaf MOS raw file",
            |builder, ifd0| {
                samples(builder, ifd0, &[16]);
                builder
                    .remove(ifd0, PHOTOMETRIC_INTERPRETATION)
                    .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[1])
                    .long(ifd0, TILE_WIDTH, &[256]);
            },
        ),
        ("a color filter array", |builder, ifd0| {
            builder.remove(ifd0, PHOTOMETRIC_INTERPRETATION).short(
                ifd0,
                PHOTOMETRIC_INTERPRETATION,
                &[CFA],
            );
        }),
        ("no width", |builder, ifd0| {
            builder.remove(ifd0, IMAGE_WIDTH);
        }),
    ];
    for (what, change) in changes {
        let picture = picture_after(|sample| change(&mut sample.builder, sample.ifd0));
        assert!(!picture, "{what}");
    }
}

/// Gives IFD0 `bits` as its BitsPerSample, and as many samples to a
/// pixel.
fn samples(builder: &mut TiffBuilder, ifd0: IfdId, bits: &[u16]) {
    let count = u16::try_from(bits.len()).unwrap();
    builder
        .remove(ifd0, BITS_PER_SAMPLE)
        .short(ifd0, BITS_PER_SAMPLE, bits)
        .remove(ifd0, SAMPLES_PER_PIXEL)
        .short(ifd0, SAMPLES_PER_PIXEL, &[count]);
}

#[test]
fn an_editors_export_is_a_picture() {
    // Point 2 as an editor exports a picture: 16-bit or 32-bit samples,
    // an alpha channel or more extra samples, compressed pixels,
    // grayscale, CMYK, tiles. The Make is Nikon's, so a file that were
    // no picture would be claimed as a NEF.
    type Change = fn(&mut TiffBuilder, IfdId);
    fn compressed(builder: &mut TiffBuilder, ifd0: IfdId, code: u16) {
        builder
            .remove(ifd0, COMPRESSION)
            .short(ifd0, COMPRESSION, &[code]);
    }
    fn photometric(builder: &mut TiffBuilder, ifd0: IfdId, code: u16) {
        builder.remove(ifd0, PHOTOMETRIC_INTERPRETATION).short(
            ifd0,
            PHOTOMETRIC_INTERPRETATION,
            &[code],
        );
    }
    let changes: [(&str, Change); 14] = [
        ("16-bit samples", |builder, ifd0| {
            samples(builder, ifd0, &[16, 16, 16]);
        }),
        ("32-bit samples", |builder, ifd0| {
            samples(builder, ifd0, &[32, 32, 32]);
        }),
        ("two extra samples", |builder, ifd0| {
            samples(builder, ifd0, &[8; 5]);
        }),
        ("8-bit grayscale", |builder, ifd0| {
            samples(builder, ifd0, &[8]);
            photometric(builder, ifd0, 1);
        }),
        ("16-bit grayscale, white as zero", |builder, ifd0| {
            samples(builder, ifd0, &[16]);
            photometric(builder, ifd0, 0);
        }),
        ("CMYK", |builder, ifd0| {
            samples(builder, ifd0, &[8; 4]);
            photometric(builder, ifd0, 5);
        }),
        ("RGB in tiles", |builder, ifd0| {
            builder.long(ifd0, TILE_WIDTH, &[256]);
        }),
        ("an alpha channel", |builder, ifd0| {
            samples(builder, ifd0, &[8; 4]);
        }),
        ("16-bit samples and an alpha channel", |builder, ifd0| {
            samples(builder, ifd0, &[16; 4]);
        }),
        ("LZW", |builder, ifd0| compressed(builder, ifd0, 5)),
        ("Deflate", |builder, ifd0| compressed(builder, ifd0, 8)),
        ("PackBits", |builder, ifd0| compressed(builder, ifd0, 32773)),
        ("JPEG", |builder, ifd0| compressed(builder, ifd0, 7)),
        ("no Compression", |builder, ifd0| {
            builder.remove(ifd0, COMPRESSION);
        }),
    ];
    for (what, change) in changes {
        let mut sample = tiff_picture::sample("NIKON CORPORATION", "NIKON D810");
        change(&mut sample.builder, sample.ifd0);
        let (mut src, tree) = testing::read(sample.bytes());
        assert!(is_picture(&mut src, &tree).unwrap(), "{what}");
    }
}

#[test]
fn linear_raw_beside_a_16_bit_picture_makes_no_picture() {
    // Raw data marked only as linear raw, of the picture's own width:
    // its PhotometricInterpretation says raw data, whatever its width.
    let picture = picture_after(|sample| {
        samples(&mut sample.builder, sample.ifd0, &[16, 16, 16]);
        subifd(sample, sample.ifd0, |builder, sub| {
            builder
                .short(sub, PHOTOMETRIC_INTERPRETATION, &[34892])
                .short(sub, SAMPLES_PER_PIXEL, &[3])
                .short(sub, BITS_PER_SAMPLE, &[16, 16, 16]);
        });
    });
    assert!(!picture);
}

#[test]
fn another_ifd_no_wider_than_the_picture_is_no_raw_data() {
    // Point 3 takes samples wider than the picture's own for raw data,
    // not samples wider than 8 bits: a 16-bit picture whose thumbnail
    // is 16-bit too is one. An 8-bit picture beside 16-bit samples, as
    // the Canon EOS-1D's, is none (below).
    for (thumbnail, picture) in [
        (&[16, 16, 16], true),
        (&[8, 8, 8], true),
        (&[32, 32, 32], false),
    ] {
        let mut sample = tiff_picture::sample("NIKON CORPORATION", "NIKON D810");
        samples(&mut sample.builder, sample.ifd0, &[16, 16, 16]);
        let ifd1 = sample.ifd1;
        samples(&mut sample.builder, ifd1, thumbnail);
        let (mut src, tree) = testing::read(sample.bytes());
        assert_eq!(
            is_picture(&mut src, &tree).unwrap(),
            picture,
            "thumbnail of {thumbnail:?}"
        );
    }
}

#[test]
fn raw_data_in_another_ifd_makes_no_picture() {
    // Point 3. The Mamiya ZD's shape: a picture-shaped IFD0 that is
    // not marked as a copy, and a color filter array in its SubIFD.
    assert!(!picture_after(|sample| {
        subifd(sample, sample.ifd0, |builder, sub| {
            builder.short(sub, PHOTOMETRIC_INTERPRETATION, &[CFA]);
        });
    }));
    // The Canon EOS-1D's: 16-bit samples in IFD1.
    assert!(!picture_after(|sample| {
        let ifd1 = sample.ifd1;
        sample
            .builder
            .remove(ifd1, BITS_PER_SAMPLE)
            .short(ifd1, BITS_PER_SAMPLE, &[16, 16, 16]);
    }));
    // Each other sign of raw data, in a SubIFD of IFD0 and in one of
    // IFD1: tiles, and the full-resolution image.
    type Raw = fn(&mut TiffBuilder, IfdId);
    let signs: [Raw; 2] = [
        |builder, sub| {
            builder.long(sub, TILE_WIDTH, &[256]);
        },
        |builder, sub| {
            builder.long(sub, NEW_SUBFILE_TYPE, &[0]);
        },
    ];
    for (i, sign) in signs.into_iter().enumerate() {
        assert!(
            !picture_after(|sample| subifd(sample, sample.ifd0, sign)),
            "sign {i}, under IFD0"
        );
        assert!(
            !picture_after(|sample| subifd(sample, sample.ifd1, sign)),
            "sign {i}, under IFD1"
        );
    }
}

#[test]
fn another_ifd_that_holds_no_raw_data_leaves_a_picture() {
    // A SubIFD with a reduced copy, as a preview is stored.
    assert!(picture_after(|sample| {
        subifd(sample, sample.ifd0, |builder, sub| {
            builder
                .long(sub, NEW_SUBFILE_TYPE, &[1])
                .short(sub, COMPRESSION, &[6]);
        });
    }));
}

#[test]
fn an_ifd_whose_role_cannot_be_read_says_nothing() {
    // IFD1's PhotometricInterpretation as two values: what IFD1 holds
    // is unknown, which costs IFD1 alone.
    assert!(picture_after(|sample| {
        let ifd1 = sample.ifd1;
        sample
            .builder
            .remove(ifd1, PHOTOMETRIC_INTERPRETATION)
            .short(ifd1, PHOTOMETRIC_INTERPRETATION, &[2, 2]);
    }));
}

#[test]
fn the_ifds_that_hold_no_image_are_not_asked_for_raw_data() {
    // What would say raw data in an image's IFD, in the Exif IFD, in a
    // GPS IFD and in an Interoperability IFD.
    assert!(picture_after(|sample| {
        let (gps, interop) = (sample.builder.ifd(), sample.builder.ifd());
        sample
            .builder
            .gps(sample.ifd0, gps)
            .interop(sample.exif, interop);
        for ifd in [sample.exif, gps, interop] {
            sample
                .builder
                .long(ifd, NEW_SUBFILE_TYPE, &[0])
                .short(ifd, PHOTOMETRIC_INTERPRETATION, &[CFA])
                .long(ifd, TILE_WIDTH, &[256]);
        }
    }));
}

/// Adds `width` and `height` to the Exif IFD of `sample` as its
/// PixelXDimension and PixelYDimension, each where it is given.
fn pixel_dimensions(sample: &mut Sample, width: Option<u32>, height: Option<u32>) {
    if let Some(width) = width {
        sample
            .builder
            .long(sample.exif, PIXEL_X_DIMENSION, &[width]);
    }
    if let Some(height) = height {
        sample
            .builder
            .long(sample.exif, PIXEL_Y_DIMENSION, &[height]);
    }
}

#[test]
fn exif_size_tags_of_the_pictures_size_or_one_alone_leave_a_picture() {
    // Point 4. Both, of the picture's 640 by 480; then one alone, of
    // any value.
    for (width, height) in [
        (Some(640), Some(480)),
        (Some(7216), None),
        (None, Some(5412)),
    ] {
        assert!(
            picture_after(|sample| pixel_dimensions(sample, width, height)),
            "{width:?} by {height:?}"
        );
    }
    // Both as SHORTs, the other type Exif gives them.
    assert!(picture_after(|sample| {
        sample
            .builder
            .short(sample.exif, PIXEL_X_DIMENSION, &[640])
            .short(sample.exif, PIXEL_Y_DIMENSION, &[480]);
    }));
}

#[test]
fn exif_size_tags_of_another_size_make_no_picture() {
    // Phase One's and Leaf's shape: a small picture in IFD0, and the
    // real picture's size in the Exif IFD. Then each side alone off.
    for (width, height) in [(7216, 5412), (641, 480), (640, 479), (480, 640)] {
        assert!(
            !picture_after(|sample| pixel_dimensions(sample, Some(width), Some(height))),
            "{width} by {height}"
        );
    }
}

#[test]
fn an_exif_size_tag_of_another_shape_is_not_held() {
    // The width as two values, beside a height of another size: the
    // Exif IFD does not hold both, so the two say nothing.
    assert!(picture_after(|sample| {
        sample
            .builder
            .long(sample.exif, PIXEL_X_DIMENSION, &[7216, 7216])
            .long(sample.exif, PIXEL_Y_DIMENSION, &[5412]);
    }));
}

#[test]
fn a_reader_failure_while_telling_a_picture_is_an_io_error() {
    // IFD1's BitsPerSample stored past the first cached block, among
    // the picture's pixels: the test for raw data reads it.
    let mut sample = tiff_picture::sample("DSCompany", "Example");
    let far = u32::try_from(2 * FAR).unwrap();
    sample.builder.remove(sample.ifd1, BITS_PER_SAMPLE).raw(
        sample.ifd1,
        BITS_PER_SAMPLE,
        SHORT,
        3,
        RawValue::Offset(far),
    );
    let mut src = Source::new(FailsFar(Cursor::new(sample.bytes()))).unwrap();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();
    let err = is_picture(&mut src, &tree).expect_err("the read fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
}

#[test]
fn a_tiff_picture_is_claimed_by_the_tiff_reader_alone_whatever_its_make() {
    // Every claim is asked, not only up to the first that says yes: no
    // other format may take the picture, so the order does not decide.
    let specs = tiff_specs::<Cursor<Vec<u8>>>();
    for make in ["NIKON CORPORATION", "SONY", "HASSELBLAD", "DSCompany"] {
        let sample = tiff_picture::sample(make, "Example");
        let (mut src, tree) = testing::read(sample.bytes());
        for spec in &specs {
            let claimed = (spec.claims)(&mut src, &tree).unwrap();
            assert_eq!(
                claimed,
                spec.format == Format::Tiff,
                "{make}: {:?}",
                spec.format
            );
        }
        let (format, _) = detect(&mut src, &Structure::Tiff(tree), &Limits::default())
            .unwrap_or_else(|err| panic!("{make}: {err:?}"));
        assert_eq!(format, Format::Tiff, "{make}");
    }
}

#[test]
fn a_file_with_a_cr2_header_is_claimed_by_the_cr2_reader_alone() {
    // Each file has the signs of another format too, as no camera's has: its Make, or a
    // first directory that holds the picture.
    let specs = tiff_specs::<Cursor<Vec<u8>>>();
    let claimed = |bytes: Vec<u8>| -> Vec<Format> {
        let (mut src, tree) = testing::read(bytes);
        specs
            .iter()
            .filter(|spec| (spec.claims)(&mut src, &tree).unwrap())
            .map(|spec| spec.format)
            .collect()
    };
    for make in ["Canon", "NIKON CORPORATION", "SONY"] {
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        builder.ascii(ifd0, MAKE, make);
        let without = claimed(builder.build().bytes);
        assert!(!without.contains(&Format::Cr2), "{make}: {without:?}");
        builder.after_header(&cr2::MARK, Some(ifd0));
        assert_eq!(claimed(builder.build().bytes), [Format::Cr2], "{make}");
        // A DNG keeps its maker's name, and is a DNG with this header too.
        builder.byte(ifd0, DNG_VERSION, &[1, 4, 0, 0]);
        assert_eq!(claimed(builder.build().bytes), [Format::Dng], "{make}");
    }
    // No file shows a big-endian CR2.
    let mut big_endian = TiffBuilder::new(Order::Big);
    let ifd0 = big_endian.ifd();
    big_endian
        .ascii(ifd0, MAKE, "Canon")
        .after_header(&cr2::MARK, Some(ifd0));
    assert_eq!(claimed(big_endian.build().bytes), []);

    let mut picture = TiffBuilder::new(Order::Little);
    let ifd0 = picture.ifd();
    picture
        .short(ifd0, IMAGE_WIDTH, &[2])
        .short(ifd0, IMAGE_LENGTH, &[1])
        .short(ifd0, BITS_PER_SAMPLE, &[8, 8, 8])
        .short(ifd0, PHOTOMETRIC_INTERPRETATION, &[2])
        .short(ifd0, SAMPLES_PER_PIXEL, &[3])
        .long(ifd0, STRIP_OFFSETS, &[0]);
    assert_eq!(claimed(picture.build().bytes), [Format::Tiff]);
    picture.after_header(&cr2::MARK, Some(ifd0));
    assert_eq!(claimed(picture.build().bytes), [Format::Cr2]);
}

#[test]
fn a_utf8_make_is_text_and_a_utf8_entry_counts_where_any_type_does() {
    // Exif 3.0 lets a camera write its Make in UTF-8, and Exif 3.1 gives
    // the Make as "ASCII or UTF-8": such a Make is read as one of type
    // ASCII is, padding and all. A DNGVersion counts by its presence,
    // of any type the IFD reader keeps, UTF-8 among them.
    let (mut src, tree) = testing::file(|builder, ifd| {
        builder
            .raw(ifd, MAKE, 129, 8, RawValue::Offset(512))
            .raw(ifd, DNG_VERSION, 129, 1, RawValue::Inline([0; 4]))
            .blob_at(512, b" NIKON \0");
    });
    assert!(make_starts_with(&mut src, &tree, b"NIKON").unwrap());
    assert!(!make_starts_with(&mut src, &tree, b"SONY").unwrap());
    assert!(is_dng(&tree));
}

#[test]
fn a_file_without_a_dng_version_is_not_a_dng() {
    let (_, tree) = file("SONY");
    assert!(!is_dng(&tree));
}

/// Whether the Make of the file that `build` describes starts with
/// `name`, as [`make_starts_with`] reads it.
fn make_of(build: impl FnOnce(&mut TiffBuilder, IfdId), name: &[u8]) -> Result<bool> {
    let (mut src, tree) = testing::file(build);
    make_starts_with(&mut src, &tree, name)
}

/// Whether the Make `make`, as ASCII, starts with `name`.
fn starts_with(make: &str, name: &[u8]) -> bool {
    make_of(
        |builder, ifd| {
            builder.ascii(ifd, MAKE, make);
        },
        name,
    )
    .unwrap()
}

#[test]
fn a_make_that_starts_with_the_name_starts_with_it() {
    assert!(starts_with("NIKON CORPORATION", b"NIKON"));
    assert!(starts_with("NIKON", b"NIKON"));
}

#[test]
fn a_make_is_compared_without_regard_to_case() {
    assert!(starts_with("nikon corporation", b"NIKON"));
    assert!(starts_with("Hasselblad", b"HASSELBLAD"));
}

#[test]
fn a_make_with_spaces_at_either_end_starts_with_the_name() {
    assert!(starts_with("  NIKON CORPORATION  ", b"NIKON"));
}

#[test]
fn a_make_padded_with_nuls_starts_with_the_name() {
    // The builder adds one NUL; the value holds three. Cutting the text
    // at the first NUL cannot change a prefix test, so this checks only
    // that the padding does no harm.
    assert!(starts_with("NIKON\0\0", b"NIKON"));
}

#[test]
fn a_make_of_another_manufacturer_does_not_start_with_the_name() {
    assert!(!starts_with("Canon", b"NIKON"));
}

#[test]
fn a_make_shorter_than_the_name_does_not_start_with_it() {
    assert!(!starts_with("NIKO", b"NIKON"));
}

#[test]
fn a_make_with_the_name_inside_it_but_not_first_does_not_start_with_it() {
    assert!(!starts_with("MYNIKON", b"NIKON"));
}

#[test]
fn an_empty_make_does_not_start_with_the_name() {
    assert!(!starts_with("", b"NIKON"));
}

#[test]
fn a_missing_make_does_not_start_with_the_name() {
    let starts = make_of(
        |builder, ifd| {
            // A tag that is not Make, for an IFD0 that needs an entry
            // and nothing else.
            builder.short(ifd, ORIENTATION, &[1]);
        },
        b"NIKON",
    );
    assert!(!starts.unwrap());
}

#[test]
fn a_make_that_is_not_text_does_not_start_with_the_name() {
    let starts = make_of(
        |builder, ifd| {
            builder.byte(ifd, MAKE, b"NIKON\0");
        },
        b"NIKON",
    );
    assert!(!starts.unwrap());
}

#[test]
fn a_make_too_long_to_read_is_an_error() {
    // A Make of more bytes than the 1 MiB one value may take under the
    // default limits, inside the file.
    let count: u32 = 1024 * 1024 + 1;
    let err = make_of(
        |builder, ifd| {
            builder.raw(ifd, MAKE, ASCII, count, RawValue::Offset(4096));
            builder.pad_to(4096 + u64::from(count));
        },
        b"NIKON",
    )
    .expect_err("the Make is too long");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{err:?}");
    assert_eq!(err.offset(), Some(4096));
}

/// What a Nikon file's Exif IFD holds as its MakerNote in the tests of
/// the layout: none at all, as in an editor's re-save that drops it; a
/// block that starts with Nikon's signature but whose inner TIFF header
/// cannot be read, so that the reader reads no MakerNote; and one the
/// reader reads, whose IFD holds only its version.
const MAKERNOTES: [(&str, Option<&[u8]>); 3] = [
        ("no MakerNote", None),
        (
            "an unreadable MakerNote",
            Some(b"Nikon\0\x02\x11\0\0XX\0\0\0\0\0\0\0\0\0\0"),
        ),
        (
            "a readable MakerNote",
            Some(b"Nikon\0\x02\x11\0\0II\x2A\0\x08\0\0\0\x01\0\x01\0\x07\0\x04\0\0\0\x30\x32\x31\x31\0\0\0\0"),
        ),
    ];

/// The TIFF structure of a Nikon file whose IFD0's Model is `model`,
/// when there is one, and whose Exif IFD holds `makernote` as its
/// MakerNote, when there is one.
fn nikon_tiff(model: Option<&str>, makernote: Option<&[u8]>) -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
    tiff.ascii(ifd0, MAKE, "NIKON CORPORATION").exif(ifd0, exif);
    if let Some(model) = model {
        tiff.ascii(ifd0, MODEL, model);
    }
    if let Some(makernote) = makernote {
        let block = tiff.blob(makernote);
        tiff.undefined_blob(exif, MAKER_NOTE, block);
    }
    tiff.build().bytes
}

/// The format and the metadata detection gives the file `bytes`, read
/// as opening a file reads it.
fn detected_metadata(bytes: Vec<u8>) -> (Format, Metadata) {
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let structure = Structure::read(&mut src, BRANDS, &Limits::default()).unwrap();
    let (format, parsed) = detect(&mut src, &structure, &Limits::default()).unwrap();
    (format, parsed.metadata)
}

/// The metadata of the Nikon file whose Model is `model` and whose
/// MakerNote is `makernote`, as a NEF file and as a JPEG file whose
/// Exif segment holds the same TIFF structure, each with its format,
/// which is checked.
fn nikon_files(model: Option<&str>, makernote: Option<&[u8]>) -> [(Format, Metadata); 2] {
    let tiff = nikon_tiff(model, makernote);
    let mut jpeg = JpegBuilder::new();
    jpeg.exif(&tiff).frame(640, 480, 0xC0);
    let files = [
        detected_metadata(tiff),
        detected_metadata(jpeg.build().bytes),
    ];
    assert_eq!([files[0].0, files[1].0], [Format::Nef, Format::Jpeg]);
    files
}

/// Checks that `layout` is the D600's, by values written here from the
/// record in the NEF notes rather than read from the table: its Model,
/// its 6016 by 4016 frame, its 39 points, and point 38, B1, the top of
/// the leftmost column, at (1812, 1705) with a box of 164 by 164.
fn assert_the_d600_layout(layout: Option<FocusLayout>, what: &str) {
    let layout = layout.unwrap_or_else(|| panic!("{what}: no layout"));
    assert_eq!(layout.recorded_model(), "NIKON D600", "{what}");
    assert_eq!(
        layout.frame(),
        Size {
            width: 6016,
            height: 4016
        },
        "{what}"
    );
    assert_eq!(layout.points().len(), 39, "{what}");
    let point_38 = layout
        .point(38)
        .unwrap_or_else(|| panic!("{what}: no point 38"));
    assert_eq!(point_38.center(), Point { x: 1812, y: 1705 }, "{what}");
    assert_eq!(
        point_38.size(),
        Size {
            width: 164,
            height: 164
        },
        "{what}"
    );
}

#[test]
fn a_file_of_a_body_with_a_table_gives_its_layout_whatever_its_makernote() {
    // The layout depends on the Model alone: a D600 file gives it with
    // no MakerNote, with one that cannot be read and with one that
    // can, as a NEF file and as a JPEG file alike.
    for (what, makernote) in MAKERNOTES {
        for (format, metadata) in nikon_files(Some("NIKON D600"), makernote) {
            let what = format!("{format:?}, {what}");
            assert_eq!(
                metadata.camera().recorded_model(),
                Some("NIKON D600"),
                "{what}"
            );
            assert_the_d600_layout(metadata.focus_layout(), &what);
        }
    }
}

#[test]
fn a_body_without_a_table_gives_no_layout() {
    // The D610, whose layout is the D600's but whose table raw-files
    // does not have, the Z 9, a Model that only starts with the D600's,
    // and no Model at all, whatever the MakerNote holds.
    for model in [
        Some("NIKON D610"),
        Some("NIKON Z 9"),
        Some("NIKON D6000"),
        None,
    ] {
        for (what, makernote) in MAKERNOTES {
            for (format, metadata) in nikon_files(model, makernote) {
                let what = format!("{model:?}, {format:?}, {what}");
                assert_eq!(metadata.camera().recorded_model(), model, "{what}");
                assert_eq!(metadata.focus_layout(), None, "{what}");
            }
        }
    }
}

#[test]
fn the_layout_is_found_by_the_model_as_trimmed() {
    // The Model padded with spaces, or cut by a NUL before more text,
    // is the D600's once the text rule has trimmed it, as
    // `Camera::recorded_model` gives it; in lower case, or with a
    // space inside, it is another Model's.
    for (model, layout) in [
        ("NIKON D600   ", true),
        ("NIKON D600\0SPARE", true),
        ("   NIKON D600", true),
        ("nikon d600", false),
        ("NIKON  D600", false),
    ] {
        for (format, metadata) in nikon_files(Some(model), None) {
            let what = format!("{model:?}, {format:?}");
            if layout {
                assert_eq!(
                    metadata.camera().recorded_model(),
                    Some("NIKON D600"),
                    "{what}"
                );
                assert_the_d600_layout(metadata.focus_layout(), &what);
            } else {
                assert_eq!(metadata.focus_layout(), None, "{what}");
            }
        }
    }
}

#[test]
fn a_make_the_nef_claim_takes_need_not_name_a_maker() {
    // The NEF claim takes a Make that starts with NIKON in any case,
    // as the JPEG reader's choice of MakerNote does through the same
    // `make_starts_with`, while `Camera::make` knows only the whole
    // texts files have shown (ADR022): such a file opens as a NEF with
    // no maker.
    for make in ["Nikon", "NIKON CORP"] {
        let mut tiff = TiffBuilder::new(Order::Little);
        let (ifd0, exif) = (tiff.ifd(), tiff.ifd());
        tiff.ascii(ifd0, MAKE, make).exif(ifd0, exif);
        let (format, metadata) = detected_metadata(tiff.build().bytes);
        assert_eq!(format, Format::Nef, "{make}");
        assert_eq!(metadata.camera().recorded_make(), Some(make), "{make}");
        assert_eq!(metadata.camera().make(), None, "{make}");
    }
}

/// A reader that writes down where each of its reads starts, so that a
/// test sees which of the source's cached blocks are loaded, and in
/// what order.
struct Recording {
    inner: Cursor<Vec<u8>>,
    starts: Rc<RefCell<Vec<u64>>>,
}

impl Read for Recording {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.starts.borrow_mut().push(self.inner.position());
        self.inner.read(buf)
    }
}

impl Seek for Recording {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        self.inner.seek(pos)
    }
}

/// A private directory read for the test of the order of the steps: it
/// reads the first bytes of the fifth cached block, and finds none.
fn private_in_the_fifth_block<R: Read + Seek>(
    src: &mut Source<R>,
    _: &Tree,
    _: &Limits,
) -> Result<Lookup<Ifd>> {
    src.bytes(4 * BLOCK_SIZE, 4)?;
    Ok(Lookup::Absent)
}

#[test]
fn a_tiff_based_file_is_read_in_the_order_of_its_steps() {
    // The MakerNote in the second block, the preview's JPEG in the
    // third, the Model's text in the fourth and what the private
    // directory reads in the fifth: each step of `parse_tiff` loads
    // its own block, after the walk has loaded the first.
    let mut builder = TiffBuilder::new(Order::Little);
    let (ifd0, exif) = (builder.ifd(), builder.ifd());
    builder.ascii(ifd0, MAKE, "SONY").exif(ifd0, exif);
    // A Sony MakerNote IFD of one entry, WhiteBalance, held in its
    // entry, without a header.
    let mut makernote = vec![1, 0, 0x15, 0x01, 4, 0, 1, 0, 0, 0];
    makernote.extend([0; 8]);
    let makernote = builder.blob_at(BLOCK_SIZE, &makernote);
    builder.undefined_blob(exif, MAKER_NOTE, makernote);
    let jpeg = builder.blob_at(2 * BLOCK_SIZE, &jpeg_stub(160, 120, 0xC0));
    builder
        .long_blob(ifd0, JPEG_INTERCHANGE_FORMAT, jpeg)
        .long_blob_len(ifd0, JPEG_INTERCHANGE_FORMAT_LENGTH, jpeg);
    builder.blob_at(3 * BLOCK_SIZE, b"ILCE-7M2\0");
    let model_at = u32::try_from(3 * BLOCK_SIZE).unwrap();
    builder.raw(ifd0, MODEL, ASCII, 9, RawValue::Offset(model_at));
    builder.pad_to(5 * BLOCK_SIZE);
    let starts = Rc::new(RefCell::new(Vec::new()));
    let reader = Recording {
        inner: Cursor::new(builder.build().bytes),
        starts: Rc::clone(&starts),
    };
    let mut src = Source::new(reader).unwrap();
    let limits = Limits::default();
    let file_block = Block::file(src.len());
    let tree = walk(&mut src, &file_block, &limits).unwrap();
    assert_eq!(*starts.borrow(), [0], "the walk reads the first block");
    starts.borrow_mut().clear();

    let parsed = parse_tiff::<sony::MakerNote, _>(
        &mut src,
        &tree,
        &limits,
        Some(private_in_the_fifth_block),
        None,
        raw_decoder::Maker::sony,
    )
    .unwrap();
    let blocks: Vec<u64> = starts
        .borrow()
        .iter()
        .map(|start| start / BLOCK_SIZE)
        .collect();
    // The MakerNote, the private directory, the previews, the standard
    // tags.
    assert_eq!(blocks, [1, 4, 2, 3]);
    // Each step found what it read.
    assert_eq!(parsed.previews.len(), 1);
    assert_eq!(
        parsed.metadata.camera.recorded_model.as_deref(),
        Some("ILCE-7M2")
    );
    assert!(parsed.entries.directories().contains(&Directory::MakerNote));
}

/// A packet of one property, a rating of 3.
const PACKET: &[u8] = b"<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\
        <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
        <rdf:Description xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" xmp:Rating=\"3\"/>\
        </rdf:RDF></x:xmpmeta>";

#[test]
fn an_embedded_packet_is_read_within_the_file_and_the_cap() {
    // Ten bytes, then the packet, then ten more.
    let mut bytes = vec![b'-'; 10];
    bytes.extend_from_slice(PACKET);
    bytes.extend_from_slice(&[b'-'; 10]);
    let mut src = Source::new(Cursor::new(bytes)).unwrap();
    let len = u64::try_from(PACKET.len()).unwrap();
    let packet = 10..10 + len;
    let rating = Xmp::default().with_property(crate::namespaces::XMP, "Rating", "3");
    let read = |src: &mut Src, range: Range<u64>, cap: u64| {
        let limits = Limits::default().with_max_value_bytes(cap);
        embedded_xmp(src, range, &limits).expect("damage is no error")
    };
    assert_eq!(read(&mut src, packet.clone(), len), Some(rating));
    // One byte over the cap; running past the end of the file, which
    // no caller passes but which costs only the packet; and bytes that
    // are not the whole packet.
    assert_eq!(read(&mut src, packet.clone(), len - 1), None);
    assert_eq!(read(&mut src, 10..10 + len + 11, u64::MAX), None);
    assert_eq!(read(&mut src, 10..10 + len - 1, len), None);
}

#[test]
fn a_failing_reader_while_reading_an_embedded_packet_is_an_io_error() {
    // The packet past the first cached block, where the reader fails.
    let mut bytes = vec![0; usize::try_from(FAR).unwrap()];
    bytes.extend_from_slice(PACKET);
    let len = u64::try_from(bytes.len()).unwrap();
    let mut src = Source::new(FailsFar(Cursor::new(bytes))).unwrap();
    let packet = FAR..len;
    let err = embedded_xmp(&mut src, packet, &Limits::default()).expect_err("the reader fails");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
}
