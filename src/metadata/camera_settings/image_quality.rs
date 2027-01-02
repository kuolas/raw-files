// SPDX-License-Identifier: GPL-3.0-or-later

//! How the camera recorded a picture: its [`RawImageSize`],
//! [`RawCompression`], [`JpegQuality`], [`JpegCompression`] and [`ColorSpace`].
//!
//! [`CameraSettings`](crate::CameraSettings) gives each for a file through
//! a getter of its own, such as
//! [`raw_image_size`](crate::CameraSettings::raw_image_size).

use std::fmt;

/// The raw size the camera was set to. Its size in pixels is
/// [`Metadata::raw_size`](crate::Metadata::raw_size).
///
/// `RawImageSize` is `#[non_exhaustive]`, so match on it with a wildcard arm.
/// It orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "Large", "Medium" and "Small".
///
/// # Examples
///
/// ```
/// use raw_files::RawImageSize;
///
/// assert_eq!(RawImageSize::Large.name(), "Large");
/// assert_eq!(RawImageSize::Small.to_string(), "Small");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RawImageSize {
    /// The large raw size, the camera's largest.
    Large,
    /// The medium raw size.
    Medium,
    /// The small raw size.
    Small,
}

impl RawImageSize {
    /// The size's name, for an information panel: "Large", "Medium" or
    /// "Small".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            RawImageSize::Large => "Large",
            RawImageSize::Medium => "Medium",
            RawImageSize::Small => "Small",
        }
    }
}

impl fmt::Display for RawImageSize {
    /// Writes [`name`](RawImageSize::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The color space the camera was set to.
///
/// Exif's ColorSpace names sRGB alone; for any other color space it says
/// "uncalibrated". A file in Adobe RGB then names it in its
/// Interoperability IFD, with the index `R03` of a DCF option file, so
/// "uncalibrated" with that index is [`AdobeRgb`](Self::AdobeRgb), and
/// "uncalibrated" with another index, or none, is `None`. That the index
/// means Adobe RGB is from ExifTool's published documentation of the tag,
/// read as documentation, and the camera files checked agree.
///
/// Canon's raw files do not follow it. Their index, where they have one, is `R98`
/// whatever the color space, and Canon's MakerNote names Adobe RGB
/// ([`CameraSettings::color_space`](crate::CameraSettings::color_space)).
///
/// `ColorSpace` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds. Its [`name`](Self::name)s,
/// which `Display` writes too, are "sRGB" and "Adobe RGB".
///
/// # Examples
///
/// ```
/// use raw_files::ColorSpace;
///
/// assert_eq!(ColorSpace::Srgb.name(), "sRGB");
/// assert_eq!(ColorSpace::AdobeRgb.to_string(), "Adobe RGB");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ColorSpace {
    /// sRGB.
    Srgb,
    /// Adobe RGB.
    AdobeRgb,
}

impl ColorSpace {
    /// The color space's name, for an information panel: "sRGB" or "Adobe
    /// RGB".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            ColorSpace::Srgb => "sRGB",
            ColorSpace::AdobeRgb => "Adobe RGB",
        }
    }
}

impl fmt::Display for ColorSpace {
    /// Writes [`name`](ColorSpace::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// How the raw data is compressed, in words that fit any maker, each
/// maker's finer kinds folded in:
///
/// - stored as it is, TIFF's code 1 and Nikon's uncompressed raws, those
///   reduced to 12 bits and those packed into 12 or 14 bits, and the packed
///   raws of Sony's DSLR-A850 and A900:
///   [`Uncompressed`](Self::Uncompressed);
/// - compressed with no loss, Nikon's and Sony's lossless compressed raws,
///   the raws of Sony's DSLR-A100 to A390, Canon's RAW in a CR3, the raw data of a
///   CR2, and a DNG's lossless JPEG and Deflate:
///   [`Lossless`](Self::Lossless);
/// - compressed with a loss, Nikon's two lossy compressed forms, Sony's
///   compressed raw, the ILCE-7M5's compressed and compressed HQ raws,
///   Canon's C-RAW in a CR3, and a DNG's JPEG with loss:
///   [`Lossy`](Self::Lossy);
/// - Nikon's High Efficiency raws: [`HighEfficiency`](Self::HighEfficiency),
///   the smaller files of the two, and
///   [`HighEfficiencyStar`](Self::HighEfficiencyStar), marked with a star,
///   the higher quality.
///
/// A maker's code is named where it is in a list that its published
/// documentation gives and that the measured files agree with, as the
/// [decision to read the metadata from the standard tags](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr011-metadata-from-standard-tags.md)
/// says; any other code gives `None`. Two files' values come from no code:
///
/// - the DSLR-A100 records none, and its raw data has a single, lossless coding;
/// - the code of a CR2 means JPEG of any kind, and the header of the JPEG says that
///   it is lossless.
///
/// `RawCompression` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. It orders as its variants are listed, and a new variant is added
/// after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Uncompressed",
/// "Lossless compressed", "Lossy compressed", "High efficiency" and "High
/// efficiency*".
///
/// # Examples
///
/// ```
/// use raw_files::RawCompression;
///
/// assert_eq!(RawCompression::Lossless.name(), "Lossless compressed");
/// assert_eq!(RawCompression::HighEfficiencyStar.to_string(), "High efficiency*");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum RawCompression {
    /// The raw data is stored without compression, though it may be packed.
    Uncompressed,
    /// The raw data is compressed without loss.
    Lossless,
    /// The raw data is compressed with a loss.
    Lossy,
    /// Nikon's High Efficiency compression, the smaller files of its two.
    HighEfficiency,
    /// Nikon's High Efficiency compression marked with a star, the higher
    /// quality of its two.
    HighEfficiencyStar,
}

