// SPDX-License-Identifier: MIT OR Apache-2.0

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
//! Every value is optional. A file may not record it, or may record it in a
//! way that cannot be read, such as a tag of the wrong type; either way the
//! value is `None`, and the others are unaffected.
//!
//! A program that uses raw-files can build these values for its own tests,
//! without a camera file: [`Metadata`], [`Camera`], [`Authorship`],
//! [`Exposure`], [`Lens`], [`CameraSettings`], [`CameraState`],
//! [`FocusPoints`], [`Location`], [`Xmp`] and [`Iim`] through their
//! `with_…` methods, and a
//! [`Focus`], a
//! [`FocusLayout`], a [`DateTime`], a [`Rational`] and a location's
//! coordinates through their checked constructors.
//! [`Metadata`]'s docs show how.

use std::hash::{Hash, Hasher};

use crate::authorship::Authorship;
use crate::camera::Camera;
use crate::camera_settings::CameraSettings;
use crate::camera_state::CameraState;
use crate::datetime::DateTime;
use crate::focus::{Focus, FocusLayout, FocusPoints, PlacedFocusLayout};
use crate::geometry::Size;
use crate::iim::Iim;
use crate::location::Location;
use crate::orientation::Orientation;
use crate::rational::{Rational, SignedRational};
use crate::xmp::Xmp;

