// SPDX-License-Identifier: GPL-3.0-or-later

//! raw-files: a camera RAW library in pure Rust.
//!
//! raw-files reads Nikon NEF, Sony ARW, Canon CR3 and CR2, and Adobe DNG raw files, and
//! the JPEG and TIFF pictures cameras write. It gives their previews, their
//! metadata and where the camera focused. It decodes the raw sensor data of NEF,
//! ARW, CR2 and DNG files, and does not develop it into a picture. That of a CR3 is
//! not decoded. Nor are a few other layouts, such as Canon's small raws, Sony's ARW 6.0
//! and the lossy JPEG of some DNG files. Nikon's High Efficiency is decoded only with a
//! [Cargo feature](#the-cargo-feature). A file whose raw data is not decoded still
//! gives its previews and its metadata.
//! [`CameraFile::read_raw_image`] lists the layouts it decodes. The
//! [format notes](https://github.com/kuolas/raw-files/blob/master/docs/formats/README.md)
//! say what each format holds, and the
//! [roadmap](https://github.com/kuolas/raw-files/blob/master/docs/ROADMAP.md)
//! says what comes next.
//!
//! # Opening a file
//!
//! [`CameraFile`] is an open camera file. [`CameraFile::open`] opens one by
//! path, [`CameraFile::from_bytes`] from memory, and
//! [`CameraFile::from_reader`] from any reader that can seek. The format is
//! found from the file's content, and [`CameraFile::format`] says which
//! [`Format`] it is. [`Options`] opens a file under other [`Limits`].
//!
//! # What a file gives
//!
//! | What | Method | Type |
//! |---|---|---|
//! | The previews | [`CameraFile::previews`], [`CameraFile::largest_preview`], [`CameraFile::preview_at_least`] | [`Preview`] |
//! | A preview's bytes, a JPEG stream or pixels | [`CameraFile::read_preview`], [`CameraFile::read_preview_into`] | bytes, as [`PreviewFormat`] says |
//! | The raw data, decoded and not developed | [`CameraFile::read_raw_image`] | [`RawImage`]: a [`Mosaic`], a [`YCbCr`], a [`LinearRaw`] or a [`Monochrome`] |
//! | The raw images of a file with several, such as a pixel shift shot | [`CameraFile::raw_frames`], [`CameraFile::read_raw_frame`] | [`RawFrame`], [`RawImage`] |
//! | The steps of processing a DNG asks for | [`RawImage::opcode_list`] | [`OpcodeList`] of [`Opcode`] |
//! | A mosaic ready for a demosaic algorithm | [`Mosaic::balanced`] | [`BalancedMosaic`] |
//! | What the camera recorded about the picture | [`CameraFile::metadata`] | [`Metadata`] |
//! | Every entry of the file's TIFF directories | [`CameraFile::entries`] | [`Entries`] of [`Entry`] |
//! | The directories those entries lie in | [`Entries::directories`] | [`Directory`] |
//! | The entries of one directory | [`Entries::in_directory`] | [`Entry`] |
//! | One entry, by its directory and a tag of [`tags`] | [`Entries::entry`] | [`Entry`] |
//! | One entry's value | [`CameraFile::read_value`] | [`Value`] |
//! | A MakerNote record a maker hides, deciphered | [`CameraFile::read_deciphered_value`] | [`Value`] |
//! | A value's short form, to print | [`Value::display`] | [`ValueDisplay`] |
//! | The directories left out, which could not be read, but for a CR3's | [`Entries::skipped_directories`] | [`SkippedDirectory`] |
//! | The boxes of a CR3 file | [`CameraFile::boxes`] | [`FileBox`], with its [`BoxType`] |
//! | One of those boxes, by a type of [`box_types`] | [`CameraFile::first_box`] | [`FileBox`] |
//! | The boxes inside one | [`FileBox::children`], or [`FileBox::first_child`] by a type | [`FileBox`] |
//! | What is in one box | [`CameraFile::read_box`] | bytes |
//!
//! The metadata is read when the file is opened. Each of its values comes
//! from one method of [`Metadata`]:
//!
//! | What | Method | Type |
//! |---|---|---|
//! | The camera, its serial number and its owner | [`Metadata::camera`] | [`Camera`], with its [`Make`] |
//! | The software that wrote the file | [`Metadata::software`] | text |
//! | Who made the picture, and what they wrote about it | [`Metadata::authorship`] | [`Authorship`] |
//! | Where the picture was taken | [`Metadata::location`] | [`Location`] |
//! | The XMP packet the file embeds | [`Metadata::xmp`] | [`Xmp`] |
//! | The IPTC block the file embeds | [`Metadata::iim`] | [`Iim`] |
//! | When it was taken | [`Metadata::capture_time`] | [`DateTime`] |
//! | When it was stored as digital data | [`Metadata::digitized_time`] | [`DateTime`] |
//! | How to turn it upright | [`Metadata::orientation`] | [`Orientation`] |
//! | The exposure | [`Metadata::exposure`] | [`Exposure`] |
//! | How the camera was set | [`Metadata::camera_settings`] | [`CameraSettings`] |
//! | The state it was in, such as its shutter count | [`Metadata::camera_state`] | [`CameraState`] |
//! | The settings of its menus, named as its maker's guide names them | [`Metadata::menu_settings`] | [`MenuSettings`] of [`MenuSetting`], each with its [`MenuItem`], [`Menu`] and [`MenuSettingOrigin`] |
//! | The lens, its maker and name from raw-files' table of lenses, and a text to show for it | [`Metadata::lens`] | [`Lens`], with its [`LensIdentifier`], [`FirmwareVersion`] and [`Make`] |
//! | The size of the raw data | [`Metadata::raw_size`] | [`Size`] |
//! | The size of the visible image | [`Metadata::image_size`] | [`Size`] |
//! | The part of it that the camera's aspect ratio keeps | [`Metadata::aspect_crop`] | [`Rectangle`] |
//! | Where the camera focused: every point it used | [`Metadata::focus_points`] | [`FocusPoints`] of [`FocusPoint`] |
//! | The primary one of them, where the file names one | [`FocusPoints::primary_focus`] | [`Focus`] |
//! | The layout of the body's autofocus points | [`Metadata::focus_layout`] | [`FocusLayout`] |
//! | That layout placed on the picture | [`Metadata::placed_focus_layout`] | [`PlacedFocusLayout`] |
//!
//! Several menu settings share a name, such as Number of shots. Their
//! path tells them apart: [`MenuItem::path`] gives the menu's name, the
//! items above the setting, then its name.
//!
//! # Printing a value
//!
//! Some values print with `{}`, and others have a method that gives their
//! text:
//!
//! - **An enum of plain values**, such as [`MeteringMode`], prints its
//!   name, which `name()` gives too.
//! - **A camera setting with a variant per maker**, such as
//!   [`DynamicRangeOptimization`], does not print. `setting_name()` gives
//!   the maker's word for the setting. `name()` gives the name of what the
//!   variant holds. [`HighDynamicRange`] has no `name()`, since it holds
//!   several values.
//! - **A small value with one text form** prints it: a [`Size`], a
//!   [`Point`], a [`Rectangle`], a [`CfaPattern`], a [`DateTime`], a
//!   [`Directory`], a [`BoxType`] and an [`IimKey`]. A [`Rational`] and a [`SignedRational`] print as the file stores them,
//!   such as `10/3200`. An exposure time prints as a person reads it, such
//!   as `1/320 s`, through [`Rational::display_exposure_time`], and a
//!   number of EV through `display_ev` on either fraction: with its sign,
//!   such as `-0.7 EV`, through [`SignedRational::display_ev`], or with
//!   none, such as `3 EV`, through [`Rational::display_ev`].
//! - **A [`Value`]** prints through [`Value::display`].
//! - **An [`Error`]** and a [`ValueError`] print their message.
//! - **Any other value**, such as an [`Exposure`] or a [`Latitude`], does
//!   not print. A caller prints its parts. Its methods give them, or its
//!   public fields, as a [`FirmwareVersion`]'s do, or its variants, as a
//!   [`LensIdentifier`]'s do. [`Camera::display_name`] and
//!   [`Lens::display_name`] give a text to show.
//!
//! # Raw data
//!
//! [`CameraFile::read_raw_image`] decodes the samples a raw file stores, and
//! develops nothing.
//!
//! - **A file with no raw data gives `None`.** A JPEG file and a TIFF
//!   picture are such files.
//! - **A layout that is not decoded gives an error** of kind
//!   [`Unsupported`](ErrorKind::Unsupported). The file's previews and
//!   metadata still read.
//! - **A [`RawImage`] is of one of four kinds.** A [`Mosaic`] holds one
//!   sample a place, behind a color filter array. A [`YCbCr`] image is a
//!   raw that the camera already demosaiced. A [`LinearRaw`] has every color at
//!   each pixel, and a [`Monochrome`] image one sample a pixel with no color
//!   filter. Only DNG files give those two.
//! - **A file can hold several raw images of one scene.** Each is a raw frame,
//!   a [`RawFrame`]. [`CameraFile::raw_frames`] lists them, and
//!   [`CameraFile::read_raw_frame`] reads one.
//!   [`CameraFile::read_raw_image`] reads the first. The frame of a focus point
//!   is another thing: the size of the picture it is measured on
//!   ([`Focus::frame`]).
//! - **The image includes the border around the picture.** Its size is
//!   [`Metadata::raw_size`], and [`RawImage::default_crop`] says where the
//!   picture lies in it.
//! - **A DNG can ask for further steps of processing**, such as evening out
//!   shading, and say which may be left out. raw-files does none of them.
//!   [`RawImage::opcode_list`] gives each [`OpcodeList`], and
//!   [`Opcode::parameters`] says how to do a step.
//! - **A damaged file can still give an image.** [`RawImage::damage`] says
//!   how many samples the decoder knows to be lost. [`RawDamage`] says what
//!   damage cannot be told.
//! - **Each call decodes the raw data again.** A program keeps the image.
//!
//! [`Mosaic::balanced`] makes a mosaic ready for a demosaic algorithm, as a
//! [`BalancedMosaic`]. raw-files has no such algorithm. An
//! [example](#examples) reads a file and balances its mosaic.
//!
//! # XMP sidecars
//!
//! An editor writes ratings, keywords and descriptions to an XMP sidecar,
//! a file beside the picture, or to the packet inside the file, which
//! [`Metadata::xmp`] gives. [`Xmp::open`] reads a sidecar by its path,
//! [`Xmp::from_bytes`] from memory and [`Xmp::from_reader`] from any
//! reader. raw-files never looks for a sidecar: the caller names it, and
//! [`Xmp::open`] shows the two names tools give one. An [`Xmp`] holds
//! every property of the packet, each an [`XmpValue`] named by its
//! namespace URI and local name. [`namespaces`] gives the URIs of the
//! rating's and IPTC Core's namespaces. For the IPTC block that
//! [`Metadata::iim`] gives, [`datasets`] has the keys of the datasets
//! raw-files reads. [`Xmp::rating`] gives the rating as a [`Rating`],
//! [`Xmp::label`] the label, and [`Xmp::iptc_core`] the IPTC's Core
//! properties as an [`IptcCore`], such as the keywords and the title:
//!
//! ```no_run
//! use raw_files::{Rating, Xmp};
//!
//! # fn main() -> raw_files::Result<()> {
//! let xmp = Xmp::open("DSC_0001.NEF.xmp")?;
//! if let Some(Rating::Stars(stars)) = xmp.rating() {
//!     println!("rated {} stars", stars.to_f64());
//! }
//! println!("keywords: {}", xmp.iptc_core().keywords().join(", "));
//! if let Some(title) = xmp.iptc_core().title() {
//!     println!("title: {}", title.default_text());
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Values without a file
//!
//! A program builds the values of raw-files without a file, for its tests.
//! The `with_…` methods and the checked constructors, such as
//! [`Focus::new`], build every metadata value. [`Metadata`] shows how.
//! [`Mosaic::new`], [`LinearRaw::new`], [`Monochrome::new`] and
//! [`YCbCr::new`] build the four kinds of raw image, and
//! each converts into a [`RawImage`] with `From`. A [`BalancedMosaic`] comes
//! only from [`Mosaic::balanced`], and an [`Entry`], a [`RawFrame`] and a
//! [`FileBox`] only from a file. [`Opcode::new`] takes the bytes of an opcode's parameters, and
//! [`Opcode::parameters`] reads them. A
//! constructor that refuses its arguments returns a [`ValueError`] that
//! names the rule they broke.
//!
//! # Examples
//!
//! Read the largest preview of a NEF file, with its size, its format (a
//! JPEG stream, or pixels when a file holds no JPEG) and the orientation
//! to show it in:
//!
//! ```no_run
//! use raw_files::CameraFile;
//!
//! # fn main() -> raw_files::Result<()> {
//! let file = CameraFile::open("photo.nef")?;
//! if let Some(preview) = file.largest_preview() {
//!     let bytes = file.read_preview(&preview)?;
//!     println!(
//!         "{} pixels, {}, {} bytes. To show it upright: {}",
//!         preview.size(),
//!         preview.format(),
//!         bytes.len(),
//!         preview.orientation(),
//!     );
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Say why a file did not open, by the error's [`ErrorKind`]. An I/O
//! error's own text does not say what the reader reported, which is its
//! `source()`:
//!
//! ```
//! use std::error::Error as _;
//!
//! use raw_files::{CameraFile, ErrorKind};
//!
//! /// Why a file did not open, for a message to its user.
//! fn reason(err: &raw_files::Error) -> String {
//!     match (err.kind(), err.source()) {
//!         (ErrorKind::Io, Some(cause)) => format!("could not be read: {cause}"),
//!         (ErrorKind::UnknownFormat, _) => "is not a file raw-files reads".to_owned(),
//!         (kind, _) => format!("did not open, {kind}: {err}"),
//!     }
//! }
//!
//! let missing = CameraFile::open("no-such-file.nef").unwrap_err();
//! assert_eq!(missing.kind(), ErrorKind::Io);
//! assert!(reason(&missing).starts_with("could not be read: "));
//!
//! let notes = CameraFile::from_bytes(b"Shot in Giverny.").unwrap_err();
//! assert_eq!(reason(&notes), "is not a file raw-files reads");
//!
//! // A TIFF header whose first directory starts at byte 8, where the
//! // file ends.
//! let cut = CameraFile::from_bytes(b"II*\0\x08\0\0\0").unwrap_err();
//! assert_eq!(
//!     reason(&cut),
//!     "did not open, malformed file: data runs past the end of the file at byte 8",
//! );
//! ```
//!
//! Print when a picture was taken, with which camera and lens, and at what
//! ISO. Each value is optional, so each is handled on its own. The example
//! of [`Exposure`] prints the exposure time, the f-number and the exposure
//! bias as a person reads them:
//!
//! ```no_run
//! use raw_files::CameraFile;
//!
//! # fn main() -> raw_files::Result<()> {
//! let file = CameraFile::open("photo.nef")?;
//! let metadata = file.metadata();
//! if let Some(time) = metadata.capture_time() {
//!     println!("taken {time}");
//! }
//! if let Some(name) = metadata.camera().display_name() {
//!     println!("camera: {name}");
//! }
//! if let Some(name) = metadata.lens().display_name() {
//!     println!("lens: {name}");
//! }
//! if let Some(iso) = metadata.exposure().iso() {
//!     println!("ISO {iso}");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Find where the camera focused on the largest preview, shown upright.
//! That is where to measure how sharp the picture is. A file can record several
//! points and name none of them the primary, as most Canon files with several areas
//! in focus do. So the example takes the primary where there is one, and else every
//! point. A point recorded without its area has no [`FocusPoint::size`]:
//!
//! ```no_run
//! use raw_files::CameraFile;
//!
//! # fn main() -> raw_files::Result<()> {
//! let file = CameraFile::open("photo.nef")?;
//! // The camera measures the points in its own frame; scale them to the
//! // preview, then turn them as a viewer turns the preview upright.
//! let upright = file
//!     .largest_preview()
//!     .zip(file.metadata().focus_points())
//!     .and_then(|(preview, points)| {
//!         let on_preview = points.scaled_to(preview.size()).ok()?;
//!         Some(on_preview.turned_by(preview.orientation()))
//!     });
//! match upright {
//!     Some(points) => {
//!         println!("on the upright {} preview:", points.frame());
//!         let chosen = match points.primary() {
//!             Some(primary) => vec![primary],
//!             None => points.points().to_vec(),
//!         };
//!         for point in chosen {
//!             println!("focused at {}", point.center());
//!             if let Some(size) = point.size() {
//!                 println!("measure sharpness in the {size} area around it");
//!             }
//!         }
//!     }
//!     None => println!("no focus point to show"),
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Say where a focus point came from, as a viewer's caption does.
//! [`FocusPoints::origin`] tells a point the camera recorded from one named
//! by number and placed from a table of the body's points.
//! [`CameraSettings::focus_area_mode`] gives the AF-area mode the camera
//! was set to:
//!
//! ```
//! use raw_files::{
//!     CameraSettings, Focus, FocusAreaMode, FocusOrigin, FocusPoint, FocusPoints, Metadata,
//!     Point, Size,
//! };
//!
//! # fn main() -> Result<(), raw_files::ValueError> {
//!
//! /// A caption for the primary point, if the file names one.
//! fn caption(metadata: &Metadata) -> Option<String> {
//!     let points = metadata.focus_points()?;
//!     let primary = points.primary()?;
//!     let point = match primary.number() {
//!         Some(number) => format!("point {number} at {}", primary.center()),
//!         None => format!("at {}", primary.center()),
//!     };
//!     Some(match metadata.camera_settings().focus_area_mode() {
//!         Some(mode) => format!("{}: {point}, {mode}", points.origin()),
//!         None => format!("{}: {point}", points.origin()),
//!     })
//! }
//!
//! // A Nikon Z 9 records the position it focused at.
//! let frame = Size { width: 8256, height: 5504 };
//! let recorded = Focus::new(frame, Point { x: 4905, y: 2461 }, FocusOrigin::Recorded)?;
//! let z9 = Metadata::default().with_focus_points(FocusPoints::from(recorded));
//! assert_eq!(caption(&z9).as_deref(), Some("Recorded: at (4905, 2461)"));
//!
//! // A Nikon D600 shot through the viewfinder names point 38, which
//! // raw-files places from its table of the D600's points.
//! let frame = Size { width: 6016, height: 4016 };
//! let point_38 = FocusPoint::new(Point { x: 1812, y: 1705 })
//!     .with_number(38)
//!     .with_size(Size { width: 164, height: 164 });
//! let placed = FocusPoints::new(frame, FocusOrigin::Table)
//!     .and_then(|points| points.with_point(point_38))
//!     .and_then(|points| points.with_primary_index(0))?;
//! let d600 = Metadata::default()
//!     .with_focus_points(placed)
//!     .with_camera_settings(
//!         CameraSettings::default().with_focus_area_mode(FocusAreaMode::Single),
//!     );
//! assert_eq!(
//!     caption(&d600).as_deref(),
//!     Some("Placed from a table: point 38 at (1812, 1705), Single point"),
//! );
//! # Ok(())
//! # }
//! ```
//!
//! Show how the camera was set, as a viewer's information panel does.
//! Every setting is optional, and one the file does not record is left
//! out:
//!
//! ```
//! use raw_files::{
//!     CameraSettings, ExposureProgram, MeteringMode, WhiteBalance,
//!     WhiteBalanceMode,
//! };
//!
//! /// The lines an information panel shows for the settings a file records.
//! fn panel(settings: &CameraSettings) -> Vec<String> {
//!     let mut lines = Vec::new();
//!     if let Some(program) = settings.exposure_program() {
//!         lines.push(format!("Exposure program: {program}"));
//!     }
//!     if let Some(mode) = settings.metering_mode() {
//!         lines.push(format!("Metering: {mode}"));
//!     }
//!     let white_balance = settings.white_balance();
//!     if let Some(mode) = white_balance.mode() {
//!         lines.push(match white_balance.color_temperature() {
//!             Some(temperature) => format!("White balance: {mode}, {temperature} K"),
//!             None => format!("White balance: {mode}"),
//!         });
//!     }
//!     lines
//! }
//!
//! // A file's settings: panel(file.metadata().camera_settings())
//! let settings = CameraSettings::default()
//!     .with_exposure_program(ExposureProgram::AperturePriority)
//!     .with_metering_mode(MeteringMode::MultiSegment)
//!     .with_white_balance(
//!         WhiteBalance::default()
//!             .with_mode(WhiteBalanceMode::Auto)
//!             .with_color_temperature(5_200),
//!     );
//! for line in panel(&settings) {
//!     println!("{line}");
//! }
//! assert_eq!(
//!     panel(&settings),
//!     [
//!         "Exposure program: Aperture priority",
//!         "Metering: Multi-segment",
//!         "White balance: Auto, 5200 K",
//!     ]
//! );
//! ```
//!
//! List every entry of the MakerNote, the maker's own directory, though no
//! standard names its tags. Then say how many of its entries could not be
//! read, and read one standard entry's value:
//!
//! ```no_run
//! use raw_files::{CameraFile, Directory, tags};
//!
//! # fn main() -> raw_files::Result<()> {
//! let file = CameraFile::open("photo.nef")?;
//! let entries = file.entries();
//! for entry in entries.in_directory(Directory::MakerNote) {
//!     println!("0x{:04X} {} x {}", entry.tag(), entry.field_type(), entry.count());
//! }
//! let left_out = entries.skipped_entries(Directory::MakerNote);
//! if left_out > 0 {
//!     println!("{left_out} entries could not be read");
//! }
//! if let Some(model) = entries.entry(Directory::Ifd(0), tags::tiff::MODEL) {
//!     if let Some(text) = file.read_value(&model)?.to_text() {
//!         println!("Model: {text}");
//!     }
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Read the raw data for a demosaic algorithm of your own. raw-files has
//! none. [`Mosaic::balanced`] removes the black level, scales the samples to
//! the white level and balances the colors, here with the camera's white. A
//! file whose white level raw-files does not know needs one from the program,
//! set with [`Mosaic::set_white_level`]:
//!
//! ```no_run
//! use raw_files::{BalancedMosaic, Limits, Options, RawImage};
//!
//! /// The balanced mosaic of a file, or `None` when it holds no mosaic or
//! /// records no white balance.
//! fn balanced(path: &str) -> Result<Option<BalancedMosaic>, Box<dyn std::error::Error>> {
//!     let limits = Limits::default();
//!     let file = Options::new().with_limits(limits).open(path)?;
//!     let Some(RawImage::Mosaic(mosaic)) = file.read_raw_image()? else {
//!         return Ok(None);
//!     };
//!     let Some(white) = mosaic.white_balance_gains() else {
//!         return Ok(None);
//!     };
//!     Ok(Some(mosaic.balanced(&white, &limits)?))
//! }
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! if let Some(mosaic) = balanced("photo.arw")? {
//!     let samples = mosaic.samples();
//!     println!("{} samples behind {}", samples.len(), mosaic.pattern());
//! }
//! # Ok(())
//! # }
//! ```
//!
//! Tell a raw file from the JPEG of the same shot by their names, before
//! opening either. A photo browser that shows the two as one picture does
//! this. [`Format::from_extension`] gives the format a name suggests, and
//! [`Format::is_raw`] whether that format holds raw data:
//!
//! ```
//! use std::path::Path;
//!
//! use raw_files::Format;
//!
//! /// The format a file's name says it holds, if raw-files reads it.
//! fn format_of(name: &str) -> Option<Format> {
//!     let extension = Path::new(name).extension()?.to_str()?;
//!     Format::from_extension(extension)
//! }
//!
//! for name in ["DSC_0001.NEF", "DSC_0001.JPG", "DSC_0002.TIF", "notes.txt"] {
//!     let kind = match format_of(name) {
//!         Some(format) if format.is_raw() => "a raw file",
//!         Some(_) => "a picture with no raw data",
//!         None => "not a file raw-files reads",
//!     };
//!     println!("{name}: {kind}");
//! }
//! assert_eq!(format_of("DSC_0001.NEF").map(Format::is_raw), Some(true));
//! assert_eq!(format_of("DSC_0001.JPG").map(Format::is_raw), Some(false));
//! assert_eq!(format_of("DSC_0002.TIF").map(Format::is_raw), Some(false));
//! assert_eq!(format_of("notes.txt"), None);
//! ```
//!
//! # The Cargo feature
//!
//! raw-files has one Cargo feature, `jpeg-xs`, which is off by default. It adds the
//! decoder of the raw data of Nikon's High Efficiency and High Efficiency\* files, a
//! form of JPEG XS. What [`CameraFile::read_raw_image`] gives for such a file
//! depends on it:
//!
//! - **With the feature**, a [`Mosaic`] of 14 bits. Data with a header or a size of a
//!   kind that no measured file has gives an error of kind
//!   [`Unsupported`](ErrorKind::Unsupported). The data is in slices of 64
//!   rows. Damage inside one costs up to 74 rows, since a slice reaches some of its
//!   neighbors'. When the next slice cannot be found, it costs all that follow.
//!   [`RawDamage`] counts them. A wrong bit that the decoder
//!   cannot tell changes samples and is not reported.
//! - **Without it**, an error of kind [`Unsupported`](ErrorKind::Unsupported) that
//!   names the feature.
//!
//! A program turns the feature on in its `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! raw-files = { version = "0.15", features = ["jpeg-xs"] }
//! ```
//!
//! - **The feature changes nothing else.** Every public item is there without it,
//!   and so are the previews and the metadata of these files.
//! - **It is no decoder of JPEG XS at large.** It reads the raw data of these
//!   files, and no other JPEG XS stream.
//! - **It is off because JPEG XS has a patent pool.** The
//!   [page on patents](https://github.com/kuolas/raw-files/blob/master/docs/PATENTS.md)
//!   says what is known. Cargo joins the features that a build asks for, so a
//!   dependency can turn it on too.
//!
//! # Guarantees
//!
//! - **A malformed file gets a result, never a panic.** The result is an
//!   error, or a value that holds what is sound. Every offset and length
//!   read from a file is checked before it is used. The tests feed the
//!   readers truncated and corrupted files, and fuzz targets exercise them.
//! - **Damaged metadata costs only what it damages.** A tag that is
//!   missing, of an unexpected type or out of range leaves its value
//!   `None`. The other values and the previews stay as they are. A damaged
//!   directory, such as an Exif IFD with a wrong pointer, loses only the
//!   values in it.
//! - **Damaged raw data can still give an image.** A sample that cannot be
//!   decoded is zero, and one out of range takes the nearest value.
//!   [`RawImage::damage`] counts both. A wrong value inside the range is not
//!   counted, since nothing tells it from a sound one. A wrong structure, such
//!   as a strip that runs past the end of the file, fails that read with
//!   [`Malformed`](ErrorKind::Malformed).
//! - **A JPEG whose Exif segment is missing or cannot be read still
//!   opens.** Its previews are the file itself and the large thumbnails
//!   its MPF list holds. Its metadata holds the image size, the XMP packet
//!   and the IPTC block, which lie outside the Exif segment. Its
//!   orientation is the default, no transform.
//! - **An untrusted file cannot make the library allocate or walk without
//!   bound.** [`Limits`] caps the number of directories, their entries and
//!   their nesting. It also caps the size of a preview, of an entry's
//!   value, of a decoded raw image and of a balanced mosaic, and the markers
//!   a walk over a JPEG stream reads. For a file built from boxes, it caps how
//!   many are listed, how deep they nest and the size of one that is read. For an XMP
//!   packet, it caps how deep it nests and how many values it gives. For
//!   an IPTC block, it caps how many datasets it holds. Its defaults suit
//!   untrusted input.
//! - **A cap fails only what it must.** A cap the walk cannot go on without
//!   fails the open with [`LimitExceeded`](ErrorKind::LimitExceeded): the
//!   first directory's size, or the total number of directories. So does a
//!   Make longer than the cap on one value in a TIFF file, every NEF and ARW
//!   file among them, since the Make tells its format. A DNG, a TIFF picture and
//!   a file whose first directory is stored in tiles do not fail by it: each
//!   is told before its Make is read.
//!   A preview or a raw image larger than allowed fails that read alone.
//!   A balanced mosaic larger than allowed fails [`Mosaic::balanced`] alone,
//!   with a [`ValueError`]. A value
//!   larger than allowed fails its own [`CameraFile::read_value`] or
//!   [`CameraFile::read_deciphered_value`], is `None` to the metadata, and
//!   costs the previews and directories located by it. A directory past the
//!   first that crosses a cap, or one nested too deep, is left out like a
//!   damaged one. In a JPEG file, a cap crossed inside its Exif or MPF
//!   segment costs at most that segment, not the file. In a CR3, a directory
//!   that crosses one is left out, the first included. A walk over a JPEG
//!   stream stops at its cap on markers as at a damaged segment. So a preview
//!   whose frame header lies past the cap is left out, and a JPEG file whose
//!   frame header does is of unknown format. A DNG's raw data whose frame
//!   header does has no [`raw_compression`](CameraSettings::raw_compression).
//!   The list of a file's boxes ends at its caps, and a box larger than allowed
//!   fails its own [`CameraFile::read_box`].
//! - **The format comes from the file's content, never from its name.** A
//!   renamed file opens as what it is. A DNG opens as DNG even when its Make
//!   names Nikon or Sony, and a TIFF picture opens as TIFF whatever its
//!   Make. [`Format::from_extension`] serves file pickers and
//!   folder scans, which choose before opening anything.
//! - **Opening reads little.** It reads the structure, each JPEG preview's
//!   frame header and where a preview of pixels lies, a few blocks through
//!   a cache rather than the whole file.
//!   A preview's bytes and the samples of the raw data are read only when
//!   asked for. Where a DNG stores its raw data as JPEG, opening reads the
//!   frame header of the first stream, which says whether it lost anything.
//!   Listing the entries reads nothing more. [`CameraFile::read_value`] and
//!   [`CameraFile::read_deciphered_value`] read a value each time it is
//!   asked for. Opening also reads, for the metadata, what it needs of the
//!   MakerNote records a maker hides, and the bytes that give the key of
//!   Nikon's. On every file measured they lay in blocks it had read
//!   already. Opening reads the XMP packet and the IPTC block a file embeds
//!   too, each whole, under the cap on one value. Almost every XMP packet
//!   measured lay in blocks it had read already.
//! - **Pure Rust, with no dependencies outside the standard library.** The
//!   crate forbids `unsafe` code.
//! - **No serde feature,** since it would be a dependency. A caller that
//!   stores metadata serializes what the getters return: text, integers,
//!   booleans, small structs of these, and enums. Most enums give their
//!   text through `name`. One with no `name`, such as a [`Rating`] or a
//!   [`LensIdentifier`], has variants that hold values. A caller stores
//!   which variant it is, and the value it holds, if any. A
//!   [`Directory`] gives its text through `Display`. A [`Value`]
//!   holds its numbers, fractions or bytes in a vector.
//!
//! # Formats
//!
//! raw-files reads Nikon NEF, Sony ARW, JPEG and TIFF pictures, and DNG. It
//! reads Canon CR3 too, all but its raw data: its previews, its metadata, where
//! the camera focused, its entries and its boxes. Of Canon CR2 it reads the same,
//! but for the boxes, which it does not have, and the raw data when that is a mosaic.
//! [`Format`] says which files each includes. Any other file is refused
//! with [`UnknownFormat`](ErrorKind::UnknownFormat). A
//! TIFF of another form, such as an editor's bilevel or palette export,
//! is refused too, but under a Nikon or a Sony Make it is still taken for
//! a raw file when it is stored in strips. Each format's test data
//! lists the files it is checked on: [NEF](https://github.com/kuolas/raw-files/blob/master/docs/formats/nef/test-data.md#2-what-is-committed-and-what-is-downloaded),
//! [ARW](https://github.com/kuolas/raw-files/blob/master/docs/formats/arw/test-data.md#2-what-is-committed-and-what-is-downloaded),
//! [JPEG](https://github.com/kuolas/raw-files/blob/master/docs/formats/jpeg/test-data.md#2-the-sample-files),
//! [TIFF](https://github.com/kuolas/raw-files/blob/master/docs/formats/tiff/test-data.md#2-the-built-files),
//! [DNG](https://github.com/kuolas/raw-files/blob/master/docs/formats/dng/test-data.md#the-sample-files),
//! [CR3](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr3/test-data.md#which-files-are-samples) and
//! [CR2](https://github.com/kuolas/raw-files/blob/master/docs/formats/cr2/test-data.md#which-files-are-samples).

// The logo docs.rs shows at the top of the sidebar. Published docs fetch
// it from this path on master, so the file keeps its name and place.
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/kuolas/raw-files/master/docs/images/logo.svg"
)]

