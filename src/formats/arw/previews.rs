// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a Sony RAW file keeps its previews, and how the reader finds them.
//!
//! A Sony camera writes its JPEG previews into the IFDs of IFD0's chain,
//! never into a SubIFD:
//!
//! - IFD0 holds a medium one;
//! - IFD1 holds a thumbnail;
//! - IFD2 holds a full-size one, on bodies that write version 4.0 or later
//!   of Sony's file format.
//!
//! The SRF files of the earliest bodies are the exception: their IFD0
//! describes the raw data, and their only JPEG is in IFD1. On every other
//! body but the DSLR-A100, the raw data is in IFD0's one SubIFD. The shared
//! TIFF preview finder does all the work, over the whole tree
//! ([`parse_tiff`](crate::formats::parse_tiff)). Sony's MakerNote points at
//! no preview that the IFDs do not list, so no candidate is added. This
//! module holds no code of its own, only the tests of what the reader
//! finds.
//!
//! On the newest bodies the raw data can look like a preview. A lossless
//! raw is stored as tiles of lossless JPEG, and a medium or small raw is a
//! YCbCr image, as IFD2's JPEG is. The finder keeps them out by its test
//! for raw data ([`is_raw`](crate::formats::preview_finder::is_raw)), and
//! drops a lossless frame behind it.
//!
//! The sizes of each body's previews, and where the SRF files and the
//! DSLR-A100 keep their raw data, are in the ARW notes
//! (`docs/formats/arw/container-and-previews.md`, sections 1.3 and 4).

#[cfg(test)]
mod tests {
    use crate::containers::tiff::tags::{
        JPEG_INTERCHANGE_FORMAT, JPEG_INTERCHANGE_FORMAT_LENGTH, MAKE, NEW_SUBFILE_TYPE,
    };
    use crate::containers::tiff::{Block, walk};
    use crate::geometry::Size;
    use crate::io::Source;
    use crate::jpeg_stub::jpeg_stub;
    use crate::limits::Limits;
    use crate::preview::Preview;
    use crate::testing::size;
    use crate::tiff_builder::{IfdId, Order, TiffBuilder};
    use std::io::Cursor;

    /// Adds a stub JPEG of `width` by `height` to the file, and points
    /// `ifd`'s JPEGInterchangeFormat and JPEGInterchangeFormatLength at it.
    fn jpeg(builder: &mut TiffBuilder, ifd: IfdId, width: u16, height: u16) {
        let blob = builder.blob(&jpeg_stub(width, height, 0xC0));
        builder.long_blob(ifd, JPEG_INTERCHANGE_FORMAT, blob);
        builder.long_blob_len(ifd, JPEG_INTERCHANGE_FORMAT_LENGTH, blob);
    }

    #[test]
    fn parse_finds_the_jpegs_of_ifd0_and_of_ifd2_along_the_chain() {
        // IFD0 → IFD1 → IFD2, as Sony's newer bodies write them; IFD1
        // holds no JPEG here, so only the chain reaches IFD2's.
        let mut builder = TiffBuilder::new(Order::Little);
        let ifd0 = builder.ifd();
        let (ifd1, ifd2) = (builder.ifd(), builder.ifd());
        builder.ascii(ifd0, MAKE, "SONY");
        jpeg(&mut builder, ifd0, 1616, 1080);
        builder.long(ifd1, NEW_SUBFILE_TYPE, &[1]);
        jpeg(&mut builder, ifd2, 7008, 4672);
        builder.next(ifd0, Some(ifd1)).next(ifd1, Some(ifd2));
        let mut src = Source::new(Cursor::new(builder.build().bytes)).unwrap();
        let file_block = Block::file(src.len());
        let tree = walk(&mut src, &file_block, &Limits::default()).unwrap();

        let parsed = super::super::parse(&mut src, &tree, &Limits::default()).unwrap();
        let sizes: Vec<Size> = parsed.previews.iter().map(Preview::size).collect();
        assert_eq!(sizes, [size(1616, 1080), size(7008, 4672)]);
    }
}
