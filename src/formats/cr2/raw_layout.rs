// SPDX-License-Identifier: GPL-3.0-or-later

//! How a CR2 lays its raw samples out, by the header of the JPEG that holds them
//! (`docs/formats/cr2/raw-data.md`, section 1).
//!
//! The raw directory does not say it. Its one strip is a stream of lossless JPEG in
//! every public file. The stream has the same few segments in all of them, and five
//! shapes: by its components, their sampling and the bits of a sample.

use std::io::{Read, Seek};

use crate::error::{Error, Result};
use crate::formats::raw_decoder::lossless_jpeg::{Refusal, rows};
use crate::formats::raw_decoder::strips::{Strip, Strips};
use crate::formats::raw_decoder::{Layout, RawDirectory, unsupported};
use crate::io::Source;

/// The layout of the raw data that `raw` describes, read from `src`.
///
/// It is [`Layout::Unknown`] for data in several strips. No file shows how those would
/// share the stream.
///
/// # Errors
///
/// - `Unsupported` when the stream has another shape than the five, with a message that
///   names it;
/// - as for [`refusal`] when its headers cannot be read, and as for [`Strips::read`];
/// - `Io` when the reader fails.
pub(in crate::formats) fn layout<R: Read + Seek>(
    src: &mut Source<R>,
    raw: &RawDirectory,
) -> Result<Layout> {
    let strips = Strips::read(src, raw)?;
    let strip = strips.first();
    if strips.iter().count() > 1 {
        return Ok(Layout::Unknown);
    }
    let header = rows::header(src, strip)?.map_err(|refused| refusal(refused, strip))?;
    let components = header.components.iter();
    let sampling: Vec<(u8, u8)> = components.map(|component| component.sampling).collect();
    match (&sampling[..], header.precision) {
        ([(1, 1), (1, 1)], 12 | 14) | ([(1, 1), (1, 1), (1, 1), (1, 1)], 14) => {
            Ok(Layout::CanonMosaic)
        }
        ([(2, 1 | 2), (1, 1), (1, 1)], 15) => Ok(Layout::CanonSmallRaw),
        (_, bits) => {
            let sampled: Vec<String> = sampling
                .iter()
                .map(|(across, down)| format!("{across}x{down}"))
                .collect();
            Err(unsupported(&format!(
                "a CR2's, in lossless JPEG of {bits} bits with components sampled {}",
                sampled.join(", ")
            )))
        }
    }
}

/// The error of raw data whose JPEG, in `strip`, gives no samples because of `refused`.
///
/// It is `Malformed` where the headers do not hold together. The one stream is the whole
/// image, and its header tells what kind of image it is. So nothing of it is left to
/// give, as there is where one of several tiles is damaged. It is `Unsupported` where the
/// stream is a JPEG of another kind.
pub(in crate::formats) fn refusal(refused: Refusal, strip: Strip) -> Error {
    match refused {
        Refusal::Broken(at) => Error::malformed(
            "the headers of the raw data's JPEG do not hold together",
            strip.offset + at as u64,
        ),
        Refusal::AnotherKind => {
            unsupported("a CR2's, in JPEG of another kind than the lossless one with Huffman codes")
        }
    }
}