// The modules, in the four parts that docs/ARCHITECTURE.md describes.

// The handle.
mod camera_file;
mod options;

// The format readers.
mod formats;

// The containers, and the checked reader every read goes through.
mod containers;
mod io;

// The values. `box_types`, `datasets`, `namespaces` and `tags` are the public
// modules.
pub mod box_types;
pub mod datasets;
mod datetime;
mod entries;
mod error;
mod file_box;
mod format;
mod geometry;
mod iim;
mod iptc_core;
mod limits;
mod metadata;
pub mod namespaces;
mod orientation;
mod preview;
mod rational;
mod raw_frame;
mod raw_image;
pub mod tags;
mod text;
mod value_error;
mod xmp;

// The entry points of the fuzz targets in `fuzz/`: compiled only with
// `--cfg fuzzing`, which cargo-fuzz sets, and hidden from the docs.
#[cfg(fuzzing)]
#[doc(hidden)]
pub mod fuzzing;

// The README's code samples, compiled by `cargo test` and run where they
// open no file: only a doc-test build sees this module, so it is never part
// of the library or its docs.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
mod readme {}

// Each file of tests/support included below is also listed in Cargo.toml's
// `include`: without it, the unit tests do not compile from the packaged
// crate.
//
// The builder of Canon MakerNotes, the CR3 builder, the stub JPEG and the JPEG file builder live with the integration tests
// and are shared with the unit tests, as the TIFF fixture builder below is.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/canon.rs"]
mod canon_builder;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/cr3.rs"]
mod cr3_builder;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/jpeg_builder.rs"]
mod jpeg_builder;
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/jpeg_stub.rs"]
mod jpeg_stub;
// The writer of lossless JPEG streams, shared in the same way.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/lossless_jpeg.rs"]
mod lossless_jpeg;
// The TIFF fixture builder lives with the integration tests and is shared
// with the unit tests: compiled into each test build, never into the
// library. Each side uses only part of it.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/tiff_builder.rs"]
mod tiff_builder;
// The TIFF picture the builder lays out as the Exif standard's sample
// file, shared with the unit tests in the same way.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/support/tiff_picture.rs"]
mod tiff_picture;

