// SPDX-License-Identifier: GPL-3.0-or-later

//! What the camera recorded about a picture.
//!
//! Besides the image, a camera records how the picture was taken: by which
//! camera and when, the software that wrote the file, who made the picture
//! and what they wrote about it, the exposure it chose, how the camera was
//! set and the state it was in, the lens it was taken with, how large the
//! image is, where the camera focused, and where the picture was taken. A
//! file may also hold an XMP packet and an IPTC block, which programs fill
//! with a rating, keywords and the like.
//! [`Metadata`] holds all of it, read when the file is opened; [`Camera`]
//! holds the camera as the file names it, [`Authorship`] the texts on who
//! made the picture, [`Location`] where it was taken, [`Xmp`] and [`Iim`]
//! the packet and the block, [`Exposure`] and [`Lens`] the
//! exposure and the lens as the file records them, fractions with the
//! numerator and denominator it stored, [`CameraSettings`] the camera's
//! settings, [`CameraState`] the state it was in, [`Focus`] where the
//! camera's autofocus aimed, as the camera recorded it, [`FocusPoints`]
//! the autofocus points it used, and [`FocusLayout`] every autofocus point
//! of the body, where raw-files has its table of them.
//!
//! A file may not record a value, or may record it in a way that cannot be
//! read, such as a tag of the wrong type. Either way the others are
//! unaffected. [`Metadata`]'s docs say which values are then `None`, and
//! which are records that are always there.
//!
//! A program that uses raw-files can build these values for its own tests,
//! without a camera file: [`Metadata`], [`Camera`], [`Authorship`],
//! [`Exposure`], [`Lens`], [`CameraSettings`], [`CameraState`],
//! [`FocusPoints`], [`Location`], [`Xmp`] and [`Iim`] through their
//! `with_…` methods, and a [`Focus`], a [`FocusLayout`], a [`DateTime`],
//! a [`Rational`](crate::Rational) and a location's coordinates through
//! their checked constructors. [`Metadata`]'s docs show how.
//!
//! Each record that only [`Metadata`] gives has a file of its own in this
//! module's folder, with its parts: [`authorship`], [`camera`],
//! [`camera_settings`], [`camera_state`], [`exposure`], [`focus`],
//! [`lens`], [`location`] and [`menu_settings`]. docs/ARCHITECTURE.md says
//! where a new file goes.

pub(crate) mod authorship;
pub(crate) mod camera;
pub(crate) mod camera_settings;
pub(crate) mod camera_state;
pub(crate) mod exposure;
pub(crate) mod focus;
pub(crate) mod lens;
pub(crate) mod location;
pub(crate) mod menu_settings;

use authorship::Authorship;
use camera::Camera;
use camera_settings::CameraSettings;
use camera_state::CameraState;
use exposure::Exposure;
use focus::{Focus, FocusLayout, FocusPoints, PlacedFocusLayout};
use lens::Lens;
use location::Location;
use menu_settings::MenuSettings;

use crate::datetime::DateTime;
use crate::geometry::{Rectangle, Size};
use crate::iim::Iim;
use crate::orientation::Orientation;
use crate::xmp::Xmp;

/// What the camera recorded about a picture.
/// [`CameraFile::metadata`](crate::CameraFile::metadata) gives it, read when
/// the file is opened. The [crate docs](crate#what-a-file-gives) list its
/// values, each with the method that reads it.
///
/// Some parts are always there, and the others are an `Option`:
///
/// - **A record of optional values is always there**:
///   [`camera`](Self::camera), [`authorship`](Self::authorship),
///   [`exposure`](Self::exposure),
///   [`camera_settings`](Self::camera_settings),
///   [`camera_state`](Self::camera_state),
///   [`menu_settings`](Self::menu_settings) and [`lens`](Self::lens). It
///   is empty when the file records none of its values.
/// - **The orientation is always there**: it is
///   [`NoTransforms`](Orientation::NoTransforms) when the file records
///   none that can be read, or a value that is not one of Exif's eight,
///   such as 0.
/// - **Every other part is an `Option`**. A text, a time, a size, the
///   location and a [`Focus`] have no empty state. The XMP packet and the
///   IPTC block are each a block the file holds or does not hold. A part is
///   `None` when the file does not record it, or records it in a way that
///   cannot be read. The focus, its points and the layouts are `None` in
///   more cases, such as on a body raw-files has no table of. Their getters
///   list them.
///
/// A damaged value costs only itself, and a damaged directory only the
/// values in it. The rest is still read, and the file still opens with its
/// previews.
///
/// A program builds a `Metadata` for its tests without a file.
/// `Metadata::default()` is an empty one: every record is empty, every
/// `Option` is `None`, and the orientation is `NoTransforms`. A `with_…`
/// method, such as [`with_camera`](Self::with_camera), sets one value and
/// replaces any set before. It is named after the method that reads the
/// value back.
///
/// A `with_…` method stores the value as given: none refuses or changes
/// one, so a test gets back what it wrote. What the readers give for a
/// file, such as a text cleaned of padding, is in the docs of the method
/// that reads the value. There is no separate builder type
/// ([the decision on the shape of the API](https://github.com/kuolas/raw-files/blob/master/docs/architecture-decisions/adr009-public-api-shape.md)).
///
/// # Examples
///
/// The camera is always there, and the values it holds are optional, as the
/// image size is. Each is handled on its own, since a file that lacks one
/// still gives the others:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// let metadata = file.metadata();
/// let camera = metadata.camera();
/// let name = camera.display_name();
/// println!("camera: {}", name.as_deref().unwrap_or("unknown"));
/// println!(
///     "serial number: {}",
///     camera.serial_number().unwrap_or("not recorded")
/// );
/// if let Some(size) = metadata.image_size() {
///     println!("{size} pixels");
/// }
/// # Ok(())
/// # }
/// ```
///
/// A program's tests build a `Metadata` without a camera file, from the
/// empty one, and read back what they set. A value they do not set stays
/// `None`:
///
/// ```
/// use raw_files::{
///     Camera, CameraSettings, DateTime, Exposure, Focus, FocusOrigin, Lens, Metadata, MeteringMode,
///     Point, Rational, Size,
/// };
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let time = DateTime::new(2022, 2, 5, 13, 46, 41)?
///     .with_subseconds(850_000_000, 2)?
///     .with_offset_minutes(-300)?;
/// let exposure = Exposure::default()
///     .with_iso(64)
///     .with_exposure_time(Rational::new(10, 3200)?);
/// let frame = Size { width: 8256, height: 5504 };
/// let focus = Focus::new(frame, Point { x: 4905, y: 2461 }, FocusOrigin::Recorded)?
///     .with_size(Size { width: 291, height: 323 })?
///     .with_in_focus(true);
/// let metadata = Metadata::default()
///     .with_camera(Camera::default().with_recorded_model("NIKON Z 9"))
///     .with_capture_time(time)
///     .with_exposure(exposure)
///     .with_camera_settings(
///         CameraSettings::default().with_metering_mode(MeteringMode::MultiSegment),
///     )
///     .with_lens(Lens::default().with_recorded_model("NIKKOR Z 14-30mm f/4 S"))
///     .with_focus(focus);
///
/// assert_eq!(metadata.camera().recorded_model(), Some("NIKON Z 9"));
/// assert_eq!(
///     metadata.capture_time().map(|time| time.to_string()).as_deref(),
///     Some("2022-02-05T13:46:41.85-05:00")
/// );
/// assert_eq!(metadata.exposure().iso(), Some(64));
/// assert_eq!(metadata.exposure().exposure_time(), Some(Rational::new(10, 3200)?));
/// assert_eq!(
///     metadata.camera_settings().metering_mode(),
///     Some(MeteringMode::MultiSegment)
/// );
/// assert_eq!(metadata.camera_settings().white_balance().mode(), None);
/// assert_eq!(metadata.lens().recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
/// assert_eq!(
///     metadata.focus().map(|focus| focus.center()),
///     Some(Point { x: 4905, y: 2461 })
/// );
/// // The focus is a list of that one point, its primary.
/// let points = metadata.focus_points();
/// assert_eq!(points.map(|points| points.points().len()), Some(1));
/// let primary = points.and_then(|points| points.primary());
/// assert_eq!(
///     primary.map(|point| point.center()),
///     Some(Point { x: 4905, y: 2461 })
/// );
/// assert_eq!(metadata.camera().serial_number(), None);
/// assert_eq!(metadata.exposure().f_number(), None);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Metadata {
    pub(crate) camera: Camera,
    pub(crate) software: Option<String>,
    pub(crate) authorship: Authorship,
    pub(crate) location: Option<Location>,
    pub(crate) xmp: Option<Xmp>,
    pub(crate) iim: Option<Iim>,
    pub(crate) capture_time: Option<DateTime>,
    pub(crate) digitized_time: Option<DateTime>,
    pub(crate) orientation: Orientation,
    pub(crate) exposure: Exposure,
    pub(crate) camera_settings: CameraSettings,
    pub(crate) camera_state: CameraState,
    pub(crate) menu_settings: MenuSettings,
    pub(crate) lens: Lens,
    pub(crate) raw_size: Option<Size>,
    pub(crate) image_size: Option<Size>,
    pub(crate) aspect_crop: Option<Rectangle>,
    pub(crate) focus_points: Option<FocusPoints>,
    pub(crate) focus_layout: Option<FocusLayout>,
    pub(crate) placed_focus_layout: Option<PlacedFocusLayout>,
}

