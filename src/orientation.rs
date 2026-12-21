// SPDX-License-Identifier: GPL-3.0-or-later

//! Image orientation: how a viewer turns the stored pixels upright.

use std::fmt;

/// What a viewer must do to the stored pixels to show the image upright, as
/// the camera recorded it from its orientation sensor.
///
/// The stored preview is not rotated or flipped: the viewer applies this
/// itself. The variants are the eight values of the Exif `Orientation` tag,
/// numbered 1 to 8 in the variant docs, and carry the same names as the
/// `image` crate uses, so an application using it can map one to one.
///
/// `Orientation` is not `#[non_exhaustive]`: Exif defines exactly these eight
/// values. It orders as its variants are listed, by their Exif number, so
/// that orientations can key a map or be sorted.
///
/// As text, [`name`](Self::name) and [`Display`](fmt::Display), an
/// orientation says what a viewer does to the stored pixels, for an
/// information panel: "Rotate 90 degrees clockwise". `Debug` gives the
/// variant's name, `Rotate90`.
///
/// # Rotation and mirror
///
/// Each orientation is a turn clockwise, then a mirror left to right or
/// none, in that order. [`rotation_degrees`](Self::rotation_degrees) gives
/// the turn and [`is_mirrored`](Self::is_mirrored) the mirror:
///
/// | Variant | Exif | Rotation | Mirrored |
/// |---|---|---|---|
/// | [`NoTransforms`](Self::NoTransforms) | 1 | 0 | no |
/// | [`FlipHorizontal`](Self::FlipHorizontal) | 2 | 0 | yes |
/// | [`Rotate180`](Self::Rotate180) | 3 | 180 | no |
/// | [`FlipVertical`](Self::FlipVertical) | 4 | 180 | yes |
/// | [`Rotate90FlipH`](Self::Rotate90FlipH) | 5 | 90 | yes |
/// | [`Rotate90`](Self::Rotate90) | 6 | 90 | no |
/// | [`Rotate270FlipH`](Self::Rotate270FlipH) | 7 | 270 | yes |
/// | [`Rotate270`](Self::Rotate270) | 8 | 270 | no |
///
/// A mirror top to bottom, `FlipVertical`, is a turn of 180 degrees and a
/// mirror left to right. With the two parts, a program in another language
/// says what a viewer does without matching the eight variants, here in
/// French:
///
/// ```
/// use raw_files::Orientation;
///
/// fn en_francais(orientation: Orientation) -> String {
///     let turn = match orientation.rotation_degrees() {
///         0 => None,
///         degrees => Some(format!("pivoter de {degrees} degrés dans le sens horaire")),
///     };
///     let mirror = orientation.is_mirrored().then_some("retourner de gauche à droite");
///     match (turn, mirror) {
///         (None, None) => "aucun changement".to_owned(),
///         (Some(turn), None) => turn,
///         (None, Some(mirror)) => mirror.to_owned(),
///         (Some(turn), Some(mirror)) => format!("{turn}, puis {mirror}"),
///     }
/// }
///
/// assert_eq!(
///     en_francais(Orientation::Rotate90FlipH),
///     "pivoter de 90 degrés dans le sens horaire, puis retourner de gauche à droite"
/// );
/// assert_eq!(en_francais(Orientation::NoTransforms), "aucun changement");
/// ```
///
/// # Turning a point with the picture
///
/// A point of the stored pixels, such as the center of a
/// [`Focus`](crate::Focus), moves when a viewer turns the picture.
/// [`Focus::turned_by`](crate::Focus::turned_by),
/// [`FocusPoints::turned_by`](crate::FocusPoints::turned_by) and
/// [`PlacedFocusLayout::turned_by`](crate::PlacedFocusLayout::turned_by)
/// turn a focus, a list of points and a placed layout, the frame, each
/// center and each area together. To turn one on a preview, place it
/// there with its `scaled_to` first, then turn it.
///
/// A point of a caller's own takes its new place from the same two parts,
/// the turn first. The point and the stored size must be of one frame: for
/// a point of a focus, [`Focus::frame`](crate::Focus::frame), which may
/// differ from the image size, and on a preview, the preview's size:
///
/// ```
/// use raw_files::{Orientation, Point, Size};
///
/// /// Where `point`, which lies on the stored picture, is on the upright one.
/// fn upright(point: Point, stored: Size, orientation: Orientation) -> Point {
///     let Point { x, y } = point;
///     let Size { width, height } = stored;
///     let (x, y) = match orientation.rotation_degrees() {
///         90 => (height - y, x),
///         180 => (width - x, height - y),
///         270 => (y, width - x),
///         _ => (x, y),
///     };
///     // The mirror acts on the turned picture, so across its width.
///     let width = if orientation.swaps_dimensions() { height } else { width };
///     let x = if orientation.is_mirrored() { width - x } else { x };
///     Point { x, y }
/// }
///
/// // Near the top-left corner of a stored picture of 60x40 pixels.
/// let (point, stored) = (Point { x: 10, y: 5 }, Size { width: 60, height: 40 });
/// let turned = |orientation| {
///     let Point { x, y } = upright(point, stored, orientation);
///     (x, y)
/// };
/// // These four keep the size, 60x40.
/// assert_eq!(turned(Orientation::NoTransforms), (10, 5));
/// assert_eq!(turned(Orientation::FlipHorizontal), (50, 5));
/// assert_eq!(turned(Orientation::Rotate180), (50, 35));
/// assert_eq!(turned(Orientation::FlipVertical), (10, 35));
/// // These four stand the picture on its side, 40x60.
/// assert_eq!(turned(Orientation::Rotate90FlipH), (5, 10));
/// assert_eq!(turned(Orientation::Rotate90), (35, 10));
/// assert_eq!(turned(Orientation::Rotate270FlipH), (35, 50));
/// assert_eq!(turned(Orientation::Rotate270), (5, 50));
/// ```
///
/// A [`Point`](crate::Point) holds its distances from the left and top
/// edges, so one at x from the left is at `width - x` from the right. For
/// the column of a pixel, which counts from 0, it is `width - 1 - x`. A focus
/// area turns with its center, and its width and height change places when
/// [`swaps_dimensions`](Self::swaps_dimensions) says so.
///
/// # Examples
///
/// ```
/// use raw_files::Orientation;
///
/// # fn main() {
/// #     example().expect("6 is an Exif orientation");
/// # }
/// # fn example() -> Option<()> {
/// let orientation = Orientation::from_exif(6)?;
/// assert_eq!(orientation, Orientation::Rotate90);
/// assert!(orientation.swaps_dimensions());
/// assert_eq!(orientation.to_string(), "Rotate 90 degrees clockwise");
/// // Exif defines no orientation 9.
/// assert_eq!(Orientation::from_exif(9), None);
/// # Some(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Orientation {
    /// Apply nothing: the stored pixels are upright. Exif 1.
    #[default]
    NoTransforms,
    /// Mirror the image left to right. Exif 2.
    FlipHorizontal,
    /// Rotate the image by 180 degrees. Exif 3.
    Rotate180,
    /// Mirror the image top to bottom. Exif 4.
    FlipVertical,
    /// Rotate the image 90 degrees clockwise, then mirror it left to right.
    /// Exif 5.
    Rotate90FlipH,
    /// Rotate the image 90 degrees clockwise. Exif 6.
    Rotate90,
    /// Rotate the image 270 degrees clockwise, then mirror it left to right.
    /// Exif 7.
    Rotate270FlipH,
    /// Rotate the image 270 degrees clockwise (90 degrees counterclockwise).
    /// Exif 8.
    Rotate270,
}

