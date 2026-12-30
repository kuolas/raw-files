// SPDX-License-Identifier: GPL-3.0-or-later

//! The types of the boxes raw-files reads, so that a lookup says what it looks
//! for.
//!
//! A file such as a Canon CR3 is built from boxes, each a
//! [`FileBox`](crate::FileBox) with a type of four characters. Each constant
//! here is one such type, named after its characters: `iso::MOOV` is `moov`.
//!
//! | Module | Whose boxes |
//! |---|---|
//! | [`iso`] | Those that ISO/IEC 14496-12 defines, the standard that MP4 and HEIF files follow too |
//! | [`canon`] | Canon's own, in CR3 files |
//! | [`extended`] | The boxes of type `uuid`, told apart by 16 bytes more |
//!
//! The modules keep apart what capitals would hide: `free` is a box of the
//! standard's, and `CRAW` one of Canon's.
//!
//! A type has a constant when raw-files itself looks for it. A program writes
//! any other as [`BoxType::new(*b"mdat")`](crate::BoxType::new).
//!
//! A maker's boxes have constants, though its [`tags`](crate::tags) have none.
//! A tag is a number, whose name would come from another reader. The type of a
//! box is a name already, and the file writes it.
//!
//! # Examples
//!
//! Find the box that holds the tracks of a CR3 file:
//!
//! ```no_run
//! use raw_files::{CameraFile, box_types};
//!
//! fn main() -> raw_files::Result<()> {
//!     let file = CameraFile::open("IMG_0001.CR3")?;
//!     for file_box in file.boxes() {
//!         if file_box.box_type() == box_types::iso::MOOV {
//!             println!("{} boxes inside moov", file_box.children().len());
//!         }
//!     }
//!     Ok(())
//! }
//! ```

/// Declares a module of box types, from one row per type: its four characters,
/// its constant and what the box holds. So no type is written twice.
macro_rules! box_types {
    (
        $(#[$meta:meta])*
        $module:ident {
            $($characters:literal $constant:ident $holds:literal,)*
        }
    ) => {
        $(#[$meta])*
        pub mod $module {
            use crate::BoxType;

            $(
                #[doc = $holds]
                pub const $constant: BoxType = BoxType::new(*$characters);
            )*

            /// Every constant of the module, with its name.
            #[cfg(test)]
            pub(crate) const ALL: &[(&str, BoxType)] =
                &[$((stringify!($constant), $constant)),*];
        }
    };
}

box_types! {
    /// The types that ISO/IEC 14496-12 defines. The clause of the standard's
    /// edition of 2026 is given with each.
    iso {
        b"co64" CO64 "`co64`, where the data of a track starts, in 64 bits (8.7.5).",
        b"dinf" DINF "`dinf`, which says where the data of a track is (8.7.1).",
        b"dref" DREF "`dref`, the list of the files that hold the data of a track (8.7.2).",
        b"ftyp" FTYP "`ftyp`, the first box of a file, which names the kind of file it is (5.2).",
        b"mdia" MDIA "`mdia`, what a track holds and how (8.4.1).",
        b"minf" MINF "`minf`, inside `mdia`, what depends on the kind of track (8.4.4).",
        b"moov" MOOV "`moov`, the tracks of the file and what is said of them (8.2.1).",
        b"stbl" STBL "`stbl`, the tables that say where the data of a track lies (8.5.1).",
        b"stco" STCO "`stco`, where the data of a track starts, in 32 bits (8.7.5).",
        b"stsd" STSD "`stsd`, the descriptions of how the data of a track is coded (8.5.2).",
        b"stsz" STSZ "`stsz`, the size of each sample of a track (8.7.3).",
        b"stz2" STZ2 "`stz2`, the same for small sizes, in 4, 8 or 16 bits (8.7.3).",
        b"trak" TRAK "`trak`, one track (8.3.1).",
        b"uuid" UUID "`uuid`, a box that a company defines, which 16 bytes more name (4.2.2).",
    }
}

box_types! {
    /// The types of Canon's own boxes, in CR3 files. Canon publishes no
    /// description of them. What each holds comes from the
    /// [notes on CR3](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/container-and-previews.md).
    canon {
        b"CCTP" CCTP "`CCTP`, a box for each track, with the track's number.",
        b"CDI1" CDI1 "`CDI1`, inside `CRAW`, the rectangles of a raw image.",
        b"CMP1" CMP1 "`CMP1`, inside `CRAW`, the size of a raw image and how it is compressed.",
        b"CMT1" CMT1 "`CMT1`, a TIFF structure with what a TIFF file keeps in IFD0.",
        b"CMT2" CMT2 "`CMT2`, a TIFF structure with what a TIFF file keeps in the Exif IFD.",
        b"CMT3" CMT3 "`CMT3`, a TIFF structure with Canon's MakerNote.",
        b"CMT4" CMT4 "`CMT4`, a TIFF structure with what a TIFF file keeps in the GPS IFD.",
        b"CNCV" CNCV "`CNCV`, a text that names the format and its version.",
        b"CRAW" CRAW "`CRAW`, inside `stsd`, how one picture is coded.",
        b"CTMD" CTMD "`CTMD`, inside `stsd`, how the timed metadata is stored: as records.",
        b"HEVC" HEVC "`HEVC`, inside `CRAW`, what decodes a full-size picture stored as HEVC.",
        b"JPEG" JPEG "`JPEG`, inside `CRAW`, which says that a full-size picture is a JPEG.",
        b"PRVW" PRVW "`PRVW`, the preview: a JPEG, or boxes where the picture is HEVC.",
        b"THMB" THMB "`THMB`, the thumbnail: a JPEG, or boxes where the picture is HEVC.",
    }
}

/// The 16 bytes that say which box a `uuid` box is, as
/// [`FileBox::extended_type`](crate::FileBox::extended_type) gives them. The
/// file has no name for these boxes, so the names are raw-files' own.
pub mod extended {
    /// Canon's box inside `moov`, which holds the version text, the metadata
    /// and the thumbnail of a CR3 file:
    /// `85c0b687-820f-11e0-8111-f4ce462b6a48`.
    pub const CANON: [u8; 16] = [
        0x85, 0xC0, 0xB6, 0x87, 0x82, 0x0F, 0x11, 0xE0, 0x81, 0x11, 0xF4, 0xCE, 0x46, 0x2B, 0x6A,
        0x48,
    ];

    /// The box that holds the preview of a CR3 file, in a `PRVW` box:
    /// `eaf42b5e-1c98-4b88-b9fb-b7dc406e4d16`.
    pub const CANON_PREVIEW: [u8; 16] = [
        0xEA, 0xF4, 0x2B, 0x5E, 0x1C, 0x98, 0x4B, 0x88, 0xB9, 0xFB, 0xB7, 0xDC, 0x40, 0x6E, 0x4D,
        0x16,
    ];

    /// The box that holds the XMP packet of a file built from boxes, by the type
    /// that XMP's specification gives it: `be7acfcb-97a9-42e8-9c71-999491e3afac`.
    pub const XMP: [u8; 16] = [
        0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF,
        0xAC,
    ];
}

#[cfg(test)]
mod tests;
