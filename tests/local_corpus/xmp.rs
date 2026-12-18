// SPDX-License-Identifier: GPL-3.0-or-later

//! The tally of the XMP packets: how many files give one, and how many hold
//! one raw-files does not give, by why. Of the packets given, it counts the
//! ratings by variant and the IPTC Core values by name.

use std::collections::BTreeMap;
use std::fmt::{self, Write};
use std::io::{self, Read, Seek};

use raw_files::{CameraFile, Directory, FieldType, Rating, Xmp};

use crate::support::samples::iptc_core_given;
use crate::{XMP_PACKET, first_segment, jpeg_with_packet, nef_with_packet};

/// The XMP packets the files embed, in counts: the files whose packet
/// raw-files gives, and those that hold one it does not give, by why; of
/// the packets given, their ratings by variant and their IPTC Core values
/// by name. No property's value is kept, nor a number of stars.
#[derive(Default)]
pub(crate) struct XmpTally {
    /// Files whose packet the metadata gives.
    given: usize,
    /// Packets given, by their rating's variant: `rejected`, `unrated`,
    /// `stars`, or `none` where the packet gives no rating.
    ratings: BTreeMap<&'static str, usize>,
    /// Packets given that give each IPTC Core value, by its name, as
    /// `IptcCore`'s getter names it.
    iptc_core: BTreeMap<&'static str, usize>,
    /// Files that hold a packet the metadata does not give, by the message
    /// of the error reading or parsing it gives, its offset left out.
    not_given: BTreeMap<String, usize>,
    /// Raw and TIFF files whose IFD0 0x02BC is of a type other than BYTE
    /// or UNDEFINED, which gives no packet.
    other_type: usize,
}

impl XmpTally {
    /// Counts the packet of `file`. For a JPEG file, `whole` is the file's
    /// bytes, where the test finds the first XMP segment on its own; a raw
    /// or a TIFF file's packet is its IFD0 0x02BC entry, a value of four
    /// bytes or fewer counted apart, since the reader does not parse it.
    pub(crate) fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>, whole: Option<&[u8]>) {
        if let Some(xmp) = file.metadata().xmp() {
            self.given += 1;
            self.record_typed(xmp);
            return;
        }
        let parsed = match whole {
            Some(bytes) => match first_xmp_packet(bytes) {
                Some(packet) => Xmp::from_bytes(packet).map(drop),
                None => return,
            },
            None => {
                let Some(entry) = file.entries().entry(Directory::Ifd(0), 0x02BC) else {
                    return;
                };
                if !matches!(entry.field_type(), FieldType::Byte | FieldType::Undefined) {
                    self.other_type += 1;
                    return;
                }
                if entry.byte_range().is_none() {
                    // Four bytes or fewer, which the reader does not parse.
                    *self
                        .not_given
                        .entry("a value held in the entry itself".to_owned())
                        .or_default() += 1;
                    return;
                }
                file.read_value(&entry)
                    .and_then(|value| Xmp::from_bytes(value.as_bytes().unwrap_or_default()))
                    .map(drop)
            }
        };
        let message = match parsed {
            // Not expected: the test parses under the limits the file was
            // opened with.
            Ok(()) => "parses here, yet was not given".to_owned(),
            Err(error) => without_offset(&error),
        };
        *self.not_given.entry(message).or_default() += 1;
    }

    /// Counts the rating's variant and the IPTC Core values of a packet
    /// given.
    fn record_typed(&mut self, xmp: &Xmp) {
        let rating = match xmp.rating() {
            Some(Rating::Rejected) => "rejected",
            Some(Rating::Unrated) => "unrated",
            Some(Rating::Stars(_)) => "stars",
            None => "none",
        };
        *self.ratings.entry(rating).or_default() += 1;
        for name in iptc_core_given(xmp.iptc_core()) {
            *self.iptc_core.entry(name).or_default() += 1;
        }
    }

    pub(crate) fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(out, "XMP packets given: {}", self.given)?;
        writeln!(out, "XMP ratings by variant: {:?}", self.ratings)?;
        writeln!(
            out,
            "XMP IPTC Core values given, by name: {:?}",
            self.iptc_core
        )?;
        writeln!(out, "XMP packets not given, by why: {:?}", self.not_given)?;
        writeln!(
            out,
            "IFD0 0x02BC of a type other than BYTE or UNDEFINED: {}",
            self.other_type
        )?;
        Ok(())
    }
}

