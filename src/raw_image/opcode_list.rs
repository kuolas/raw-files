// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps of processing that a file asks a reader to do.

use std::fmt;

use super::opcode_parameters::OpcodeParameters;

/// When a reader does the steps of an [`OpcodeList`]. A DNG has a list for each
/// of three stages.
///
/// `OpcodeStage` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, which is the order of the stages. As text
/// ([`Display`](fmt::Display)), a stage is its [`name`](Self::name).
///
/// There is no `Default`: none of the stages is the usual one.
///
/// # Examples
///
/// The steps that an image asks for, in the order to do them:
///
/// ```
/// use raw_files::{Mosaic, OpcodeStage};
///
/// fn print_steps(mosaic: &Mosaic) {
///     for &stage in OpcodeStage::all() {
///         let Some(list) = mosaic.opcode_list(stage) else {
///             continue;
///         };
///         for opcode in list.opcodes() {
///             match opcode.kind() {
///                 Some(kind) => println!("{stage}: {kind}"),
///                 None => println!("{stage}: number {}", opcode.id()),
///             }
///         }
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OpcodeStage {
    /// On the numbers as the file stores them. The specification calls this list
    /// OpcodeList1.
    ///
    /// They are before the file's linearization table, if it has one. The samples
    /// of an image come after that table. So a number in the parameters, such as
    /// the one that marks a bad pixel, is then not on the samples' scale.
    ///
    /// The directory of the raw image tells whether the file has a table:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, tags};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.dng")?;
    /// for frame in file.raw_frames() {
    ///     let has_table = frame.directory().is_some_and(|directory| {
    ///         let table = tags::tiff::LINEARIZATION_TABLE;
    ///         file.entries().entry(directory, table).is_some()
    ///     });
    ///     println!("{}, a table: {has_table}", frame.size());
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[doc(alias = "OpcodeList1")]
    Stored,
    /// On the samples once the levels have scaled them from 0.0 to 1.0. The
    /// specification calls this list OpcodeList2.
    ///
    /// Of a [`Mosaic`](crate::Mosaic), those are the samples that
    /// [`balanced`](crate::Mosaic::balanced) gives with a gain of 1.0 for each
    /// color.
    #[doc(alias = "OpcodeList2")]
    Linearized,
    /// On the picture once it has every color at each pixel. The specification
    /// calls this list OpcodeList3.
    ///
    /// A [`LinearRaw`](crate::LinearRaw) and a [`Monochrome`](crate::Monochrome)
    /// need no demosaic algorithm. These steps then come right after those of
    /// [`Linearized`](Self::Linearized).
    #[doc(alias = "OpcodeList3")]
    Demosaiced,
}

impl OpcodeStage {
    /// Every stage, in the order a reader comes to them.
    #[must_use]
    pub fn all() -> &'static [Self] {
        &[Self::Stored, Self::Linearized, Self::Demosaiced]
    }

    /// The stage in one word, such as "Linearized". [`Display`](fmt::Display)
    /// writes the same. The specification numbers its lists and names no stage.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Stored => "Stored",
            Self::Linearized => "Linearized",
            Self::Demosaiced => "Demosaiced",
        }
    }
}

impl fmt::Display for OpcodeStage {
    /// Writes [`name`](OpcodeStage::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The steps of processing that a file asks a reader to do at one
/// [`OpcodeStage`], in the order to do them.
///
/// A DNG can hold such lists. Their steps fill in bad pixels, even out shading
/// or straighten what a lens bends. **raw-files does none of them.** The samples
/// of an image are as if the file had no list, and
/// [`Mosaic::balanced`](crate::Mosaic::balanced) does no step either. A program
/// that develops the image does them, as the DNG specification says in its
/// chapter 7.
///
/// Each step is an [`Opcode`]. Most files mark some as optional
/// ([`Opcode::is_optional`]). A picture developed without one of the others is
/// not the picture the file describes.
///
/// A list that ends too early gives the opcodes that are whole, and
/// [`missing_opcodes`](Self::missing_opcodes) says how many are not there.
///
/// The `Default` is an empty list, as in the specification. There is no
/// `Display`: a list has no text of its own.
///
/// # Examples
///
/// A program that evens out shading and does no other step asks whether it can
/// show a list's picture as the file describes it. It does no opcode of a newer
/// version than the one it was written from:
///
/// ```
/// use raw_files::{Opcode, OpcodeKind, OpcodeList};
///
/// fn can_show(list: &OpcodeList) -> bool {
///     let done = |opcode: &Opcode| {
///         opcode.kind() == Some(OpcodeKind::GainMap) && opcode.version() <= [1, 7, 1, 0]
///     };
///     list.missing_opcodes() == 0
///         && list.opcodes().iter().all(|opcode| done(opcode) || opcode.is_optional())
/// }
///
/// let version = [1, 3, 0, 0];
/// let shading = Opcode::new(OpcodeKind::GainMap.to_id(), version, vec![0; 80]);
/// let optional = Opcode::new(OpcodeKind::FixBadPixelsConstant.to_id(), version, vec![0; 8])
///     .with_flags(Opcode::OPTIONAL);
/// let distortion = Opcode::new(OpcodeKind::WarpRectilinear.to_id(), version, vec![0; 68]);
///
/// assert!(can_show(&OpcodeList::new(vec![shading.clone(), optional])));
/// assert!(!can_show(&OpcodeList::new(vec![shading.clone(), distortion])));
/// assert!(!can_show(&OpcodeList::new(vec![shading]).with_missing_opcodes(1)));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct OpcodeList {
    opcodes: Vec<Opcode>,
    missing_opcodes: u32,
}

