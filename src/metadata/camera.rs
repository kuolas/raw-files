// SPDX-License-Identifier: GPL-3.0-or-later

//! The camera a picture was taken with.
//!
//! A camera names itself in the file it writes: its maker and its model,
//! each in a text tag of the file's first directory, IFD0, on many bodies
//! its serial number, and on some its owner's name. [`Camera`] holds the
//! four as the file records them, and [`Metadata::camera`](crate::Metadata::camera) gives
//! them for a file. From the maker's text, raw-files recognizes the maker
//! as a [`Make`], such as [`Make::Nikon`] from `NIKON CORPORATION`, which
//! [`Camera::make`] gives; and from the maker and the model's text
//! together, the name the maker sells the body under, such as `Z6III` from
//! `NIKON Z6_3`, which [`Camera::model`] gives for the bodies raw-files'
//! table of names holds. [`Camera::display_name`] gives a text to show a
//! person: the two names joined, or else the model's text.
//!
//! Every value is optional. A file may not record it, or may record it in
//! a way that cannot be read, such as a tag of the wrong type; either way
//! the value is `None`, and the others are unaffected.
//!
//! A program that uses raw-files can build a [`Camera`] for its own tests,
//! without a camera file, through its `with_…` methods. [`Camera`]'s docs
//! show how.

use std::fmt;

use crate::metadata::camera_settings::image_area::ImageArea;

/// The camera body a picture was taken with, as the file names it: its
/// maker and its model as the file records them, its serial number and its
/// owner's name;
/// and its maker and the name it sells the body under, as raw-files reads
/// them from the recorded texts.
///
/// The recorded maker and model are the file's text, cleaned as every text
/// value is and nothing more: cut at the first NUL character, trimmed of
/// spaces at both ends, with any bytes that are not UTF-8 replaced by
/// U+FFFD. So a program gets the text that another reader of the same file
/// shows, such as `NIKON CORPORATION` and `NIKON Z 9` from a Nikon Z 9, or
/// `SONY` and `ILCE-7M4` from a Sony ILCE-7M4. Each is `None` when:
///
/// - the file does not record its tag, or records it in another type than
///   ASCII or UTF-8;
/// - nothing is left once it is cleaned;
/// - the text before the NUL is longer than 255 bytes, or the value longer
///   than [`Limits::max_value_bytes`](crate::Limits::max_value_bytes).
///
/// From the recorded maker, raw-files recognizes the camera's maker, a
/// [`Make`] that [`make`](Self::make) gives, such as [`Make::Nikon`] from
/// `NIKON CORPORATION`; and from the maker and the recorded model
/// together, the name the maker sells the body under, which
/// [`model`](Self::model) gives, such as `Z6III` from `NIKON Z6_3`, for
/// the bodies raw-files' table of names holds and for no other.
/// [`display_name`](Self::display_name) gives a text to show a person for
/// every file that records a Model: the two names joined, such as
/// `Nikon Z6III`, or else the recorded model. Each is read from the
/// recorded texts each time it is asked for, so none has a `with_…` method
/// of its own: a test sets the recorded texts, and gets what a file with
/// those texts gives.
///
/// Every value is `None` when the file does not record it or records it in
/// a way that cannot be read; a damaged value costs only itself.
///
/// `Camera::default()` is an empty one, with every value `None`. A caller's
/// tests start from it and set the values they need with the `with_…`
/// methods, such as [`with_recorded_model`](Self::with_recorded_model),
/// each named after the method that reads the value back and each replacing
/// any value set before, and set the camera on a [`Metadata`] with
/// [`Metadata::with_camera`]. The empty `Camera` is the start of every
/// chain.
///
/// The `with_…` methods store each value as given. A text is not trimmed or
/// otherwise changed, though the readers clean a file's text before they
/// store it: a test gets back what it wrote. A text may be a `&str`, which
/// is copied, or a `String`, which is moved.
///
/// # Examples
///
/// The camera's maker and model as the file records them, such as
/// `NIKON CORPORATION` and `NIKON Z 9`, and its serial number. Each is
/// printed on a line of its own, since Nikon's Model repeats the brand:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// let camera = file.metadata().camera();
/// println!("make: {}", camera.recorded_make().unwrap_or("not recorded"));
/// println!("model: {}", camera.recorded_model().unwrap_or("not recorded"));
/// println!(
///     "serial number: {}",
///     camera.serial_number().unwrap_or("not recorded")
/// );
/// # Ok(())
/// # }
/// ```
///
/// A program's tests build the camera of a Nikon Z 9 file and set it on
/// the metadata, and build a camera whose file records its model alone:
///
/// ```
/// use raw_files::{Camera, Make, Metadata};
///
/// let z9 = Camera::default()
///     .with_recorded_make("NIKON CORPORATION")
///     .with_recorded_model("NIKON Z 9")
///     .with_serial_number("3001234");
/// assert_eq!(z9.make(), Some(Make::Nikon));
/// assert_eq!(z9.model(), Some("Z 9"));
/// assert_eq!(z9.recorded_make(), Some("NIKON CORPORATION"));
/// assert_eq!(z9.recorded_model(), Some("NIKON Z 9"));
/// assert_eq!(z9.serial_number(), Some("3001234"));
/// let metadata = Metadata::default().with_camera(z9.clone());
/// assert_eq!(metadata.camera(), &z9);
///
/// let model_alone = Camera::default().with_recorded_model("NIKON D600");
/// assert_eq!(model_alone.make(), None);
/// // The name needs the maker too.
/// assert_eq!(model_alone.model(), None);
/// assert_eq!(model_alone.recorded_make(), None);
/// assert_eq!(model_alone.recorded_model(), Some("NIKON D600"));
/// assert_eq!(model_alone.serial_number(), None);
/// ```
///
/// [`Metadata`]: crate::Metadata
/// [`Metadata::with_camera`]: crate::Metadata::with_camera
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Camera {
    pub(crate) recorded_make: Option<String>,
    pub(crate) recorded_model: Option<String>,
    pub(crate) serial_number: Option<String>,
    pub(crate) owner_name: Option<String>,
}