impl Metadata {
    /// The camera the picture was taken with, as the file names it (see
    /// [`Camera`]): its maker and model as the file records them, and its
    /// serial number; and, from those texts, the maker and the name the
    /// body is sold under, as [`Camera::make`] and [`Camera::model`] give
    /// them. Always present, though each of its values is optional.
    #[must_use]
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// The software that wrote the file: IFD0's Software, as the file
    /// records it, cleaned of padding by the reader as every text value
    /// is, or as given to [`with_software`](Self::with_software).
    ///
    /// A camera writes its firmware version there, such as `Ver.01.00`
    /// (Nikon) or `ILCE-7M4 v2.00` (Sony), and a program that rewrites the
    /// file writes its own name, so a caller cannot tell which without
    /// reading the text. It is `None` on a file that records none, such as
    /// those of the Sony DSC-F828 and DSC-R1.
    #[must_use]
    pub fn software(&self) -> Option<&str> {
        self.software.as_deref()
    }

    /// Who made the picture and what they wrote about it (see
    /// [`Authorship`]): the artist, the copyright notice, the photographer,
    /// the editor, the title, the description and the comment, each as the
    /// file records it. Always present, though each of its values is
    /// optional: a camera writes most of them only when its owner has set
    /// them.
    ///
    /// Files of every format give them alike, from the standard TIFF and Exif
    /// tags; nothing is read from a maker's MakerNote. A program's
    /// tests build the authorship with the `with_…` methods of [`Authorship`]
    /// and set it with [`with_authorship`](Self::with_authorship).
    ///
    /// # Examples
    ///
    /// A caption from the title and the artist, each when the file records
    /// it:
    ///
    /// ```
    /// use raw_files::{Authorship, Metadata};
    ///
    /// fn caption(metadata: &Metadata) -> String {
    ///     let authorship = metadata.authorship();
    ///     match (authorship.title(), authorship.artist()) {
    ///         (Some(title), Some(artist)) => format!("{title}, by {artist}"),
    ///         (Some(title), None) => title.to_owned(),
    ///         (None, Some(artist)) => format!("by {artist}"),
    ///         (None, None) => String::from("untitled"),
    ///     }
    /// }
    ///
    /// let metadata = Metadata::default().with_authorship(
    ///     Authorship::default()
    ///         .with_artist("Claude Monet")
    ///         .with_title("Impression, soleil levant"),
    /// );
    /// assert_eq!(caption(&metadata), "Impression, soleil levant, by Claude Monet");
    /// assert_eq!(caption(&Metadata::default()), "untitled");
    /// ```
    #[must_use]
    pub fn authorship(&self) -> &Authorship {
        &self.authorship
    }

    /// Where the picture was taken (see [`Location`]): the position the
    /// GPS IFD records, with the altitude, the GPS time, the direction the
    /// camera faced and the map datum when it records them.
    ///
    /// A file has a location only when its GPS IFD records a sound
    /// position: GPSLatitudeRef `N` or `S` and GPSLongitudeRef `E` or `W`,
    /// with GPSLatitude and GPSLongitude as exactly three fractions each
    /// that name a place, with no zero denominator, minutes and seconds
    /// below 60, and no more than 90° of latitude or 180° of longitude.
    /// Without one it is `None`, whatever else the GPS IFD holds: many
    /// cameras write a GPS IFD of only its version when no position was
    /// recorded, and some write every tag with nothing in it. The other
    /// parts are each read from both their tags, and a part whose tags are
    /// missing or damaged is `None` alone; [`Location`]'s getters say
    /// what each needs.
    ///
    /// Or the location given to [`with_location`](Self::with_location).
    ///
    /// # Examples
    ///
    /// Where a picture was taken, in decimal degrees for a map, and how
    /// high:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(location) = file.metadata().location() {
    ///     println!(
    ///         "at {:.5}, {:.5}",
    ///         location.latitude().to_decimal_degrees(),
    ///         location.longitude().to_decimal_degrees()
    ///     );
    ///     if let Some(altitude) = location.altitude() {
    ///         println!("{:.0} m", altitude.to_meters());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }

    /// The XMP packet the file embeds (see [`Xmp`]): every property it
    /// holds, as a sidecar gives them. A camera writes a packet into its
    /// raw files, and an editor writes the rating, the label and its own
    /// settings there.
    ///
    /// A NEF, ARW, DNG or TIFF file holds its packet in IFD0's tag 0x02BC, of type
    /// BYTE or UNDEFINED (XMP Part 3, Table 13). A JPEG file holds it in an
    /// APP1 segment whose payload starts with `http://ns.adobe.com/xap/1.0/`
    /// and a zero byte (Table 6). A CR3 holds it in a box of the type that XMP
    /// has for it ([`box_types::extended::XMP`](crate::box_types::extended::XMP)).
    /// It is read and parsed when the file is opened, wherever it lies. It is
    /// `None`:
    ///
    /// - when the file holds no packet;
    /// - when IFD0's 0x02BC is of another type, or so short that it is held
    ///   in the entry itself;
    /// - when the packet is longer than the cap on one value
    ///   ([`Limits::max_value_bytes`](crate::Limits::max_value_bytes));
    /// - when it does not parse, as [`Xmp::from_bytes`] would refuse it. A
    ///   NEF's, ARW's, DNG's or TIFF's stays reachable as the bytes of IFD0's
    ///   0x02BC, from [`CameraFile::entries`](crate::CameraFile::entries). A
    ///   JPEG's is not reachable through raw-files: its segments are not
    ///   entries. A CR3's is, with
    ///   [`CameraFile::read_box`](crate::CameraFile::read_box).
    ///
    /// A JPEG file that holds two XMP segments gives the first, as it gives
    /// its first Exif segment; the second is ignored, even when the first
    /// does not parse. Extended XMP, the segments that continue a packet
    /// too long for one, is not joined to it: the packet is the first
    /// segment's alone.
    ///
    /// The packet is given apart from the texts the Exif tags record, which
    /// [`authorship`](Self::authorship) gives. Nothing is merged, even where
    /// both record the same thing, such as the copyright notice. The
    /// Metadata Working Group's guidelines say which to prefer: the Exif
    /// text, unless a program changed one and not the other.
    ///
    /// Or the packet given to [`with_xmp`](Self::with_xmp).
    ///
    /// # Examples
    ///
    /// The rating an editor gave a picture, as written in the packet:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, XmpValue, namespaces};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let rating = file
    ///     .metadata()
    ///     .xmp()
    ///     .and_then(|xmp| xmp.property(namespaces::XMP, "Rating"))
    ///     .and_then(XmpValue::text);
    /// println!("rating: {}", rating.unwrap_or("none"));
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn xmp(&self) -> Option<&Xmp> {
        self.xmp.as_ref()
    }

    /// The IPTC block the file embeds (see [`Iim`]): every dataset of the
    /// Information Interchange Model it holds, and the IPTC Core values
    /// among them, which [`Iim::iptc_core`] gives. Editors write it beside
    /// the XMP packet.
    ///
    /// It is read when the file is opened, from:
    ///
    /// - in a NEF, ARW, DNG or TIFF file, IFD0's tag 0x83BB, of type UNDEFINED,
    ///   BYTE or LONG, its value read as bytes whatever the type; else
    ///   resource 1028 of Photoshop's image resources in IFD0's tag 0x8649,
    ///   of one of the same types. XMP Part 3 names the two tags (Table
    ///   12) but not their types; the one measured file with 0x83BB writes
    ///   it as LONG;
    /// - in a JPEG file, resource 1028 of Photoshop's image resources in
    ///   its APP13 segments whose payload starts with `Photoshop 3.0` and a
    ///   zero byte. Their payloads are joined in file order first, since
    ///   XMP Part 3 splits a long list of resources over several segments.
    ///   The Exif segment's IFD0 tags are not read, as XMP Part 3 says it
    ///   holds none.
    ///
    /// Where the resources hold resource 1028 twice, as a JPEG file holds
    /// it when a program appended a segment with a list of its own, the
    /// first stands, as for a second Exif or XMP segment. Where the joined
    /// list gives none, each segment's list is walked alone, so a first
    /// list without the block does not hide the second's. Photoshop's other
    /// resources are not read, and nor is its MD5 digest of the block,
    /// resource 1061.
    ///
    /// It is `None`:
    ///
    /// - when the file holds no block. A 0x83BB of another type, or so
    ///   short that its value lies in the entry itself, counts as none,
    ///   and 0x8649 is read in its place; a 0x8649 such as that counts as
    ///   none too;
    /// - when the block, or the joined resources of a JPEG file, are longer
    ///   than the cap on one value
    ///   ([`Limits::max_value_bytes`](crate::Limits::max_value_bytes));
    /// - when the resources before resource 1028 are damaged, so that it
    ///   cannot be found;
    /// - when the block is damaged, or holds more datasets than
    ///   [`Limits::max_iim_datasets`](crate::Limits::max_iim_datasets), as
    ///   [`Iim::from_bytes`] would refuse it. A NEF's, ARW's, DNG's or TIFF's stays
    ///   reachable as the bytes of its IFD0 entry, from
    ///   [`CameraFile::entries`](crate::CameraFile::entries); a JPEG's is
    ///   not reachable through raw-files.
    ///
    /// The block is given apart from the Exif texts and the XMP packet.
    /// Nothing is merged. The Metadata Working Group's guidelines say to
    /// prefer the packet's values, unless the block's MD5 digest shows that
    /// a program unaware of XMP changed it.
    ///
    /// Or the block given to [`with_iim`](Self::with_iim).
    ///
    /// # Examples
    ///
    /// The keywords an editor gave a picture, from the block and from the
    /// packet:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// let metadata = file.metadata();
    /// if let Some(iim) = metadata.iim() {
    ///     println!("IIM keywords: {}", iim.iptc_core().keywords().join(", "));
    /// }
    /// if let Some(xmp) = metadata.xmp() {
    ///     println!("XMP keywords: {}", xmp.iptc_core().keywords().join(", "));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[doc(alias = "IPTC")]
    #[must_use]
    pub fn iim(&self) -> Option<&Iim> {
        self.iim.as_ref()
    }