/// What the camera recorded about a picture.
/// [`CameraFile::metadata`](crate::CameraFile::metadata) gives it, read when
/// the file is opened. The [crate docs](crate#what-a-file-gives) list its
/// values, each with the method that reads it.
///
/// Every value is `None` when the file does not record it, or records it
/// in a way that cannot be read. A damaged value costs only itself, and a
/// damaged directory only the values in it. The rest is still read, and
/// the file still opens with its previews.
///
/// A program builds a `Metadata` for its tests without a file.
/// `Metadata::default()` is an empty one: every value is `None`, and the
/// orientation is [`NoTransforms`](Orientation::NoTransforms). A `with_…`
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
/// Every value is optional, so each is handled on its own; a file that
/// lacks one still gives the others:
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
/// empty one, and read back what they set; what they do not set stays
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
/// let points = metadata.focus_points().expect("a focus is a list of one point");
/// assert_eq!(points.points().len(), 1);
/// assert_eq!(
///     points.primary().map(|point| point.center()),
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
    pub(crate) lens: Lens,
    pub(crate) raw_size: Option<Size>,
    pub(crate) image_size: Option<Size>,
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
    /// NEF, ARW and JPEG files give them alike, from the standard TIFF and
    /// Exif tags; nothing is read from a maker's MakerNote. A program's
    /// tests build the authorship with the `with_…` methods of
    /// [`Authorship`] and set it with
    /// [`with_authorship`](Self::with_authorship).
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
    pub fn location(&self) -> Option<&Location> {
        self.location.as_ref()
    }

    /// The XMP packet the file embeds (see [`Xmp`]): every property it
    /// holds, as a sidecar gives them. A camera writes a packet into its
    /// raw files, and an editor writes the rating, the label and its own
    /// settings there.
    ///
    /// A NEF or ARW file holds its packet in IFD0's tag 0x02BC, of type
    /// BYTE or UNDEFINED (XMP Part 3, Table 13). A JPEG file holds it in an
    /// APP1 segment whose payload starts with `http://ns.adobe.com/xap/1.0/`
    /// and a zero byte (Table 6). It is read and parsed when the file is
    /// opened, wherever it lies. It is `None`:
    ///
    /// - when the file holds no packet;
    /// - when IFD0's 0x02BC is of another type, or so short that it is held
    ///   in the entry itself;
    /// - when the packet is longer than the cap on one value
    ///   ([`Limits::max_value_bytes`](crate::Limits::max_value_bytes));
    /// - when it does not parse, as [`Xmp::from_bytes`] would refuse it.
    ///   A NEF's or ARW's stays reachable as the bytes of IFD0's 0x02BC,
    ///   from [`CameraFile::entries`](crate::CameraFile::entries). A JPEG's
    ///   is not reachable through raw-files: its segments are not entries.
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
    /// - in a NEF or ARW file, IFD0's tag 0x83BB, of type UNDEFINED, BYTE
    ///   or LONG, its value read as bytes whatever the type; else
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
    ///   [`Iim::from_bytes`] would refuse it. A NEF's or ARW's stays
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
    pub fn iim(&self) -> Option<&Iim> {
        self.iim.as_ref()
    }

    /// When the picture was taken, as the camera's clock showed it: the
    /// Exif DateTimeOriginal, with its fraction of a second and its offset
    /// from UTC when the file records them (see [`DateTime`]). The offset
    /// is the Exif one or, on older Nikon bodies, which record none, the
    /// time-zone setting of the camera's clock.
    ///
    /// Both are what the camera was set to. A clock that was never set
    /// gives its default date, which the library cannot tell from a real
    /// one: the raw.pixls.us sample 2956 of the Nikon 1 J1 records
    /// 2010-01-01 00:11, with its time-zone setting of +02:00.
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
    /// let times = (metadata.capture_time(), metadata.digitized_time());
    /// if let (Some(taken), Some(stored)) = times
    ///     && taken != stored
    /// {
    ///     println!("taken {taken}, stored {stored}");
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub fn digitized_time(&self) -> Option<DateTime> {
        self.digitized_time
    }

    /// What a viewer must do to the stored pixels to show the picture
    /// upright. For a file, it is the same value the previews carry
    /// ([`Preview::orientation`](crate::Preview::orientation)), and
    /// [`NoTransforms`](Orientation::NoTransforms) when the file records
    /// none.
    pub fn orientation(&self) -> Orientation {
        self.orientation
    }

    /// The exposure the picture was taken with. Always present, though each
    /// of its values is optional.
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
    /// NEF, ARW and JPEG files give the settings that their standard tags
    /// record. The files of Nikon and Sony cameras, raw and JPEG, also
    /// give those their MakerNote records in plain tags.
    /// [`CameraSettings`] says which settings each maker's files give, and
    /// each of its getters where its value comes from. A program's tests
    /// build the settings with the `with_…` methods of [`CameraSettings`]
    /// and set them with
    /// [`with_camera_settings`](Self::with_camera_settings).
    pub fn camera_settings(&self) -> &CameraSettings {
        &self.camera_settings
    }

    /// The state the camera was in when it took the picture, such as how
    /// many times it had released its shutter (see [`CameraState`]).
    /// Always present, though each of its values is optional.
    pub fn camera_state(&self) -> &CameraState {
        &self.camera_state
    }

    /// The lens the picture was taken with. Always present, though each of
    /// its values is optional: a file that describes no lens gives a lens
    /// with every value `None`.
    pub fn lens(&self) -> &Lens {
        &self.lens
    }

    /// The size of the raw data as stored, before any orientation is
    /// applied.
    ///
    /// It can include masked border pixels and padding beyond the visible
    /// image. On a camera's medium or small raw it is that smaller stored
    /// size, not the sensor's. A JPEG file holds no raw data, so it has no
    /// raw size.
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
    /// It is the default crop, not an aspect ratio chosen in the camera. On
    /// a Nikon small raw it counts the stored pixels, which can differ from
    /// the size the camera's menu names. For a RAW file, it is `None` when
    /// there is no raw size.
    ///
    /// It counts stored pixels, which are not always square. A Nikon D1X
    /// stores one row for every two rows of the picture: its image size is
    /// about 3:1, and the picture 3:2, the shape of its preview. Its raw
    /// directory records this, with an XResolution twice its YResolution,
    /// which the raw view gives ([`tags::tiff::X_RESOLUTION`] and
    /// [`tags::tiff::Y_RESOLUTION`]).
    ///
    /// For a JPEG file, it is the size its frame header gives: the picture's
    /// own size.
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
    pub fn image_size(&self) -> Option<Size> {
        self.image_size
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
    /// - in a file of a maker other than Nikon or Sony;
    /// - on a manual-focus shot;
    /// - when the file records no position, and names no point that
    ///   raw-files can place. A shot through the viewfinder of a Nikon
    ///   DSLR is one, on a body without a table of points;
    /// - in a record of a layout raw-files does not read, such as an
    ///   AFInfo2 version it does not know;
    /// - on a crop whose point cannot be placed on the cropped picture;
    /// - in a JPEG whose picture has another shape than the frame the
    ///   point is measured in, as an export cut or turned upright has.
    ///
    /// A JPEG that an editor cut to the camera's shape, or cut from a
    /// Nikon crop-mode JPEG, keeps a point that may be misplaced
    /// ([the open questions on JPEG files](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/open-questions.md#1-decisions-for-the-maintainers)).
    ///
    /// The format notes hold each maker's rules:
    ///
    /// - Nikon: [the notes on Nikon's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/makernote-and-metadata.md#86-focus-point);
    /// - Sony: [the notes on Sony's focus point](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/makernote-and-metadata.md#96-focus-point);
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
    /// A position the camera recorded is a list of one point, its primary,
    /// with no number and the origin
    /// [`Recorded`](crate::FocusOrigin::Recorded). A point placed from a
    /// table of the body's points comes with the other points of the table
    /// that the file names as used, in number order. Each has its number
    /// and the table's box, and the list has the origin
    /// [`Table`](crate::FocusOrigin::Table). On a crop, a point the crop's
    /// window leaves out is not in the list, and
    /// [`placed_focus_layout`](Self::placed_focus_layout) gives the body's
    /// whole grid of points in the list's frame.
    ///
    /// It is `None` for the reasons [`focus`](Self::focus) gives. Every list
    /// the readers give has a primary.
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
    ///   a JPEG whose picture is the whole frame, at any size;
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
    /// - in a JPEG whose picture has another shape than the frame, as an
    ///   export cut or turned upright has;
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

/// The exposure of a picture: its sensitivity, how long and how wide the
/// lens was open, at what focal length, also in 35 mm terms, the
/// compensation chosen, and how far away the subject was.
///
/// Every value is `None` when the file does not record it or records it in
/// a way that cannot be read. A zero ISO, exposure time, f-number, focal
/// length, focal length in 35 mm terms or subject distance means the camera
/// did not know it, and the readers never return one: the value is `None`,
/// unless, for the ISO, another of the file's sensitivity tags gives it. A
/// zero exposure bias is a real value.
///
/// `Exposure::default()` is an empty one, with every value `None`. A
/// caller's tests start from it and set the values they need with the
/// `with_…` methods, such as [`with_iso`](Self::with_iso), each named after
/// the method that reads the value back and each replacing any value set
/// before. The empty `Exposure` is the start of every chain.
///
/// The `with_…` methods store each value as given: none refuses or changes
/// one, so a test reads back even a zero it wrote, such as an ISO of 0 or
/// an f-number of 0/10, though the readers never return a zero ISO,
/// exposure time, f-number, focal length, focal length in 35 mm terms or
/// subject distance. `Exposure` is `Clone` and not `Copy`.
///
/// # Examples
///
/// The exposure in lowest terms, such as `1/320 s, f/9, ISO 64` from the
/// fractions as stored (`10/3200` and `900/100`):
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// let exposure = file.metadata().exposure();
/// if let (Some(time), Some(f_number), Some(iso)) = (
///     exposure.exposure_time(),
///     exposure.f_number(),
///     exposure.iso(),
/// ) {
///     println!("{} s, f/{}, ISO {iso}", time.reduced(), f_number.to_f64());
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Exposure {
    pub(crate) iso: Option<u32>,
    pub(crate) exposure_time: Option<Rational>,
    pub(crate) f_number: Option<Rational>,
    pub(crate) focal_length: Option<Rational>,
    pub(crate) focal_length_in_35mm_film: Option<u32>,
    pub(crate) exposure_bias: Option<SignedRational>,
    pub(crate) subject_distance: Option<SubjectDistance>,
}

impl Exposure {
    /// The ISO sensitivity, such as 64.
    ///
    /// For a file, 65535 means 65535 or more: Exif records that value for
    /// any higher sensitivity, and it is kept when the file records no
    /// exact one. A recorded 0 means the camera did not know it, and the
    /// readers give `None`, unless another of the file's sensitivity tags
    /// gives the ISO.
    pub fn iso(&self) -> Option<u32> {
        self.iso
    }

    /// How long the shutter was open, in seconds, as stored, such as
    /// 10/3200 for 1/320 s.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`.
    pub fn exposure_time(&self) -> Option<Rational> {
        self.exposure_time
    }

    /// The f-number the picture was taken at, as stored, such as 900/100
    /// for f/9.
    ///
    /// A recorded 0 means the camera did not know it, as with the manual
    /// lens of the public ILCE-7S sample 1582, and the readers give `None`.
    pub fn f_number(&self) -> Option<Rational> {
        self.f_number
    }

    /// The focal length the picture was taken at, in millimeters, as
    /// stored: the lens's actual focal length, not its 35 mm equivalent,
    /// which [`focal_length_in_35mm_film`](Self::focal_length_in_35mm_film)
    /// gives.
    ///
    /// A recorded 0 means the camera did not know it, as with the manual
    /// lens of the public ILCE-7S sample 1582, and the readers give `None`.
    pub fn focal_length(&self) -> Option<Rational> {
        self.focal_length
    }

    /// The focal length in 35 mm terms the camera recorded, in whole
    /// millimeters: the focal length that would give the same field of
    /// view on a 35 mm film (full-frame) camera, so that pictures from
    /// bodies with different sensor sizes compare, such as 75 for a 50 mm
    /// lens on a Nikon DX body. It is Exif's FocalLengthIn35mmFilm.
    ///
    /// A recorded 0 means the camera did not know it, as with the manual
    /// lens of the public ILCE-7S sample 1582, and the readers give `None`.
    pub fn focal_length_in_35mm_film(&self) -> Option<u32> {
        self.focal_length_in_35mm_film
    }

    /// The exposure compensation chosen, in EV, as stored, such as -2/3.
    /// A zero, such as 0/6, means no compensation, not an unknown one.
    pub fn exposure_bias(&self) -> Option<SignedRational> {
        self.exposure_bias
    }

    /// How far away the subject was: Exif's SubjectDistance, a distance
    /// in meters as stored, such as 25/10 for 2.5 m, or infinity.
    ///
    /// A numerator of 0xFFFFFFFF is infinity, whatever the denominator, as
    /// Exif defines it. Only the Exif tag is read: no documentation gives
    /// the scale of the focus distance that Nikon's LensData holds.
    ///
    /// `None` when:
    ///
    /// - the file does not record the tag, as no Nikon or Sony file
    ///   measured does, or not as a RATIONAL;
    /// - the numerator is 0, which Exif writes for a distance the camera
    ///   did not know;
    /// - the denominator is 0.
    pub fn subject_distance(&self) -> Option<SubjectDistance> {
        self.subject_distance
    }

    /// Sets the ISO sensitivity, in place of any set before;
    /// [`iso`](Self::iso) reads it.
    #[must_use]
    pub fn with_iso(mut self, iso: u32) -> Self {
        self.iso = Some(iso);
        self
    }

    /// Sets how long the shutter was open, in seconds, in place of any time
    /// set before; [`exposure_time`](Self::exposure_time) reads it.
    #[must_use]
    pub fn with_exposure_time(mut self, seconds: Rational) -> Self {
        self.exposure_time = Some(seconds);
        self
    }

    /// Sets the f-number, in place of any set before;
    /// [`f_number`](Self::f_number) reads it.
    #[must_use]
    pub fn with_f_number(mut self, f_number: Rational) -> Self {
        self.f_number = Some(f_number);
        self
    }

    /// Sets the focal length, in millimeters, in place of any set before;
    /// [`focal_length`](Self::focal_length) reads it.
    #[must_use]
    pub fn with_focal_length(mut self, millimeters: Rational) -> Self {
        self.focal_length = Some(millimeters);
        self
    }

    /// Sets the focal length in 35 mm terms, in whole millimeters, in place
    /// of any set before;
    /// [`focal_length_in_35mm_film`](Self::focal_length_in_35mm_film) reads
    /// it.
    #[must_use]
    pub fn with_focal_length_in_35mm_film(mut self, millimeters: u32) -> Self {
        self.focal_length_in_35mm_film = Some(millimeters);
        self
    }

    /// Sets the exposure compensation, in EV, in place of any set before;
    /// [`exposure_bias`](Self::exposure_bias) reads it.
    #[must_use]
    pub fn with_exposure_bias(mut self, ev: SignedRational) -> Self {
        self.exposure_bias = Some(ev);
        self
    }

    /// Sets how far away the subject was, in place of any distance set
    /// before; [`subject_distance`](Self::subject_distance) reads it.
    #[must_use]
    pub fn with_subject_distance(mut self, distance: SubjectDistance) -> Self {
        self.subject_distance = Some(distance);
        self
    }
}

/// How far away the subject of a picture was, as Exif's SubjectDistance
/// records it: a distance in meters, or infinity.
///
/// A distance the camera did not know is no `SubjectDistance`: the
/// readers give `None` for it. Exif defines these two cases and no other,
/// so the enum is exhaustive.
///
/// [`Meters`](Self::Meters) holds the fraction as stored, so `25/10` and
/// `5/2` are not equal, as for every [`Rational`], and the enum has no
/// order. A caller sorts by [`to_meters`](Self::to_meters). It has no
/// `Display` either: a caller writes the distance in the unit and the
/// language it needs. A value built in a test may hold any fraction in
/// `Meters`. The readers never give one with a zero numerator or
/// denominator, nor with a numerator of 0xFFFFFFFF, which they give as
/// [`Infinity`](Self::Infinity), as Exif defines it.
///
/// # Examples
///
/// ```
/// use raw_files::{Rational, SubjectDistance};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let near = SubjectDistance::Meters(Rational::new(25, 10)?);
/// let text = match near {
///     SubjectDistance::Meters(meters) => format!("{} m", meters.to_f64()),
///     SubjectDistance::Infinity => "infinity".to_string(),
/// };
/// assert_eq!(text, "2.5 m");
/// assert!(near.to_meters() < SubjectDistance::Infinity.to_meters());
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SubjectDistance {
    /// A distance in meters, as stored, such as `25/10` for 2.5 m.
    Meters(Rational),
    /// Infinity: Exif's numerator of 0xFFFFFFFF.
    Infinity,
}

impl SubjectDistance {
    /// The distance in meters, as a floating-point number to sort or
    /// compare by: [`f64::INFINITY`] for [`Infinity`](Self::Infinity).
    /// The fraction of a value built with a zero denominator gives what
    /// [`Rational::to_f64`] gives for it.
    pub fn to_meters(self) -> f64 {
        match self {
            Self::Meters(meters) => meters.to_f64(),
            Self::Infinity => f64::INFINITY,
        }
    }

    /// The distance Exif's SubjectDistance `recorded` gives: infinity
    /// for a numerator of 0xFFFFFFFF, whatever the denominator, then
    /// `None` for a numerator or a denominator of 0, then the distance
    /// in meters (CIPA DC-008-2026, 4.6.6.7.18, p. 60). The standard tests
    /// the numerator alone, so infinity comes first.
    pub(crate) fn from_exif(recorded: Rational) -> Option<Self> {
        if recorded.numerator == u32::MAX {
            return Some(Self::Infinity);
        }
        Rational::known(recorded.numerator, recorded.denominator).map(Self::Meters)
    }
}

/// The lens a picture was taken with, as the file describes it: its maker
/// and model as the file records them, its serial number, its range of
/// focal lengths with the widest aperture at each end, and its firmware's
/// version.
///
/// A prime lens has the same shortest and longest focal length. A camera
/// with a fixed lens may describe it by its ranges alone, with no model.
///
/// Every value is `None` when the file does not record it or records it in
/// a way that cannot be read; a file that describes no lens gives a lens
/// with every value `None`. Focal lengths are in millimeters, the lens's
/// actual ones, not their 35 mm equivalents; apertures are f-numbers. Both
/// are fractions as stored, and a zero, which a file writes for a value it
/// does not know, is read as `None`, unless the file is a Nikon one whose
/// Exif gives none of the four: they are then read from Nikon's
/// MakerNote.
///
/// `Lens::default()` is an empty one, with every value `None`. A caller's
/// tests start from it and set the values they need with the `with_…`
/// methods, such as [`with_recorded_model`](Self::with_recorded_model),
/// each named after the method that reads the value back and each replacing
/// any value set before. The empty `Lens` is the start of every chain. Two
/// lenses are equal when every getter gives the same value for both.
///
/// The `with_…` methods store each value as given. A text is not trimmed or
/// otherwise changed, and a model made only of `-` characters is kept,
/// though the readers leave such a model out of a file: they clean a file's
/// text before they store it, and a test gets back what it wrote. A text
/// may be a `&str`, which is copied, or a `String`, which is moved.
///
/// # Examples
///
/// The lens's name and its range of focal lengths, such as
/// `NIKKOR Z 14-30mm f/4 S` and `14-30 mm`, each when the file records it:
///
/// ```no_run
/// use raw_files::CameraFile;
///
/// # fn main() -> raw_files::Result<()> {
/// let file = CameraFile::open("photo.nef")?;
/// let lens = file.metadata().lens();
/// if let Some(name) = lens.recorded_model() {
///     println!("lens: {name}");
/// }
/// if let (Some(min), Some(max)) = (lens.min_focal_length(), lens.max_focal_length()) {
///     println!("focal lengths: {}-{} mm", min.to_f64(), max.to_f64());
/// }
/// # Ok(())
/// # }
/// ```
///
/// A program's tests build a camera's fixed 9-72 mm f/2.8-4.5 lens, which
/// its files describe by the range alone, and a lens described by its name
/// alone:
///
/// ```
/// use raw_files::{Lens, Rational};
///
/// # fn main() -> Result<(), raw_files::ValueError> {
/// let fixed = Lens::default()
///     .with_min_focal_length(Rational::new(90, 10)?)
///     .with_max_focal_length(Rational::new(720, 10)?)
///     .with_f_number_at_min_focal_length(Rational::new(28, 10)?)
///     .with_f_number_at_max_focal_length(Rational::new(45, 10)?);
/// assert_eq!(fixed.recorded_model(), None);
/// assert_eq!(fixed.min_focal_length(), Some(Rational::new(90, 10)?));
/// assert_eq!(fixed.max_focal_length(), Some(Rational::new(720, 10)?));
/// assert_eq!(fixed.f_number_at_min_focal_length(), Some(Rational::new(28, 10)?));
/// assert_eq!(fixed.f_number_at_max_focal_length(), Some(Rational::new(45, 10)?));
///
/// let named = Lens::default().with_recorded_model("NIKKOR Z 14-30mm f/4 S");
/// assert_eq!(named.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
/// assert_eq!(named.min_focal_length(), None);
/// # Ok(())
/// # }
/// ```
#[derive(Clone, Debug, Default)]
pub struct Lens {
    pub(crate) recorded_make: Option<String>,
    pub(crate) recorded_model: Option<String>,
    pub(crate) serial_number: Option<String>,
    pub(crate) min_focal_length: Option<Rational>,
    pub(crate) max_focal_length: Option<Rational>,
    pub(crate) f_number_at_min_focal_length: Option<Rational>,
    pub(crate) f_number_at_max_focal_length: Option<Rational>,
    pub(crate) firmware: Option<FirmwareVersion>,
    /// The identifier the file records for the lens, which the lens's
    /// name will be looked up by. No getter gives it yet, so equality and
    /// the hash leave it out: a caller can build every lens it compares
    /// with.
    pub(crate) identifier: Option<LensIdentifier>,
}

impl PartialEq for Lens {
    fn eq(&self, other: &Self) -> bool {
        self.public_values() == other.public_values()
    }
}

impl Eq for Lens {}

impl Hash for Lens {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.public_values().hash(state);
    }
}