impl Camera {
    /// The camera's maker, such as [`Make::Nikon`], as raw-files recognizes
    /// it from the Make text the file records, which
    /// [`recorded_make`](Self::recorded_make) gives. `None` when the file
    /// records no Make, or a text raw-files does not recognize; [`Make`]
    /// says which texts it does.
    ///
    /// It is read each time it is asked for, from what
    /// [`with_recorded_make`](Self::with_recorded_make) sets, and has no
    /// `with_…` method of its own: a test sets the recorded text, and gets
    /// the maker that a file with that text gives.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::{Camera, Make};
    ///
    /// let z9 = Camera::default().with_recorded_make("NIKON CORPORATION");
    /// assert_eq!(z9.make(), Some(Make::Nikon));
    /// if let Some(make) = z9.make() {
    ///     assert_eq!(format!("{make}"), "Nikon");
    /// }
    ///
    /// // The maker's name is not a text a file records.
    /// let unknown = Camera::default().with_recorded_make("Nikon");
    /// assert_eq!(unknown.make(), None);
    /// ```
    #[must_use]
    pub fn make(&self) -> Option<Make> {
        self.recorded_make.as_deref().and_then(Make::from_recorded)
    }

    /// The name the camera's maker sells the body under, such as `Z6III`
    /// for a file whose Model is `NIKON Z6_3`, `α7 II` for `ILCE-7M2`, or
    /// `EOS R6 Mark II` for `Canon EOS R6m2`.
    /// `None` for a body raw-files' table of names does not hold. For a text
    /// to show a person, use [`display_name`](Self::display_name).
    ///
    /// The brand is not part of the name: [`make`](Self::make) gives it.
    ///
    /// The name is spelled as its maker writes it in its own documents,
    /// with its spaces and its case, such as `Z 9` with a space and `Z6III`
    /// without one, and with Sony's Greek letter α, so it is not always
    /// ASCII; a program that needs ASCII uses
    /// [`recorded_model`](Self::recorded_model).
    ///
    /// Canon sells one body under several names, by the region: the EOS 800D is
    /// the EOS Rebel T7i in the Americas. The body writes another Model text in
    /// each region, and the name is that region's.
    ///
    /// It comes from raw-files' table of names, looked up by the maker and
    /// the whole recorded Model text together, case included. The table
    /// holds the bodies that the
    /// [notes on camera names](https://github.com/kuolas/raw-files/blob/master/docs/formats/camera-names.md)
    /// list, each with a file that shows its Model text and the maker's
    /// document that gives its name. It is `None` too when the file records
    /// no Model, or no Make that raw-files recognizes. It is never the
    /// recorded text in a name's place, so that a program can tell a name
    /// from a code.
    ///
    /// It is read each time it is asked for, from what
    /// [`with_recorded_make`](Self::with_recorded_make) and
    /// [`with_recorded_model`](Self::with_recorded_model) set, and has no
    /// `with_…` method of its own: a test sets the recorded texts of a body
    /// the table holds, and gets the name that a file with those texts
    /// gives.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Camera;
    ///
    /// let z6iii = Camera::default()
    ///     .with_recorded_make("NIKON CORPORATION")
    ///     .with_recorded_model("NIKON Z6_3");
    /// assert_eq!(z6iii.model(), Some("Z6III"));
    ///
    /// // A body the table does not hold has no name. Its text to show is
    /// // the Model as recorded.
    /// let d7200 = Camera::default()
    ///     .with_recorded_make("NIKON CORPORATION")
    ///     .with_recorded_model("NIKON D7200");
    /// assert_eq!(d7200.model(), None);
    /// assert_eq!(d7200.display_name().as_deref(), Some("NIKON D7200"));
    /// ```
    #[must_use]
    pub fn model(&self) -> Option<&'static str> {
        marketing_name(self.make()?, self.recorded_model.as_deref()?)
    }

    /// The published facts of the body, its sensor format and whether it
    /// offers raw sizes, from raw-files' table, looked up as
    /// [`model`](Self::model) looks up the name: by the maker and the whole
    /// recorded Model text together. [`BodyFacts::NONE`] for a body the table holds no
    /// facts for, and when the file records no Model or no Make that
    /// raw-files recognizes.
    pub(crate) fn body_facts(&self) -> BodyFacts {
        self.make()
            .zip(self.recorded_model.as_deref())
            .and_then(|(make, model)| entry(make, model))
            .map_or(BodyFacts::NONE, |entry| entry.facts)
    }

    /// The camera's name to show a person, for every file that records a
    /// Model.
    ///
    /// - Where raw-files has the maker's name and the body's, it is the
    ///   two joined by a space: [`make`](Self::make) and
    ///   [`model`](Self::model), such as `Nikon Z6III`.
    /// - For any other body, it is the Model as the file records it, such
    ///   as `NIKON D7200`: [`recorded_model`](Self::recorded_model).
    /// - It is `None` when the file records no Model.
    ///
    /// It is a text to show, not to match on: it may be a name or a code.
    /// A program that compares cameras uses `make`, `model` or
    /// `recorded_model`, which say which they are.
    ///
    /// It is read each time it is asked for, from what
    /// [`with_recorded_make`](Self::with_recorded_make) and
    /// [`with_recorded_model`](Self::with_recorded_model) set. It has no
    /// `with_…` method of its own.
    ///
    /// # Examples
    ///
    /// ```
    /// use raw_files::Camera;
    ///
    /// let z6iii = Camera::default()
    ///     .with_recorded_make("NIKON CORPORATION")
    ///     .with_recorded_model("NIKON Z6_3");
    /// assert_eq!(z6iii.display_name().as_deref(), Some("Nikon Z6III"));
    ///
    /// // A body the table does not hold: the Model as recorded, with no
    /// // maker's name added before it.
    /// let d7200 = Camera::default()
    ///     .with_recorded_make("NIKON CORPORATION")
    ///     .with_recorded_model("NIKON D7200");
    /// assert_eq!(d7200.display_name().as_deref(), Some("NIKON D7200"));
    ///
    /// // A Make alone: nothing to show.
    /// let make_alone = Camera::default().with_recorded_make("SONY");
    /// assert_eq!(make_alone.display_name(), None);
    /// ```
    ///
    /// A file's camera:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.arw")?;
    /// if let Some(name) = file.metadata().camera().display_name() {
    ///     println!("camera: {name}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn display_name(&self) -> Option<String> {
        let recorded_model = self.recorded_model.as_deref()?;
        let named = self.make().and_then(|make| {
            marketing_name(make, recorded_model).map(|name| format!("{make} {name}"))
        });
        Some(named.unwrap_or_else(|| recorded_model.to_owned()))
    }

    /// The camera's maker as the file records it, such as
    /// `NIKON CORPORATION`: IFD0's Make, cleaned of padding by the reader
    /// as every text value is, or as given to
    /// [`with_recorded_make`](Self::with_recorded_make).
    #[must_use]
    pub fn recorded_make(&self) -> Option<&str> {
        self.recorded_make.as_deref()
    }

    /// The camera's model as the file records it, such as `NIKON Z 9`:
    /// IFD0's Model, cleaned of padding by the reader as every text value
    /// is, or as given to [`with_recorded_model`](Self::with_recorded_model).
    #[must_use]
    pub fn recorded_model(&self) -> Option<&str> {
        self.recorded_model.as_deref()
    }

    /// The camera body's serial number, as text: the Exif BodySerialNumber,
    /// cleaned of padding by the reader as every text value is, or as given to
    /// [`with_serial_number`](Self::with_serial_number). Many bodies do not
    /// record one in a form the library reads, and then it is `None`.
    ///
    /// On a Nikon or a Canon file that records none in Exif, it is the
    /// SerialNumber of the MakerNote. Canon's is a number, given with no zeros in
    /// front, though the text another body writes in Exif may have some. It is given
    /// where the MakerNote says that the camera prints it as a decimal number.
    #[must_use]
    pub fn serial_number(&self) -> Option<&str> {
        self.serial_number.as_deref()
    }

    /// The name of the camera's owner, as the file records it: the Exif
    /// CameraOwnerName, of type ASCII or UTF-8, or, on a Canon file that
    /// records none there, the OwnerName of Canon's MakerNote. It is cleaned of
    /// padding by the reader as every text value is, or as given to
    /// [`with_owner_name`](Self::with_owner_name).
    ///
    /// It names whoever owns the body, set once in the camera, not
    /// whoever took the picture, which
    /// [`Authorship::artist`](crate::Authorship::artist) and
    /// [`Authorship::photographer`](crate::Authorship::photographer) give.
    /// Exif says it shall in principle not be rewritten. Few bodies record
    /// one, and a blank field, as a camera writes one its owner has not
    /// set, is `None`. So is the text `unknown` of some older Canon bodies. raw-files gives it as the file records it, with no
    /// option to hide it.
    #[must_use]
    pub fn owner_name(&self) -> Option<&str> {
        self.owner_name.as_deref()
    }

    /// Sets the camera's maker as the file records it, in place of any set
    /// before. [`recorded_make`](Self::recorded_make) reads it, and
    /// [`make`](Self::make) reads the maker from it.
    /// [`model`](Self::model) and [`display_name`](Self::display_name)
    /// read from it and the recorded model together.
    #[must_use]
    pub fn with_recorded_make(mut self, make: impl Into<String>) -> Self {
        self.recorded_make = Some(make.into());
        self
    }

    /// Sets the camera's model as the file records it, in place of any set
    /// before. [`recorded_model`](Self::recorded_model) reads it.
    /// [`model`](Self::model) and [`display_name`](Self::display_name)
    /// read from it and the recorded make together.
    #[must_use]
    pub fn with_recorded_model(mut self, model: impl Into<String>) -> Self {
        self.recorded_model = Some(model.into());
        self
    }

    /// Sets the camera body's serial number, in place of any set before;
    /// [`serial_number`](Self::serial_number) reads it.
    #[must_use]
    pub fn with_serial_number(mut self, serial_number: impl Into<String>) -> Self {
        self.serial_number = Some(serial_number.into());
        self
    }

    /// Sets the name of the camera's owner, in place of any set before;
    /// [`owner_name`](Self::owner_name) reads it.
    #[must_use]
    pub fn with_owner_name(mut self, owner_name: impl Into<String>) -> Self {
        self.owner_name = Some(owner_name.into());
        self
    }
}