    /// When the picture was taken, as the camera's clock showed it: the
    /// Exif DateTimeOriginal, with its fraction of a second and its offset
    /// from UTC when the file records them (see [`DateTime`]). The offset
    /// is the Exif one or, on older Nikon bodies, which record none, the
    /// time-zone setting of the camera's clock.
    ///
    /// Both are what the camera was set to. On some cameras, a clock that
    /// was never set gives its default date, which the library cannot tell
    /// from a real one: the raw.pixls.us sample 2956 of the Nikon 1 J1
    /// records 2010-01-01 00:11, with its time-zone setting of +02:00.
    ///
    /// `None` when:
    ///
    /// - the file does not record DateTimeOriginal, or not as an ASCII text
    ///   in Exif's form, `YYYY:MM:DD HH:MM:SS`;
    /// - the text names no real date and time, such as one of zeros. Other
    ///   cameras write zeros, or spaces, when the clock was never set.
    ///
    /// A fraction of a second or an offset that cannot be read counts as
    /// one the file does not record, and the time is still given.
    #[must_use]
    pub fn capture_time(&self) -> Option<DateTime> {
        self.capture_time
    }

    /// When the picture was stored as digital data: the Exif
    /// DateTimeDigitized, with its own fraction of a second and offset from
    /// UTC when the file records them, read by the rules of
    /// [`capture_time`](Self::capture_time). On older Nikon bodies, which
    /// record no offset, the offset is the time-zone setting of the
    /// camera's clock, as for the capture time.
    ///
    /// A camera writes the capture time here too, as Exif asks of it, on
    /// every public sample that records both. It writes a later time when
    /// it stores the picture later, as when it makes a JPEG from a raw
    /// file it holds. The capture time never falls back on this one, so a
    /// file that records only this time gives no capture time.
    ///
    /// `None` in the cases [`capture_time`](Self::capture_time) lists, for
    /// DateTimeDigitized.
    ///
    /// The time-zone setting stands in for a missing offset whether or not
    /// this time equals the capture time. A program that wrote this time in
    /// its own zone, kept a Nikon camera's MakerNote and wrote no offset
    /// would get the camera's; no measured file does.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.jpg")?;
    /// let metadata = file.metadata();
    /// match (metadata.capture_time(), metadata.digitized_time()) {
    ///     (Some(taken), Some(stored)) if taken != stored => {
    ///         println!("taken {taken}, stored {stored}");
    ///     }
    ///     _ => {}
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn digitized_time(&self) -> Option<DateTime> {
        self.digitized_time
    }

    /// What a viewer must do to the stored pixels to show the picture
    /// upright. For a file, it is the same value the previews carry
    /// ([`Preview::orientation`](crate::Preview::orientation)), and
    /// [`NoTransforms`](Orientation::NoTransforms) when the file records
    /// none that can be read, or a value that is not one of Exif's eight,
    /// such as 0.
    #[must_use]
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// The exposure the picture was taken with. Always present, though each
    /// of its values is optional.
    #[must_use]
    pub fn exposure(&self) -> &Exposure {
        &self.exposure
    }

    /// How the camera was set for the picture, for a viewer's information
    /// panel beside the exposure: the white balance, the exposure program,
    /// the flash, the focus mode and the other settings that
    /// [`CameraSettings`] lists. Always present, though each of its values
    /// is optional: `None` when the file does not record it or records it
    /// in a way that cannot be read, a damaged value costing only itself.
    ///
    /// Files of every format give the settings that their standard tags
    /// record. The files of Nikon, Sony and Canon cameras, raw and pictures, also give
    /// those their MakerNote records in plain tags. So do the DNG files that
    /// Adobe's software makes from their raw files.
    /// [`CameraSettings`] says which settings each maker's files give, and
    /// each of its getters where its value comes from. A program's tests
    /// build the settings with the `with_…` methods of [`CameraSettings`]
    /// and set them with
    /// [`with_camera_settings`](Self::with_camera_settings).
    #[must_use]
    pub fn camera_settings(&self) -> &CameraSettings {
        &self.camera_settings
    }

    /// The state the camera was in when it took the picture, such as how
    /// many times it had released its shutter (see [`CameraState`]).
    /// Always present, though each of its values is optional.
    #[must_use]
    pub fn camera_state(&self) -> &CameraState {
        &self.camera_state
    }

    /// The settings of the camera's menus, its custom settings among them,
    /// each named as the maker's guide names it (see [`MenuSettings`]).
    /// Always present, and empty when:
    ///
    /// - the file records none: of Nikon's bodies, the D6, D7500, D780 and
    ///   D850 and the Z 5, Z 6, Z 6II, Z 7, Z 7II, Z 30, Z 50 and Z fc
    ///   write the plain record 0x004E, and the Z 8, Z 9 and Z6III a menu
    ///   block inside the encrypted record ShotInfo;
    /// - the menu block is of a body or firmware whose files were not
    ///   measured: only the Z 9 at firmware 01.00 and 05.30, and the Z 8
    ///   and the Z6III at 01.00, are read, since a later firmware may move
    ///   the block's settings. A file that editing software saved again
    ///   names the software in Software, so its firmware is not known;
    /// - the menu block fails its check: its copies of the image area,
    ///   auto ISO and time zone disagree with the plain values of the same
    ///   file, or it has another length than its firmware's files give it;
    /// - the menu block cannot be read: the file gives no key to decrypt
    ///   it, or records no Model or no Software, which name the pair;
    /// - the record or the block is not the one every measured file holds,
    ///   or is cut short;
    /// - the record names no setting the notes on menu settings list;
    /// - the file is of another maker's camera.
    ///
    /// A file takes its settings from one of the two places: the menu
    /// block where it passes its check, else 0x004E.
    ///
    /// A setting the file records is also missing where its value cannot
    /// be told, such as one recorded twice with two values
    /// ([`MenuSettings`] says more).
    ///
    /// # Examples
    ///
    /// Print every setting a file records, with its value's name where the
    /// guides give one. Several settings share a name, such as Number of
    /// shots, so each is printed after its menu and the items above it,
    /// which tell them apart:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// for setting in file.metadata().menu_settings() {
    ///     let path = setting.item().path().join(" > ");
    ///     let value = setting.value().to_string();
    ///     println!("{path}: {}", setting.value_name().unwrap_or(&value));
    /// }
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// Build the list for a test:
    ///
    /// ```
    /// use raw_files::{MenuItem, MenuSetting, MenuSettingOrigin, MenuSettings, Metadata};
    ///
    /// let record = MenuSettingOrigin::SettingsRecord;
    /// let setting = MenuSetting::new(MenuItem::PhotoFlickerReduction, 2, record).with_value_name("OFF");
    /// let settings = MenuSettings::default().with_setting(setting);
    /// let metadata = Metadata::default().with_menu_settings(settings);
    /// let flicker = metadata.menu_settings().setting(MenuItem::PhotoFlickerReduction);
    /// assert_eq!(flicker.and_then(|setting| setting.value_name()), Some("OFF"));
    /// assert!(Metadata::default().menu_settings().is_empty());
    /// ```
    #[must_use]
    pub fn menu_settings(&self) -> &MenuSettings {
        &self.menu_settings
    }