/// The values of a [`Lens`] that its getters give, in the order of its
/// fields: what equality and the hash compare.
type PublicLensValues<'a> = (
    &'a Option<String>,
    &'a Option<String>,
    &'a Option<String>,
    [Option<Rational>; 4],
    Option<FirmwareVersion>,
);

/// The identifier a file records for its lens: the bytes the maker's
/// MakerNote uses to say which lens it was, which a table of lenses is
/// keyed by. Each variant is one maker's and mount's identifier, as the
/// NEF and ARW notes describe it (`docs/formats/nef/makernote-and-metadata.md`,
/// section 7; `docs/formats/arw/makernote-and-metadata.md`, section 4).
///
/// Crate-internal: the lens's name read from it waits for a table of
/// raw-files' own, and until then nothing public gives the identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LensIdentifier {
    /// An F-mount lens on a Nikon body: LensData's seven identity bytes,
    /// the lens number, the f-stops, the shortest and longest focal
    /// length, the f-number at each and the MCU version, then the lens
    /// type byte of MakerNote tag 0x0083.
    NikonF([u8; 8]),
    /// A Z-mount lens on a Nikon body: the lens number LensData 08xx
    /// records at its bytes 48 and 49.
    NikonZ(u16),
    /// An E-mount lens on a Sony body: the lens number Sony's enciphered
    /// 0x940C records at its bytes 9 and 10, where a second record,
    /// 0x9050 or 0x9416, names the same number for an E-mount lens.
    SonyE(u16),
    /// A lens a Sony body names by MakerNote tag 0xB027, LensType: an
    /// A-mount lens, or one behind an adapter that reports such a number.
    /// 65535, which E-mount bodies record for every E-mount lens, gives
    /// none.
    SonyA(u32),
}

impl Lens {
    /// The values its getters give, which equality and the hash compare.
    /// It destructures the lens whole, so that a field added later must
    /// be named here, as compared or as left out.
    fn public_values(&self) -> PublicLensValues<'_> {
        let Self {
            recorded_make,
            recorded_model,
            serial_number,
            min_focal_length,
            max_focal_length,
            f_number_at_min_focal_length,
            f_number_at_max_focal_length,
            firmware,
            identifier: _,
        } = self;
        (
            recorded_make,
            recorded_model,
            serial_number,
            [
                *min_focal_length,
                *max_focal_length,
                *f_number_at_min_focal_length,
                *f_number_at_max_focal_length,
            ],
            *firmware,
        )
    }

    /// Whether the lens has a range: whether any of its four fractions, the
    /// shortest and longest focal length and the f-number at each, is
    /// known.
    pub(crate) fn has_range(&self) -> bool {
        self.min_focal_length.is_some()
            || self.max_focal_length.is_some()
            || self.f_number_at_min_focal_length.is_some()
            || self.f_number_at_max_focal_length.is_some()
    }

    /// Replaces the lens's range with `range`: the shortest and longest
    /// focal length, then the f-number at each, the order in which the Exif
    /// LensSpecification and Nikon's Lens tag store them. The recorded make
    /// and model and the serial number are kept.
    pub(crate) fn set_range(&mut self, range: [Option<Rational>; 4]) {
        [
            self.min_focal_length,
            self.max_focal_length,
            self.f_number_at_min_focal_length,
            self.f_number_at_max_focal_length,
        ] = range;
    }

    /// The lens's maker as the file records it: the Exif LensMake, cleaned
    /// of padding by the reader as every text value is, or as given to
    /// [`with_recorded_make`](Self::with_recorded_make).
    pub fn recorded_make(&self) -> Option<&str> {
        self.recorded_make.as_deref()
    }

    /// The lens's model as the file records it, such as
    /// `NIKKOR Z 14-30mm f/4 S`: the Exif LensModel, cleaned of padding by
    /// the reader as every text value is, or as given to
    /// [`with_recorded_model`](Self::with_recorded_model). In a file, a
    /// model made only of `-` characters, which Sony writes for a manual
    /// lens, names no lens and is read as `None`.
    pub fn recorded_model(&self) -> Option<&str> {
        self.recorded_model.as_deref()
    }

    /// The lens's serial number, as the text the file records.
    pub fn serial_number(&self) -> Option<&str> {
        self.serial_number.as_deref()
    }

    /// The shortest focal length of the lens, in millimeters, as stored,
    /// such as 140/10 for 14 mm.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn min_focal_length(&self) -> Option<Rational> {
        self.min_focal_length
    }

    /// The longest focal length of the lens, in millimeters, as stored;
    /// equal to the shortest on a prime lens.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn max_focal_length(&self) -> Option<Rational> {
        self.max_focal_length
    }

    /// The widest aperture at the shortest focal length, as an f-number
    /// stored as a fraction, such as 400/100 for f/4.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn f_number_at_min_focal_length(&self) -> Option<Rational> {
        self.f_number_at_min_focal_length
    }

    /// The widest aperture at the longest focal length, as an f-number
    /// stored as a fraction; on a lens whose aperture does not change as
    /// it zooms, the same as at the shortest.
    ///
    /// A recorded 0 means the camera did not know it, and the readers give
    /// `None`, unless the file is a Nikon one whose Exif gives none of the
    /// lens's four range values: the four are then read from Nikon's
    /// MakerNote.
    pub fn f_number_at_max_focal_length(&self) -> Option<Rational> {
        self.f_number_at_max_focal_length
    }

    /// The version of the lens's firmware, as the lens reports it to the
    /// camera, such as 1.01.
    ///
    /// A Nikon Z lens on a Nikon body gives one, from Nikon's LensData,
    /// decrypted. So does an E-mount lens on a Sony body, from a record
    /// Sony enciphers, 0x940C. [`FirmwareVersion`] says how its two numbers
    /// are read.
    ///
    /// `None` where the file records no version that raw-files reads:
    ///
    /// - a lens of another mount, such as an F-mount or an A-mount lens,
    ///   and a file of another maker's camera, but for the Sony-built
    ///   Hasselblad Lunar's;
    /// - a Nikon file that gives no key to decrypt LensData with;
    /// - a Nikon file whose LensData records an F-mount lens too, or
    ///   another focal length than Exif's. A Z lens behind a teleconverter,
    ///   which no measured file shows, may be such a one;
    /// - a Sony file whose 0x940C records a lens number that no second
    ///   record confirms, as on every ILCE-7M5's and ILCE-1M2's measured
    ///   file;
    /// - a file that does not hold the record, as the NEX-3's, NEX-5's and
    ///   NEX-C3's;
    /// - a record that holds no lens number, as with a manual lens, and on
    ///   most of the ILCE-7RM2's measured files;
    /// - a version of 0, which no measured file holds.
    pub fn firmware(&self) -> Option<FirmwareVersion> {
        self.firmware
    }

    /// Sets the lens's maker as the file records it, in place of any set
    /// before; [`recorded_make`](Self::recorded_make) reads it.
    #[must_use]
    pub fn with_recorded_make(mut self, make: impl Into<String>) -> Self {
        self.recorded_make = Some(make.into());
        self
    }

    /// Sets the lens's model as the file records it, such as
    /// `NIKKOR Z 14-30mm f/4 S`, in place of any set before;
    /// [`recorded_model`](Self::recorded_model) reads it.
    #[must_use]
    pub fn with_recorded_model(mut self, model: impl Into<String>) -> Self {
        self.recorded_model = Some(model.into());
        self
    }

    /// Sets the lens's serial number, in place of any set before;
    /// [`serial_number`](Self::serial_number) reads it.
    #[must_use]
    pub fn with_serial_number(mut self, serial_number: impl Into<String>) -> Self {
        self.serial_number = Some(serial_number.into());
        self
    }

    /// Sets the shortest focal length of the lens, in millimeters, in place
    /// of any set before; [`min_focal_length`](Self::min_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_min_focal_length(mut self, millimeters: Rational) -> Self {
        self.min_focal_length = Some(millimeters);
        self
    }

    /// Sets the longest focal length of the lens, in millimeters, in place
    /// of any set before; [`max_focal_length`](Self::max_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_max_focal_length(mut self, millimeters: Rational) -> Self {
        self.max_focal_length = Some(millimeters);
        self
    }

    /// Sets the widest aperture at the shortest focal length, as an
    /// f-number, in place of any set before;
    /// [`f_number_at_min_focal_length`](Self::f_number_at_min_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_f_number_at_min_focal_length(mut self, f_number: Rational) -> Self {
        self.f_number_at_min_focal_length = Some(f_number);
        self
    }

    /// Sets the widest aperture at the longest focal length, as an
    /// f-number, in place of any set before;
    /// [`f_number_at_max_focal_length`](Self::f_number_at_max_focal_length)
    /// reads it.
    #[must_use]
    pub fn with_f_number_at_max_focal_length(mut self, f_number: Rational) -> Self {
        self.f_number_at_max_focal_length = Some(f_number);
        self
    }

    /// Sets the version of the lens's firmware, in place of any set before;
    /// [`firmware`](Self::firmware) reads it.
    #[must_use]
    pub fn with_firmware(mut self, firmware: FirmwareVersion) -> Self {
        self.firmware = Some(firmware);
        self
    }
}