impl Orientation {
    /// The orientation for an Exif `Orientation` tag value.
    ///
    /// Returns `None` for 0 and for 9 and above, which real files do contain;
    /// 0 is common for "unknown".
    #[must_use]
    pub fn from_exif(value: u16) -> Option<Self> {
        match value {
            1 => Some(Self::NoTransforms),
            2 => Some(Self::FlipHorizontal),
            3 => Some(Self::Rotate180),
            4 => Some(Self::FlipVertical),
            5 => Some(Self::Rotate90FlipH),
            6 => Some(Self::Rotate90),
            7 => Some(Self::Rotate270FlipH),
            8 => Some(Self::Rotate270),
            _ => None,
        }
    }

    /// The Exif `Orientation` tag value for this orientation, from 1 to 8.
    #[must_use]
    pub fn to_exif(self) -> u16 {
        match self {
            Self::NoTransforms => 1,
            Self::FlipHorizontal => 2,
            Self::Rotate180 => 3,
            Self::FlipVertical => 4,
            Self::Rotate90FlipH => 5,
            Self::Rotate90 => 6,
            Self::Rotate270FlipH => 7,
            Self::Rotate270 => 8,
        }
    }

    /// What a viewer does to the stored pixels to show the image upright,
    /// in a person's words, for an information panel: "No change",
    /// "Mirror left to right", "Rotate 90 degrees clockwise" or "Rotate 90
    /// degrees counterclockwise, then mirror left to right".
    /// [`Display`](fmt::Display) writes the same.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::NoTransforms => "No change",
            Self::FlipHorizontal => "Mirror left to right",
            Self::Rotate180 => "Rotate 180 degrees",
            Self::FlipVertical => "Mirror top to bottom",
            Self::Rotate90FlipH => "Rotate 90 degrees clockwise, then mirror left to right",
            Self::Rotate90 => "Rotate 90 degrees clockwise",
            Self::Rotate270FlipH => "Rotate 90 degrees counterclockwise, then mirror left to right",
            Self::Rotate270 => "Rotate 90 degrees counterclockwise",
        }
    }

    /// Whether applying this orientation exchanges the width and height.
    ///
    /// When true (Exif 5 to 8), the displayed width is the stored height and
    /// the displayed height is the stored width. This matters when choosing a
    /// preview that fits a box.
    #[must_use]
    pub fn swaps_dimensions(self) -> bool {
        matches!(self.rotation_degrees(), 90 | 270)
    }

    /// How far a viewer turns the stored pixels clockwise, in degrees: 0,
    /// 90, 180 or 270. The viewer turns them first, then mirrors them when
    /// [`is_mirrored`](Self::is_mirrored) says so, as the
    /// [table of the type](Self#rotation-and-mirror) shows.
    #[must_use]
    pub fn rotation_degrees(self) -> u16 {
        match self {
            Self::NoTransforms | Self::FlipHorizontal => 0,
            Self::Rotate90FlipH | Self::Rotate90 => 90,
            Self::Rotate180 | Self::FlipVertical => 180,
            Self::Rotate270FlipH | Self::Rotate270 => 270,
        }
    }

    /// Whether a viewer mirrors the stored pixels left to right, after
    /// turning them by [`rotation_degrees`](Self::rotation_degrees), as the
    /// [table of the type](Self#rotation-and-mirror) shows.
    #[must_use]
    pub fn is_mirrored(self) -> bool {
        matches!(
            self,
            Self::FlipHorizontal | Self::FlipVertical | Self::Rotate90FlipH | Self::Rotate270FlipH
        )
    }
}

impl fmt::Display for Orientation {
    /// Writes [`name`](Orientation::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests;
