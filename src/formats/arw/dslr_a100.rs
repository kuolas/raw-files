// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a DSLR-A100's file keeps what describes its raw data.
//!
//! It was the first body to write ARW files, and the only one whose file has no
//! directory for the raw data. Two tags of IFD0 lead to what stands in for it.
//! SubIFDs (0x014A) holds the offset of the data itself. DNGPrivateData
//! (0xC634) points at a block in Minolta's form ([`minolta_block`]), which gives
//! the data's length and size and the gains of the white balance.
//!
//! No tag gives the pattern of the color filter array. The samples of the one
//! public file show it, and it is that of the DSLR-A200, whose block is the
//! same but for its gains and settings (`docs/formats/arw/raw-data.md`, "The
//! DSLR-A100").
//!
//! [`minolta_block`]: super::minolta_block

use std::io::{Read, Seek};

use super::minolta_block::MinoltaBlock;
use super::private_pointer;
use crate::containers::tiff::Tree;
use crate::error::Result;
use crate::formats::raw_decoder::sony_arw1::{self, Stream};
use crate::formats::raw_decoder::strips::Strip;
use crate::geometry::Size;
use crate::io::Source;
use crate::raw_image::cfa_pattern::{CfaColor, CfaPattern};

/// The rule of IFD0's SubIFDs, which holds the offset of the raw data.
mod rules {
    use crate::containers::tiff::tags;
    use crate::containers::tiff::{FieldType, Held};

    pub(super) const DATA_OFFSET: Held<[u32; 1]> = Held::new(tags::SUB_IFDS, &[FieldType::Long]);
}

/// The size of the sensor's grid. The data holds one column more, which it
/// stores last.
const SENSOR: Size = Size {
    width: 3880,
    height: 2608,
};

/// What the block gives for the pattern, on the DSLR-A200 to A390 too, whose raw
/// directories say that it is this one: red, green, green, blue.
const PATTERN: u8 = 0;
const COLORS: [CfaColor; 4] = [
    CfaColor::Red,
    CfaColor::Green,
    CfaColor::Green,
    CfaColor::Blue,
];

/// The raw data of the DSLR-A100 file in `src` whose IFDs are `tree`. `None`
/// when a tag is missing, and when the block says anything else than that of
/// the measured file does, but for the gains and the length.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn raw_data<R: Read + Seek>(src: &mut Source<R>, tree: &Tree) -> Result<Option<Stream>> {
    let ifd0 = tree.ifd0();
    let (Some([data]), Some(pointer)) = (ifd0.held(rules::DATA_OFFSET), private_pointer(tree))
    else {
        return Ok(None);
    };
    let (Some(offset), Some(block)) = (
        ifd0.block().at(data.into()),
        ifd0.block().at(ifd0.order().u32(pointer).into()),
    ) else {
        return Ok(None);
    };
    let Some(block) = MinoltaBlock::read(src, block)? else {
        return Ok(None);
    };
    if (block.sensor, block.pattern) != (SENSOR, PATTERN)
        || u32::from(block.bit_depth) != sony_arw1::BIT_DEPTH
    {
        return Ok(None);
    }
    let tile = Size {
        width: 2,
        height: 2,
    };
    let (Some(len), Ok(pattern)) = (block.data_len, CfaPattern::new(tile, &COLORS)) else {
        return Ok(None);
    };
    Ok(Some(Stream {
        strip: Strip {
            offset,
            len: u64::from(len),
        },
        size: block.sensor,
        pattern,
        white_balance: block
            .white_balance
            .map(|[red, green, _, blue]| [red, green, blue].map(f64::from)),
        described_at: ifd0.offset(),
    }))
}
