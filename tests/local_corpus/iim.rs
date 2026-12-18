// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the IIM blocks: how many files give one, and how many hold
//! one where raw-files looks and give none. Of the blocks given, it counts
//! the datasets and the IPTC Core values by name.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write};
use std::io::{self, Read, Seek};

use raw_files::{CameraFile, Directory, Iim, IimDataset, IimKey, datasets};

use crate::support;
use crate::support::jpeg_stub::segment;
use crate::support::samples::iptc_core_given;
use crate::{SCAN, XMP_PACKET, first_segment, jpeg_with_packet, nef_with_packet};

/// The IIM blocks the files embed, in counts: the files whose block
/// raw-files gives, and those that hold one where raw-files looks and give
/// none; of the blocks given, whether 1:90 declares UTF-8, how many hold
/// each dataset, by record and number, the largest number of datasets one
/// block holds, the IPTC Core values they give by name, and the blocks
/// whose date and time created give no date. No dataset's bytes are kept.
#[derive(Default)]
pub(crate) struct IimTally {
    /// Files whose block the metadata gives.
    given: usize,
    /// Blocks given whose 1:90 declares UTF-8.
    utf8: usize,
    /// Blocks given that hold each dataset, by its key, a dataset repeated
    /// in one block counted once.
    datasets: BTreeMap<IimKey, usize>,
    /// The most datasets one block given holds.
    most_datasets: usize,
    /// Blocks given that give each IPTC Core value, by its name.
    iptc_core: BTreeMap<&'static str, usize>,
    /// Blocks given that hold 2:55 and 2:60 and give no date created: a
    /// form IIM does not define, or a date that does not exist.
    dates_not_read: usize,
    /// Raw and TIFF files with IFD0's 0x83BB or 0x8649, and JPEG files with
    /// an APP13 segment of Photoshop's, whose metadata gives no block: a
    /// list without resource 1028 among them.
    not_given: usize,
}

impl IimTally {
    /// Counts the block of `file`. For a JPEG file, `whole` is the file's
    /// bytes, where the test looks for a Photoshop segment on its own; a raw
    /// or a TIFF file's places are its IFD0 entries.
    pub(crate) fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>, whole: Option<&[u8]>) {
        if let Some(iim) = file.metadata().iim() {
            self.given += 1;
            self.record_block(iim);
            return;
        }
        let holds_one = match whole {
            Some(bytes) => has_photoshop_segment(bytes),
            None => [0x83BB, 0x8649]
                .into_iter()
                .any(|tag| file.entries().entry(Directory::Ifd(0), tag).is_some()),
        };
        if holds_one {
            self.not_given += 1;
        }
    }

    /// Counts what a block given holds.
    fn record_block(&mut self, iim: &Iim) {
        if iim.is_utf8() {
            self.utf8 += 1;
        }
        let held: BTreeSet<IimKey> = iim.iter().map(IimDataset::key).collect();
        for key in held {
            *self.datasets.entry(key).or_default() += 1;
        }
        self.most_datasets = self.most_datasets.max(iim.len());
        let iptc = iim.iptc_core();
        for name in iptc_core_given(iptc) {
            *self.iptc_core.entry(name).or_default() += 1;
        }
        if iim.dataset(datasets::DATE_CREATED).is_some()
            && iim.dataset(datasets::TIME_CREATED).is_some()
            && iptc.date_created().is_none()
        {
            self.dates_not_read += 1;
        }
    }

    pub(crate) fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(out, "IIM blocks given: {}", self.given)?;
        writeln!(out, "IIM blocks declaring UTF-8: {}", self.utf8)?;
        let datasets: Vec<String> = self
            .datasets
            .iter()
            .map(|(key, count)| format!("{key}: {count}"))
            .collect();
        writeln!(
            out,
            "IIM blocks holding each dataset: {{{}}}",
            datasets.join(", ")
        )?;
        writeln!(
            out,
            "IIM datasets in the largest block: {}",
            self.most_datasets
        )?;
        writeln!(
            out,
            "IIM IPTC Core values given, by name: {:?}",
            self.iptc_core
        )?;
        writeln!(
            out,
            "IIM blocks whose date and time give no date: {}",
            self.dates_not_read
        )?;
        writeln!(
            out,
            "files holding a block where raw-files looks, none given: {}",
            self.not_given
        )?;
        Ok(())
    }
}

/// Whether the JPEG file `bytes` holds an APP13 segment whose payload
/// starts with `Photoshop 3.0` and a zero byte, found by the test's own
/// walk over the segments before the scan.
fn has_photoshop_segment(bytes: &[u8]) -> bool {
    first_segment(bytes, |code, payload| {
        code == 0xED && payload.starts_with(b"Photoshop 3.0\0")
    })
    .is_some()
}

/// A JPEG file whose APP13 segment of Photoshop's holds `resources`.
fn jpeg_with_resources(resources: &[u8]) -> Vec<u8> {
    let mut payload = b"Photoshop 3.0\0".to_vec();
    payload.extend_from_slice(resources);
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xED, &payload));
    bytes.extend(segment(0xC0, &[8, 0, 16, 0, 16, 1, 1, 0x11, 0]));
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(SCAN);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}

#[test]
fn the_iim_tally_counts_blocks_datasets_and_files_with_none_given() {
    use support::iim_blocks::{dataset, resource};
    let utf8_block = [
        dataset(1, 90, b"\x1B\x25\x47"),
        dataset(2, 25, b"harbor"),
        dataset(2, 25, b"sunrise"),
        dataset(2, 80, b"Claude Monet"),
    ]
    .concat();
    // A date in a form IIM does not define.
    let latin_block = [dataset(2, 55, b"1872-5-13"), dataset(2, 60, b"07:30:00")].concat();
    let files = [
        jpeg_with_resources(&resource(1028, b"", &utf8_block)),
        jpeg_with_resources(&resource(1028, b"", &utf8_block)),
        jpeg_with_resources(&resource(1028, b"", &latin_block)),
        // A list without the block, and a damaged block.
        jpeg_with_resources(&resource(1005, b"", &[0; 4])),
        jpeg_with_resources(&resource(1028, b"", b"\x1D")),
        jpeg_with_packet(None),
    ];
    let mut tally = IimTally::default();
    for bytes in &files {
        let file = CameraFile::from_reader(io::Cursor::new(bytes.clone())).unwrap();
        tally.record(&file, Some(&bytes[..]));
    }
    assert_eq!(tally.given, 3);
    assert_eq!(tally.utf8, 2);
    assert_eq!(
        tally.datasets,
        BTreeMap::from([
            (datasets::CODED_CHARACTER_SET, 2),
            (datasets::KEYWORDS, 2),
            (datasets::DATE_CREATED, 1),
            (datasets::TIME_CREATED, 1),
            (datasets::BY_LINE, 2)
        ])
    );
    assert_eq!(tally.most_datasets, 4);
    assert_eq!(
        tally.iptc_core,
        BTreeMap::from([("creators", 2), ("keywords", 2)])
    );
    assert_eq!(tally.dates_not_read, 1);
    assert_eq!(tally.not_given, 2);
    // A raw file counts its IFD0 entries.
    let mut raw = IimTally::default();
    let file = CameraFile::from_reader(io::Cursor::new(nef_with_packet(1, XMP_PACKET.as_bytes())))
        .unwrap();
    raw.record(&file, None);
    assert_eq!((raw.given, raw.not_given), (0, 0));
}
