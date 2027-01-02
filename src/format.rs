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
/// assert_eq!(Format::from_extension("dng"), Some(Format::Dng));
/// assert_eq!(Format::from_extension("gpr"), Some(Format::Dng));
/// assert_eq!(Format::from_extension("CR3"), Some(Format::Cr3));
/// assert_eq!(Format::from_extension("cr2"), Some(Format::Cr2));
/// assert_eq!(Format::Nef.to_string(), "Nikon NEF");
/// assert_eq!(Format::Arw.to_string(), "Sony ARW");
/// assert_eq!(Format::Jpeg.to_string(), "JPEG");
/// assert_eq!(Format::Tiff.to_string(), "TIFF");
/// assert_eq!(Format::Dng.to_string(), "DNG");
/// assert_eq!(Format::Cr3.to_string(), "Canon CR3");
/// assert_eq!(Format::Cr2.to_string(), "Canon CR2");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Format {
    /// Nikon NEF, including the NRW files of Coolpix cameras: a TIFF file
    /// whose first directory's Make names Nikon.
    ///
    /// Two kinds of TIFF file with that Make are not NEF files: a DNG
    /// ([`Dng`](Self::Dng)), and a TIFF picture ([`Tiff`](Self::Tiff)),
    /// whose first directory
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
    /// orientation; from a Nikon, a Sony or a Canon camera, also what its
    /// MakerNote records, as in a NEF, an ARW or a CR3: what the Exif segment
    /// lacks. The camera settings are among it, and the white balance setting, finer
    /// than the Exif segment's. Its image size is the size of the picture, and
    /// it has no raw size.
    ///
    /// Its focus point comes from the MakerNote of a Nikon camera, placed
    /// on the picture on a crop mode, of a Sony camera, as in an ARW, or of a
    /// Canon camera, as in a CR3. It is given only when its frame has the picture's shape.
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
    /// and, from a Nikon, a Sony or a Canon camera, what its MakerNote adds. Its
    /// image size is the size of the picture, and it has no raw size. It
    /// has no JPEG quality or JPEG compression, since it holds no JPEG the
    /// camera wrote.
    ///
    /// Its focus point comes from the MakerNote, as a JPEG's does, and is
    /// given only when its frame has the picture's shape.
    Tiff,
    /// DNG: Adobe's Digital Negative, a raw format with a published
    /// specification. Cameras, phones, drones and scanners write it, and
    /// converters write it from other makers' raw files. It is a TIFF file
    /// whose first directory holds DNGVersion, whatever its Make.
    ///
    /// Of its raw data, raw-files decodes the mosaics and the linear raw of whole
    /// numbers of 8 to 16 bits, uncompressed or as lossless JPEG. For any other,
    /// [`CameraFile::read_raw_image`](crate::CameraFile::read_raw_image)
    /// gives an error of kind
    /// [`Unsupported`](crate::ErrorKind::Unsupported) that names the layout. The
    /// previews, the metadata and the entries read all the same, and
    /// [`CameraFile::raw_frames`](crate::CameraFile::raw_frames) lists the raw
    /// images.
    ///
    /// Its previews are the JPEGs it holds, and the ones it stores as
    /// uncompressed 8-bit RGB pixels
    /// ([`PreviewFormat::Rgb8`](crate::PreviewFormat::Rgb8)). Many files
    /// hold none. These are no previews:
    ///
    /// - a smaller copy of the raw data, which holds the camera's own colors;
    /// - a picture stored as uncompressed YCbCr or 16-bit grayscale;
    /// - another rendering of the picture, which the specification has a
    ///   program show only when asked for it.
    ///
    /// Its metadata is what its standard tags record. A DNG may keep Exif's
    /// tags, such as the exposure, in its first directory. A tag is read there
    /// where the Exif directory does not hold it. Its raw size is that of
    /// the first directory that says it holds the raw data at its full size
    /// and gives its width and height. Of a file made from
    /// a Nikon, a Sony or a Canon raw file, the camera's MakerNote is read too, in
    /// the private data, where Adobe's software keeps it, or else under Exif's own
    /// tag. It gives what it gives in the original file, and the focus point where
    /// its frame has the shape of the DNG's picture. The settings that raw-files
    /// finds by Nikon's firmware version are not given, since the software
    /// overwrites it: the menu settings and the diffraction compensation of some Z
    /// bodies. No other DNG gives a focus point.
    ///
    /// A file in the 64-bit form of TIFF, BigTIFF, which the specification has
    /// for files over 4 GiB, opens too. No measured file has that form, so it is
    /// checked on built files alone. A BigTIFF file that is no DNG is of no format
    /// raw-files reads.
    ///
    /// A JPEG file named `.dng`, as some phones write, is of the format
    /// [`Jpeg`](Self::Jpeg).
    ///
    /// The raw files of GoPro's cameras, named `.gpr`, are DNG files by their
    /// content. No measured one holds a preview. Their raw data is compressed as
    /// VC-5, which raw-files does not decode.
    Dng,
    /// Canon CR3, the raw files of Canon's cameras since 2018, the EOS R bodies
    /// among them.
    ///
    /// It is built from boxes, as MP4 and HEIF files are, and not from the
    /// directories of a TIFF file. Its first box names the brand `crx `, and the
    /// version text in Canon's own box starts with `CanonCR3`. Another movie or
    /// picture built from boxes is of no format raw-files reads.
    ///
    /// It gives its previews, up to three JPEGs: a thumbnail, a preview and the
    /// full-size picture. A file taken with HDR PQ on holds these pictures as HEVC,
    /// and gives none. What decodes such a picture lies in another box, so its
    /// bytes alone are no picture.
    ///
    /// It gives the entries of its four directories: IFD0, the Exif and the GPS
    /// IFD, and Canon's MakerNote. Its metadata is what the standard tags of the
    /// first three record, its XMP packet, the size and the compression of its
    /// raw data, and, from the MakerNote, the lens's identifier, how the camera was
    /// set, how it processed the picture and the state it was in, such as its
    /// temperature, and the areas it focused on.
    ///
    /// Its raw data is in a compression of Canon's own, CRX, which raw-files does
    /// not decode.
    ///
    /// [`CameraFile::boxes`](crate::CameraFile::boxes) lists its boxes, and
    /// [`CameraFile::read_box`](crate::CameraFile::read_box) reads one.
    Cr3,
    /// Canon CR2, the raw files of Canon's cameras before CR3: its DSLRs from 2004
    /// on, the first EOS M bodies and many PowerShots.
    ///
    /// It is a little-endian TIFF file with eight bytes of Canon's own after the TIFF
    /// header: `CR`, the version 2.0, and where the directory of the raw data lies. It
    /// is told by that header, whatever its Make. A file named `.cr2` that has a DNG's
    /// content is a DNG ([`Dng`](Self::Dng)).
    ///
    /// Its previews to show are JPEGs: a thumbnail, and a picture that on many files has the
    /// size of the photo. Some compacts and EOS M bodies keep a third between the two,
    /// of up to 1620 by 1080.
    ///
    /// One more preview is pixels: a small picture of the sensor's own values, at most
    /// 670 pixels wide on the files measured. It is not ready to show
    /// ([`PreviewFormat::is_ready_to_show`](crate::PreviewFormat::is_ready_to_show)).
    ///
    /// Its metadata is what its standard tags, its XMP packet and Canon's MakerNote record.
    /// Its entries are those of every directory, the MakerNote among them.
    ///
    /// Its raw data is a lossless JPEG. raw-files decodes it where it is a mosaic, and not
    /// yet where it is one of Canon's small raws, sRAW and mRAW.
    Cr2,
}