    /// The lens the picture was taken with. Always present, though each of
    /// its values is optional: a file that describes no lens gives a lens
    /// with every value `None`.
    #[must_use]
    pub fn lens(&self) -> &Lens {
        &self.lens
    }

    /// The size of the raw data as stored, before any orientation is
    /// applied.
    ///
    /// It can include masked border pixels and columns beyond the visible
    /// image. On a camera's medium or small raw it is that smaller stored
    /// size, not the sensor's.
    ///
    /// It is the width and height of the directory that describes the raw
    /// data, but for three kinds of Sony file, which record the size of what is
    /// stored apart from it:
    ///
    /// - **Lossless tiles.** Their padding is not part of the size
    ///   (SonyRawImageSize, tag 0x7038).
    /// - **The DSLR-A200, A230, A290, A300, A330, A350, A380 and A390.** They
    ///   store 8 rows more than the directory says, which the size counts.
    /// - **The DSLR-A100**, whose file has no such directory.
    ///
    /// A CR3 has no such directory. Its raw size is the one that the box of its
    /// full-size raw image gives.
    ///
    /// Of a DNG, it is the first directory that says it holds the raw data at
    /// its full size and gives its width and height, whatever the size of the
    /// others. So it is the size of the first of
    /// [`CameraFile::raw_frames`](crate::CameraFile::raw_frames), as it is of
    /// every raw file.
    ///
    /// `None` for a JPEG file or a TIFF picture, which holds no raw data; for a CR3
    /// that gives no size of its raw image, or one that does not hold the whole
    /// picture, or that has no [image size](Self::image_size); and for any other raw file none of whose directories describes
    /// raw data and gives its width and height. A directory marked as a reduced copy
    /// of another does not count. Nor does the small copy in a Coolpix E5700's
    /// file, which is not marked.
    #[must_use]
    pub fn raw_size(&self) -> Option<Size> {
        self.raw_size
    }