/// The version of a piece of firmware, such as a lens's: two numbers, the
/// major and the minor, such as 1 and 1 for the version a person reads as
/// 1.01.
///
/// A file stores the version as a 16-bit number, and raw-files reads its
/// high byte as the major number and its low byte as the minor, as stored.
/// The files hold 0x0100 and 0x0101 for Nikon's lenses, and 0x0100 to
/// 0x0500 for Sony's, and no documentation says which byte is which, nor
/// whether a minor number of 10 is stored as 0x0A or as 0x10, so
/// `FirmwareVersion` has no text form of its own.
///
/// Versions order by the major number, then the minor, so 1.01 comes
/// before 1.10 and 2.00. A version has no empty state, so there is no
/// `default()`.
///
/// # Examples
///
/// A lens's firmware printed with the minor number in two digits, one form
/// a caller may choose:
///
/// ```
/// use raw_files::{FirmwareVersion, Lens};
///
/// let lens = Lens::default().with_firmware(FirmwareVersion { major: 1, minor: 1 });
/// if let Some(FirmwareVersion { major, minor }) = lens.firmware() {
///     assert_eq!(format!("{major}.{minor:02}"), "1.01");
/// }
/// assert!(FirmwareVersion { major: 1, minor: 1 } < FirmwareVersion { major: 1, minor: 10 });
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FirmwareVersion {
    /// The major number, the high byte as stored.
    pub major: u8,
    /// The minor number, the low byte as stored.
    pub minor: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera_settings::{
        ColorSpace, ExposureProgram, MeteringMode, RawImageSize, Shutter,
    };
    use crate::focus::{FocusLayoutPoint, FocusOrigin, FocusPoint};
    use crate::geometry::Point;
    use crate::location::{Altitude, Direction, Latitude, Longitude, North};
    use crate::testing::fraction;
    use crate::testing::{point, size, z9_focus, z9_focus_from};

    /// An exposure of 1/320 s at f/9, 14 mm, 14 mm in 35 mm terms too on a
    /// full-frame body, and ISO 64, with -2/3 EV of compensation and a
    /// subject 2.5 m away, as a camera stores it.
    fn z9_exposure() -> Exposure {
        Exposure {
            iso: Some(64),
            exposure_time: Some(fraction(10, 3200)),
            f_number: Some(fraction(900, 100)),
            focal_length: Some(fraction(140, 10)),
            focal_length_in_35mm_film: Some(14),
            exposure_bias: Some(SignedRational {
                numerator: -4,
                denominator: 6,
            }),
            subject_distance: Some(SubjectDistance::Meters(fraction(25, 10))),
        }
    }

    #[test]
    fn default_exposure_is_empty() {
        let exposure = Exposure::default();
        assert_eq!(exposure.iso(), None);
        assert_eq!(exposure.exposure_time(), None);
        assert_eq!(exposure.f_number(), None);
        assert_eq!(exposure.focal_length(), None);
        assert_eq!(exposure.focal_length_in_35mm_film(), None);
        assert_eq!(exposure.exposure_bias(), None);
        assert_eq!(exposure.subject_distance(), None);
    }

    #[test]
    fn exposure_getters_return_what_was_set() {
        let exposure = z9_exposure();
        assert_eq!(exposure.iso(), Some(64));
        assert_eq!(exposure.exposure_time(), Some(fraction(10, 3200)));
        assert_eq!(exposure.f_number(), Some(fraction(900, 100)));
        assert_eq!(exposure.focal_length(), Some(fraction(140, 10)));
        assert_eq!(exposure.focal_length_in_35mm_film(), Some(14));
        assert_eq!(
            exposure.exposure_bias(),
            Some(SignedRational {
                numerator: -4,
                denominator: 6,
            })
        );
        assert_eq!(
            exposure.subject_distance(),
            Some(SubjectDistance::Meters(fraction(25, 10)))
        );
    }

    #[test]
    fn exposure_equality_is_as_stored() {
        let reduced = Exposure {
            exposure_time: Some(fraction(1, 320)),
            ..z9_exposure()
        };
        assert_ne!(z9_exposure(), reduced);
        assert_eq!(z9_exposure(), z9_exposure());
    }

    /// A NIKKOR Z 14-30mm f/4 S, every value set, the fractions as a Z 9
    /// stores them.
    fn z_lens() -> Lens {
        Lens {
            recorded_make: Some("Nikon".to_owned()),
            recorded_model: Some("NIKKOR Z 14-30mm f/4 S".to_owned()),
            serial_number: Some("20012345".to_owned()),
            min_focal_length: Some(fraction(140, 10)),
            max_focal_length: Some(fraction(300, 10)),
            f_number_at_min_focal_length: Some(fraction(400, 100)),
            f_number_at_max_focal_length: Some(fraction(400, 100)),
            firmware: Some(FirmwareVersion { major: 1, minor: 1 }),
            identifier: None,
        }
    }

    /// The hash of `value`, by std's default hasher.
    fn hash_of(value: &impl Hash) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn a_lens_is_compared_by_its_getters_alone() {
        // The identifier, which no getter gives, plays no part.
        let identified = Lens {
            identifier: Some(LensIdentifier::NikonZ(0x0123)),
            ..z_lens()
        };
        assert_eq!(identified, z_lens());
        assert_eq!(hash_of(&identified), hash_of(&z_lens()));
        let other = Lens {
            identifier: Some(LensIdentifier::NikonF([1, 2, 3, 4, 5, 6, 7, 8])),
            ..Lens::default()
        };
        assert_eq!(other, Lens::default());
        assert_eq!(hash_of(&other), hash_of(&Lens::default()));
        // Every value a getter gives does.
        let lenses = [
            z_lens(),
            z_lens().with_recorded_make("x"),
            z_lens().with_recorded_model("x"),
            z_lens().with_serial_number("x"),
            z_lens().with_min_focal_length(fraction(1, 1)),
            z_lens().with_max_focal_length(fraction(1, 1)),
            z_lens().with_f_number_at_min_focal_length(fraction(1, 1)),
            z_lens().with_f_number_at_max_focal_length(fraction(1, 1)),
            z_lens().with_firmware(FirmwareVersion { major: 2, minor: 0 }),
        ];
        for (i, a) in lenses.iter().enumerate() {
            for (j, b) in lenses.iter().enumerate() {
                assert_eq!(a == b, i == j, "{i} {j}");
            }
        }
    }

    #[test]
    fn default_lens_is_empty() {
        let lens = Lens::default();
        assert_eq!(lens.recorded_make(), None);
        assert_eq!(lens.recorded_model(), None);
        assert_eq!(lens.serial_number(), None);
        assert_eq!(lens.min_focal_length(), None);
        assert_eq!(lens.max_focal_length(), None);
        assert_eq!(lens.f_number_at_min_focal_length(), None);
        assert_eq!(lens.f_number_at_max_focal_length(), None);
        assert_eq!(lens.firmware(), None);
        assert!(!lens.has_range());
    }

    #[test]
    fn a_z_lens_reads_back_exactly() {
        let lens = z_lens();
        assert_eq!(lens.recorded_make(), Some("Nikon"));
        assert_eq!(lens.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
        assert_eq!(lens.serial_number(), Some("20012345"));
        assert_eq!(lens.min_focal_length(), Some(fraction(140, 10)));
        assert_eq!(lens.max_focal_length(), Some(fraction(300, 10)));
        assert_eq!(
            lens.f_number_at_min_focal_length(),
            Some(fraction(400, 100))
        );
        assert_eq!(
            lens.f_number_at_max_focal_length(),
            Some(fraction(400, 100))
        );
        assert_eq!(
            lens.firmware(),
            Some(FirmwareVersion { major: 1, minor: 1 })
        );
        // As stored, not reduced: 140/10 is not 14/1.
        assert_ne!(lens.min_focal_length(), Some(fraction(14, 1)));
    }

    #[test]
    fn exif_says_infinity_by_the_numerator_alone() {
        let recorded = |numerator, denominator| {
            SubjectDistance::from_exif(Rational {
                numerator,
                denominator,
            })
        };
        assert_eq!(recorded(u32::MAX, 1), Some(SubjectDistance::Infinity));
        assert_eq!(recorded(u32::MAX, 0), Some(SubjectDistance::Infinity));
        assert_eq!(recorded(u32::MAX, 100), Some(SubjectDistance::Infinity));
        assert_eq!(recorded(0, 1), None);
        assert_eq!(recorded(0, 0), None);
        assert_eq!(recorded(25, 0), None);
        assert_eq!(
            recorded(25, 10),
            Some(SubjectDistance::Meters(fraction(25, 10)))
        );
        // One below infinity is a distance.
        assert_eq!(
            recorded(u32::MAX - 1, 1),
            Some(SubjectDistance::Meters(fraction(u32::MAX - 1, 1)))
        );
    }

    #[test]
    fn a_subject_distance_gives_its_meters_to_sort_by() {
        assert_eq!(SubjectDistance::Meters(fraction(25, 10)).to_meters(), 2.5);
        assert_eq!(SubjectDistance::Infinity.to_meters(), f64::INFINITY);
        // As stored, so equal distances stored apart are not equal.
        let a = SubjectDistance::Meters(fraction(25, 10));
        let b = SubjectDistance::Meters(fraction(5, 2));
        assert_ne!(a, b);
        assert_eq!(a.to_meters(), b.to_meters());
    }

    #[test]
    fn firmware_versions_order_by_major_then_minor() {
        let version = |major, minor| FirmwareVersion { major, minor };
        let ordered = [
            version(0, 255),
            version(1, 0),
            version(1, 1),
            version(1, 10),
            version(2, 0),
        ];
        for pair in ordered.windows(2) {
            assert!(pair[0] < pair[1], "{pair:?}");
        }
    }

    #[test]
    fn a_fixed_lens_described_by_its_ranges_alone() {
        let lens = Lens::default()
            .with_min_focal_length(fraction(90, 10))
            .with_max_focal_length(fraction(720, 10))
            .with_f_number_at_min_focal_length(fraction(28, 10))
            .with_f_number_at_max_focal_length(fraction(45, 10));
        assert_eq!(lens.recorded_model(), None);
        assert_eq!(lens.min_focal_length(), Some(fraction(90, 10)));
        assert_eq!(lens.max_focal_length(), Some(fraction(720, 10)));
        assert_eq!(lens.f_number_at_min_focal_length(), Some(fraction(28, 10)));
        assert_eq!(lens.f_number_at_max_focal_length(), Some(fraction(45, 10)));
    }

    #[test]
    fn a_lens_has_a_range_when_any_of_its_four_fractions_is_known() {
        let value = fraction(1, 1);
        // A lens named but with no range, as the Nikon 1 J1's Exif tags
        // describe it (public sample 2956).
        assert!(!Lens::default().with_recorded_model("x").has_range());
        let ranges = [
            Lens::default().with_min_focal_length(value),
            Lens::default().with_max_focal_length(value),
            Lens::default().with_f_number_at_min_focal_length(value),
            Lens::default().with_f_number_at_max_focal_length(value),
        ];
        for (place, lens) in ranges.into_iter().enumerate() {
            assert!(lens.has_range(), "value {place}");
        }
    }

    #[test]
    fn setting_a_range_replaces_the_four_values_in_order_and_keeps_the_texts() {
        // Four values that differ from each other, so that any two swapped
        // are caught, and from the Z lens's, so that one left unset is.
        let range = [
            Some(fraction(240, 10)),
            Some(fraction(700, 10)),
            Some(fraction(28, 10)),
            Some(fraction(40, 10)),
        ];
        let mut lens = z_lens();
        lens.set_range(range);
        assert_eq!(
            lens,
            Lens {
                min_focal_length: range[0],
                max_focal_length: range[1],
                f_number_at_min_focal_length: range[2],
                f_number_at_max_focal_length: range[3],
                ..z_lens()
            }
        );
        // A range of nothing leaves the texts alone.
        lens.set_range([None; 4]);
        assert!(!lens.has_range());
        assert_eq!(lens.recorded_model(), Some("NIKKOR Z 14-30mm f/4 S"));
    }

    #[test]
    fn each_lens_builder_sets_its_own_value_and_no_other() {
        let one = fraction(1, 1);
        // From the empty lens, and from a full one whose every value
        // differs from the one set, so that a builder writing another
        // value, or clearing one, is caught. The expected value is built
        // field by field, not through the builders.
        for start in [Lens::default(), z_lens()] {
            let cases = [
                (
                    start.clone().with_recorded_make("x"),
                    Lens {
                        recorded_make: Some("x".to_owned()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_recorded_model("x"),
                    Lens {
                        recorded_model: Some("x".to_owned()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_serial_number("x"),
                    Lens {
                        serial_number: Some("x".to_owned()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_min_focal_length(one),
                    Lens {
                        min_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_max_focal_length(one),
                    Lens {
                        max_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_f_number_at_min_focal_length(one),
                    Lens {
                        f_number_at_min_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_f_number_at_max_focal_length(one),
                    Lens {
                        f_number_at_max_focal_length: Some(one),
                        ..start.clone()
                    },
                ),
                (
                    start
                        .clone()
                        .with_firmware(FirmwareVersion { major: 2, minor: 0 }),
                    Lens {
                        firmware: Some(FirmwareVersion { major: 2, minor: 0 }),
                        ..start.clone()
                    },
                ),
            ];
            for (place, (built, expected)) in cases.into_iter().enumerate() {
                assert_eq!(built, expected, "builder {place} from {start:?}");
            }
        }
    }

    #[test]
    fn a_lens_keeps_its_texts_as_given() {
        // Neither trimmed nor left out, as the readers would a file's.
        let lens = Lens::default()
            .with_recorded_make("  padded  ")
            .with_recorded_model("----")
            .with_serial_number("");
        assert_eq!(lens.recorded_make(), Some("  padded  "));
        assert_eq!(lens.recorded_model(), Some("----"));
        assert_eq!(lens.serial_number(), Some(""));
    }

    #[test]
    fn a_lens_moves_an_owned_text_rather_than_copy_it() {
        let make = String::from("Nikon");
        let model = String::from("NIKKOR Z 14-30mm f/4 S");
        let serial_number = String::from("20012345");
        let addresses = [make.as_ptr(), model.as_ptr(), serial_number.as_ptr()];
        let lens = Lens::default()
            .with_recorded_make(make)
            .with_recorded_model(model)
            .with_serial_number(serial_number);
        let texts = [
            lens.recorded_make(),
            lens.recorded_model(),
            lens.serial_number(),
        ];
        assert_eq!(
            texts,
            [
                Some("Nikon"),
                Some("NIKKOR Z 14-30mm f/4 S"),
                Some("20012345")
            ]
        );
        // The very texts given, not copies of them.
        assert_eq!(texts.map(|text| text.map(str::as_ptr)), addresses.map(Some));
    }

    #[test]
    fn a_later_lens_value_replaces_an_earlier_one() {
        let one = fraction(1, 1);
        let lens = Lens::default()
            .with_recorded_make("A")
            .with_recorded_model("A")
            .with_serial_number("A")
            .with_min_focal_length(one)
            .with_max_focal_length(one)
            .with_f_number_at_min_focal_length(one)
            .with_f_number_at_max_focal_length(one)
            .with_firmware(FirmwareVersion { major: 9, minor: 9 });
        // The Z lens's values, each set after an earlier one.
        let lens = lens
            .with_recorded_make("Nikon")
            .with_recorded_model("NIKKOR Z 14-30mm f/4 S")
            .with_serial_number("20012345")
            .with_min_focal_length(fraction(140, 10))
            .with_max_focal_length(fraction(300, 10))
            .with_f_number_at_min_focal_length(fraction(400, 100))
            .with_f_number_at_max_focal_length(fraction(400, 100))
            .with_firmware(FirmwareVersion { major: 1, minor: 1 });
        assert_eq!(lens, z_lens());
    }

    #[test]
    fn lenses_and_exposures_collect_in_a_set() {
        // A culler listing the lenses of a folder puts them in a set.
        let lens = |model: &str| Lens::default().with_recorded_model(model);
        let lenses: std::collections::HashSet<Lens> =
            [lens("A"), lens("B"), lens("A")].into_iter().collect();
        assert_eq!(lenses.len(), 2);

        let exposure = |iso| Exposure {
            iso: Some(iso),
            ..Exposure::default()
        };
        let exposures: std::collections::HashSet<Exposure> =
            [exposure(64), exposure(64), exposure(100)]
                .into_iter()
                .collect();
        assert_eq!(exposures.len(), 2);
    }

    /// Camera settings of a Z 9 picture: aperture priority, matrix
    /// metering and the electronic front curtain.
    fn z9_camera_settings() -> CameraSettings {
        CameraSettings::default()
            .with_exposure_program(ExposureProgram::AperturePriority)
            .with_metering_mode(MeteringMode::MultiSegment)
            .with_shutter(Shutter::ElectronicFrontCurtain)
    }

    /// The authorship of a picture, every text set, each one different
    /// from the others.
    fn z9_authorship() -> Authorship {
        Authorship {
            artist: Some("Claude Monet".to_owned()),
            copyright: Some("Copyright Claude Monet".to_owned()),
            photographer: Some("Camille Pissarro".to_owned()),
            editor: Some("Alfred Sisley".to_owned()),
            title: Some("Impression, soleil levant".to_owned()),
            description: Some("The port of Le Havre\nat sunrise".to_owned()),
            comment: Some("Painted from a window".to_owned()),
        }
    }

    /// A made-up location, every part set and each unlike any other
    /// value of these tests: the Eiffel Tower's position in degrees and
    /// minutes, as Nikon writes one, with an altitude, a GPS time, a
    /// direction and a datum, built field by field.
    fn z9_location() -> Location {
        Location {
            latitude: Latitude::north(fraction(48, 1), fraction(514_933, 10_000), fraction(0, 1))
                .unwrap(),
            longitude: Longitude::east(fraction(2, 1), fraction(176_700, 10_000), fraction(0, 1))
                .unwrap(),
            altitude: Altitude::above(fraction(3_505, 100)).ok(),
            time: DateTime::new(2024, 5, 1, 8, 20, 30)
                .and_then(|time| time.with_subseconds(850_000_000, 2))
                .and_then(|time| time.with_offset_minutes(0))
                .ok(),
            image_direction: Direction::new(fraction(27_550, 100), North::Magnetic).ok(),
            map_datum: Some("WGS-84".to_owned()),
        }
    }

    /// The camera of a Z 9 picture, every value set.
    fn z9_camera() -> Camera {
        Camera {
            recorded_make: Some("NIKON CORPORATION".to_owned()),
            recorded_model: Some("NIKON Z 9".to_owned()),
            serial_number: Some("3001234".to_owned()),
            owner_name: Some("Paul Cézanne".to_owned()),
        }
    }

    /// The state of the Z 9 that took the picture, every value set.
    fn z9_camera_state() -> CameraState {
        CameraState {
            shutter_count: Some(12_345),
            mechanical_shutter_count: Some(10_002),
            ambient_temperature: Some(21),
            camera_temperature: Some(33),
            battery_level: Some(87),
            roll: Some(fraction(5_931_008, 65_536)),
            pitch: Some(fraction(23_478_272, 65_536)),
            yaw: Some(fraction(17_760_256, 65_536)),
            sequence_number: Some(7),
            shots_since_power_up: Some(19),
        }
    }

    /// The metadata of a Z 9 picture, every value set but the layout of the
    /// body's autofocus points, which a Z 9 has none of, and each one
    /// different from the others, so that a getter reading the wrong value
    /// is caught.
    fn z9_metadata() -> Metadata {
        Metadata {
            camera: z9_camera(),
            software: Some("Ver.01.00".to_owned()),
            authorship: z9_authorship(),
            location: Some(z9_location()),
            xmp: Some(z9_xmp()),
            iim: None,
            capture_time: DateTime::from_exif(b"2024:05:01 10:20:30", Some(b"85"), Some(b"+02:00")),
            digitized_time: DateTime::from_exif(
                b"2024:05:01 10:20:31",
                Some(b"5"),
                Some(b"+01:00"),
            ),
            orientation: Orientation::Rotate90,
            exposure: z9_exposure(),
            camera_settings: z9_camera_settings(),
            camera_state: z9_camera_state(),
            lens: Lens::default().with_recorded_model("NIKKOR Z 14-30mm f/4 S"),
            raw_size: Some(Size {
                width: 8_280,
                height: 5_520,
            }),
            image_size: Some(Size {
                width: 8_256,
                height: 5_504,
            }),
            focus_points: Some(FocusPoints::from(z9_focus())),
            focus_layout: None,
            placed_focus_layout: None,
        }
    }

    /// The XMP packet of a Z 9 picture: its creator tool and a rating of
    /// 0, as the camera writes them.
    fn z9_xmp() -> Xmp {
        Xmp::default()
            .with_property(crate::namespaces::XMP, "CreatorTool", "NIKON Z 9 Ver.01.00")
            .with_property(crate::namespaces::XMP, "Rating", "0")
    }

    /// Two points of the Nikon D600's layout, as the record of my
    /// D600 in the NEF format notes gives them: the center point, 1,
    /// and the top point of the leftmost column, 38.
    static D600_POINTS: [FocusLayoutPoint; 2] = [
        FocusLayoutPoint::new(1, D600_CENTER, D600_BOX),
        FocusLayoutPoint::new(38, Point { x: 1_812, y: 1_705 }, D600_BOX),
    ];

    /// The D600's center point alone.
    static D600_CENTER_POINT: [FocusLayoutPoint; 1] =
        [FocusLayoutPoint::new(1, D600_CENTER, D600_BOX)];

    /// Where the D600's center point lies, and the box of every point.
    const D600_CENTER: Point = Point { x: 3_008, y: 2_007 };
    const D600_BOX: Size = Size {
        width: 164,
        height: 164,
    };

    /// A made-up layout of two of the D600's points, in its 6016 × 4016
    /// frame: unlike any other value of these tests.
    fn d600_layout() -> FocusLayout {
        FocusLayout::new("NIKON D600", size(6_016, 4_016), &D600_POINTS).unwrap()
    }

    /// A made-up layout of the D600's center point alone: unlike
    /// [`d600_layout`].
    fn d600_center_layout() -> FocusLayout {
        FocusLayout::new("NIKON D600", size(6_016, 4_016), &D600_CENTER_POINT).unwrap()
    }

    /// Two points placed from a table in a D600-sized frame, the second
    /// the primary, in auto area: a list unlike the Z 9's in every value.
    fn two_points() -> FocusPoints {
        FocusPoints::new(size(6_016, 4_016), FocusOrigin::Table)
            .and_then(|list| list.with_point(FocusPoint::new(point(1_000, 1_000)).with_number(1)))
            .and_then(|list| {
                list.with_point(
                    FocusPoint::new(point(3_008, 2_008))
                        .with_number(21)
                        .with_size(size(164, 164)),
                )
            })
            .and_then(|list| list.with_primary_index(1))
            .unwrap()
    }

    #[test]
    fn default_metadata_is_empty() {
        let metadata = Metadata::default();
        assert_eq!(metadata.camera(), &Camera::default());
        assert_eq!(metadata.software(), None);
        assert_eq!(metadata.authorship(), &Authorship::default());
        assert_eq!(metadata.location(), None);
        assert_eq!(metadata.xmp(), None);
        assert_eq!(metadata.capture_time(), None);
        assert_eq!(metadata.digitized_time(), None);
        assert_eq!(metadata.orientation(), Orientation::NoTransforms);
        assert_eq!(metadata.exposure(), &Exposure::default());
        assert_eq!(metadata.camera_settings(), &CameraSettings::default());
        assert_eq!(metadata.camera_state(), &CameraState::default());
        assert_eq!(metadata.lens(), &Lens::default());
        assert_eq!(metadata.raw_size(), None);
        assert_eq!(metadata.image_size(), None);
        assert_eq!(metadata.focus(), None);
        assert_eq!(metadata.focus_points(), None);
        assert_eq!(metadata.focus_layout(), None);
        assert_eq!(metadata.placed_focus_layout(), None);
    }

    #[test]
    fn metadata_getters_return_what_was_set() {
        let metadata = z9_metadata();
        assert_eq!(metadata.camera(), &z9_camera());
        assert_eq!(metadata.software(), Some("Ver.01.00"));
        assert_eq!(metadata.authorship(), &z9_authorship());
        assert_eq!(metadata.location(), Some(&z9_location()));
        assert_eq!(metadata.xmp(), Some(&z9_xmp()));
        let time = metadata.capture_time().unwrap();
        assert_eq!(time.to_string(), "2024-05-01T10:20:30.85+02:00");
        let digitized = metadata.digitized_time().unwrap();
        assert_eq!(digitized.to_string(), "2024-05-01T10:20:31.5+01:00");
        assert_eq!(metadata.orientation(), Orientation::Rotate90);
        assert_eq!(metadata.exposure(), &z9_exposure());
        assert_eq!(metadata.camera_settings(), &z9_camera_settings());
        assert_eq!(metadata.camera_state(), &z9_camera_state());
        assert_eq!(
            metadata.lens().recorded_model(),
            Some("NIKKOR Z 14-30mm f/4 S")
        );
        assert_eq!(
            metadata.raw_size(),
            Some(Size {
                width: 8_280,
                height: 5_520,
            })
        );
        assert_eq!(
            metadata.image_size(),
            Some(Size {
                width: 8_256,
                height: 5_504,
            })
        );
        assert_eq!(metadata.focus(), Some(z9_focus()));
        assert_eq!(
            metadata.focus_points(),
            Some(&FocusPoints::from(z9_focus()))
        );
        // A Z 9 has no layout; one set beside its values is read back.
        assert_eq!(metadata.focus_layout(), None);
        let with_layout = Metadata {
            focus_layout: Some(d600_layout()),
            ..z9_metadata()
        };
        assert_eq!(with_layout.focus_layout(), Some(d600_layout()));
        assert_eq!(
            with_layout.focus_points(),
            Some(&FocusPoints::from(z9_focus()))
        );
    }

    #[test]
    fn focus_is_the_primary_of_the_points() {
        let metadata = Metadata::default().with_focus_points(two_points());
        let focus = Focus::new(size(6_016, 4_016), point(3_008, 2_008), FocusOrigin::Table)
            .and_then(|focus| focus.with_size(size(164, 164)))
            .unwrap();
        assert_eq!(metadata.focus(), Some(focus));
        assert_eq!(metadata.focus_points(), Some(&two_points()));

        // The first point as the primary gives that one instead.
        let first = two_points().with_primary_index(0).unwrap();
        let metadata = Metadata::default().with_focus_points(first);
        let focus =
            Focus::new(size(6_016, 4_016), point(1_000, 1_000), FocusOrigin::Table).unwrap();
        assert_eq!(metadata.focus(), Some(focus));
    }

    #[test]
    fn a_list_without_a_primary_gives_no_focus() {
        let unmarked = FocusPoints::new(size(6_016, 4_016), FocusOrigin::Recorded)
            .and_then(|list| list.with_point(FocusPoint::new(point(3_008, 2_008))))
            .unwrap();
        let metadata = Metadata::default().with_focus_points(unmarked.clone());
        assert_eq!(metadata.focus(), None);
        assert_eq!(metadata.focus_points(), Some(&unmarked));
        // Nor does an empty list.
        let empty = FocusPoints::new(size(6_016, 4_016), FocusOrigin::Recorded).unwrap();
        let metadata = Metadata::default().with_focus_points(empty);
        assert_eq!(metadata.focus(), None);
        assert!(metadata.focus_points().is_some());
    }

    #[test]
    fn with_focus_stores_a_list_of_that_one_point() {
        let without_area = Focus::new(size(7, 3), point(6, 0), FocusOrigin::Recorded).unwrap();
        for focus in [z9_focus(), z9_focus_from(FocusOrigin::Table), without_area] {
            let metadata = Metadata::default().with_focus(focus);
            let points = metadata.focus_points().unwrap();
            assert_eq!(points.frame(), focus.frame(), "{focus:?}");
            assert_eq!(points.origin(), focus.origin(), "{focus:?}");
            let only = FocusPoint::new(focus.center());
            let only = match focus.size() {
                Some(size) => only.with_size(size),
                None => only,
            };
            let only = match focus.in_focus() {
                Some(in_focus) => only.with_in_focus(in_focus),
                None => only,
            };
            assert_eq!(points.points(), [only], "{focus:?}");
            assert_eq!(points.primary(), Some(only), "{focus:?}");
            assert_eq!(points.primary().unwrap().number(), None, "{focus:?}");
            assert_eq!(metadata.focus(), Some(focus), "{focus:?}");
        }
    }

    #[test]
    fn the_layout_and_the_points_used_are_set_apart() {
        let (layout, list, z9) = (d600_layout(), two_points(), z9_focus());
        // A layout alone gives no points and no focus.
        let alone = Metadata::default().with_focus_layout(layout);
        assert_eq!(alone.focus_layout(), Some(layout));
        assert_eq!(alone.focus_points(), None);
        assert_eq!(alone.focus(), None);
        // A layout set after the points, or after the focus, leaves them.
        let listed = Metadata::default()
            .with_focus_points(list.clone())
            .with_focus_layout(layout);
        assert_eq!(listed.focus_points(), Some(&list));
        assert_eq!(listed.focus_layout(), Some(layout));
        let focused = Metadata::default().with_focus(z9).with_focus_layout(layout);
        assert_eq!(focused.focus(), Some(z9));
        assert_eq!(focused.focus_layout(), Some(layout));
        // The points, or the focus, set after the layout leave it.
        let listed_after = Metadata::default()
            .with_focus_layout(layout)
            .with_focus_points(list.clone());
        assert_eq!(listed_after, listed);
        let focused_after = Metadata::default().with_focus_layout(layout).with_focus(z9);
        assert_eq!(focused_after, focused);
    }

    #[test]
    fn the_placed_layout_is_set_apart_from_the_layout_and_the_points() {
        let (layout, list) = (d600_layout(), two_points());
        let placed = PlacedFocusLayout::new(size(3_936, 2_624), D600_POINTS.to_vec()).unwrap();
        // Alone, it gives nothing else.
        let alone = Metadata::default().with_placed_focus_layout(placed.clone());
        assert_eq!(alone.placed_focus_layout(), Some(&placed));
        assert_eq!(alone.focus_layout(), None);
        assert_eq!(alone.focus_points(), None);
        assert_eq!(alone.focus(), None);
        // Set before or after the layout and the points, each setter
        // leaves the others.
        let after = Metadata::default()
            .with_focus_layout(layout)
            .with_focus_points(list.clone())
            .with_placed_focus_layout(placed.clone());
        let before = Metadata::default()
            .with_placed_focus_layout(placed.clone())
            .with_focus_layout(layout)
            .with_focus_points(list.clone());
        assert_eq!(after, before);
        assert_eq!(after.placed_focus_layout(), Some(&placed));
        assert_eq!(after.focus_layout(), Some(layout));
        assert_eq!(after.focus_points(), Some(&list));
        // A later placed layout replaces the earlier one.
        let empty = PlacedFocusLayout::new(size(1, 1), Vec::new()).unwrap();
        let replaced = after.with_placed_focus_layout(empty.clone());
        assert_eq!(replaced.placed_focus_layout(), Some(&empty));
    }

    #[test]
    fn a_later_focus_or_list_replaces_the_earlier_one() {
        let one = Focus::new(size(1, 1), point(0, 0), FocusOrigin::Recorded).unwrap();
        let z9 = z9_focus();
        let list = two_points();
        // Each pair in turn, the later one kept whatever the earlier.
        let by_focus = |metadata: Metadata| metadata.with_focus(z9);
        let by_list = |metadata: Metadata| metadata.with_focus_points(list.clone());
        for earlier in [
            Metadata::default().with_focus(one),
            Metadata::default().with_focus_points(list.clone().with_primary_index(0).unwrap()),
        ] {
            let focused = by_focus(earlier.clone());
            assert_eq!(focused.focus(), Some(z9), "{earlier:?}");
            assert_eq!(
                focused.focus_points(),
                Some(&FocusPoints::from(z9)),
                "{earlier:?}"
            );
            let listed = by_list(earlier.clone());
            assert_eq!(listed.focus_points(), Some(&list), "{earlier:?}");
            assert_eq!(listed.focus(), list.primary_focus(), "{earlier:?}");
        }
    }

    #[test]
    fn metadata_collects_in_a_set() {
        // A renamer grouping a folder's pictures by what they record puts
        // their metadata in a set.
        let metadata = |model: &str| Metadata {
            camera: Camera {
                recorded_model: Some(model.to_owned()),
                ..Camera::default()
            },
            ..Metadata::default()
        };
        let all: std::collections::HashSet<Metadata> =
            [metadata("A"), metadata("B"), metadata("A")]
                .into_iter()
                .collect();
        assert_eq!(all.len(), 2);
    }

    #[test]
    fn each_exposure_builder_sets_its_own_value_and_no_other() {
        let bias = SignedRational {
            numerator: 3,
            denominator: 3,
        };
        // From the empty exposure, and from a full one whose every value
        // differs from the one set, so that a builder writing another
        // value, or clearing one, is caught. The expected value is built
        // field by field, not through the builders.
        for start in [Exposure::default(), z9_exposure()] {
            let cases = [
                (
                    start.clone().with_iso(100),
                    Exposure {
                        iso: Some(100),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_exposure_time(fraction(1, 250)),
                    Exposure {
                        exposure_time: Some(fraction(1, 250)),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_f_number(fraction(56, 10)),
                    Exposure {
                        f_number: Some(fraction(56, 10)),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_focal_length(fraction(240, 10)),
                    Exposure {
                        focal_length: Some(fraction(240, 10)),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_focal_length_in_35mm_film(36),
                    Exposure {
                        focal_length_in_35mm_film: Some(36),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_exposure_bias(bias),
                    Exposure {
                        exposure_bias: Some(bias),
                        ..start.clone()
                    },
                ),
                (
                    start
                        .clone()
                        .with_subject_distance(SubjectDistance::Infinity),
                    Exposure {
                        subject_distance: Some(SubjectDistance::Infinity),
                        ..start.clone()
                    },
                ),
            ];
            for (place, (built, expected)) in cases.into_iter().enumerate() {
                assert_eq!(built, expected, "builder {place} from {start:?}");
            }
        }
    }

    #[test]
    fn each_metadata_builder_sets_its_own_value_and_no_other() {
        let time = DateTime::new(2022, 2, 5, 13, 46, 41).unwrap();
        let exposure = Exposure {
            iso: Some(100),
            ..Exposure::default()
        };
        let focus = Focus::new(
            size(6_000, 4_000),
            point(3_000, 2_000),
            FocusOrigin::Recorded,
        )
        .unwrap();
        let points = two_points();
        let camera = Camera {
            recorded_model: Some("NIKON Z 8".to_owned()),
            ..Camera::default()
        };
        let settings = CameraSettings::default().with_color_space(ColorSpace::Srgb);
        let state = CameraState::default().with_shutter_count(1);
        let authorship = Authorship::default().with_artist("Berthe Morisot");
        let location = Location::new(
            Latitude::south(fraction(33, 1), fraction(51, 1), fraction(31_000, 1000)).unwrap(),
            Longitude::east(fraction(151, 1), fraction(12, 1), fraction(55_000, 1000)).unwrap(),
        );
        let xmp = Xmp::default().with_property(crate::namespaces::XMP, "Label", "Red");
        let iim = Iim::default().with_dataset(2, 25, "harbor");
        // From the empty metadata, and from a full one whose every value
        // differs from the one set, so that a builder writing another
        // value, or clearing one, is caught: the Z 9's, which has no
        // layout, and the Z 9's with a layout, so that a builder clearing
        // the layout is caught too. The expected value is built field by
        // field, not through the builders.
        let z9_with_layout = Metadata {
            focus_layout: Some(d600_center_layout()),
            ..z9_metadata()
        };
        for start in [Metadata::default(), z9_metadata(), z9_with_layout] {
            let cases = [
                (
                    start.clone().with_camera(camera.clone()),
                    Metadata {
                        camera: camera.clone(),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_software("Ver.01.10"),
                    Metadata {
                        software: Some("Ver.01.10".to_owned()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_authorship(authorship.clone()),
                    Metadata {
                        authorship: authorship.clone(),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_location(location.clone()),
                    Metadata {
                        location: Some(location.clone()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_xmp(xmp.clone()),
                    Metadata {
                        xmp: Some(xmp.clone()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_iim(iim.clone()),
                    Metadata {
                        iim: Some(iim.clone()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_capture_time(time),
                    Metadata {
                        capture_time: Some(time),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_digitized_time(time),
                    Metadata {
                        digitized_time: Some(time),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_orientation(Orientation::Rotate270),
                    Metadata {
                        orientation: Orientation::Rotate270,
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_exposure(exposure.clone()),
                    Metadata {
                        exposure: exposure.clone(),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_camera_settings(settings.clone()),
                    Metadata {
                        camera_settings: settings.clone(),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_camera_state(state.clone()),
                    Metadata {
                        camera_state: state.clone(),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_lens(z_lens()),
                    Metadata {
                        lens: z_lens(),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_raw_size(size(6_048, 4_024)),
                    Metadata {
                        raw_size: Some(size(6_048, 4_024)),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_image_size(size(6_000, 4_000)),
                    Metadata {
                        image_size: Some(size(6_000, 4_000)),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_focus(focus),
                    Metadata {
                        focus_points: Some(FocusPoints::from(focus)),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_focus_points(points.clone()),
                    Metadata {
                        focus_points: Some(points.clone()),
                        ..start.clone()
                    },
                ),
                (
                    start.clone().with_focus_layout(d600_layout()),
                    Metadata {
                        focus_layout: Some(d600_layout()),
                        ..start.clone()
                    },
                ),
            ];
            for (place, (built, expected)) in cases.into_iter().enumerate() {
                assert_eq!(built, expected, "builder {place} from {start:?}");
            }
        }
    }

    /// [`z9_metadata`] built through fourteen of its sixteen builders, all but
    /// [`Metadata::with_focus_points`], whose list `with_focus` makes, and
    /// [`Metadata::with_focus_layout`], since a Z 9 has no layout.
    fn z9_metadata_built() -> Metadata {
        let lens = Lens::default().with_recorded_model("NIKKOR Z 14-30mm f/4 S");
        Metadata::default()
            .with_camera(z9_camera())
            .with_software("Ver.01.00")
            .with_authorship(z9_authorship_built())
            .with_location(z9_location())
            .with_xmp(z9_xmp())
            .with_capture_time(
                DateTime::from_exif(b"2024:05:01 10:20:30", Some(b"85"), Some(b"+02:00")).unwrap(),
            )
            .with_digitized_time(
                DateTime::from_exif(b"2024:05:01 10:20:31", Some(b"5"), Some(b"+01:00")).unwrap(),
            )
            .with_orientation(Orientation::Rotate90)
            .with_exposure(z9_exposure_built())
            .with_camera_settings(z9_camera_settings())
            .with_camera_state(z9_camera_state_built())
            .with_lens(lens)
            .with_raw_size(size(8_280, 5_520))
            .with_image_size(size(8_256, 5_504))
            .with_focus(z9_focus())
    }

    /// [`z9_camera_state`] built through its builders.
    fn z9_camera_state_built() -> CameraState {
        CameraState::default()
            .with_shutter_count(12_345)
            .with_mechanical_shutter_count(10_002)
            .with_ambient_temperature(21)
            .with_camera_temperature(33)
            .with_battery_level(87)
            .with_roll(fraction(5_931_008, 65_536))
            .with_pitch(fraction(23_478_272, 65_536))
            .with_yaw(fraction(17_760_256, 65_536))
            .with_sequence_number(7)
            .with_shots_since_power_up(19)
    }

    /// [`z9_authorship`] built through the seven builders.
    fn z9_authorship_built() -> Authorship {
        Authorship::default()
            .with_artist("Claude Monet")
            .with_copyright("Copyright Claude Monet")
            .with_photographer("Camille Pissarro")
            .with_editor("Alfred Sisley")
            .with_title("Impression, soleil levant")
            .with_description("The port of Le Havre\nat sunrise")
            .with_comment("Painted from a window")
    }

    /// [`z9_exposure`] built through the seven builders.
    fn z9_exposure_built() -> Exposure {
        Exposure::default()
            .with_iso(64)
            .with_exposure_time(fraction(10, 3200))
            .with_f_number(fraction(900, 100))
            .with_focal_length(fraction(140, 10))
            .with_focal_length_in_35mm_film(14)
            .with_exposure_bias(SignedRational {
                numerator: -4,
                denominator: 6,
            })
            .with_subject_distance(SubjectDistance::Meters(fraction(25, 10)))
    }

    #[test]
    fn every_builder_in_a_chain_equals_the_value_built_field_by_field() {
        assert_eq!(z9_exposure_built(), z9_exposure());
        assert_eq!(z9_authorship_built(), z9_authorship());
        assert_eq!(z9_metadata_built(), z9_metadata());
        // The fifteenth builder at the end of the chain.
        assert_eq!(
            z9_metadata_built().with_focus_layout(d600_layout()),
            Metadata {
                focus_layout: Some(d600_layout()),
                ..z9_metadata()
            }
        );
    }

    #[test]
    fn a_later_exposure_or_metadata_value_replaces_an_earlier_one() {
        let one = fraction(1, 1);
        let exposure = Exposure::default()
            .with_iso(1)
            .with_exposure_time(one)
            .with_f_number(one)
            .with_focal_length(one)
            .with_focal_length_in_35mm_film(1)
            .with_exposure_bias(SignedRational {
                numerator: 1,
                denominator: 1,
            })
            .with_subject_distance(SubjectDistance::Infinity);
        // The Z 9's values, each set after a value of 1, or infinity.
        let exposure = exposure
            .with_iso(64)
            .with_exposure_time(fraction(10, 3200))
            .with_f_number(fraction(900, 100))
            .with_focal_length(fraction(140, 10))
            .with_focal_length_in_35mm_film(14)
            .with_exposure_bias(SignedRational {
                numerator: -4,
                denominator: 6,
            })
            .with_subject_distance(SubjectDistance::Meters(fraction(25, 10)));
        assert_eq!(exposure, z9_exposure());

        let earlier = Metadata::default()
            .with_camera(Camera {
                recorded_make: Some("A".to_owned()),
                recorded_model: Some("A".to_owned()),
                serial_number: Some("A".to_owned()),
                owner_name: Some("A".to_owned()),
            })
            .with_software("A")
            .with_authorship(Authorship::default().with_title("A"))
            .with_location(Location::new(
                Latitude::north(fraction(1, 1), fraction(1, 1), fraction(1, 1)).unwrap(),
                Longitude::west(fraction(1, 1), fraction(1, 1), fraction(1, 1)).unwrap(),
            ))
            .with_xmp(Xmp::default().with_property(crate::namespaces::XMP, "Rating", "1"))
            .with_capture_time(DateTime::new(2000, 1, 1, 0, 0, 0).unwrap())
            .with_digitized_time(DateTime::new(2000, 1, 1, 0, 0, 1).unwrap())
            .with_orientation(Orientation::Rotate180)
            .with_exposure(Exposure::default().with_iso(1))
            .with_camera_settings(
                CameraSettings::default().with_raw_image_size(RawImageSize::Small),
            )
            .with_camera_state(CameraState::default().with_mechanical_shutter_count(1))
            .with_lens(Lens::default().with_recorded_model("A"))
            .with_raw_size(size(1, 1))
            .with_image_size(size(1, 1))
            .with_focus_points(two_points())
            .with_focus_layout(d600_center_layout());
        // Every value of `earlier` differs from the Z 9's, and its layout
        // from the one set below, so each builder below has one to
        // replace.
        let z9 = Metadata {
            focus_layout: Some(d600_layout()),
            ..z9_metadata()
        };
        let metadata = earlier
            .with_camera(z9.camera.clone())
            .with_software("Ver.01.00")
            .with_authorship(z9.authorship.clone())
            .with_location(z9.location.clone().unwrap())
            .with_xmp(z9.xmp.clone().unwrap())
            .with_capture_time(z9.capture_time.unwrap())
            .with_digitized_time(z9.digitized_time.unwrap())
            .with_orientation(z9.orientation)
            .with_exposure(z9.exposure.clone())
            .with_camera_settings(z9.camera_settings.clone())
            .with_camera_state(z9.camera_state.clone())
            .with_lens(z9.lens.clone())
            .with_raw_size(z9.raw_size.unwrap())
            .with_image_size(z9.image_size.unwrap())
            .with_focus(z9.focus().unwrap())
            .with_focus_layout(d600_layout());
        assert_eq!(metadata, z9);
    }

    #[test]
    fn the_software_builder_moves_an_owned_text_rather_than_copy_it() {
        let software = String::from("Ver.01.00");
        let address = software.as_ptr();
        let metadata = Metadata::default().with_software(software);
        assert_eq!(metadata.software(), Some("Ver.01.00"));
        // The very text given, not a copy of it.
        assert_eq!(metadata.software().map(str::as_ptr), Some(address));
    }

    #[test]
    fn the_builders_store_values_as_given() {
        // Neither cleaned nor refused, as the readers would a file's: a
        // padded text, a zero ISO, fraction or focal length in 35 mm terms,
        // and an image size with no raw size.
        let zero = Rational {
            numerator: 0,
            denominator: 1,
        };
        let exposure = Exposure::default()
            .with_iso(0)
            .with_exposure_time(zero)
            .with_f_number(zero)
            .with_focal_length(zero)
            .with_focal_length_in_35mm_film(0);
        assert_eq!(exposure.iso(), Some(0));
        assert_eq!(exposure.exposure_time(), Some(zero));
        assert_eq!(exposure.f_number(), Some(zero));
        assert_eq!(exposure.focal_length(), Some(zero));
        assert_eq!(exposure.focal_length_in_35mm_film(), Some(0));

        let metadata = Metadata::default()
            .with_software("Ver.1.10 ")
            .with_image_size(size(0, 0));
        assert_eq!(metadata.software(), Some("Ver.1.10 "));
        assert_eq!(metadata.raw_size(), None);
        assert_eq!(metadata.image_size(), Some(size(0, 0)));
    }
}
