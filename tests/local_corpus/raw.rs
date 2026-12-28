// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the raw data: what reading each file's gives, by how it is
//! stored.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::io::{Read, Seek};

use raw_files::{CameraFile, ErrorKind, RawFrame, RawImage};

/// What [`CameraFile::read_raw_image`] gives, in counts. Each file counts
/// once, under one of the four outcomes, or as a picture with no raw data.
#[derive(Default)]
pub(crate) struct RawTally {
    /// Files that hold no raw data.
    none: usize,
    /// Files by the number of raw frames they list.
    frames: BTreeMap<String, usize>,
    /// Raw frames after a file's first, by what reading each gives.
    later_frames: BTreeMap<String, usize>,
    /// Images that report no damage, by the compression and
    /// the depth the metadata gives, and the depth and pattern of the image.
    decoded: BTreeMap<String, usize>,
    /// Images that report damage, by the same.
    damaged: BTreeMap<String, usize>,
    /// Raw data that is not decoded, by the error's text, which names the
    /// layout.
    unsupported: BTreeMap<String, usize>,
    /// Any other error, by its kind.
    failed: BTreeMap<String, usize>,
    /// First raw frames and images whose size is not the metadata's raw size,
    /// later raw frames whose image is not of their size, and images whose
    /// picture is not of its image size: this must stay zero.
    pub(crate) disagreements: usize,
    /// Mosaics with a black level, by the levels recorded and those to
    /// develop with.
    black_levels: BTreeMap<String, usize>,
    /// Mosaics with a recorded black level and none to develop with.
    unscaled: usize,
    /// Mosaics with a white level, by the level recorded and the one to
    /// develop with.
    white_levels: BTreeMap<String, usize>,
    /// Mosaics with white balance gains.
    gains: usize,
}

impl RawTally {
    /// Reads and counts the raw data of `file`.
    pub(crate) fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        let frames = file.raw_frames();
        *self.frames.entry(frames.len().to_string()).or_default() += 1;
        if frames.first().map(RawFrame::size) != file.metadata().raw_size() {
            self.disagreements += 1;
        }
        for frame in frames.iter().skip(1) {
            let given = match file.read_raw_frame(frame) {
                Ok(image) => {
                    self.disagreements += usize::from(image.size() != frame.size());
                    let damaged = image.damage().is_some();
                    if damaged { "damaged" } else { "sound" }.to_owned()
                }
                Err(error) => error.to_string(),
            };
            *self.later_frames.entry(given).or_default() += 1;
        }
        let image = match file.read_raw_image() {
            Ok(Some(image)) => image,
            Ok(None) => {
                self.none += 1;
                return;
            }
            Err(error) if error.kind() == ErrorKind::Unsupported => {
                *self.unsupported.entry(error.to_string()).or_default() += 1;
                return;
            }
            Err(error) => {
                *self.failed.entry(error.kind().to_string()).or_default() += 1;
                return;
            }
        };
        let metadata = file.metadata();
        let crop = image.default_crop();
        if Some(image.size()) != metadata.raw_size()
            || crop.is_some_and(|crop| Some(crop.size) != metadata.image_size())
        {
            self.disagreements += 1;
        }
        if let RawImage::Mosaic(mosaic) = &image {
            match (mosaic.recorded_black_levels(), mosaic.black_levels()) {
                (recorded, Some(levels)) => {
                    let recorded = recorded.map(|recorded| recorded.levels().to_vec());
                    let label = format!("{recorded:?} recorded, {:?}", levels.levels());
                    *self.black_levels.entry(label).or_default() += 1;
                }
                (Some(_), None) => self.unscaled += 1,
                (None, None) => {}
            }
            let white = (mosaic.recorded_white_level(), mosaic.white_level());
            if white != (None, None) {
                let label = format!("{:?} recorded, {:?}", white.0, white.1);
                *self.white_levels.entry(label).or_default() += 1;
            }
            self.gains += usize::from(mosaic.white_balance_gains().is_some());
        }
        let settings = metadata.camera_settings();
        let stored = settings
            .raw_compression()
            .map_or("of no known compression", |compression| compression.name());
        let recorded = settings
            .raw_bit_depth()
            .map_or("no depth recorded".to_owned(), |bits| {
                format!("{bits} bits")
            });
        let decoded = match &image {
            RawImage::Mosaic(mosaic) => {
                format!("{} at {} bits", mosaic.pattern(), mosaic.bit_depth())
            }
            RawImage::YCbCr(image) => {
                format!(
                    "YCbCr {} at {} bits, whose zero is {:?}",
                    image.subsampling(),
                    image.bit_depth(),
                    image.chroma_zero()
                )
            }
            _ => "another kind".to_owned(),
        };
        let crop = if crop.is_some() { "with" } else { "without" };
        let label = format!("{stored}, {recorded}: {decoded}, {crop} a crop");
        let outcomes = if image.damage().is_some() {
            &mut self.damaged
        } else {
            &mut self.decoded
        };
        *outcomes.entry(label).or_default() += 1;
    }

    pub(crate) fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(out, "files with no raw data: {}", self.none)?;
        for (what, outcomes) in [
            ("files by the number of raw frames", &self.frames),
            ("raw frames after the first", &self.later_frames),
            ("raw data decoded", &self.decoded),
            ("raw data decoded with damage", &self.damaged),
            ("raw data not decoded", &self.unsupported),
            ("raw data not read, by kind of error", &self.failed),
            ("mosaics with a black level", &self.black_levels),
            ("mosaics with a white level", &self.white_levels),
        ] {
            writeln!(out, "{what}: {}", outcomes.values().sum::<usize>())?;
            for (label, count) in outcomes {
                writeln!(out, "  {count}: {label}")?;
            }
        }
        writeln!(
            out,
            "mosaics whose recorded black level gives none to develop with: {}",
            self.unscaled
        )?;
        writeln!(out, "mosaics with white balance gains: {}", self.gains)?;
        writeln!(
            out,
            "raw frames and images whose size or crop is not the metadata's: {}",
            self.disagreements
        )
    }
}