impl OpcodeList {
    /// The list of `opcodes`, in the order to do them, with none missing.
    #[must_use]
    pub fn new(opcodes: Vec<Opcode>) -> Self {
        Self {
            opcodes,
            missing_opcodes: 0,
        }
    }

    /// The list, with `count` opcodes more that it should hold after its own and
    /// does not.
    #[must_use]
    pub fn with_missing_opcodes(mut self, count: u32) -> Self {
        self.missing_opcodes = count;
        self
    }

    /// The opcodes, in the order to do them.
    #[must_use]
    pub fn opcodes(&self) -> &[Opcode] {
        &self.opcodes
    }

    /// How many opcodes the file says the list has and does not give whole. They
    /// come after [`opcodes`](Self::opcodes). It is 0 for a list that is whole.
    ///
    /// Nothing is known of a missing opcode, so a program cannot take it for an
    /// optional one. The number is the file's own word, and a damaged file can
    /// say any.
    ///
    /// Of an image read from a file, opcodes are also missing from a list longer
    /// than [`Limits::max_value_bytes`](crate::Limits::max_value_bytes).
    #[must_use]
    pub fn missing_opcodes(&self) -> u32 {
        self.missing_opcodes
    }
}

/// One step of processing that a file asks a reader to do, of an
/// [`OpcodeList`].
///
/// It has a number that says what to do ([`id`](Self::id), and
/// [`kind`](Self::kind) for the ones the DNG specification names), and
/// parameters that say how. raw-files does not do it, and gives the parameters
/// as the bytes the file stores. [`parameters`](Self::parameters) reads those of
/// the kinds that files hold.
///
/// [`Debug`](fmt::Debug) prints how many bytes the parameters take and not the
/// bytes, which can be tens of thousands. There is no `Default`: no step is the
/// usual one. There is no `Display`; [`OpcodeKind`] has a name to print.
///
/// # Examples
///
/// ```
/// use raw_files::{Opcode, OpcodeKind};
///
/// let opcode = Opcode::new(4, [1, 3, 0, 0], vec![0; 8]).with_flags(Opcode::OPTIONAL);
/// assert_eq!(opcode.kind(), Some(OpcodeKind::FixBadPixelsConstant));
/// assert!(opcode.is_optional());
///
/// // A number the specification does not name.
/// assert_eq!(Opcode::new(1000, [1, 8, 0, 0], Vec::new()).kind(), None);
/// ```
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Opcode {
    id: u32,
    version: [u8; 4],
    flags: u32,
    parameters: Vec<u8>,
}

impl Opcode {
    /// The bit of the [`flags`](Self::flags) that marks an opcode as optional,
    /// which [`is_optional`](Self::is_optional) reads.
    pub const OPTIONAL: u32 = 1;
    /// The bit of the [`flags`](Self::flags) that marks one a preview can do
    /// without, which [`is_skippable_for_preview`](Self::is_skippable_for_preview)
    /// reads.
    pub const SKIPPABLE_FOR_PREVIEW: u32 = 2;

    /// The opcode of number `id`, defined in `version` of the DNG specification,
    /// with its `parameters` as a file stores them. No flag is set, so a reader
    /// may not leave it out. [`with_flags`](Self::with_flags) sets them.
    ///
    /// Nothing is checked: a file can hold an opcode of any number, with any
    /// parameters.
    #[must_use]
    pub fn new(id: u32, version: [u8; 4], parameters: Vec<u8>) -> Self {
        Self {
            id,
            version,
            flags: 0,
            parameters,
        }
    }