/// The maker of a camera or of a lens. A camera's is recognized from the
/// Make text a file records, such as [`Nikon`](Self::Nikon) from
/// `NIKON CORPORATION`, and [`Camera::make`] gives it. A lens's comes from
/// raw-files' table of lenses, and [`Lens::make`](crate::Lens::make) gives
/// it.
///
/// Each maker's name is spelled as the maker writes its own name in its
/// own published documents, as the
/// [decision to take names as their makers write them](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr022-names-as-their-makers-write-them.md)
/// sets out, such as "Nikon" and "PENTAX". [`name`](Self::name) gives it,
/// and `Display` writes it.
///
/// A maker is recognized only from a Make text that a still camera has been
/// seen to write, matched whole and with its case, so any other text, such as
/// `Sony` or `nikon`, gives none. A text that only phones, drones, action
/// cameras or scanners write gives none either, such as `Apple` or `DJI`.
/// Each variant names its texts; the
/// [notes on camera names](https://github.com/kuolas/raw-files/blob/master/docs/formats/camera-names.md)
/// list the files that show each text, the maker's documents behind each
/// name, and the texts of DNG files that name no maker.
///
/// The maker is the company the text names, not the brand on the body.
/// [`RicohImaging`](Self::RicohImaging) makes both the Pentax K-1 and the
/// Ricoh GR III, and the recorded model tells the two brands apart.
///
/// Which maker's reader opens a file is decided otherwise, by a looser
/// test of the same text: a Make that starts with `NIKON` or `SONY`,
/// whatever its case, once trimmed, or, in a raw file that holds Sony's
/// private pointer, `HASSELBLAD`. So a file whose Make is `Nikon`, as Nikon's
/// film scanners write it, is read as a Nikon file, with the values Nikon's
/// MakerNote records, and still gives no maker here.
///
/// `Make` is `#[non_exhaustive]`, so match on it with a wildcard arm: more
/// makers are added as files show their Make texts or their lenses. It
/// orders as its variants are listed, and a new variant is added after the
/// existing ones, so an order once observed holds.
///
/// # Examples
///
/// ```
/// use raw_files::{Camera, Make};
///
/// let camera = Camera::default().with_recorded_make("SONY");
/// let label = match camera.make() {
///     Some(Make::Nikon) => "a Nikon".to_owned(),
///     Some(make) => format!("a camera by {make}"),
///     None => "a camera by a maker raw-files does not recognize".to_owned(),
/// };
/// assert_eq!(label, "a camera by Sony");
/// assert_eq!(Make::Hasselblad.name(), "Hasselblad");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Make {
    /// Nikon: the Make text `NIKON CORPORATION`, which every Nikon body
    /// checked writes but twelve Coolpix compacts, such as the E5700 and the
    /// P7800, which write `NIKON`.
    Nikon,
    /// Sony: the Make text `SONY`, which every Sony body checked writes.
    Sony,
    /// Hasselblad: the Make text `HASSELBLAD`, which its Lunar writes, and
    /// `Hasselblad`, which its other cameras write, those on DJI's drones
    /// among them.
    Hasselblad,
    /// Canon: the Make text `Canon`, which every Canon body checked writes.
    Canon,
    /// Sigma: the Make text `SIGMA`, which its fp, fp L and sd Quattro write.
    Sigma,
    /// Fujifilm: the Make text `FUJIFILM`, which its X100S writes.
    Fujifilm,
    /// Leica: the Make text `Leica Camera AG`, which its M bodies write, and
    /// `LEICA CAMERA AG`, which others write, such as the Q2 and the SL2.
    Leica,
    /// Light: the Make text `Light`, which its L16 writes.
    Light,
    /// Panasonic: the Make text `Panasonic`, which its DMC-LX1 writes.
    Panasonic,
    /// Pentax: the Make text `PENTAX`, which bodies such as the K-5 and the
    /// K-50 write, and `PENTAX Corporation`, which the K10D writes. Later
    /// bodies are by [`RicohImaging`](Self::RicohImaging).
    Pentax,
    /// Ricoh: the Make text `RICOH`, which its GR DIGITAL 2, GX200 and GXR
    /// write. Later bodies are by [`RicohImaging`](Self::RicohImaging).
    Ricoh,
    /// Ricoh Imaging, the company that makes the later cameras of the Pentax
    /// and the Ricoh brands: the Make text `RICOH IMAGING COMPANY, LTD.`,
    /// which bodies of both write, such as the Pentax K-1 and the Ricoh
    /// GR III, and `PENTAX RICOH IMAGING`, its earlier name, which the Pentax
    /// MX-1 writes.
    RicohImaging,
    /// Samsung: the Make text `SAMSUNG TECHWIN Co.`, which its GX10 and GX20
    /// write. Its phones write `samsung`, which gives no maker.
    Samsung,
    /// YI: the Make text `YI TECHNOLOGY`, which its M1 writes.
    Yi,
}