impl Format {
    /// Every format, in a fixed order.
    ///
    /// Detection tries the formats in this order, asking only those that
    /// the file's container, TIFF, JPEG or boxes, can hold.
    #[must_use]
    pub fn all() -> &'static [Format] {
        &[
            Format::Nef,
            Format::Arw,
            Format::Jpeg,
            Format::Tiff,
            Format::Dng,
            Format::Cr3,
            Format::Cr2,
        ]
    }

    /// The name of the format as a person would say it, for example in a
    /// file picker: "Nikon NEF".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Format::Nef => "Nikon NEF",
            Format::Arw => "Sony ARW",
            Format::Jpeg => "JPEG",
            Format::Tiff => "TIFF",
            Format::Dng => "DNG",
            Format::Cr3 => "Canon CR3",
            Format::Cr2 => "Canon CR2",
        }
    }

    /// The file extensions that files of this format carry, in lower case and
    /// without the leading dot.
    #[must_use]
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Format::Nef => &["nef", "nrw"],
            Format::Arw => &["arw", "srf", "sr2", "arq"],
            Format::Jpeg => &["jpg", "jpeg"],
            Format::Tiff => &["tif", "tiff"],
            Format::Dng => &["dng", "gpr"],
            Format::Cr3 => &["cr3"],
            Format::Cr2 => &["cr2"],
        }
    }

    /// Whether files of this format hold a camera's raw sensor data, as NEF,
    /// ARW, DNG, CR3 and CR2 files do and JPEG and TIFF files do not.
    ///
    /// A program that treats raw files and other images apart, such as a
    /// browser that pairs a raw file with the JPEG of the same shot, can ask
    /// this instead of matching every variant of this `#[non_exhaustive]`
    /// enum, which may gain formats that hold no raw data. It is `true` for
    /// NEF, ARW, DNG, CR3 and CR2, and `false` for JPEG and TIFF. It says nothing of the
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
            Format::Nef | Format::Arw | Format::Dng | Format::Cr3 | Format::Cr2 => true,
            Format::Jpeg | Format::Tiff => false,
        }
    }

    /// The format whose files carry the given extension, if any.
    ///
    /// The comparison ignores case, and the extension may be given with or
    /// without its leading dot: `"NEF"`, `".nef"` and `"nef"` all name the
    /// same format. A format can have several extensions: `"gpr"`, of GoPro's
    /// cameras, names [`Dng`](Self::Dng), as `"dng"` does. Anything else,
    /// including the empty string and a lone dot, gives `None`.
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
mod tests;