    /// The opcode with `flags`, in place of those it had: any of
    /// [`OPTIONAL`](Self::OPTIONAL) and
    /// [`SKIPPABLE_FOR_PREVIEW`](Self::SKIPPABLE_FOR_PREVIEW), joined by `|`. A
    /// bit that the specification does not define is kept, as a file can hold
    /// one.
    #[must_use]
    pub fn with_flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    /// The number that says what to do.
    #[must_use]
    pub fn id(&self) -> u32 {
        self.id
    }

    /// What to do, when the DNG specification names the number. The number alone
    /// decides it, whatever the [`version`](Self::version).
    #[must_use]
    pub fn kind(&self) -> Option<OpcodeKind> {
        OpcodeKind::from_id(self.id)
    }

    /// The version of the DNG specification that defined the opcode, as the file
    /// records it: `[1, 3, 0, 0]` is 1.3.0.0. A reader is not to do one that is
    /// newer than the version it knows.
    #[must_use]
    pub fn version(&self) -> [u8; 4] {
        self.version
    }

    /// The flags as the file stores them. The specification defines the lowest
    /// two bits, which [`is_optional`](Self::is_optional) and
    /// [`is_skippable_for_preview`](Self::is_skippable_for_preview) give.
    #[must_use]
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// Whether a reader may leave the opcode out, because it chooses to or does
    /// not know it.
    #[must_use]
    pub fn is_optional(&self) -> bool {
        self.flags & Self::OPTIONAL != 0
    }

    /// Whether a reader may leave the opcode out of a preview, and need do it
    /// only at full quality.
    #[must_use]
    pub fn is_skippable_for_preview(&self) -> bool {
        self.flags & Self::SKIPPABLE_FOR_PREVIEW != 0
    }

    /// The parameters as the file stores them. Their numbers are big-endian,
    /// whatever the file's own byte order. The specification gives the layout for
    /// each [`kind`](Self::kind).
    #[must_use]
    pub fn parameter_bytes(&self) -> &[u8] {
        &self.parameters
    }

    /// The parameters read from [`parameter_bytes`](Self::parameter_bytes), for
    /// the kinds that [`OpcodeParameters`] has a variant of. As
    /// [`kind`](Self::kind) does, it goes by the number alone, whatever the
    /// [`version`](Self::version).
    ///
    /// `None` for each other number, and for bytes that do not hold what the
    /// specification says of the kind:
    ///
    /// - their length is not that of the numbers they should hold;
    /// - a rectangle's bottom is above its top, or its right is left of its left;
    /// - a pitch is 0;
    /// - a warp has no coefficients, a table no entry or a gain map no gain;
    /// - the spacing of a gain map's points is not above 0;
    /// - a floating-point number is infinite or not a number.
    ///
    /// A program cannot do such a step, as it cannot do one it does not know.
    ///
    /// Each call reads the bytes again, so a program keeps what it gives.
    #[must_use]
    pub fn parameters(&self) -> Option<OpcodeParameters> {
        OpcodeParameters::read(self.kind()?, &self.parameters)
    }
}

impl fmt::Debug for Opcode {
    /// Writes the values but the parameters, of which it writes the length.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Opcode")
            .field("id", &self.id)
            .field("kind", &self.kind())
            .field("version", &self.version)
            .field("flags", &self.flags)
            .field("parameters_len", &self.parameters.len())
            .finish_non_exhaustive()
    }
}

/// What an [`Opcode`] does, for each one that the DNG specification 1.7.1.0
/// names in its chapter 7.
///
/// `OpcodeKind` is `#[non_exhaustive]`, so match on it with a wildcard arm. It
/// orders as its variants are listed, by their number ([`to_id`](Self::to_id)). Its
/// [`name`](Self::name)s, which [`Display`](fmt::Display) writes too, are the
/// specification's.
///
/// There is no `Default`: none is the usual one.
///
/// # Examples
///
/// ```
/// use raw_files::OpcodeKind;
///
/// assert_eq!(OpcodeKind::GainMap.to_id(), 9);
/// assert_eq!(OpcodeKind::GainMap.to_string(), "GainMap");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum OpcodeKind {
    /// Straightens what a lens bends, and brings together the colors it
    /// spreads.
    WarpRectilinear,
    /// Turns the picture of a fisheye lens into one with straight lines.
    WarpFisheye,
    /// Brightens the picture towards its corners.
    FixVignetteRadial,
    /// Fills in the samples that hold a given number, which marks a bad pixel.
    FixBadPixelsConstant,
    /// Fills in the samples at given places and in given rectangles.
    FixBadPixelsList,
    /// Cuts the image to a rectangle.
    TrimBounds,
    /// Puts each value of an area through a table.
    MapTable,
    /// Puts each value of an area through a polynomial.
    MapPolynomial,
    /// Multiplies an area by a grid of gains, as against shading.
    GainMap,
    /// Adds a number to each row of an area.
    DeltaPerRow,
    /// Adds a number to each column of an area.
    DeltaPerColumn,
    /// Multiplies each row of an area by a number.
    ScalePerRow,
    /// Multiplies each column of an area by a number.
    ScalePerColumn,
    /// Straightens what a lens bends, with more terms than
    /// [`WarpRectilinear`](Self::WarpRectilinear).
    ///
    /// Where it is marked optional, a reader that does it leaves out the next
    /// opcode of the list if that is a `WarpRectilinear` or a
    /// [`WarpFisheye`](Self::WarpFisheye), which is there for older readers.
    WarpRectilinear2,
}

