// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::containers::tiff::tags::{
    ACTIVE_AREA, BITS_PER_SAMPLE, COMPRESSION, DEFAULT_CROP_ORIGIN, DEFAULT_CROP_SIZE,
    IMAGE_LENGTH, IMAGE_WIDTH, PHOTOMETRIC_INTERPRETATION, SAMPLES_PER_PIXEL, STRIP_BYTE_COUNTS,
    STRIP_OFFSETS,
};
use crate::entries::Directory;
use crate::formats::testing::{Src, file};
use crate::geometry::Point;
use crate::testing::size;

/// CFARepeatPatternDim and CFAPattern.
const PATTERN: [u16; 2] = [0x828D, 0x828E];

/// The value of every sample of the first raw frame of [`two_frames`], and of
/// the second.
const SAMPLES: [u16; 2] = [100, 200];

/// The size of both.
const FRAME: (u32, u32) = (4, 2);

/// A file of two raw frames of one size, and what its handle keeps to read
/// them, with the first one's picture at `crop`.
///
/// They are uncompressed, as a D4S stores its one, since raw-files decodes no
/// raw data of a DNG yet. Each holds one value throughout. The second has an
/// active area, and a crop that counts from its corner.
fn two_frames(crop: Option<Rectangle>) -> (Src, RawDirectories) {
    let (src, tree) = file(|builder, ifd0| {
        let frames = SAMPLES.map(|sample| (builder.ifd(), sample));
        builder.subifds(ifd0, &frames.map(|(ifd, _)| ifd));
        for (ifd, sample) in frames {
            let count = usize::try_from(FRAME.0 * FRAME.1).unwrap();
            let strip = builder.blob(&sample.to_le_bytes().repeat(count));
            builder
                .long(ifd, IMAGE_WIDTH, &[FRAME.0])
                .long(ifd, IMAGE_LENGTH, &[FRAME.1])
                .short(ifd, BITS_PER_SAMPLE, &[14])
                .short(ifd, COMPRESSION, &[1])
                .short(ifd, PHOTOMETRIC_INTERPRETATION, &[32803])
                .short(ifd, SAMPLES_PER_PIXEL, &[1])
                .short(ifd, PATTERN[0], &[2, 2])
                .byte(ifd, PATTERN[1], &[0, 1, 1, 2])
                .long_blob(ifd, STRIP_OFFSETS, strip)
                .long_blob_len(ifd, STRIP_BYTE_COUNTS, strip);
        }
        let [_, (second, _)] = frames;
        builder
            .long(second, ACTIVE_AREA, &[0, 1, 2, 4])
            .long(second, DEFAULT_CROP_ORIGIN, &[1, 0])
            .long(second, DEFAULT_CROP_SIZE, &[2, 1]);
    });
    let described = tree
        .iter()
        .skip(1)
        .map(|(link, ifd)| RawDirectory {
            link,
            ifd: ifd.clone(),
            stored: size(FRAME.0, FRAME.1),
            size: size(FRAME.0, FRAME.1),
        })
        .collect();
    let mut metadata = Metadata::default();
    metadata.camera.recorded_model = Some("NIKON D4S".to_owned());
    let maker = Maker::nikon(Lookup::Absent, Cipher::None, Lookup::Absent);
    let entries = Entries::of_tree(&tree);
    let raw = RawDirectories::new(maker, described, crop, &tree, &entries, &metadata);
    (src, raw)
}

/// The samples of `image`, a mosaic, and its crop.
fn mosaic(image: Result<RawImage>) -> (Vec<u16>, Option<Rectangle>) {
    let Ok(RawImage::Mosaic(mosaic)) = image else {
        panic!("no mosaic: {image:?}");
    };
    let samples = mosaic.samples().as_u16().unwrap().to_vec();
    (samples, mosaic.default_crop())
}

/// The rectangle of `width` by `height` at column `x` and row `y`.
fn rectangle([x, y, width, height]: [u32; 4]) -> Rectangle {
    Rectangle {
        top_left: Point { x, y },
        size: size(width, height),
    }
}

#[test]
fn each_raw_frame_gives_its_own_samples_and_its_own_crop() {
    // The first frame's crop is the one the handle keeps.
    for first_crop in [None, Some(rectangle([0, 0, 3, 2]))] {
        let (mut src, raw) = two_frames(first_crop);
        let limits = Limits::default();
        let frame = |number| RawFrame::new(size(FRAME.0, FRAME.1), Some(Directory::SubIfd(number)));
        assert_eq!(raw.frames(), [frame(0), frame(1)]);
        let first = mosaic(raw.read_frame(&mut src, &frame(0), &limits));
        assert_eq!(first, (vec![SAMPLES[0]; 8], first_crop));
        assert_eq!(mosaic(raw.read(&mut src, &limits)), first);
        // Its crop starts at column 1 of its active area, which starts at
        // column 1 of the grid.
        let second = mosaic(raw.read_frame(&mut src, &frame(1), &limits));
        assert_eq!(second, (vec![SAMPLES[1]; 8], Some(rectangle([2, 0, 2, 1]))));
    }
}

#[test]
fn a_raw_frame_is_found_by_its_size_and_its_directory_together() {
    let (mut src, raw) = two_frames(None);
    for foreign in [
        RawFrame::new(size(FRAME.0, FRAME.1), Some(Directory::SubIfd(2))),
        RawFrame::new(size(FRAME.0, FRAME.1), None),
        RawFrame::new(size(FRAME.1, FRAME.0), Some(Directory::SubIfd(1))),
    ] {
        let error = raw
            .read_frame(&mut src, &foreign, &Limits::default())
            .unwrap_err();
        assert_eq!(
            (error.kind(), error.offset()),
            (ErrorKind::Malformed, None),
            "{foreign:?}"
        );
        assert_eq!(error.to_string(), "the raw frame is not one of this file's");
    }
}