    /// The size of the visible image as stored, before any orientation is
    /// applied.
    ///
    /// It is the default crop the file records, when that lies inside the
    /// raw data: DNG's DefaultCropSize, which Sony writes, or Nikon's crop
    /// area. Otherwise it is the [raw size](Self::raw_size), which then
    /// includes the border pixels: older Nikon bodies, before the D850,
    /// record no crop, and on the raw.pixls.us samples their stored raw is
    /// up to 64 pixels wider and 24 taller than the camera's own full-size
    /// preview.
    ///
    /// A DNG's crop must lie inside its ActiveArea, the part of the sensor
    /// that light reaches, where it records one. A DNG without a crop gives
    /// the raw size, even where its ActiveArea is smaller.
    ///
    /// It is the default crop, not an aspect ratio chosen in the camera, which
    /// [`aspect_crop`](Self::aspect_crop) gives for a CR3. On
    /// a Nikon small raw it counts the stored pixels, which can differ from
    /// the size the camera's menu names. For a RAW file other than a CR3, it is
    /// `None` when there is no raw size.
    ///
    /// For a CR3, it is the size that Exif records of the picture
    /// (PixelXDimension and PixelYDimension), which is that of the full-size
    /// picture in the file. It is `None` when Exif does not record both sides,
    /// or records a zero.
    ///
    /// It counts stored pixels, which are not always square. A Nikon D1X
    /// stores one row for every two rows of the picture: its image size is
    /// about 3:1, and the picture 3:2, the shape of its preview. Its raw
    /// directory records this, with an XResolution twice its YResolution,
    /// which the raw view gives ([`tags::tiff::X_RESOLUTION`] and
    /// [`tags::tiff::Y_RESOLUTION`]).
    ///
    /// For a JPEG file, it is the size its frame header gives: the picture's
    /// own size. For a TIFF picture, it is the width and height its first
    /// directory gives, the picture's own size too.
    ///
    /// [`tags::tiff::X_RESOLUTION`]: crate::tags::tiff::X_RESOLUTION
    /// [`tags::tiff::Y_RESOLUTION`]: crate::tags::tiff::Y_RESOLUTION
    ///
    /// # Examples
    ///
    /// The resolutions of a D1X's raw directory, its first SubIFD, give
    /// the shape of its pixels:
    ///
    /// ```
    /// use std::path::Path;
    ///
    /// use raw_files::{CameraFile, Directory, Value, tags};
    ///
    /// fn print_pixel_shape(path: &Path) -> raw_files::Result<()> {
    ///     let file = CameraFile::open(path)?;
    ///     let read = |tag| match file.entries().entry(Directory::SubIfd(0), tag) {
    ///         Some(entry) => file.read_value(&entry).map(Some),
    ///         None => Ok(None),
    ///     };
    ///     let x = read(tags::tiff::X_RESOLUTION)?;
    ///     let y = read(tags::tiff::Y_RESOLUTION)?;
    ///     if let (Some(size), Some(Value::Rational(x)), Some(Value::Rational(y))) =
    ///         (file.metadata().image_size(), x, y)
    ///     {
    ///         // 4028x1324 stored, at 600/1 by 300/1 per inch
    ///         println!("{size} stored, at {} by {} per inch", x[0], y[0]);
    ///     }
    ///     Ok(())
    /// }
    /// # fn main() -> raw_files::Result<()> {
    /// #     // A sample file, which only a checkout with the samples holds.
    /// #     let path = concat!(env!("CARGO_MANIFEST_DIR"), "/raw-samples/nikon-d1x-12bit-lossy.nef");
    /// #     if Path::new(path).exists() {
    /// #         print_pixel_shape(Path::new(path))?;
    /// #     }
    /// #     Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn image_size(&self) -> Option<Size> {
        self.image_size
    }

    /// The part of the picture that the camera's aspect ratio setting keeps, where the
    /// file stores the whole picture: 1:1, 16:9 or another shape than the sensor's.
    ///
    /// The rectangle is in the frame of [`image_size`](Self::image_size), before any
    /// orientation is applied. The previews and the raw data are not cut to it. A
    /// viewer that shows the picture as it was framed cuts them itself.
    ///
    /// Read from Canon's MakerNote, its AspectInfo, in a CR3. The file's full-size
    /// picture has the size of `image_size`, so the rectangle fits it as it is. A
    /// smaller preview needs it scaled.
    ///
    /// `None` when:
    ///
    /// - the camera was set to the picture's own shape, or the file records no such
    ///   rectangle;
    /// - the rectangle is empty, does not lie inside the picture, or is not in its
    ///   middle, as a camera's crop is;
    /// - the file is a JPEG or a TIFF picture, which the camera has already cut;
    /// - the file is a DNG, a NEF or an ARW, whose record of one, if it has any, is not
    ///   read. So `None` does not say that the camera was set to no other shape.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.cr3")?;
    /// if let Some(crop) = file.metadata().aspect_crop() {
    ///     println!("framed as {crop}"); // 4000x4000 at (1000, 0)
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn aspect_crop(&self) -> Option<Rectangle> {
        self.aspect_crop
    }

    /// Where the camera focused, as the file records it: the camera's own
    /// record only, never an estimate from the picture.
    ///
    /// It is the primary point of [`focus_points`](Self::focus_points) as
    /// a [`Focus`], with the list's frame and origin. The docs of
    /// [`Focus`] say which cameras record one.
    ///
    /// It is `None` when there is no list, or the list names no primary:
    ///
    /// - in a file of a maker other than Nikon, Sony or Canon;
    /// - on a manual-focus shot;
    /// - on a shot of a Canon camera with several areas in focus, unless it is a compact
    ///   camera, which says which one is the primary. Then
    ///   [`focus_points`](Self::focus_points) has the areas, so read that when this is
    ///   `None`. It is so on 49 of the 110 public CR3 files, and 44 give a focus. A
    ///   compact camera gives none either if the area it names is not in the list;
    /// - on a shot of a Canon camera with no area in focus;
    /// - when the file records no position, and names no point that
    ///   raw-files can place. A shot through the viewfinder of a Nikon
    ///   DSLR is one, on a body without a table of points;
    /// - in a record of a layout raw-files does not read, such as an
    ///   AFInfo2 version it does not know;
    /// - on a crop whose point cannot be placed on the cropped picture;
    /// - in a JPEG or a TIFF picture whose picture has another shape than
    ///   the frame the point is measured in, as an export cut or turned
    ///   upright has.
    ///
    /// A JPEG that an editor cut to the camera's shape, or cut from a
    /// Nikon crop-mode JPEG, keeps a point that may be misplaced
    /// ([the open questions on JPEG files](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/open-questions.md#1-decisions-for-the-maintainers)).
    ///
    /// The format notes hold each maker's rules:
    ///
    /// - Nikon: [the notes on Nikon's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#86-focus-point);
    /// - Sony: [the notes on Sony's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#96-focus-point);
    /// - Canon: [the notes on Canon's focus](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/makernote-and-metadata.md#13-the-focus);
    /// - a camera's JPEG: [the notes on a JPEG's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/container-and-metadata.md#12-recommendation-for-raw-files), item 7.
    ///
    /// # Examples
    ///
    /// Where the camera focused, and whether it confirmed focus there:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// if let Some(focus) = file.metadata().focus() {
    ///     let (center, frame) = (focus.center(), focus.frame());
    ///     println!("focused at {center} on a frame of {frame} pixels");
    ///     match focus.in_focus() {
    ///         Some(true) => println!("in focus"),
    ///         Some(false) => println!("missed focus"),
    ///         None => println!("focus not recorded"),
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn focus(&self) -> Option<Focus> {
        self.focus_points.as_ref()?.primary_focus()
    }

    /// The autofocus points the camera used for the picture, in one frame
    /// (see [`FocusPoints`]): each with its number when the file gives one,
    /// the center of its area, the area's size when recorded, and whether
    /// the camera confirmed focus there when the file says; which of them
    /// is the primary, the one [`focus`](Self::focus) reports; and where
    /// the points came from. The AF-area mode the camera was set to is a
    /// camera setting,
    /// [`CameraSettings::focus_area_mode`](crate::CameraSettings::focus_area_mode),
    /// given whether or not the file gives points.
    ///
    /// A position that a Nikon or a Sony camera recorded is a list of one point, its
    /// primary, with no number and the origin
    /// [`Recorded`](crate::FocusOrigin::Recorded). A Canon camera's list is the same,
    /// but with every area that was in focus. In a CR3 the areas lie in the whole
    /// picture, as the previews show it, whatever aspect ratio the camera was set to.
    /// [`aspect_crop`](Self::aspect_crop) is a part of that picture. A point placed from a
    /// table of the body's points comes with the other points of the table
    /// that the file names as used, in number order. Each has its number
    /// and the table's box, and the list has the origin
    /// [`Table`](crate::FocusOrigin::Table). On a crop, a point the crop's
    /// window leaves out is not in the list, and
    /// [`placed_focus_layout`](Self::placed_focus_layout) gives the body's
    /// whole grid of points in the list's frame.
    ///
    /// It is `None` for the reasons [`focus`](Self::focus) gives, but for the missing
    /// primary. Every list the readers give has a primary, except a Canon camera's with
    /// several areas in focus. A compact camera's has one then too, unless the area it
    /// names is not in the list or its record ends early. No file measured is so.
    ///
    /// # Examples
    ///
    /// Every point the camera used, the primary marked, and the AF-area
    /// mode beside them:
    ///
    /// ```no_run
    /// use raw_files::CameraFile;
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let metadata = file.metadata();
    /// if let Some(points) = metadata.focus_points() {
    ///     for (index, point) in points.points().iter().enumerate() {
    ///         let primary = points.primary_index() == Some(index);
    ///         let mark = if primary { ", the primary" } else { "" };
    ///         println!("a point at {}{mark}", point.center());
    ///     }
    ///     if let Some(mode) = metadata.camera_settings().focus_area_mode() {
    ///         println!("AF-area mode: {mode}");
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn focus_points(&self) -> Option<&FocusPoints> {
        self.focus_points.as_ref()
    }

    /// The layout of the body's autofocus points (see [`FocusLayout`]):
    /// every point the body has, each with its number, the center of its
    /// box and the box's size, in the frame of raw-files' table of that
    /// body, the body's full-size output.
    ///
    /// A file has a layout only from a table of the body's points, for a
    /// body whose table is in raw-files, the body the file's Model names.
    /// The
    /// [NEF format notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/autofocus-points.md)
    /// record each body measured, and the tables in raw-files are written
    /// from those records, so a body the notes record has a layout only
    /// when its table is in raw-files. It is `None` for every other body
    /// and when the file names no Model.
    ///
    /// A body with one layout, such as the Nikon D600, gives it from the
    /// Model alone, whatever the shot and whatever the file's MakerNote
    /// holds, so a manual-focus or live-view shot of such a body has it
    /// too, as does a file whose MakerNote is missing or cannot be read,
    /// such as an editor's re-save that keeps the Model. A body whose
    /// files name one of several layouts, each by its own layout code, as
    /// the Nikon D780's files name its 51 points through the viewfinder or
    /// its 81 points in live view, will give the layout that the file's
    /// layout code names, and `None` when the file names none.
    ///
    /// The layout's frame is always the table's: on a shot in a crop mode,
    /// the points of [`focus_points`](Self::focus_points) are in the
    /// crop's frame, not in the layout's, as they are in the window of the
    /// frame that a JPEG of some sizes shows, such as the Nikon D600's
    /// Medium JPEG. [`placed_focus_layout`](Self::placed_focus_layout)
    /// gives the layout placed on such a shot's picture.
    ///
    /// # Examples
    ///
    /// Every point of the body, with the points the camera used marked,
    /// matched by their numbers:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, FocusPoint};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let metadata = file.metadata();
    /// if let Some(layout) = metadata.focus_layout() {
    ///     let used: Vec<u16> = metadata
    ///         .focus_points()
    ///         .map(|points| points.points().iter().filter_map(FocusPoint::number).collect())
    ///         .unwrap_or_default();
    ///     for point in layout.points() {
    ///         let number = point.number();
    ///         let mark = if used.contains(&number) { ", used" } else { "" };
    ///         println!("point {number} at {}{mark}", point.center());
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn focus_layout(&self) -> Option<FocusLayout> {
        self.focus_layout
    }

    /// The layout of the body's autofocus points placed on the file's
    /// picture (see [`PlacedFocusLayout`]): every point of raw-files' table
    /// of the body that the picture shows, each with its number, the
    /// center of its box and the box's size, in the part of the table's
    /// frame that the picture shows. That frame has the framing of the
    /// picture and its previews, though not always the picture's size, so
    /// the layout is scaled onto any of them, the picture itself included.
    ///
    /// A viewer draws it on a preview with
    /// [`PlacedFocusLayout::scaled_to`], a crop's included, and marks on it
    /// the points of [`focus_points`](Self::focus_points), found by their
    /// numbers. [`focus_layout`](Self::focus_layout) gives the same points
    /// in the table's own frame.
    ///
    /// A file has one when its body has a table in raw-files, as for
    /// [`focus_layout`](Self::focus_layout), and the place of its picture
    /// in the table's frame is known. The frame is then:
    ///
    /// - the table's, on a shot that is not a crop, in a raw file and in
    ///   a JPEG or a TIFF picture whose picture is the whole frame, at any
    ///   size;
    /// - the crop's window, on a crop the table's record confirms;
    /// - the window of the frame that a JPEG of some sizes shows, such as
    ///   the Nikon D600's Medium JPEG.
    ///
    /// It does not depend on the shot's focus: a manual-focus or live-view
    /// shot has it, as does a shot whose point raw-files cannot place.
    /// Where [`focus_points`](Self::focus_points) are placed from the table,
    /// their frame is this layout's. A point of the table whose box the
    /// picture does not hold whole is left out.
    ///
    /// It is `None` where the picture's place in the table's frame is not
    /// known, even when [`focus_layout`](Self::focus_layout) gives the
    /// table:
    ///
    /// - on a crop the table's record does not confirm, or whose origin is
    ///   not the window's;
    /// - on a crop-mode JPEG whose size is not the crop's window, such as
    ///   one at a smaller size;
    /// - in a JPEG or a TIFF picture whose picture has another shape than
    ///   the frame, as an export cut or turned upright has;
    /// - in a file whose MakerNote is missing or cannot be read, which
    ///   does not say whether the shot is a crop.
    ///
    /// A JPEG that an editor cut to the camera's shape, or cut or scaled
    /// to exactly a size whose window the table keeps, such as the D600's
    /// Medium size, keeps a placed layout that may be misplaced, as its
    /// points are
    /// ([the open questions on JPEG files](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/open-questions.md#1-decisions-for-the-maintainers)).
    ///
    /// The D600's windows, and how many of its points each holds, are in
    /// [the notes on the D600's layout](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/autofocus-points.md#210-the-layout-on-the-picture).
    ///
    /// # Examples
    ///
    /// The grid of the body's points on a file's largest preview, with the
    /// points the camera used marked, matched by their numbers:
    ///
    /// ```no_run
    /// use raw_files::{CameraFile, FocusPoint};
    ///
    /// # fn main() -> raw_files::Result<()> {
    /// let file = CameraFile::open("photo.nef")?;
    /// let metadata = file.metadata();
    /// let layout = metadata.placed_focus_layout();
    /// if let (Some(layout), Some(preview)) = (layout, file.largest_preview()) {
    ///     let used: Vec<u16> = metadata
    ///         .focus_points()
    ///         .map(|points| points.points().iter().filter_map(FocusPoint::number).collect())
    ///         .unwrap_or_default();
    ///     if let Ok(grid) = layout.scaled_to(preview.size()) {
    ///         for point in grid.points() {
    ///             let (number, center, size) = (point.number(), point.center(), point.size());
    ///             let mark = if used.contains(&number) { ", used" } else { "" };
    ///             println!("point {number}: a box of {size} at {center}{mark}");
    ///         }
    ///     }
    /// }
    /// # Ok(())
    /// # }
    /// ```
    #[must_use]
    pub fn placed_focus_layout(&self) -> Option<&PlacedFocusLayout> {
        self.placed_focus_layout.as_ref()
    }

    /// Sets the camera, in place of the one it had; [`camera`](Self::camera)
    /// reads it.
    #[must_use]
    pub fn with_camera(mut self, camera: Camera) -> Self {
        self.camera = camera;
        self
    }

    /// Sets the software that wrote the file, in place of any set before;
    /// [`software`](Self::software) reads it.
    #[must_use]
    pub fn with_software(mut self, software: impl Into<String>) -> Self {
        self.software = Some(software.into());
        self
    }

    /// Sets who made the picture and what they wrote about it, in place of
    /// the authorship it had; [`authorship`](Self::authorship) reads it.
    #[must_use]
    pub fn with_authorship(mut self, authorship: Authorship) -> Self {
        self.authorship = authorship;
        self
    }

    /// Sets where the picture was taken, in place of any location set
    /// before; [`location`](Self::location) reads it.
    #[must_use]
    pub fn with_location(mut self, location: Location) -> Self {
        self.location = Some(location);
        self
    }

    /// Sets the XMP packet the file embeds, in place of any packet set
    /// before; [`xmp`](Self::xmp) reads it.
    #[must_use]
    pub fn with_xmp(mut self, xmp: Xmp) -> Self {
        self.xmp = Some(xmp);
        self
    }

    /// Sets the IPTC block the file embeds, in place of any block set
    /// before; [`iim`](Self::iim) reads it.
    #[must_use]
    pub fn with_iim(mut self, iim: Iim) -> Self {
        self.iim = Some(iim);
        self
    }

    /// Sets when the picture was taken, in place of any time set before;
    /// [`capture_time`](Self::capture_time) reads it.
    #[must_use]
    pub fn with_capture_time(mut self, time: DateTime) -> Self {
        self.capture_time = Some(time);
        self
    }

    /// Sets when the picture was stored as digital data, in place of any
    /// time set before; [`digitized_time`](Self::digitized_time) reads it.
    #[must_use]
    pub fn with_digitized_time(mut self, time: DateTime) -> Self {
        self.digitized_time = Some(time);
        self
    }

    /// Sets how to turn the picture upright, in place of the orientation
    /// it had; [`orientation`](Self::orientation) reads it.
    #[must_use]
    pub fn with_orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Sets the exposure, in place of the one it had;
    /// [`exposure`](Self::exposure) reads it.
    #[must_use]
    pub fn with_exposure(mut self, exposure: Exposure) -> Self {
        self.exposure = exposure;
        self
    }

    /// Sets the camera settings, in place of the ones it had;
    /// [`camera_settings`](Self::camera_settings) reads them.
    #[must_use]
    pub fn with_camera_settings(mut self, settings: CameraSettings) -> Self {
        self.camera_settings = settings;
        self
    }

    /// Sets the camera's state, in place of the one it had;
    /// [`camera_state`](Self::camera_state) reads it.
    #[must_use]
    pub fn with_camera_state(mut self, state: CameraState) -> Self {
        self.camera_state = state;
        self
    }

    /// Sets the settings of the camera's menus, in place of the ones it
    /// had; [`menu_settings`](Self::menu_settings) reads them.
    #[must_use]
    pub fn with_menu_settings(mut self, settings: MenuSettings) -> Self {
        self.menu_settings = settings;
        self
    }

    /// Sets the lens, in place of the one it had; [`lens`](Self::lens)
    /// reads it.
    #[must_use]
    pub fn with_lens(mut self, lens: Lens) -> Self {
        self.lens = lens;
        self
    }

    /// Sets the size of the raw data, in place of any set before;
    /// [`raw_size`](Self::raw_size) reads it.
    #[must_use]
    pub fn with_raw_size(mut self, size: Size) -> Self {
        self.raw_size = Some(size);
        self
    }

    /// Sets the size of the visible image, in place of any set before;
    /// [`image_size`](Self::image_size) reads it.
    #[must_use]
    pub fn with_image_size(mut self, size: Size) -> Self {
        self.image_size = Some(size);
        self
    }

    /// Sets the part of the picture that the camera's aspect ratio keeps, in place of
    /// any set before; [`aspect_crop`](Self::aspect_crop) reads it.
    #[must_use]
    pub fn with_aspect_crop(mut self, crop: Rectangle) -> Self {
        self.aspect_crop = Some(crop);
        self
    }

    /// Sets where the camera focused, as a list of that one point, in
    /// place of any focus or list set before: the point with no number, as
    /// the primary, in the focus's frame and with its origin, and no area
    /// mode, as [`FocusPoints::from(focus)`](FocusPoints::from) makes it.
    /// [`focus`](Self::focus) reads the focus back as given, and
    /// [`focus_points`](Self::focus_points) gives the list; a later
    /// `with_focus` or [`with_focus_points`](Self::with_focus_points)
    /// replaces it.
    #[must_use]
    pub fn with_focus(mut self, focus: Focus) -> Self {
        self.focus_points = Some(FocusPoints::from(focus));
        self
    }

    /// Sets the autofocus points the camera used, in place of any list or
    /// focus set before; [`focus_points`](Self::focus_points) reads it, and
    /// [`focus`](Self::focus) gives its primary.
    #[must_use]
    pub fn with_focus_points(mut self, points: FocusPoints) -> Self {
        self.focus_points = Some(points);
        self
    }

    /// Sets the layout of the body's autofocus points, in place of any set
    /// before; [`focus_layout`](Self::focus_layout) reads it. The focus,
    /// the points and the placed layout are left as they were, as
    /// [`with_focus`](Self::with_focus),
    /// [`with_focus_points`](Self::with_focus_points) and
    /// [`with_placed_focus_layout`](Self::with_placed_focus_layout) leave
    /// this one.
    #[must_use]
    pub fn with_focus_layout(mut self, layout: FocusLayout) -> Self {
        self.focus_layout = Some(layout);
        self
    }

    /// Sets the layout of the body's autofocus points placed on the
    /// picture, in place of any set before;
    /// [`placed_focus_layout`](Self::placed_focus_layout) reads it. The
    /// focus, the points and the layout in the table's frame are left as
    /// they were, as their setters leave this one.
    #[must_use]
    pub fn with_placed_focus_layout(mut self, layout: PlacedFocusLayout) -> Self {
        self.placed_focus_layout = Some(layout);
        self
    }
}

#[cfg(test)]
mod tests;