impl OpcodeKind {
    /// Every kind, in the order of their numbers.
    const ALL: [Self; 14] = [
        Self::WarpRectilinear,
        Self::WarpFisheye,
        Self::FixVignetteRadial,
        Self::FixBadPixelsConstant,
        Self::FixBadPixelsList,
        Self::TrimBounds,
        Self::MapTable,
        Self::MapPolynomial,
        Self::GainMap,
        Self::DeltaPerRow,
        Self::DeltaPerColumn,
        Self::ScalePerRow,
        Self::ScalePerColumn,
        Self::WarpRectilinear2,
    ];

    /// The kind of the opcodes of number `id`. `None` for a number that the
    /// specification does not name. [`to_id`](Self::to_id) gives a kind's number
    /// back.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::OpcodeKind;
    ///
    /// assert_eq!(OpcodeKind::from_id(9), Some(OpcodeKind::GainMap));
    /// assert_eq!(OpcodeKind::from_id(1000), None);
    /// ```
    #[must_use]
    pub fn from_id(id: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.to_id() == id)
    }

    /// The number that a file stores for the kind, as [`Opcode::id`] gives it:
    /// the one that [`from_id`](Self::from_id) takes.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::OpcodeKind;
    ///
    /// assert_eq!(OpcodeKind::GainMap.to_id(), 9);
    /// ```
    #[must_use]
    pub fn to_id(self) -> u32 {
        match self {
            Self::WarpRectilinear => 1,
            Self::WarpFisheye => 2,
            Self::FixVignetteRadial => 3,
            Self::FixBadPixelsConstant => 4,
            Self::FixBadPixelsList => 5,
            Self::TrimBounds => 6,
            Self::MapTable => 7,
            Self::MapPolynomial => 8,
            Self::GainMap => 9,
            Self::DeltaPerRow => 10,
            Self::DeltaPerColumn => 11,
            Self::ScalePerRow => 12,
            Self::ScalePerColumn => 13,
            Self::WarpRectilinear2 => 14,
        }
    }

    /// The specification's name, such as "GainMap". [`Display`](fmt::Display)
    /// writes the same.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::WarpRectilinear => "WarpRectilinear",
            Self::WarpFisheye => "WarpFisheye",
            Self::FixVignetteRadial => "FixVignetteRadial",
            Self::FixBadPixelsConstant => "FixBadPixelsConstant",
            Self::FixBadPixelsList => "FixBadPixelsList",
            Self::TrimBounds => "TrimBounds",
            Self::MapTable => "MapTable",
            Self::MapPolynomial => "MapPolynomial",
            Self::GainMap => "GainMap",
            Self::DeltaPerRow => "DeltaPerRow",
            Self::DeltaPerColumn => "DeltaPerColumn",
            Self::ScalePerRow => "ScalePerRow",
            Self::ScalePerColumn => "ScalePerColumn",
            Self::WarpRectilinear2 => "WarpRectilinear2",
        }
    }
}

impl fmt::Display for OpcodeKind {
    /// Writes [`name`](OpcodeKind::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The opcode lists of an image, one for each stage that has one.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct OpcodeLists {
    stored: Option<OpcodeList>,
    linearized: Option<OpcodeList>,
    demosaiced: Option<OpcodeList>,
}

impl OpcodeLists {
    /// The list of `stage`.
    pub(super) fn get(&self, stage: OpcodeStage) -> Option<&OpcodeList> {
        match stage {
            OpcodeStage::Stored => self.stored.as_ref(),
            OpcodeStage::Linearized => self.linearized.as_ref(),
            OpcodeStage::Demosaiced => self.demosaiced.as_ref(),
        }
    }

    /// Sets the list of `stage`, in place of the one it had.
    pub(super) fn set(&mut self, stage: OpcodeStage, list: OpcodeList) {
        let place = match stage {
            OpcodeStage::Stored => &mut self.stored,
            OpcodeStage::Linearized => &mut self.linearized,
            OpcodeStage::Demosaiced => &mut self.demosaiced,
        };
        *place = Some(list);
    }
}

#[cfg(test)]
mod tests;