impl Make {
    /// The maker's name, for an information panel: "Nikon", "Sony",
    /// "Hasselblad", "Canon", "Sigma", "Fujifilm", "Leica", "Light",
    /// "Panasonic", "PENTAX", "Ricoh", "RICOH IMAGING", "Samsung" or "YI".
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Make::Nikon => "Nikon",
            Make::Sony => "Sony",
            Make::Hasselblad => "Hasselblad",
            Make::Canon => "Canon",
            Make::Sigma => "Sigma",
            Make::Fujifilm => "Fujifilm",
            Make::Leica => "Leica",
            Make::Light => "Light",
            Make::Panasonic => "Panasonic",
            Make::Pentax => "PENTAX",
            Make::Ricoh => "Ricoh",
            Make::RicohImaging => "RICOH IMAGING",
            Make::Samsung => "Samsung",
            Make::Yi => "YI",
        }
    }

    /// The maker whose Make text `text` is, matched whole and with its
    /// case, or `None` for a text no maker is recognized from.
    pub(crate) fn from_recorded(text: &str) -> Option<Make> {
        MAKE_TEXTS
            .iter()
            .find(|&&(recorded, _)| recorded == text)
            .map(|&(_, make)| make)
    }
}

/// Every Make text a maker is recognized from, with its maker, in the
/// order the notes on camera names (`docs/formats/camera-names.md`,
/// section 2) list them, each one a text a file the notes name records.
static MAKE_TEXTS: [(&str, Make); 19] = [
    ("NIKON CORPORATION", Make::Nikon),
    ("NIKON", Make::Nikon),
    ("SONY", Make::Sony),
    ("HASSELBLAD", Make::Hasselblad),
    ("Hasselblad", Make::Hasselblad),
    ("Canon", Make::Canon),
    ("SIGMA", Make::Sigma),
    ("FUJIFILM", Make::Fujifilm),
    ("Leica Camera AG", Make::Leica),
    ("LEICA CAMERA AG", Make::Leica),
    ("Light", Make::Light),
    ("Panasonic", Make::Panasonic),
    ("PENTAX", Make::Pentax),
    ("PENTAX Corporation", Make::Pentax),
    ("RICOH", Make::Ricoh),
    ("RICOH IMAGING COMPANY, LTD.", Make::RicohImaging),
    ("PENTAX RICOH IMAGING", Make::RicohImaging),
    ("SAMSUNG TECHWIN Co.", Make::Samsung),
    ("YI TECHNOLOGY", Make::Yi),
];

