// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the raw data: what reading each file's gives, by how it is
//! stored.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::io::{Read, Seek};

use raw_files::{CameraFile, ErrorKind, RawImage};

/// What [`CameraFile::read_raw_image`] gives, in counts. Each file counts
/// once, under one of the four outcomes, or as a picture with no raw data.
#[derive(Default)]
pub(crate) struct RawTally {
    /// Files that hold no raw data.
    none: usize,
    /// Images whose every sample decoded soundly, by the compression and
    /// the depth the metadata gives, and the depth and pattern of the image.
    decoded: BTreeMap<String, usize>,
    /// Images that report damage, by the same.
    damaged: BTreeMap<String, usize>,
    /// Raw data that is not decoded, by the error's text, which names the
    /// layout.
    unsupported: BTreeMap<String, usize>,
    /// Any other error, by its kind.
    failed: BTreeMap<String, usize>,
    /// Images whose size is not the metadata's raw size, or whose picture
    /// is not of its image size: this must stay zero.
    pub(crate) disagreements: usize,
}

impl RawTally {
    /// Reads and counts the raw data of `file`.
    pub(crate) fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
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
                    "YCbCr {} at {} bits",
                    image.subsampling(),
                    image.bit_depth()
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
            ("raw data decoded", &self.decoded),
            ("raw data decoded with damage", &self.damaged),
            ("raw data not decoded", &self.unsupported),
            ("raw data not read, by kind of error", &self.failed),
        ] {
            writeln!(out, "{what}: {}", outcomes.values().sum::<usize>())?;
            for (label, count) in outcomes {
                writeln!(out, "  {count}: {label}")?;
            }
        }
        writeln!(
            out,
            "raw images whose size or crop is not the metadata's: {}",
            self.disagreements
        )
    }
}

#[test]
fn each_file_counts_under_one_outcome() {
    use crate::support::built_raw::{COMPRESSION, RawFile};
    use crate::support::tiff_builder::Order;

    let words = |samples: [u8; 16]| RawFile::sony((4, 2), vec![samples.to_vec()]);
    let sound = words([1; 16]);
    let mut high = [1; 16];
    high[15] = 0xFF;
    let compressed = RawFile::nikon(Order::Big, (4, 2), vec![vec![0; 11]]);
    let whole = sound.build();
    let mut tally = RawTally::default();
    for bytes in [
        &whole[..],
        &words(high).build(),
        &compressed.build_with(|builder, raw| {
            builder
                .remove(raw, COMPRESSION)
                .short(raw, COMPRESSION, &[34713]);
        }),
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
             raw data decoded: 1\n  1: {label}\n\
             raw data decoded with damage: 1\n  1: {label}\n\
             raw data not decoded: 1\n  1: the raw data is compressed with \
             Nikon's Huffman codes, which this version does not decode\n\
             raw data not read, by kind of error: 1\n  1: malformed file\n\
             raw images whose size or crop is not the metadata's: 0\n"
        )
    );
}