// What the unit tests of any module may use: the reader that fails past
// the first cached block, with which a reader's tests tell its failure
// from damage in the file; the checks of an enum's names and order; and the
// size, point, fraction and focus fixtures the focus, metadata and reader
// tests share.
#[cfg(test)]
mod testing;

pub use camera_file::CameraFile;
pub use datetime::DateTime;
pub use entries::{Directory, Entries, Entry, FieldType, SkippedDirectory, Value, ValueDisplay};
pub use error::{Error, ErrorKind, Result};
pub use file_box::{BoxType, FileBox};
pub use format::Format;
pub use geometry::{Point, Rectangle, Size};
pub use iim::{Iim, IimDataset, IimKey};
pub use iptc_core::{CreatorContactInfo, IptcCore, LanguageAlternative, LanguageAlternativeIter};
pub use limits::Limits;
pub use metadata::Metadata;
pub use metadata::authorship::Authorship;
pub use metadata::camera::{Camera, Make};
pub use metadata::camera_settings::CameraSettings;
pub use metadata::camera_settings::dynamic_range_optimization::{
    ActiveDLighting, AutoLightingOptimizer, DRangeOptimizer, DynamicRangeOptimization,
    HighlightTonePriority,
};
pub use metadata::camera_settings::exif_processing::{
    Contrast, GainControl, Saturation, SceneCaptureType, Sharpness,
};
pub use metadata::camera_settings::exposure_control::{ExposureProgram, MeteringMode};
pub use metadata::camera_settings::flash::{
    Flash, FlashControl, FlashMode, FlashSource, FlashSync,
};
pub use metadata::camera_settings::focusing::{AfFineTune, FocusAreaMode, FocusMode};
pub use metadata::camera_settings::high_dynamic_range::{
    AutoHdr, AutoHdrExposureDifference, CanonHdrMode, Hdr, HdrExposureDifferential, HdrSmoothing,
    HdrStrength, HighDynamicRange,
};
pub use metadata::camera_settings::image_area::{ApsCCapture, ImageArea};
pub use metadata::camera_settings::image_quality::{
    ColorSpace, JpegCompression, JpegQuality, RawCompression, RawImageSize,
};
pub use metadata::camera_settings::lens_corrections::{
    AutoDistortionControl, ChromaticAberrationCorrection, DigitalLensOptimizer,
    DistortionCorrection, LensAberrationCorrection, LensCompensation, VignetteControl,
    VignettingCorrection,
};
pub use metadata::camera_settings::multiple_exposure::{
    MultipleExposure, MultipleExposureBlendMode,
};
pub use metadata::camera_settings::noise_reduction::{
    HighIsoNoiseReduction, LongExposureNoiseReduction,
};
pub use metadata::camera_settings::picture_style::{
    CanonPictureStyle, CanonPictureStyleFilterEffect, CanonPictureStyleKind,
    CanonPictureStyleToningEffect, CreativeLook, CreativeStyle, PictureControl,
    PictureControlAdjustment, PictureControlFilterEffect, PictureControlToning,
    PictureControlValue, PictureStyle, SonyPictureStyle,
};
pub use metadata::camera_settings::scene::{Scene, SceneSelection, SpecialSceneMode};
pub use metadata::camera_settings::shutter_release::{Bracketing, ReleaseMode, Shutter};
pub use metadata::camera_settings::stabilization::{Stabilization, StabilizationMode};
pub use metadata::camera_settings::white_balance::{
    FluorescentLamp, WhiteBalance, WhiteBalanceFineTune, WhiteBalanceMode,
};
pub use metadata::camera_state::CameraState;
pub use metadata::exposure::{Exposure, SubjectDistance};
pub use metadata::focus::{
    Focus, FocusLayout, FocusLayoutPoint, FocusOrigin, FocusPoint, FocusPoints, PlacedFocusLayout,
};
pub use metadata::lens::{FirmwareVersion, Lens, LensIdentifier};
pub use metadata::location::{Altitude, Direction, Latitude, Location, Longitude, North};
pub use metadata::menu_settings::{Menu, MenuItem, MenuSetting, MenuSettingOrigin, MenuSettings};
pub use options::Options;
pub use orientation::Orientation;
pub use preview::{Preview, PreviewFormat};
pub use rational::{EvDisplay, ExposureTimeDisplay, Rational, SignedRational};
pub use raw_frame::RawFrame;
pub use raw_image::RawImage;
pub use raw_image::balanced_mosaic::BalancedMosaic;
pub use raw_image::black_levels::BlackLevels;
pub use raw_image::cfa_layout::CfaLayout;
pub use raw_image::cfa_pattern::{CfaColor, CfaPattern};
pub use raw_image::gain_map::GainMap;
pub use raw_image::linear_raw::LinearRaw;
pub use raw_image::monochrome::Monochrome;
pub use raw_image::mosaic::Mosaic;
pub use raw_image::opcode_list::{Opcode, OpcodeKind, OpcodeList, OpcodeStage};
pub use raw_image::opcode_parameters::{
    FixBadPixelsConstant, FixBadPixelsList, FixVignetteRadial, MapTable, OpcodeArea,
    OpcodeParameters, WarpRectilinear, WarpRectilinearCoefficients,
};
pub use raw_image::plane::Plane;
pub use raw_image::raw_damage::RawDamage;
pub use raw_image::samples::Samples;
pub use raw_image::white_balance_gains::WhiteBalanceGains;
pub use raw_image::ycbcr::{ChromaSubsampling, YCbCr};
pub use value_error::ValueError;
pub use xmp::rating::Rating;
pub use xmp::{Xmp, XmpArrayKind, XmpForm, XmpProperty, XmpValue};