#[test]
fn each_file_counts_under_one_outcome() {
    use crate::support::built_raw::RawFile;
    use crate::support::tiff_builder::Order;

    let words = |samples: [u8; 16]| RawFile::sony((4, 2), vec![samples.to_vec()]);
    let sound = words([1; 16]);
    let mut high = [1; 16];
    high[15] = 0xFF;
    // 1.5 bytes a sample in a compact camera's file, which is not decoded.
    let compact = RawFile {
        model: "E5000",
        ..RawFile::nikon(Order::Little, (4, 2), vec![vec![0; 12]])
    };
    // Two black levels, the second above every sample, and one of the files
    // with gains.
    let leveled = |level, gains: bool| {
        let file = RawFile::nikon(Order::Big, (4, 2), vec![vec![1; 16]]);
        file.build_with_makernote(|builder, makernote| {
            builder.short(makernote, 0x003D, &[level; 4]);
            if gains {
                builder.rational(makernote, 0x000C, &[(2, 1), (1, 1), (1, 1), (1, 1)]);
            }
        })
    };
    let whole = sound.build();
    let white = sound.build_with(|builder, raw| {
        builder.short(raw, 0xC61D, &[16383]);
    });
    let mut tally = RawTally::default();
    for bytes in [
        &whole[..],
        &white,
        &words(high).build(),
        &compact.build(),
        &leveled(600, true),
        &leveled(20000, false),
        // Its strip runs past the end of the file.
        &whole[..whole.len() - 1],
        &crate::support::jpeg_stub::stub((16, 8)),
    ] {
        tally.record(&CameraFile::from_bytes(bytes).unwrap());
    }
    let mut output = String::new();
    tally.print(&mut output).unwrap();
    let label = "Uncompressed, 14 bits: RGGB at 14 bits, without a crop";
    assert_eq!(
        output,
        format!(
            "files with no raw data: 1\n\
             files by the number of raw frames: 8\n  1: 0\n  7: 1\n\
             raw frames after the first: 0\n\
             raw data decoded: 4\n  4: {label}\n\
             raw data decoded with damage: 1\n  1: {label}\n\
             raw data not decoded: 1\n  1: the raw data is 12-bit samples \
             in 1.5 bytes each, which this version does not decode\n\
             raw data not read, by kind of error: 1\n  1: malformed file\n\
             mosaics with a black level: 1\n  1: Some([600.0, 600.0, 600.0, 600.0]) \
             recorded, [600.0, 600.0, 600.0, 600.0]\n\
             mosaics with a white level: 1\n  1: Some(16383.0) recorded, Some(16383.0)\n\
             mosaics whose recorded black level gives none to develop with: 1\n\
             mosaics with white balance gains: 1\n\
             raw frames and images whose size or crop is not the metadata's: 0\n"
        )
    );
}
