// SPDX-License-Identifier: GPL-3.0-or-later

//! Canon MakerNotes built in code, for the unit tests of Canon's reader and for
//! the integration tests, which put them into whole files
//! (`tests/support/canon_files.rs`).
//!
//! [`rf`] is laid out as a body with an RF lens writes one, and [`older`] as an
//! early DSLR does. The names, the texts and the serial number are made up.

use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// Writes a MakerNote's entries into a directory.
pub type Note = fn(&mut TiffBuilder, IfdId);

/// The tags of the entries that the notes here hold.
pub const CAMERA_SETTINGS: u16 = 0x0001;
pub const OWNER_NAME: u16 = 0x0009;
pub const SERIAL_NUMBER: u16 = 0x000C;
pub const SERIAL_NUMBER_FORMAT: u16 = 0x0015;
pub const FILE_INFO: u16 = 0x0093;
pub const LENS_MODEL: u16 = 0x0095;

/// The number of the RF lens of [`rf`].
pub const RF_NUMBER: u16 = 303;

/// The number of the EF lens of [`older`].
pub const EF_NUMBER: u16 = 45;

/// The serial number of [`older`], which has nine digits.
pub const SERIAL: u32 = 330_113_864;

/// A record of `count` SHORTs: number 0 is its length in bytes, `numbers` are each
/// at their place, and every other number is 0.
pub fn record(count: usize, numbers: &[(usize, u16)]) -> Vec<u16> {
    let mut record = vec![0; count];
    record[0] = u16::try_from(count * 2).unwrap();
    for &(place, number) in numbers {
        record[place] = number;
    }
    record
}

/// `text`, filled with NULs up to `len` bytes less the one the builder adds, as
/// Canon fills its texts.
pub fn padded(text: &str, len: usize) -> String {
    format!("{text:\0<width$}", width = len - 1)
}

/// The CameraSettings of a lens of 24 to 105 mm, whose number is `lens`, in
/// `units` to a millimeter.
pub fn settings(count: usize, lens: u16, units: u16) -> Vec<u16> {
    record(
        count,
        &[(22, lens), (23, 105 * units), (24, 24 * units), (25, units)],
    )
}

/// The MakerNote of a body with an RF lens: no serial number and no name of an
/// owner, and entries out of the order of their tags.
pub fn rf(tiff: &mut TiffBuilder, ifd: IfdId) {
    tiff.unsorted(ifd)
        .short(ifd, FILE_INFO, &record(91, &[(61, RF_NUMBER)]))
        .ascii(ifd, OWNER_NAME, &padded("", 32))
        .short(ifd, CAMERA_SETTINGS, &settings(73, 61182, 1))
        .ascii(ifd, LENS_MODEL, &padded("RF24-105mm F4 L IS USM", 138));
}

/// The MakerNote of an early DSLR: the serial number and the owner's name are here
/// alone, and there is no FileInfo.
pub fn older(tiff: &mut TiffBuilder, ifd: IfdId) {
    tiff.short(ifd, CAMERA_SETTINGS, &settings(46, EF_NUMBER, 1))
        .ascii(ifd, OWNER_NAME, &padded("Claude Monet", 32))
        .long(ifd, SERIAL_NUMBER, &[SERIAL])
        .long(ifd, SERIAL_NUMBER_FORMAT, &[0xA000_0000])
        .ascii(ifd, LENS_MODEL, &padded("EF24-105mm f/4L IS USM", 64));
}

/// `note` as a TIFF structure of its own, as the `CMT3` box of a CR3 holds one.
pub fn structure(note: Note) -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    note(&mut tiff, ifd);
    tiff.build().bytes
}
