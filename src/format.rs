// SPDX-License-Identifier: GPL-3.0-or-later

//! The formats of the camera files raw-files reads: RAW files, and the
//! JPEG and TIFF pictures cameras write.

use std::fmt;

/// A format of the camera files raw-files can open: a RAW format, or JPEG
/// or TIFF, the formats of the pictures cameras write beside their raw
/// files or instead of them.
///
/// `Format` is `#[non_exhaustive]`: formats are added in later releases, so
/// match on it with a wildcard arm. It orders as its variants are listed,
/// and a new variant is added after the existing ones, so an order once
/// observed holds.
///
/// Opening a file never looks at its extension: the content is sniffed, so a
/// renamed file opens as what it is. [`from_extension`](Format::from_extension)
/// exists for file pickers and folder scans, which must decide what to offer
/// before opening anything.
///
/// # Examples
///
/// ```
/// use raw_files::Format;
///
/// assert_eq!(Format::from_extension(".NEF"), Some(Format::Nef));
/// assert_eq!(Format::from_extension(".ARW"), Some(Format::Arw));
/// assert_eq!(Format::from_extension("sr2"), Some(Format::Arw));
/// assert_eq!(Format::from_extension("jpg"), Some(Format::Jpeg));
/// assert_eq!(Format::from_extension("TIF"), Some(Format::Tiff));
/// assert_eq!(Format::Nef.to_string(), "Nikon NEF");
/// assert_eq!(Format::Arw.to_string(), "Sony ARW");
/// assert_eq!(Format::Jpeg.to_string(), "JPEG");
/// assert_eq!(Format::Tiff.to_string(), "TIFF");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Format {
    /// Nikon NEF, including the NRW files of Coolpix cameras: a TIFF file
    /// whose first directory's Make names Nikon.
    ///
    /// Two kinds of TIFF file with that Make are not NEF files: a DNG,
    /// and a TIFF picture ([`Tiff`](Self::Tiff)), whose first directory
    /// holds the picture itself, where a NEF's holds a small copy. Nor is
    /// a file whose first directory is stored in tiles, as no NEF's is.
    Nef,
    /// Sony ARW, with the SRF and SR2 files of Sony's earliest bodies and
    /// the ARQ pixel-shift composites made by Sony's software: a TIFF file
    /// whose first directory's Make names Sony, or names Hasselblad for
    /// the Sony-built Hasselblad bodies (the Lunar among them), which
    /// write Sony's structure.
    ///
    /// A DNG, a TIFF picture and a file whose first directory is stored
    /// in tiles are not ARW files, whatever their Make, as for
    /// [`Nef`](Self::Nef).
    Arw,
    /// JPEG: a JPEG file as a camera writes it beside its raw files or
    /// instead of them, or as an editor exports it. It holds no raw data.
    ///
    /// Its previews are the file itself and the smaller images it carries:
    /// the thumbnail of its Exif segment, a JPEG stream or, where it is
    /// stored uncompressed, its pixels
    /// ([`PreviewFormat::Rgb8`](crate::PreviewFormat::Rgb8)); the images
    /// its Multi-Picture Format (MPF) list holds after the main one; and,
    /// from a Nikon camera that writes one, such as the D70, the small
    /// preview of its MakerNote.
    ///
    /// Its metadata is what its Exif segment records, read as in a raw
    /// file: the camera, its serial number, the capture time, the
    /// exposure, the camera's settings, the lens, the software and the
    /// orientation; from a Nikon or a Sony camera, also what its MakerNote
    /// records, as in a NEF or an ARW: what the Exif segment lacks, the
    /// camera settings among it, and the white balance setting, finer than
    /// the Exif segment's. Its image size is the size of the picture, and
    /// it has no raw size.
    ///
    /// Its focus point comes from the MakerNote of a Nikon camera, placed
    /// on the picture on a crop mode, or of a Sony camera, as in an ARW. It
    /// is given only when its frame has the picture's shape.
    Jpeg,
    /// TIFF: a picture stored in a TIFF file, as some cameras write it in
    /// place of a JPEG, and as editors export it. The Exif standard calls
    /// a camera's an uncompressed file. It holds no raw data.
    ///
    /// The file's first directory holds the picture itself: grayscale,
    /// RGB, YCbCr or CMYK, with up to four samples beyond the colors',
    /// such as an alpha channel, all of 8, 16 or 32 bits, compressed or
    /// not, in strips, or in tiles unless it is grayscale. A raw file's
    /// first directory holds a small copy, and says so. A TIFF file of
    /// another kind, such as a bilevel or a palette one, is not of this
    /// format.
    ///
    /// Its previews are its picture and its thumbnail, as the pixels the
    /// file stores ([`PreviewFormat::Rgb8`](crate::PreviewFormat::Rgb8)),
    /// and the JPEGs it holds: from a Nikon camera that writes one, such as
    /// the D810, the small preview of its MakerNote. A picture stored as
    /// one JPEG stream is a JPEG preview. A picture whose pixels are not
    /// three 8-bit RGB samples, compressed in another way, in tiles, in
    /// planes of one sample each, or in strips that do not follow one
    /// another, is no preview, and the file still opens. Such a file may
    /// have no preview at all.
    ///
    /// Its metadata is read as a JPEG's: what its standard tags record,
    /// and, from a Nikon or a Sony camera, what its MakerNote adds. Its
    /// image size is the size of the picture, and it has no raw size. It
    /// has no JPEG quality or JPEG compression, since it holds no JPEG the
    /// camera wrote.
    ///
    /// Its focus point comes from the MakerNote, as a JPEG's does, and is
    /// given only when its frame has the picture's shape.
    Tiff,
}

