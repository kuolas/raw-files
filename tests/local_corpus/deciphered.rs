// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the MakerNote records a maker hides: how many the raw view
//! gives deciphered, by tag, and how many it does not, by why.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::io::{Read, Seek};

use raw_files::{CameraFile, Directory};

use crate::support;

/// The MakerNote records a maker hides, read by the raw view's second
/// read, in counts: the records deciphered, by tag; those it cannot
/// decipher, by tag and the version their first four bytes give; and any
/// other error, by tag and kind. No record's bytes are kept.
#[derive(Default)]
pub(crate) struct DecipheredTally {
    /// Records the second read gives deciphered, by tag.
    deciphered: BTreeMap<u16, usize>,
    /// Records it cannot decipher, an error of kind `Unsupported`, by tag
    /// and version.
    unsupported: BTreeMap<(u16, String), usize>,
    /// Records whose second read fails otherwise, by tag and error kind.
    failed: BTreeMap<(u16, String), usize>,
}

impl DecipheredTally {
    /// Counts the records of `file`'s MakerNote.
    pub(crate) fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        for entry in file.entries().in_directory(Directory::MakerNote) {
            match file.read_deciphered_value(entry) {
                Ok(Some(_)) => *self.deciphered.entry(entry.tag()).or_default() += 1,
                Ok(None) => {}
                Err(err) if err.kind() == raw_files::ErrorKind::Unsupported => {
                    let version = file
                        .read_value(entry)
                        .ok()
                        .and_then(|value| {
                            let head = value.as_bytes()?.get(..4)?.to_vec();
                            String::from_utf8(head).ok()
                        })
                        .unwrap_or_default();
                    *self.unsupported.entry((entry.tag(), version)).or_default() += 1;
                }
                Err(err) => {
                    let key = (entry.tag(), err.kind().to_string());
                    *self.failed.entry(key).or_default() += 1;
                }
            }
        }
    }

    pub(crate) fn print(&self, out: &mut impl Write) -> fmt::Result {
        let deciphered: Vec<String> = self
            .deciphered
            .iter()
            .map(|(tag, count)| format!("{tag:#06X}: {count}"))
            .collect();
        writeln!(
            out,
            "records deciphered, by tag: {{{}}}",
            deciphered.join(", ")
        )?;
        let unsupported: Vec<String> = self
            .unsupported
            .iter()
            .map(|((tag, version), count)| format!("{tag:#06X} {version}: {count}"))
            .collect();
        writeln!(
            out,
            "records not deciphered, by tag and version: {{{}}}",
            unsupported.join(", ")
        )?;
        let failed: Vec<String> = self
            .failed
            .iter()
            .map(|((tag, kind), count)| format!("{tag:#06X} {kind}: {count}"))
            .collect();
        writeln!(
            out,
            "records whose deciphered read failed otherwise: {{{}}}",
            failed.join(", ")
        )?;
        Ok(())
    }
}

#[test]
fn the_deciphered_tally_counts_records_by_tag_and_version() {
    use support::nef::nikon_makernote_with;
    use support::tiff_builder::{Order, TiffBuilder};
    // A Sony file whose 0x9050 and 0x9400 are enciphered records, and a
    // plain tag; a Nikon file whose ColorBalance is at 0602, which no
    // measured file holds, and whose LensData is at a plain version.
    let mut sony = TiffBuilder::new(Order::Little);
    let (ifd0, exif, makernote) = (sony.ifd(), sony.ifd(), sony.ifd());
    sony.ascii(ifd0, 0x010F, "SONY");
    sony.exif(ifd0, exif);
    sony.undefined(makernote, 0x9050, &[0; 8])
        .undefined(makernote, 0x9400, &[0; 8])
        .byte(makernote, 0x201B, &[3]);
    sony.undefined_ifd(exif, 0x927C, makernote);
    let (block, _) = nikon_makernote_with(Order::Big, [0x02, 0x11], None, |inner, ifd| {
        inner
            .undefined(ifd, 0x0097, b"0602 colors")
            .undefined(ifd, 0x0098, b"0101 a lens");
    });
    let mut nikon = TiffBuilder::new(Order::Big);
    let (ifd0, exif) = (nikon.ifd(), nikon.ifd());
    nikon.ascii(ifd0, 0x010F, "NIKON CORPORATION");
    nikon.exif(ifd0, exif);
    let blob = nikon.blob(&block);
    nikon.undefined_blob(exif, 0x927C, blob);

    let mut tally = DecipheredTally::default();
    for bytes in [sony.build().bytes, nikon.build().bytes] {
        tally.record(&CameraFile::from_bytes(&bytes).unwrap());
    }
    assert_eq!(tally.deciphered, BTreeMap::from([(0x9050, 1), (0x9400, 1)]));
    assert_eq!(
        tally.unsupported,
        BTreeMap::from([((0x0097, "0602".to_owned()), 1)])
    );
    assert!(tally.failed.is_empty());
}