impl fmt::Display for Make {
    /// Writes [`name`](Make::name).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One body's name, as its maker sells it, by the maker and the Model text
/// the body's files record, with the facts its maker publishes about it
/// where the notes give them.
struct Name {
    /// The maker, as [`Make::from_recorded`] recognizes it from the Make
    /// text the body's files record.
    make: Make,
    /// The whole Model text the body's files record, cleaned of padding as
    /// [`Camera::recorded_model`] gives it, such as `NIKON Z6_3`.
    recorded_model: &'static str,
    /// The name, as its maker writes it, without the brand, such as
    /// `Z6III`.
    name: &'static str,
    /// The body's sensor format and whether it offers raw sizes, each where the notes on
    /// camera names give it. A body may have a name and no facts.
    facts: BodyFacts,
}

/// What a body's maker publishes about it that fills two camera settings
/// its files may not record: the image area and the raw image size. The
/// Nikon reader gives each where a file does not record it, and the Canon reader
/// the image area ([`Camera::body_facts`]). Each fact rests on its own document, so a
/// body may have one without the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BodyFacts {
    /// The format of the body's sensor, as the image area of the whole
    /// sensor: [`ImageArea::FullFrame`] for what Nikon calls FX and Canon full-frame, and
    /// [`ImageArea::ApsC`] for DX and APS-C. `None` where the notes give none, or a
    /// format that [`ImageArea`] has no word for, such as Canon's APS-H.
    pub(crate) sensor: Option<ImageArea>,
    /// Whether the body offers a raw size other than its largest. A body
    /// that offers none writes every raw file at the large size. `None` where the notes
    /// do not say.
    pub(crate) offers_raw_sizes: Option<bool>,
}

impl BodyFacts {
    /// What the table gives for a body it holds no facts for.
    pub(crate) const NONE: BodyFacts = BodyFacts {
        sensor: None,
        offers_raw_sizes: None,
    };
}

/// The sensor format of a body that Canon calls full-frame.
const FULL_FRAME: Option<ImageArea> = Some(ImageArea::FullFrame);

/// The sensor format of a body whose sensor Canon calls APS-C in size.
const APS_C: Option<ImageArea> = Some(ImageArea::ApsC);

/// The entry of a Canon body: the Model text its files record, its name and the format
/// of its sensor. Whether it offers raw sizes is not read from Canon's pages: a Canon raw
/// file records its own size.
const fn canon(
    recorded_model: &'static str,
    name: &'static str,
    sensor: Option<ImageArea>,
) -> Name {
    Name {
        make: Make::Canon,
        recorded_model,
        name,
        facts: BodyFacts {
            sensor,
            offers_raw_sizes: None,
        },
    }
}