impl Format {
    /// Every format, in a fixed order.
    ///
    /// Detection tries the formats in this order, asking only those that
    /// the file's container, TIFF or JPEG, can hold.
    pub fn all() -> &'static [Format] {
        &[Format::Nef, Format::Arw, Format::Jpeg, Format::Tiff]
    }

    /// The name of the format as a person would say it, for example in a
    /// file picker: "Nikon NEF".
    pub fn name(self) -> &'static str {
        match self {
            Format::Nef => "Nikon NEF",
            Format::Arw => "Sony ARW",
            Format::Jpeg => "JPEG",
            Format::Tiff => "TIFF",
        }
    }

    /// The file extensions that files of this format carry, in lower case and
    /// without the leading dot.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Format::Nef => &["nef", "nrw"],
            Format::Arw => &["arw", "srf", "sr2", "arq"],
            Format::Jpeg => &["jpg", "jpeg"],
            Format::Tiff => &["tif", "tiff"],
        }
    }

    /// Whether files of this format hold a camera's raw sensor data, as NEF
    /// and ARW files do and JPEG and TIFF files do not.
    ///
    /// A program that treats raw files and other images apart, such as a
    /// browser that pairs a raw file with the JPEG of the same shot, can ask
    /// this instead of matching every variant of this `#[non_exhaustive]`
    /// enum, which may gain formats that hold no raw data. It is `true` for
    /// NEF and ARW, and `false` for JPEG and TIFF. It says nothing of the
    /// container or of the codecs that compress the data: a NEF and a TIFF
    /// picture are both TIFF files.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Format;
    ///
    /// assert!(Format::Nef.is_raw());
    /// assert!(Format::from_extension("arw").is_some_and(Format::is_raw));
    /// assert!(!Format::Jpeg.is_raw());
    /// assert_eq!(Format::from_extension("jpg").map(Format::is_raw), Some(false));
    /// assert_eq!(Format::from_extension("tif").map(Format::is_raw), Some(false));
    /// ```
    #[must_use]
    pub fn is_raw(self) -> bool {
        // No wildcard arm: a format added later has to say here whether it
        // holds raw data.
        match self {
            Format::Nef | Format::Arw => true,
            Format::Jpeg | Format::Tiff => false,
        }
    }

    /// The format whose files carry the given extension, if any.
    ///
    /// The comparison ignores case, and the extension may be given with or
    /// without its leading dot: `"NEF"`, `".nef"` and `"nef"` all name the
    /// same format. Anything else, including the empty string and a lone dot,
    /// gives `None`.
    #[must_use]
    pub fn from_extension(ext: &str) -> Option<Format> {
        let ext = ext.strip_prefix('.').unwrap_or(ext);
        Format::all().iter().copied().find(|format| {
            format
                .extensions()
                .iter()
                .any(|known| known.eq_ignore_ascii_case(ext))
        })
    }
}

impl fmt::Display for Format {
    /// Writes [`name`](Format::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{assert_names, assert_ordered};

    #[test]
    fn every_format_name_is_the_one_documented_and_display_writes_it() {
        // The match has no wildcard arm, so a format added later does not
        // compile until it is named here, beside the list `all` must give.
        for &format in Format::all() {
            match format {
                Format::Nef | Format::Arw | Format::Jpeg | Format::Tiff => {}
            }
        }
        // `all` gives every format, in detection order, and that order is
        // the one the variants are declared in, which `Ord` follows.
        assert_eq!(
            Format::all(),
            &[Format::Nef, Format::Arw, Format::Jpeg, Format::Tiff]
        );
        assert_names(
            Format::all(),
            Format::name,
            &["Nikon NEF", "Sony ARW", "JPEG", "TIFF"],
        );
        assert_ordered(Format::all());
    }

    #[test]
    fn every_format_has_well_formed_extensions() {
        for format in Format::all() {
            assert!(!format.extensions().is_empty());
            for ext in format.extensions() {
                assert!(!ext.is_empty());
                assert_eq!(*ext, ext.to_ascii_lowercase());
                assert!(!ext.contains('.'));
            }
        }
    }

    #[test]
    fn extensions_are_those_of_each_formats_files() {
        assert_eq!(Format::Nef.extensions(), &["nef", "nrw"]);
        assert_eq!(Format::Arw.extensions(), &["arw", "srf", "sr2", "arq"]);
        assert_eq!(Format::Jpeg.extensions(), &["jpg", "jpeg"]);
        assert_eq!(Format::Tiff.extensions(), &["tif", "tiff"]);
    }

    #[test]
    fn is_raw_holds_for_nef_and_arw_and_not_for_jpeg_or_tiff() {
        assert!(Format::Nef.is_raw());
        assert!(Format::Arw.is_raw());
        assert!(!Format::Jpeg.is_raw());
        assert!(!Format::Tiff.is_raw());
    }

    #[test]
    fn from_extension_round_trips_every_listed_extension() {
        for &format in Format::all() {
            for ext in format.extensions() {
                assert_eq!(Format::from_extension(ext), Some(format));
                assert_eq!(Format::from_extension(&ext.to_uppercase()), Some(format));
                assert_eq!(Format::from_extension(&format!(".{ext}")), Some(format));
            }
        }
    }

    #[test]
    fn from_extension_rejects_everything_else() {
        for ext in [
            "", ".", "jp", "jpgx", ".jpe", "nef ", "..nef", "arw ", "..arw", "jpg ", "..jpg", "ti",
            "tifff", "tif ", "..tif",
        ] {
            assert_eq!(Format::from_extension(ext), None, "{ext:?}");
        }
    }
}