/// The message of `error`, without the offset its text ends with.
fn without_offset(error: &raw_files::Error) -> String {
    let text = error.to_string();
    match error.offset() {
        Some(offset) => text
            .strip_suffix(&format!(" at byte {offset}"))
            .unwrap_or(&text)
            .to_owned(),
        None => text,
    }
}

/// The packet of the first APP1 segment of the JPEG file `bytes` whose
/// payload starts with the XMP namespace and a zero byte, found by a walk
/// of the test's own over the segments before the scan; `None` when there
/// is none.
fn first_xmp_packet(bytes: &[u8]) -> Option<&[u8]> {
    const XMP_ID: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
    first_segment(bytes, |code, payload| {
        code == 0xE1 && payload.starts_with(XMP_ID)
    })
    .map(|payload| &payload[XMP_ID.len()..])
}

#[test]
fn the_xmp_tally_counts_the_packets_given_and_why_others_are_not() {
    let good = XMP_PACKET.as_bytes();
    // `</rdf:RDF>` written `</rdf:RDX>`: the end tags no longer match.
    let broken = XMP_PACKET.replace("</rdf:RDF>", "</rdf:RDX>");
    let broken = broken.as_bytes();
    let byte = 1;
    let long = 4;
    let files = [
        (nef_with_packet(byte, good), false),
        (nef_with_packet(7, broken), false),
        (nef_with_packet(long, &good[..good.len() / 4 * 4]), false),
        (nef_with_packet(byte, b"<a/>"), false),
        (jpeg_with_packet(Some(good)), true),
        (jpeg_with_packet(Some(broken)), true),
        (jpeg_with_packet(None), true),
    ];
    let mut tally = XmpTally::default();
    for (bytes, is_jpeg) in &files {
        let file = CameraFile::from_reader(io::Cursor::new(bytes.clone())).unwrap();
        assert_eq!(file.format().is_raw(), !is_jpeg);
        tally.record(&file, is_jpeg.then_some(&bytes[..]));
    }
    assert_eq!(tally.given, 2);
    assert_eq!(tally.ratings, BTreeMap::from([("stars", 2)]));
    assert!(tally.iptc_core.is_empty());
    assert_eq!(
        tally.not_given,
        BTreeMap::from([
            ("a value held in the entry itself".to_owned(), 1),
            ("an end tag does not match its start tag".to_owned(), 2),
        ])
    );
    assert_eq!(tally.other_type, 1);
    // The test's walk finds the packet where the library does.
    let jpeg = jpeg_with_packet(Some(good));
    assert_eq!(first_xmp_packet(&jpeg), Some(good));
    assert_eq!(first_xmp_packet(&jpeg_with_packet(None)), None);
}

#[test]
fn the_xmp_tally_counts_ratings_by_variant_and_iptc_core_values_by_name() {
    use raw_files::namespaces::{DC, PHOTOSHOP, XMP};
    let mut tally = XmpTally::default();
    for xmp in [
        Xmp::default().with_property(XMP, "Rating", "-1"),
        Xmp::default().with_property(XMP, "Rating", "0"),
        Xmp::default().with_property(XMP, "Rating", "0"),
        Xmp::default()
            .with_property(XMP, "Rating", "2.5")
            .with_property(DC, "creator", "Claude Monet")
            .with_property(PHOTOSHOP, "City", "Le Havre"),
        Xmp::default().with_property(DC, "creator", "Berthe Morisot"),
        Xmp::default().with_property(XMP, "Rating", "9"),
    ] {
        tally.record_typed(&xmp);
    }
    assert_eq!(
        tally.ratings,
        BTreeMap::from([("none", 2), ("rejected", 1), ("stars", 1), ("unrated", 2)])
    );
    assert_eq!(
        tally.iptc_core,
        BTreeMap::from([("city", 1), ("creators", 2)])
    );
}