/// The name of every body raw-files names, by its maker and its recorded
/// Model text, in the order the notes on camera names
/// (`docs/formats/camera-names.md`) list them: Nikon's bodies, Sony's and
/// then Canon's. The notes record, for every entry, a file that shows its Model
/// text and the maker's document that gives its name, and an entry needs
/// both
/// ([the decision to take names and published facts as their makers write them](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr022-names-as-their-makers-write-them.md),
/// ADR022). Each name is copied from the notes as they write it, its
/// spaces plain U+0020 spaces and Sony's α the Greek small letter alpha,
/// U+03B1.
///
/// Canon sells one body under several names, a name a region, and the body writes
/// another Model text in each. So each text has an entry, with its region's name.
///
/// A body's facts come from the same notes, sections 5 and 6, which give the
/// maker's document that states each one. A fact enters only with such a document.
static NAMES: &[Name] = &[
    // Nikon's D600 User's Manual: its name on page 326 (specifications)
    // of edition 6MB15311-01, its facts on pages 326 and 94 (image size)
    // of edition 6MB15211-06.
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON D600",
        name: "D600",
        facts: BodyFacts {
            sensor: Some(ImageArea::FullFrame),
            offers_raw_sizes: Some(false),
        },
    },
    // Nikon's D300S User's Manual: pages 385 (specifications) and 69
    // (image size).
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON D300S",
        name: "D300S",
        facts: BodyFacts {
            sensor: Some(ImageArea::ApsC),
            offers_raw_sizes: Some(false),
        },
    },
    // Nikon's D3200 Reference Manual: pages 196 (specifications) and 45
    // (image size).
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON D3200",
        name: "D3200",
        facts: BodyFacts {
            sensor: Some(ImageArea::ApsC),
            offers_raw_sizes: Some(false),
        },
    },
    // Nikon's D3300 Reference Manual: pages 342 (specifications) and 86
    // (image size).
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON D3300",
        name: "D3300",
        facts: BodyFacts {
            sensor: Some(ImageArea::ApsC),
            offers_raw_sizes: Some(false),
        },
    },
    // Nikon's D7100 User's Manual: pages 336 (specifications) and 67
    // (image size).
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON D7100",
        name: "D7100",
        facts: BodyFacts {
            sensor: Some(ImageArea::ApsC),
            offers_raw_sizes: Some(false),
        },
    },
    // Nikon's Z 9 Reference Guide, page 951, its online manual and its
    // product pages.
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z 9",
        name: "Z 9",
        facts: BodyFacts::NONE,
    },
    // The Z bodies below: each one's online manual and product page.
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z 6",
        name: "Z 6",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z 30",
        name: "Z 30",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z f",
        name: "Z f",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z fc",
        name: "Z fc",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z50_2",
        name: "Z50II",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z5_2",
        name: "Z5II",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Nikon,
        recorded_model: "NIKON Z6_3",
        name: "Z6III",
        facts: BodyFacts::NONE,
    },
    // Sony's bodies: each one's page in Sony's photo gallery.
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-1",
        name: "α1",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-1M2",
        name: "α1 II",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-6000",
        name: "α6000",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-6700",
        name: "α6700",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7M2",
        name: "α7 II",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7M3",
        name: "α7 III",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7M4",
        name: "α7 IV",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7M5",
        name: "α7 V",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7RM2",
        name: "α7R II",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7RM3",
        name: "α7R III",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7S",
        name: "α7S",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-7SM3",
        name: "α7S III",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-9",
        name: "α9",
        facts: BodyFacts::NONE,
    },
    Name {
        make: Make::Sony,
        recorded_model: "ILCE-9M3",
        name: "α9 III",
        facts: BodyFacts::NONE,
    },
    // Canon's bodies: each one's page in Canon's Camera Museum, which gives its name
    // and its sensor format. The mirrorless bodies come first, then the DSLRs, then the
    // compacts.
    canon("Canon EOS R", "EOS R", FULL_FRAME),
    canon("Canon EOS RP", "EOS RP", FULL_FRAME),
    canon("Canon EOS R5", "EOS R5", FULL_FRAME),
    canon("Canon EOS R6", "EOS R6", FULL_FRAME),
    canon("Canon EOS R3", "EOS R3", FULL_FRAME),
    canon("Canon EOS R7", "EOS R7", APS_C),
    canon("Canon EOS R10", "EOS R10", APS_C),
    canon("Canon EOS R6m2", "EOS R6 Mark II", FULL_FRAME),
    canon("Canon EOS R50", "EOS R50", APS_C),
    canon("Canon EOS R8", "EOS R8", FULL_FRAME),
    canon("Canon EOS R100", "EOS R100", APS_C),
    canon("Canon EOS R5m2", "EOS R5 Mark II", FULL_FRAME),
    canon("Canon EOS R50 V", "EOS R50 V", APS_C),
    canon("Canon EOS R6 Mark III", "EOS R6 Mark III", FULL_FRAME),
    canon("Canon EOS M", "EOS M", APS_C),
    canon("Canon EOS M2", "EOS M2", APS_C),
    canon("Canon EOS M3", "EOS M3", APS_C),
    canon("Canon EOS M10", "EOS M10", APS_C),
    canon("Canon EOS M5", "EOS M5", APS_C),
    canon("Canon EOS M6", "EOS M6", APS_C),
    canon("Canon EOS M100", "EOS M100", APS_C),
    canon("Canon EOS KISS M", "EOS Kiss M", APS_C),
    canon("Canon EOS M50", "EOS M50", APS_C),
    canon("Canon EOS M6 Mark II", "EOS M6 Mark II", APS_C),
    canon("Canon EOS M200", "EOS M200", APS_C),
    canon("Canon EOS M50m2", "EOS M50 Mark II", APS_C),
    canon("Canon EOS 300D DIGITAL", "EOS 300D", None),
    canon("Canon EOS-1D Mark II", "EOS-1D Mark II", None),
    canon("Canon EOS 20D", "EOS 20D", APS_C),
    canon("Canon EOS-1Ds Mark II", "EOS-1Ds Mark II", FULL_FRAME),
    canon("Canon EOS Kiss Digital N", "EOS Kiss Digital N", APS_C),
    canon("Canon EOS DIGITAL REBEL XT", "EOS Digital Rebel XT", APS_C),
    canon("Canon EOS 350D DIGITAL", "EOS 350D", APS_C),
    canon("Canon EOS-1D Mark II N", "EOS-1D Mark II N", None),
    canon("Canon EOS 5D", "EOS 5D", FULL_FRAME),
    canon("Canon EOS 30D", "EOS 30D", APS_C),
    canon(
        "Canon EOS DIGITAL REBEL XTi",
        "EOS Digital Rebel XTi",
        APS_C,
    ),
    canon("Canon EOS 400D DIGITAL", "EOS 400D", APS_C),
    canon("Canon EOS-1D Mark III", "EOS-1D Mark III", None),
    canon("Canon EOS 40D", "EOS 40D", APS_C),
    canon("Canon EOS-1Ds Mark III", "EOS-1Ds Mark III", FULL_FRAME),
    canon(
        "Canon EOS DIGITAL REBEL XSi",
        "EOS Digital Rebel XSi",
        APS_C,
    ),
    canon("Canon EOS 450D", "EOS 450D", APS_C),
    canon("Canon EOS Kiss F", "EOS Kiss F", APS_C),
    canon("Canon EOS DIGITAL REBEL XS", "EOS Digital Rebel XS", APS_C),
    canon("Canon EOS 1000D", "EOS 1000D", APS_C),
    canon("Canon EOS 50D", "EOS 50D", APS_C),
    canon("Canon EOS 5D Mark II", "EOS 5D Mark II", FULL_FRAME),
    canon("Canon EOS Kiss X3", "EOS Kiss X3", APS_C),
    canon("Canon EOS REBEL T1i", "EOS Rebel T1i", APS_C),
    canon("Canon EOS 500D", "EOS 500D", APS_C),
    canon("Canon EOS 7D", "EOS 7D", APS_C),
    canon("Canon EOS-1D Mark IV", "EOS-1D Mark IV", None),
    canon("Canon EOS Kiss X4", "EOS Kiss X4", APS_C),
    canon("Canon EOS REBEL T2i", "EOS Rebel T2i", APS_C),
    canon("Canon EOS 550D", "EOS 550D", APS_C),
    canon("Canon EOS 60D", "EOS 60D", APS_C),
    canon("Canon EOS REBEL T3i", "EOS Rebel T3i", APS_C),
    canon("Canon EOS 600D", "EOS 600D", APS_C),
    canon("Canon EOS REBEL T3", "EOS Rebel T3", APS_C),
    canon("Canon EOS 1100D", "EOS 1100D", APS_C),
    canon("Canon EOS 5D Mark III", "EOS 5D Mark III", FULL_FRAME),
    canon("Canon EOS-1D X", "EOS-1D X", FULL_FRAME),
    canon("Canon EOS REBEL T4i", "EOS Rebel T4i", APS_C),
    canon("Canon EOS 650D", "EOS 650D", APS_C),
    canon("Canon EOS 6D", "EOS 6D", FULL_FRAME),
    canon("Canon EOS REBEL T5i", "EOS Rebel T5i", APS_C),
    canon("Canon EOS 700D", "EOS 700D", APS_C),
    canon("Canon EOS REBEL SL1", "EOS Rebel SL1", APS_C),
    canon("Canon EOS 100D", "EOS 100D", APS_C),
    canon("Canon EOS 70D", "EOS 70D", APS_C),
    canon("Canon EOS REBEL T5", "EOS Rebel T5", APS_C),
    canon("Canon EOS 1200D", "EOS 1200D", APS_C),
    canon("Canon EOS 7D Mark II", "EOS 7D Mark II", APS_C),
    canon("Canon EOS Rebel T6i", "EOS Rebel T6i", APS_C),
    canon("Canon EOS 750D", "EOS 750D", APS_C),
    canon("Canon EOS Rebel T6s", "EOS Rebel T6s", APS_C),
    canon("Canon EOS 760D", "EOS 760D", APS_C),
    canon("Canon EOS 5DS", "EOS 5DS", FULL_FRAME),
    canon("Canon EOS 5DS R", "EOS 5DS R", FULL_FRAME),
    canon("Canon EOS 80D", "EOS 80D", APS_C),
    canon("Canon EOS-1D X Mark II", "EOS-1D X Mark II", FULL_FRAME),
    canon("Canon EOS Kiss X80", "EOS Kiss X80", APS_C),
    canon("Canon EOS Rebel T6", "EOS Rebel T6", APS_C),
    canon("Canon EOS 1300D", "EOS 1300D", APS_C),
    canon("Canon EOS 5D Mark IV", "EOS 5D Mark IV", FULL_FRAME),
    canon("Canon EOS 77D", "EOS 77D", APS_C),
    canon("Canon EOS Rebel T7i", "EOS Rebel T7i", APS_C),
    canon("Canon EOS REBEL T7i", "EOS Rebel T7i", APS_C),
    canon("Canon EOS 800D", "EOS 800D", APS_C),
    canon("Canon EOS Kiss X9", "EOS Kiss X9", APS_C),
    canon("Canon EOS Rebel SL2", "EOS Rebel SL2", APS_C),
    canon("Canon EOS 200D", "EOS 200D", APS_C),
    canon("Canon EOS 6D Mark II", "EOS 6D Mark II", FULL_FRAME),
    canon("Canon EOS Rebel T7", "EOS Rebel T7", APS_C),
    canon("Canon EOS 2000D", "EOS 2000D", APS_C),
    canon("Canon EOS Rebel SL3", "EOS REBEL SL3", APS_C),
    canon("Canon EOS 250D", "EOS 250D", APS_C),
    canon("Canon EOS 200D II", "EOS 200D II", APS_C),
    canon("Canon EOS 90D", "EOS 90D", APS_C),
    canon("Canon EOS-1D X Mark III", "EOS-1D X Mark III", FULL_FRAME),
    canon("Canon EOS 850D", "EOS 850D", APS_C),
    canon("Canon PowerShot A400", "PowerShot A400", None),
    canon("Canon PowerShot S2 IS", "PowerShot S2 IS", None),
    canon(
        "Canon PowerShot SD450",
        "PowerShot SD450 DIGITAL ELPH",
        None,
    ),
    canon("Canon PowerShot A410", "PowerShot A410", None),
    canon("Canon PowerShot A620", "PowerShot A620", None),
    canon("Canon DIGITAL IXUS 60", "DIGITAL IXUS 60", None),
    canon("Canon PowerShot A540", "PowerShot A540", None),
    canon("Canon PowerShot A640", "PowerShot A640", None),
    canon("Canon PowerShot A460", "PowerShot A460", None),
    canon("Canon PowerShot A550", "PowerShot A550", None),
    canon("Canon PowerShot A570 IS", "PowerShot A570 IS", None),
    canon("Canon PowerShot A560", "PowerShot A560", None),
    canon("Canon PowerShot A720 IS", "PowerShot A720 IS", None),
    canon("Canon PowerShot G9", "PowerShot G9", None),
    canon(
        "Canon PowerShot SD950 IS",
        "PowerShot SD950 IS DIGITAL ELPH",
        None,
    ),
    canon("Canon PowerShot SX100 IS", "PowerShot SX100 IS", None),
    canon("Canon PowerShot G10", "PowerShot G10", None),
    canon("Canon PowerShot SX10 IS", "PowerShot SX10 IS", None),
    canon("Canon PowerShot SX1 IS", "PowerShot SX1 IS", None),
    canon("Canon DIGITAL IXUS 95 IS", "Digital IXUS 95 IS", None),
    canon("Canon PowerShot A480", "PowerShot A480", None),
    canon("Canon PowerShot D10", "PowerShot D10", None),
    canon("Canon PowerShot SX20 IS", "PowerShot SX20 IS", None),
    canon("Canon PowerShot G11", "PowerShot G11", None),
    canon("Canon PowerShot S90", "PowerShot S90", None),
    canon("Canon PowerShot A3100 IS", "PowerShot A3100 IS", None),
    canon("Canon PowerShot A490", "PowerShot A490", None),
    canon("Canon PowerShot S95", "PowerShot S95", None),
    canon("Canon PowerShot SX130 IS", "PowerShot SX130 IS", None),
    canon("Canon PowerShot SX30 IS", "PowerShot SX30 IS", None),
    canon("Canon PowerShot G12", "PowerShot G12", None),
    canon("Canon PowerShot A3200 IS", "PowerShot A3200 IS", None),
    canon("Canon PowerShot SX230 HS", "PowerShot SX230 HS", None),
    canon("Canon PowerShot A3300 IS", "PowerShot A3300 IS", None),
    canon("Canon PowerShot SX40 HS", "PowerShot SX40 HS", None),
    canon("Canon PowerShot ELPH 310 HS", "PowerShot ELPH 310 HS", None),
    canon("Canon PowerShot S100", "PowerShot S100", None),
    canon("Canon PowerShot G1 X", "PowerShot G1 X", None),
    canon("Canon PowerShot SX260 HS", "PowerShot SX260 HS", None),
    canon("Canon IXY 220F", "IXY 220F", None),
    canon("Canon PowerShot ELPH 110 HS", "PowerShot ELPH 110 HS", None),
    canon("Canon PowerShot SX240 HS", "PowerShot SX240 HS", None),
    canon("Canon PowerShot SX50 HS", "PowerShot SX50 HS", None),
    canon("Canon PowerShot SX160 IS", "PowerShot SX160 IS", None),
    canon("Canon PowerShot G15", "PowerShot G15", None),
    canon("Canon PowerShot S110", "PowerShot S110", None),
    canon("Canon PowerShot ELPH 130 IS", "PowerShot ELPH 130 IS", None),
    canon("Canon PowerShot SX510 HS", "PowerShot SX510 HS", None),
    canon("Canon PowerShot G16", "PowerShot G16", None),
    canon("Canon PowerShot S120", "PowerShot S120", None),
    canon(
        "Canon PowerShot G1 X Mark II",
        "PowerShot G1 X Mark II",
        None,
    ),
    canon("Canon PowerShot G7 X", "PowerShot G7 X", None),
    canon("Canon PowerShot SX60 HS", "PowerShot SX60 HS", None),
    canon("Canon PowerShot ELPH 160", "PowerShot ELPH 160", None),
    canon("Canon PowerShot SX710 HS", "PowerShot SX710 HS", None),
    canon("Canon PowerShot SX530 HS", "PowerShot SX530 HS", None),
    canon("Canon PowerShot G3 X", "PowerShot G3 X", None),
    canon("Canon PowerShot G5 X", "PowerShot G5 X", None),
    canon("Canon PowerShot G9 X", "PowerShot G9 X", None),
    canon("Canon PowerShot ELPH 180", "PowerShot ELPH 180", None),
    canon(
        "Canon PowerShot G7 X Mark II",
        "PowerShot G7 X Mark II",
        None,
    ),
    canon(
        "Canon PowerShot G9 X Mark II",
        "PowerShot G9 X Mark II",
        None,
    ),
    canon(
        "Canon PowerShot G1 X Mark III",
        "PowerShot G1 X Mark III",
        APS_C,
    ),
    canon("Canon PowerShot SX70 HS", "PowerShot SX70 HS", None),
    canon(
        "Canon PowerShot G7 X Mark III",
        "PowerShot G7 X Mark III",
        None,
    ),
    canon(
        "Canon PowerShot G5 X Mark II",
        "PowerShot G5 X Mark II",
        None,
    ),
    canon("Canon PowerShot V1", "PowerShot V1", None),
];

/// The entry of the body of `make` whose files record the Model text
/// `recorded_model`, matched whole and with its case, or `None` for a body
/// [`NAMES`] does not hold.
fn entry(make: Make, recorded_model: &str) -> Option<&'static Name> {
    NAMES
        .iter()
        .find(|entry| entry.make == make && entry.recorded_model == recorded_model)
}

/// The name of the body of `make` whose files record the Model text
/// `recorded_model`, or `None` for a body [`NAMES`] does not hold.
fn marketing_name(make: Make, recorded_model: &str) -> Option<&'static str> {
    entry(make, recorded_model).map(|entry| entry.name)
}

#[cfg(test)]
mod tests;