impl RawCompression {
    /// The compression's name, for an information panel, such as
    /// "Lossless compressed"; the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            RawCompression::Uncompressed => "Uncompressed",
            RawCompression::Lossless => "Lossless compressed",
            RawCompression::Lossy => "Lossy compressed",
            RawCompression::HighEfficiency => "High efficiency",
            RawCompression::HighEfficiencyStar => "High efficiency*",
        }
    }
}

impl fmt::Display for RawCompression {
    /// Writes [`name`](RawCompression::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The quality step of a JPEG the camera wrote, in its maker's own words.
///
/// The makers cut the ladder from small files to fine detail into
/// different steps, so each keeps its own names, as variants of one enum:
///
/// - Nikon's steps, from its Quality text: [`Basic`](Self::Basic),
///   [`Normal`](Self::Normal) and [`Fine`](Self::Fine);
/// - Sony's steps: [`Light`](Self::Light), [`Standard`](Self::Standard),
///   [`Fine`](Self::Fine) and [`ExtraFine`](Self::ExtraFine), and on its
///   older compacts [`Economy`](Self::Economy), [`Standard`](Self::Standard),
///   [`Fine`](Self::Fine) and [`SuperFine`](Self::SuperFine);
/// - Canon's steps: [`Economy`](Self::Economy), [`Normal`](Self::Normal),
///   [`Fine`](Self::Fine) and [`SuperFine`](Self::SuperFine).
///
/// The variants are listed so that each maker's ladder runs from its
/// smallest files to its finest detail, and `JpegQuality` orders as they
/// are listed. So two steps of one maker compare as their ladder ranks
/// them, Nikon's [`Basic`](Self::Basic) below its [`Fine`](Self::Fine).
/// Across makers the order is only the list's: Nikon's or Canon's
/// [`Normal`](Self::Normal) and Sony's [`Standard`](Self::Standard) say
/// nothing of each other's size or detail.
///
/// A maker's code is named where it is in a list that its published
/// documentation gives and that the measured files agree with, as the
/// [decision to read the metadata from the standard tags](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr011-metadata-from-standard-tags.md)
/// says; any other code gives `None`.
///
/// `JpegQuality` is `#[non_exhaustive]`, so match on it with a wildcard
/// arm. A new variant is added where its maker's ladder puts it, between
/// the existing ones if need be, so two steps keep the order once observed
/// between them. Its [`name`](Self::name)s, which `Display` writes too,
/// are "Economy", "Light", "Basic", "Standard", "Normal", "Fine", "Super
/// fine" and "Extra fine".
///
/// # Examples
///
/// ```
/// use raw_files::JpegQuality;
///
/// assert_eq!(JpegQuality::ExtraFine.name(), "Extra fine");
/// assert_eq!(JpegQuality::Normal.to_string(), "Normal");
/// // Within one maker's ladder, the order ranks the steps.
/// assert!(JpegQuality::Basic < JpegQuality::Fine);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum JpegQuality {
    /// Canon's economy step, and Sony's on its older compacts, the smallest of
    /// their files.
    Economy,
    /// Sony's light step, the smallest of its files.
    Light,
    /// Nikon's basic step, the smallest of its files.
    Basic,
    /// Sony's standard step.
    Standard,
    /// Nikon's and Canon's normal step.
    Normal,
    /// Nikon's, Sony's and Canon's fine step.
    Fine,
    /// Canon's superfine step, its finest, and Sony's super fine step, the finest of
    /// its older compacts.
    SuperFine,
    /// Sony's extra fine step, its finest.
    ExtraFine,
}

impl JpegQuality {
    /// The step's name, for an information panel, such as "Extra fine";
    /// the type's docs list them all.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            JpegQuality::Economy => "Economy",
            JpegQuality::Light => "Light",
            JpegQuality::Basic => "Basic",
            JpegQuality::Standard => "Standard",
            JpegQuality::Normal => "Normal",
            JpegQuality::Fine => "Fine",
            JpegQuality::SuperFine => "Super fine",
            JpegQuality::ExtraFine => "Extra fine",
        }
    }
}

impl fmt::Display for JpegQuality {
    /// Writes [`name`](JpegQuality::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// How Nikon's JPEG compression was set: for a file size kept even across
/// pictures, or for the best quality each picture allows.
///
/// The D600's menu names the two "size priority" and "optimal quality",
/// and the Z bodies mark optimal quality with a star beside the JPEG
/// quality step.
///
/// `JpegCompression` is `#[non_exhaustive]`, so match on it with a
/// wildcard arm. It orders as its variants are listed, and a new variant is
/// added after the existing ones, so an order once observed holds. Its
/// [`name`](Self::name)s, which `Display` writes too, are "Size priority"
/// and "Optimal quality".
///
/// # Examples
///
/// ```
/// use raw_files::JpegCompression;
///
/// assert_eq!(JpegCompression::SizePriority.name(), "Size priority");
/// assert_eq!(JpegCompression::OptimalQuality.to_string(), "Optimal quality");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum JpegCompression {
    /// Compressed so that the files keep about the same size.
    SizePriority,
    /// Compressed for the best quality each picture allows, the Z bodies'
    /// starred step.
    OptimalQuality,
}

impl JpegCompression {
    /// The compression's name, for an information panel: "Size priority"
    /// or "Optimal quality".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            JpegCompression::SizePriority => "Size priority",
            JpegCompression::OptimalQuality => "Optimal quality",
        }
    }
}

impl fmt::Display for JpegCompression {
    /// Writes [`name`](JpegCompression::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
