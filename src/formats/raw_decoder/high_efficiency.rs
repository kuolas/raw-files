// SPDX-License-Identifier: GPL-3.0-or-later

//! The reader of Nikon's High Efficiency and High Efficiency\* raw data, a form
//! of JPEG XS (`docs/formats/nef/high-efficiency.md`, ADR029).
//!
//! One strip holds one stream. It starts with a header that is the same in every
//! measured file but for three numbers. Slices follow, each of up to 16
//! precincts. A precinct is four rows of the image, in eight packets. The parts,
//! in the order they are used:
//!
//! - [`header`] checks the stream's first 149 bytes.
//! - [`layout`] gives what the size of the image decides: how wide each band is,
//!   and how many precincts each slice has.
//! - [`packets`] follows the eight packets of a precinct by their lengths.
//!
//! Only the structure is read: [`check`] says whether the lengths hold together,
//! and decodes no sample.
//!
//! The module is compiled with the Cargo feature `jpeg-xs` alone.

mod header;
mod layout;
mod packets;

use std::io::{Read, Seek};

use self::layout::StreamLayout;
use self::packets::PrecinctHeader;
use super::strips::Strips;
use super::{RawDirectory, unsupported};
use crate::error::{Error, Result};
use crate::io::Source;

/// What a slice header starts with: its marker, and its length, which counts
/// itself and the slice's number.
const SLICE_START: [u8; 4] = [0xFF, 0x20, 0x00, 0x04];

/// The marker that ends the stream.
const END: [u8; 2] = [0xFF, 0x11];

/// Checks the structure of the stream that `raw` describes in `src`: its header,
/// then every slice, precinct and packet, followed by their lengths to the marker
/// that ends the stream.
///
/// A fault inside a slice is an error. That is for now: ADR029 makes it damage
/// on the image, and there is no image yet.
///
/// # Errors
///
/// - `Unsupported` when the data is in more than one strip, when the header is
///   not the measured one, and when the size is of a kind that no measured file
///   has ([`StreamLayout::new`]);
/// - `Malformed` when the header does not agree with the directory or the strip
///   ([`header::check`]), and, at the place where it is found, when a slice does
///   not start where the lengths say, a precinct or a packet runs past what holds
///   it, a number in their headers is out of its range, or the stream does not
///   end with the strip;
/// - as for [`Strips::read`];
/// - `Io` when the reader fails.
pub(super) fn check<R: Read + Seek>(src: &mut Source<R>, raw: &RawDirectory) -> Result<()> {
    let strips = Strips::read(src, raw)?;
    if strips.iter().count() != 1 {
        return Err(unsupported(
            "compressed as High Efficiency in more than one strip",
        ));
    }
    let strip = strips.first();
    header::check(src, strip, raw.size)?;
    let layout = StreamLayout::new(raw.size)?;
    let mut stream = Stream {
        src,
        at: strip.offset + header::LEN as u64,
        end: strip.offset + strip.len,
    };
    let mut precinct = Vec::new();
    for (number, precincts) in (0_u16..).zip(layout.slices()) {
        let at = stream.at;
        let start = stream.take::<6>()?;
        let [high, low] = number.to_be_bytes();
        let [a, b, c, d] = SLICE_START;
        if start != [a, b, c, d, high, low] {
            return Err(Error::malformed(
                "a slice of the raw data does not start where the lengths before it say",
                at,
            ));
        }
        for _ in 0..precincts {
            let at = stream.at;
            let header = PrecinctHeader::parse(stream.take()?);
            let header = header.map_err(|fault| fault.in_file(at))?;
            stream.take_into(header.len, at, &mut precinct)?;
            packets::follow(&precinct, &header, &layout)
                .map_err(|fault| fault.in_file(at + packets::PRECINCT_HEADER as u64))?;
        }
    }
    let at = stream.at;
    if stream.take()? != END || stream.at != stream.end {
        return Err(Error::malformed(
            "the raw data does not end where its lengths say",
            at,
        ));
    }
    Ok(())
}

/// The bytes of the strip, taken in order.
struct Stream<'a, R> {
    src: &'a mut Source<R>,
    /// Where the next byte is in the file, and where the strip ends.
    at: u64,
    end: u64,
}

impl<R: Read + Seek> Stream<'_, R> {
    /// The next `N` bytes.
    ///
    /// # Errors
    ///
    /// - `Malformed`, at the first of them, when the strip does not hold them;
    /// - `Io` when the reader fails.
    fn take<const N: usize>(&mut self) -> Result<[u8; N]> {
        let len = N as u64;
        let bytes = if len <= self.end - self.at {
            self.src.bytes(self.at, len)?
        } else {
            Vec::new()
        };
        let Ok(bytes) = bytes.try_into() else {
            return Err(Error::malformed(
                "the raw data is too short for its width and height",
                self.at,
            ));
        };
        self.at += len;
        Ok(bytes)
    }

    /// Reads the next `len` bytes into `buf`: those of the precinct whose header
    /// is at byte `header_at` of the file.
    ///
    /// # Errors
    ///
    /// - `Malformed`, at the header, when the strip does not hold them;
    /// - `Io` when the reader fails.
    fn take_into(&mut self, len: u32, header_at: u64, buf: &mut Vec<u8>) -> Result<()> {
        let len = u64::from(len);
        if len > self.end - self.at {
            return Err(Error::malformed(
                "a precinct of the raw data runs past the end of its strip",
                header_at,
            ));
        }
        self.src.read_into(self.at, len, buf)?;
        self.at += len;
        Ok(())
    }
}
