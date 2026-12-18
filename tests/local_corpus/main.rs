// SPDX-License-Identifier: GPL-3.0-or-later

//! The reader run over a folder of your own camera files, RAW, JPEG and
//! TIFF.
//! It shows whether raw-files copes with cameras and settings that the
//! tests' own files do not cover.
//!
//! This file holds two kinds of test:
//!
//! - one test that reads the folder `RAW_FILES_LOCAL_CORPUS` names. It
//!   is ignored by default. `docs/TESTING.md` says how to run it and
//!   what its output never holds;
//! - unit tests of its checks and its tallies, on files and metadata
//!   built in the test. They run with every `cargo test`.
//!
//! # What the folder test reads
//!
//! It walks the folder and its subfolders, and opens every file whose
//! extension names a format raw-files reads. Of each file it reads the
//! metadata, the previews, the bytes of the largest preview and of every
//! preview of pixels, and the value of every entry.
//!
//! It skips the AppleDouble files and counts them. Such a file's name
//! starts with `._`. Apple's macOS writes one beside a file to hold its
//! extended attributes on a disk that cannot hold them, such as one
//! formatted exFAT. It keeps the photo's extension, and it is no photo.
//!
//! It counts each file under the format its extension names, failures
//! included, and prints one section for each format. A section also
//! counts the formats its files opened as, so a renamed file shows.
//!
//! # What it checks
//!
//! The test fails on a folder it cannot read, and on one that holds no
//! file of a format raw-files reads. It fails when an entry of the
//! folder cannot be read. It also fails unless, in every section:
//!
//! - every file opens, has a preview and reads its largest and every
//!   preview of pixels, but for four cases, counted and not failed: a file
//!   named as a TIFF that raw-files refuses as a file of an unknown format,
//!   which is no TIFF picture, such as a raw file of another maker named
//!   `.tif`; a file that opens as TIFF whose picture is not among its
//!   previews, as a picture whose pixels are not three 8-bit RGB samples,
//!   compressed other than as one JPEG stream, in tiles, in planes or in
//!   strips that are not one run (below), with no preview at all included;
//!   a preview longer than the default cap on preview bytes, which the
//!   default limits refuse to read; and a file named as a TIFF that opens
//!   as a raw format with no preview, as an editor's bilevel export under a
//!   Nikon or a Sony Make does, which raw-files takes for a raw file;
//! - every entry's value can be read;
//! - the camera's text to show follows its rules (below);
//! - the lens's text built from its range equals the lens model the file
//!   records, on every file with an F-mount identifier (below);
//! - the diffraction compensation is the one the list of menu settings
//!   gives as its item: off for 0, on for 1, else none;
//! - every largest preview is a whole JPEG, and every preview of pixels
//!   is of its size's length (below);
//! - the metadata gives the orientation the largest preview carries;
//! - every focus point lies inside its frame, its area included, both
//!   as read and once placed on the largest preview;
//! - so does every point of a list of the points used;
//! - the focus point, the list, the layout and the layout placed on the
//!   picture agree (below);
//! - so does every point of the placed layout, once placed on the
//!   largest preview;
//! - no camera's shutter count, nor its mechanical shutter's count,
//!   falls in capture order on more than one step in 100, among the
//!   cameras with at least 20 steps (below);
//! - nor does a picture's place in its burst, nor the shots since
//!   power-up, where a step to 1 starts them again and a fall between
//!   files 1.5 s or more apart is not judged: a folder may hold some
//!   frames of a burst and not its first;
//! - the camera's roll says the turn the orientation says, on all but
//!   one in 100 of a body's turned files that record a roll, where the
//!   body has at least 20 (below).
//!
//! The counts of the metadata fail nothing. What a folder's cameras
//! record varies: a body that writes no serial number, or no
//! sub-seconds, is not a failure of the library. The counts are printed
//! for the reader of the output to judge.
//!
//! ## The roll against the orientation
//!
//! Each format's section judges its own files. A Nikon file records how
//! far the camera was turned about the axis of its lens, its roll, in an
//! encrypted record, at a place that goes with the body. A file whose
//! orientation is a quarter turn, with no mirror, checks that place: its
//! roll must lie within 45 degrees of a full turn less the orientation's
//! turn clockwise. An upright file checks nothing, and is not judged: a
//! camera whose rotation setting is off records an upright orientation
//! whatever its roll.
//!
//! A roll read at the wrong place is near 0 on every file, or no angle.
//! On my D7200 and Z 9, every one of the 1,226 turned files agrees
//! (`docs/formats/nef/makernote-and-metadata.md`, section 7). A camera
//! pointed straight up or down may record a roll that says another turn
//! than its orientation. So a body's turned files fail only when more
//! than one in 100 disagree, and only where there are at least 20 of
//! them. Each body is judged apart, by its recorded Make and Model, so
//! that one body read at a wrong place does not hide among the files of
//! the others. The output names no body.
//!
//! ## The camera's text to show
//!
//! `Camera::display_name` is there exactly when the file records a
//! Model. It is the maker's name and the body's, joined by a space,
//! where the library has both. It is the recorded Model where the
//! library has no name for the body.
//!
//! ## The lens's built text
//!
//! The last of `Lens::display_name`'s three texts is built from the
//! lens's range and, for an F-mount identifier, its lens type byte. A
//! Nikon body that records a lens model for an F-mount lens builds it the
//! same way, so on every file with an F-mount identifier, a recorded model
//! and a whole range the two must be equal. The test builds the text from
//! the four values and the lens type byte alone, the identifier's other
//! bytes set to 0, so that a lens the library names is compared too.
//!
//! ## A whole JPEG
//!
//! A whole JPEG starts with its start marker and ends with its end
//! marker. Only padding may follow, as some Sony cameras write it:
//!
//! - `FF` bytes, in any format;
//! - zeros, only in the largest preview of a file that opens as JPEG,
//!   which is the whole file.
//!
//! Such a file must also hold its own image's end marker, after its
//! first scan, not only its thumbnail's. Other data after the last end
//! marker fails a RAW file's preview. In a JPEG file it is only counted.
//!
//! One shape is counted and not failed: a NEF preview that ends early.
//! Its declared length is 2 more than a multiple of 512, and up to 513
//! bytes of other data follow the image's own end marker. The D600 and
//! the D3200 sometimes write it
//! (`docs/formats/nef/container-and-previews.md`, section 5).
//!
//! A preview of pixels, `PreviewFormat::Rgb8`, has no marker: it is whole
//! when it is exactly its width times its height times 3 bytes, as read.
//! Every one is read and checked, not only the largest, as a NEF's
//! thumbnail of pixels is its smallest: last, after the bytes read for
//! the largest are counted. A file that opens as TIFF has its picture
//! among its previews, but for a picture whose pixels are not three 8-bit
//! RGB samples, compressed other than as one JPEG stream, in tiles, in
//! planes or in strips that are not one run, which is no preview
//! (`docs/formats/tiff/container-and-metadata.md`, section 4): such a file is counted, not failed, whatever previews it
//! has.
//!
//! ## The focus point, the list and the layout
//!
//! - Every list marks a primary.
//! - The focus point is that primary, in the list's frame and with its
//!   origin.
//! - A recorded position is a list of one point without a number.
//! - A list placed from a table comes with a layout, for the Model the
//!   file names.
//! - Its points are points of that layout, numbered in rising order,
//!   each with the layout's box and the layout's center.
//! - On a crop, the center is moved into the centered window that is the
//!   list's frame. So it is on a JPEG whose size shows a window of the
//!   frame, such as the D600's Medium JPEG.
//! - A layout placed on the picture comes with a layout. Its frame is the
//!   centered window of the layout's frame, and it holds every point of
//!   the layout moved into that window, exactly those whose box the
//!   window holds.
//! - A list placed from a table comes with a placed layout in the same
//!   frame, each point at the placed layout's point of its number.
//!
//! These hold by how the library builds a list. The test checks them by
//! hand and does not take the library's word for it.
//!
//! ## The counts in capture order
//!
//! Four counts are walked: the shutter count, the mechanical shutter's
//! count, a picture's place in its burst and the shots since power-up.
//!
//! Each format's section judges its own files. A camera is its Make,
//! Model and serial number, as the files record them. Most Sony bodies
//! record no serial number, so a camera without one is every file of its
//! Model. Its files with a capture time are sorted by that time, then by
//! file name, so that files taken in the same second keep the order of
//! their numbers. Each step from one file to the next rises, ties or
//! falls.
//!
//! A count read at the wrong place of a record moves at random, and
//! falls on many steps. A camera's own count may fall too, but rarely.
//! My ILCE-7M2's falls on 2 of the 3,160 steps of its raw files and on 1
//! of the 1,973 of its JPEGs
//! (`docs/formats/arw/makernote-and-metadata.md`, section 4). Read at
//! another layout's place, it falls on 832 of the raw files' steps. So a
//! count that falls on more than one step in 100 fails.
//!
//! Only a camera with at least 20 steps is judged. On fewer, one fall
//! says little: a camera whose clock was reset puts its files out of
//! order, and two cameras of a model with no serial number count as one.
//! The order is by the time the camera's clock showed, so a clock set
//! back, as at the end of daylight saving time, puts a few files out of
//! order too. So a judged camera may still fail the check though its
//! count is right: one with fewer than 100 steps whose clock went back,
//! or two cameras of a model with no serial number with 21 files or
//! more between them.
//!
//! The place in a burst and the shots since power-up start again at 1,
//! with each burst and each time the camera is switched on. For them a
//! step to 1 from another number is a restart, not a fall. A fall to
//! another number between files 1.5 s apart or more is a gap, not
//! judged: a folder may hold some frames of a burst and not its first.
//! Only a fall to another number between files less than 1.5 s apart is
//! a fall. A wrong place falls within bursts, whose frames lie closer;
//! a 1 read in place of a later frame's number counts as a restart, and
//! is not caught here.
//!
//! # What it counts
//!
//! It prints counts only: totals over a section, tied to no file. A kind
//! is counted by the name the library gives it, such as "Nikon",
//! "Aperture priority" or "Auto area".
//!
//! - **The files**: how many opened, the formats they opened as, how
//!   many previews they have and how the sizes are distributed.
//! - **The entries**: how many files have each directory, and how many
//!   entries it lists and leaves out. A directory goes by the library's
//!   name for it, such as "Exif", "SubIFD1" or "MakerNote 0x0011". Then
//!   how many entries have each field type, such as "SHORT", and how many
//!   directories were left out, by the directory and the tag of the link
//!   and the cause, such as "IFD0 0x014A limit exceeded". The files with a
//!   GPS IFD are counted here.
//! - **The metadata**: how many files have each field. Of the files with
//!   a lens's identifier, how many of each kind, such as "Nikon F", on how
//!   many bodies, and how many of the identifiers differ: never a body or
//!   an identifier. How many files have a lens's name from the library's
//!   table, by its maker, and how many of the identifiers that differ have
//!   no name, by kind. By the camera's maker, how many files have a lens's
//!   text to show from the library's names, from the recorded model, built
//!   from the range, or none. How many files with an F-mount identifier
//!   were compared with their recorded model (below). How many files
//!   give the settings of the camera's menus, on how many bodies, how
//!   many settings in all and how many with a value's name, and the
//!   files by their number of settings. Of the files of the bodies that
//!   write a menu block, how many give a list from it, how many are of a
//!   firmware the reader leaves out and how many give no list, on how
//!   many pairs of body and firmware. How many files give a diffraction
//!   compensation, by setting, on how many bodies: never a body or a
//!   firmware.
//! - **The camera**: how many files have each maker, and how many a
//!   recorded Make that names none. How many have a model's name from
//!   the library's table, and how many a recorded Model but no name.
//! - **Who made the pictures**: how many files have each of the eight
//!   texts. They are the artist, the copyright notice, the photographer,
//!   the editor, the title, the description, the comment and the
//!   camera's owner.
//! - **Where they were taken**: how many files have a location, and how
//!   many each of its parts. They are the altitude, the GPS time, the
//!   image direction and the map datum.
//! - **The camera settings**, from the exposure program to the focus
//!   mode: how many files have the setting, and how many each kind of
//!   it. Also how many flashes fired, how many had red-eye reduction on,
//!   a return light detected or not, and a compensation other than zero,
//!   and the flashes by source, control and sync; how many files had the
//!   electronic front curtain setting on and how many off, and AF
//!   fine-tune on and off, and with a value at a zoom's long end. Each
//!   white balance fine-tuning is counted by its pair of shifts, such as
//!   `(-24/4, 0/4)`, and each preset slot by its number. Of the color
//!   temperatures, the lowest and the highest are printed. The raw files
//!   are counted by bit depth and by compression, and the files with a
//!   JPEG quality by its step. Of the files with an image area or a raw
//!   size, it counts those whose value came from raw-files' table of
//!   bodies rather than from a tag the file records. The APS-C capture
//!   setting is counted by setting and raw width, and Sony's auto ISO by
//!   whether it was on, each on how many bodies: never a body.
//! - **The XMP packets**: how many files give one. How many hold one
//!   raw-files does not give, by the message of the error that reading
//!   or parsing it gives, the test finding a JPEG's XMP segment by a walk
//!   of its own. How many raw files hold IFD0's 0x02BC of another type
//!   than BYTE or UNDEFINED. Of the packets given, how many give each
//!   variant of the rating, or none, and how many give each IPTC Core
//!   value, by its name: never a number of stars or a text.
//! - **The focus point**: the files that have one, and how many of those
//!   record that the camera confirmed focus, that it missed, or
//!   neither. The points by origin: "Recorded" is a position the camera
//!   measured. "Placed from a table" is a point placed from the table of
//!   the body's autofocus points. The sizes of the frames the points are
//!   measured in. How many different sizes the focus areas have. How
//!   many frames are not the file's image size.
//! - **The points used**: the files with a list, and how many of those
//!   mark a primary. How many files have each number of points. How many
//!   points the lists hold, and how many of those have a number. The
//!   lists of one point placed from a table.
//! - **The layout**: the files with one, by its number of points, and
//!   the files with one but no focus point.
//! - **The layout placed on the picture**: the files with one, by its
//!   number of points and by its frame, and the files with a layout but
//!   none placed.
//! - **The counts**: how many files have each of the four counts, and
//!   how many have any but no capture time. For each count, by maker,
//!   how many cameras and how many of them the test judges, and how many
//!   steps rise, tie and fall in capture order, and for the two that
//!   start again at 1, how many restart and how many are gaps: never a
//!   count.
//! - **The rest of the camera's state**: how many files have an ambient
//!   temperature, a camera temperature and a battery level, with the
//!   lowest and the highest of each; how many have a roll, a pitch and a
//!   yaw; and how many of the turned files with a roll agree with their
//!   orientation.
//!
//! Three of these counts gather cases the library gives alike, so the
//! output cannot tell them apart.
//!
//! A list of one point placed from a table is one of:
//!
//! - a single-point shot;
//! - a shot whose mask of the points used names no point beside the
//!   primary.
//!
//! A file with a layout and no focus point is one of these, since the
//! layout comes from the Model alone:
//!
//! - a manual-focus shot;
//! - a shot that names point 0;
//! - a crop the body's table does not confirm;
//! - a crop-mode JPEG smaller than the crop's window;
//! - a JPEG cut to another shape than the frame's, which the JPEG shape
//!   rule refuses;
//! - a file whose MakerNote is missing or cannot be read.
//!
//! A file with a layout and none placed on the picture is one of the last
//! four.

#[path = "../support/mod.rs"]
mod support;

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::fmt::{self, Write};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use raw_files::{
    Altitude, ApsCCapture, Authorship, AutoHdrExposureDifference, Camera, CameraFile,
    CameraSettings, DateTime, DiffractionCompensation, Direction, Directory, FieldType,
    FocusLayout, FocusOrigin, FocusPoints, Format, HdrExposureDifferential, HighDynamicRange, Iim,
    Latitude, Lens, LensIdentifier, Location, Longitude, Make, MenuItem, MenuSetting,
    MenuSettingOrigin, MenuSettings, Metadata, North, Orientation, PictureStyle, PlacedFocusLayout,
    Point, PreviewFormat, Rating, Rational, Size, Value, Xmp,
};

use support::samples::{diffraction_agrees, iptc_core_given, roll_agrees};

/// A file that counts the bytes its reads return, into a counter the caller
/// keeps, so that the count is still there once the library owns the file.
struct CountingReader {
    file: File,
    bytes_read: Rc<Cell<u64>>,
}

impl Read for CountingReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.file.read(buf)?;
        self.bytes_read.set(self.bytes_read.get() + n as u64);
        Ok(n)
    }
}

impl Seek for CountingReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

/// How many files have each metadata field, and how the sizes are
/// distributed. Counts only: no value of a text, a time, an exposure or a
/// lens is printed. A few are kept to be counted. The capture times are
/// kept to count the files that share one, and the lenses' identifiers to
/// count how many differ. The bodies ([`Body`]) and the pairs of Model and
/// firmware's text are kept to count how many there are. The makers are
/// counted by the name the library gives each, such as "Nikon", as the
/// camera settings are by the names of their kinds.
#[derive(Default)]
struct MetadataTally {
    /// Files by the maker the library recognizes from their recorded
    /// Make, and files whose recorded Make names no maker.
    makers: BTreeMap<&'static str, usize>,
    make_without_maker: usize,
    /// Files with a name from the library's table, and files with a
    /// recorded Model but no name.
    model: usize,
    recorded_model_without_model: usize,
    /// Files whose text to show breaks one of its rules: it is there
    /// exactly when a Model is recorded; it is the maker's name and the
    /// body's, joined by a space, where the library has both; and it is
    /// the recorded Model wherever the library has no name for the body.
    display_name_not_by_rule: usize,
    recorded_make: usize,
    recorded_model: usize,
    software: usize,
    serial_number: usize,
    /// Files with each text of who made the picture, in the order of
    /// [`AUTHORSHIP_TEXTS`], the camera's owner last.
    authorship: [usize; 8],
    /// Files with a location, then with each of its parts, in the order of
    /// [`LOCATION_PARTS`].
    location: [usize; 5],
    capture_time: usize,
    with_subseconds: usize,
    with_offset: usize,
    /// Files with a digitized time, of which `digitized_time_differs` gave
    /// one other than their capture time, or no capture time.
    digitized_time: usize,
    digitized_time_differs: usize,
    iso: usize,
    exposure_time: usize,
    f_number: usize,
    focal_length: usize,
    focal_length_in_35mm_film: usize,
    exposure_bias: usize,
    lens: usize,
    lens_recorded_model: usize,
    lens_focal_range: usize,
    /// The files that give the lens's identifier, by its kind, as
    /// [`identifier_kind`] names it.
    lens_identifiers: BTreeMap<&'static str, IdentifierCount>,
    /// Files with a lens's name from the library's table, by the name of
    /// the lens's maker.
    lens_makers: BTreeMap<&'static str, usize>,
    /// Files by the camera's maker, as the library recognizes it, or
    /// [`NO_MAKER`], and by where the lens's text to show comes from, in
    /// the order of [`LENS_TEXT_SOURCES`].
    lens_texts: BTreeMap<&'static str, [usize; 4]>,
    /// Files with an F-mount identifier that record a lens model and get
    /// a text built from the range, of which `lens_built_text_differs`
    /// get one other than the recorded model.
    lens_built_text_compared: usize,
    lens_built_text_differs: usize,
    raw_sizes: BTreeMap<(u32, u32), usize>,
    image_sizes: BTreeMap<(u32, u32), usize>,
    /// How many files record each capture time, sub-seconds and offset
    /// included (`DateTime` equality counts both), to count the files whose
    /// time is not their own.
    capture_times: HashMap<DateTime, usize>,
    /// The files that give the settings of the camera's menus.
    menu_settings: MenuSettingsCount,
}

/// How many files give the settings of the camera's menus, on how many
/// bodies, how many settings they give and how many of those have a
/// value's name, and the files by how many settings each gives, which
/// differ by body. The bodies are kept only to count them. The same files
/// are counted by the place their list comes from, its settings'
/// [`origin`](MenuSetting::origin), and those whose list holds settings of
/// two origins, which must stay none: the reader takes a file's list from
/// one place.
///
/// The files of the bodies that write a menu block, the Z 8, Z 9 and
/// Z6III, are also counted three ways: those whose list comes from the
/// block, those whose firmware the reader leaves out, not one whose files
/// were measured, and those of a measured firmware that give no list: a
/// file with no key or no ShotInfo, such as a copy whose serial number
/// was taken out, or a block the reader refuses for its length or its
/// check. Their pairs of Model and firmware's text are kept only to count
/// them.
///
/// The files that give a diffraction compensation are counted by setting,
/// on how many bodies, and those whose diffraction compensation disagrees
/// with their list's item ([`diffraction_agrees`]), which must stay none.
#[derive(Default)]
struct MenuSettingsCount {
    files: usize,
    bodies: BTreeSet<Body>,
    settings: usize,
    named: usize,
    by_settings: BTreeMap<usize, usize>,
    by_origin: BTreeMap<MenuSettingOrigin, usize>,
    two_origins: usize,
    /// Read, left out, no list.
    menu_blocks: [usize; 3],
    /// Each recorded Model with its Software.
    menu_block_firmware: BTreeSet<(String, String)>,
    diffraction: BTreeMap<DiffractionCompensation, usize>,
    diffraction_bodies: BTreeSet<Body>,
    diffraction_disagrees: usize,
}

/// A body as its files record it, by Make and Model, kept in a tally only
/// to count the bodies: the output names none.
type Body = (Option<String>, Option<String>);

/// The body that `camera` names.
fn body(camera: &Camera) -> Body {
    (
        camera.recorded_make().map(str::to_owned),
        camera.recorded_model().map(str::to_owned),
    )
}

/// The bodies that write a menu block, by their Model.
const MENU_BLOCK_BODIES: [&str; 3] = ["NIKON Z 8", "NIKON Z 9", "NIKON Z6_3"];

/// The pairs of Model and Software whose menu block the reader reads,
/// where it passes: those the NEF notes measured.
const MENU_BLOCK_PAIRS: [(&str, &str); 4] = [
    ("NIKON Z 9", "Ver.01.00"),
    ("NIKON Z 9", "Ver.05.30"),
    ("NIKON Z 8", "Ver.01.00"),
    ("NIKON Z6_3", "Ver.01.00"),
];

/// How many files give one kind of lens identifier, and the bodies and
/// the identifiers themselves, kept only to count how many differ.
#[derive(Default)]
struct IdentifierCount {
    files: usize,
    bodies: BTreeSet<Body>,
    identifiers: BTreeSet<LensIdentifier>,
}

impl IdentifierCount {
    /// How many of the identifiers that differ have no name in the
    /// library's table of lenses.
    fn without_name(&self) -> usize {
        self.identifiers
            .iter()
            .filter(|&&identifier| {
                Lens::default()
                    .with_identifier(identifier)
                    .model()
                    .is_none()
            })
            .count()
    }
}

/// The name of `identifier`'s kind, as printed: its maker and mount.
fn identifier_kind(identifier: LensIdentifier) -> &'static str {
    match identifier {
        LensIdentifier::NikonF(_) => "Nikon F",
        LensIdentifier::NikonZ(_) => "Nikon Z",
        LensIdentifier::SonyE(_) => "Sony E",
        LensIdentifier::SonyA(_) => "Sony A",
        _ => "another kind",
    }
}

/// What the counts of [`MetadataTally::authorship`] are of, as printed.
const AUTHORSHIP_TEXTS: [&str; 8] = [
    "an artist",
    "a copyright notice",
    "a photographer",
    "an editor",
    "a title",
    "a description",
    "a comment",
    "an owner",
];

/// What the counts of [`MetadataTally::location`] are of, as printed.
const LOCATION_PARTS: [&str; 5] = [
    "a location",
    "an altitude",
    "a GPS time",
    "an image direction",
    "a map datum",
];

/// Where a lens's text to show comes from, as the counts of
/// [`MetadataTally::lens_texts`] are printed: the library's names, the
/// recorded model, the text built from the range, or nowhere.
const LENS_TEXT_SOURCES: [&str; 4] = ["name", "recorded model", "built", "none"];

/// The camera's maker in [`MetadataTally::lens_texts`] for a file whose
/// recorded Make names none, or that records none.
const NO_MAKER: &str = "no maker";

/// The text built from `lens`'s range alone, as the last of
/// `Lens::display_name`'s three gives it: from the four values and, for an
/// F-mount identifier, its lens type byte. The other seven bytes are set to
/// 0, which no row of the library's table holds, so that a lens the table
/// names gets its built text too, and the recorded model is left out.
fn built_text(lens: &Lens) -> Option<String> {
    let mut built = Lens::default()
        .with_min_focal_length(lens.min_focal_length()?)
        .with_max_focal_length(lens.max_focal_length()?)
        .with_f_number_at_min_focal_length(lens.f_number_at_min_focal_length()?)
        .with_f_number_at_max_focal_length(lens.f_number_at_max_focal_length()?);
    if let Some(LensIdentifier::NikonF(bytes)) = lens.identifier() {
        built = built.with_identifier(LensIdentifier::NikonF([0, 0, 0, 0, 0, 0, 0, bytes[7]]));
    }
    built.display_name()
}

impl MetadataTally {
    /// Counts what `metadata` has.
    fn record(&mut self, metadata: &Metadata) {
        let camera = metadata.camera();
        match (camera.make(), camera.recorded_make()) {
            (Some(make), _) => *self.makers.entry(make.name()).or_default() += 1,
            (None, Some(_)) => self.make_without_maker += 1,
            (None, None) => {}
        }
        match (camera.model(), camera.recorded_model()) {
            (Some(_), _) => self.model += 1,
            (None, Some(_)) => self.recorded_model_without_model += 1,
            (None, None) => {}
        }
        let shown = camera.display_name();
        let by_rule = match (camera.make(), camera.model()) {
            (Some(make), Some(model)) => shown == Some(format!("{make} {model}")),
            _ => shown.as_deref() == camera.recorded_model(),
        };
        self.display_name_not_by_rule +=
            usize::from(!by_rule || shown.is_some() != camera.recorded_model().is_some());
        self.recorded_make += usize::from(camera.recorded_make().is_some());
        self.recorded_model += usize::from(camera.recorded_model().is_some());
        self.software += usize::from(metadata.software().is_some());
        self.serial_number += usize::from(camera.serial_number().is_some());
        let authorship = metadata.authorship();
        let texts = [
            authorship.artist(),
            authorship.copyright(),
            authorship.photographer(),
            authorship.editor(),
            authorship.title(),
            authorship.description(),
            authorship.comment(),
            camera.owner_name(),
        ];
        for (count, text) in self.authorship.iter_mut().zip(texts) {
            *count += usize::from(text.is_some());
        }
        if let Some(location) = metadata.location() {
            let parts = [
                true,
                location.altitude().is_some(),
                location.time().is_some(),
                location.image_direction().is_some(),
                location.map_datum().is_some(),
            ];
            for (count, part) in self.location.iter_mut().zip(parts) {
                *count += usize::from(part);
            }
        }
        if let Some(time) = metadata.capture_time() {
            self.capture_time += 1;
            self.with_subseconds += usize::from(time.subsecond_digits() > 0);
            self.with_offset += usize::from(time.offset_minutes().is_some());
            *self.capture_times.entry(time).or_default() += 1;
        }
        if let Some(time) = metadata.digitized_time() {
            self.digitized_time += 1;
            self.digitized_time_differs += usize::from(metadata.capture_time() != Some(time));
        }
        let exposure = metadata.exposure();
        self.iso += usize::from(exposure.iso().is_some());
        self.exposure_time += usize::from(exposure.exposure_time().is_some());
        self.f_number += usize::from(exposure.f_number().is_some());
        self.focal_length += usize::from(exposure.focal_length().is_some());
        self.focal_length_in_35mm_film +=
            usize::from(exposure.focal_length_in_35mm_film().is_some());
        self.exposure_bias += usize::from(exposure.exposure_bias().is_some());
        // A lens with no value is a file that describes none.
        let lens = metadata.lens();
        if *lens != Lens::default() {
            self.lens += 1;
            self.lens_recorded_model += usize::from(lens.recorded_model().is_some());
            self.lens_focal_range +=
                usize::from(lens.min_focal_length().is_some() && lens.max_focal_length().is_some());
        }
        if let Some(identifier) = lens.identifier() {
            let count = self
                .lens_identifiers
                .entry(identifier_kind(identifier))
                .or_default();
            count.files += 1;
            count.bodies.insert(body(camera));
            count.identifiers.insert(identifier);
        }
        if let Some(make) = lens.make() {
            *self.lens_makers.entry(make.name()).or_default() += 1;
        }
        let settings = metadata.menu_settings();
        if !settings.is_empty() {
            let count = &mut self.menu_settings;
            count.files += 1;
            count.bodies.insert(body(camera));
            count.settings += settings.len();
            count.named += settings
                .iter()
                .filter(|setting| setting.value_name().is_some())
                .count();
            *count.by_settings.entry(settings.len()).or_default() += 1;
            let origins: BTreeSet<MenuSettingOrigin> =
                settings.iter().map(MenuSetting::origin).collect();
            match origins.first() {
                Some(&origin) if origins.len() == 1 => {
                    *count.by_origin.entry(origin).or_default() += 1;
                }
                _ => count.two_origins += 1,
            }
        }
        if let Some(model) = camera
            .recorded_model()
            .filter(|model| MENU_BLOCK_BODIES.contains(model))
        {
            let software = metadata.software().unwrap_or_default();
            let measured = MENU_BLOCK_PAIRS.contains(&(model, software));
            let column = match (settings.is_empty(), measured) {
                (false, _) => 0,
                (true, false) => 1,
                (true, true) => 2,
            };
            let count = &mut self.menu_settings;
            count.menu_blocks[column] += 1;
            count
                .menu_block_firmware
                .insert((model.to_owned(), software.to_owned()));
        }
        if let Some(setting) = metadata.camera_settings().diffraction_compensation() {
            let count = &mut self.menu_settings;
            *count.diffraction.entry(setting).or_default() += 1;
            count.diffraction_bodies.insert(body(camera));
        }
        self.menu_settings.diffraction_disagrees += usize::from(!diffraction_agrees(metadata));
        let source = match (lens.model(), lens.recorded_model()) {
            (Some(_), _) => 0,
            (None, Some(_)) => 1,
            (None, None) if lens.display_name().is_some() => 2,
            (None, None) => 3,
        };
        let maker = camera.make().map_or(NO_MAKER, |make| make.name());
        self.lens_texts.entry(maker).or_default()[source] += 1;
        if let (Some(LensIdentifier::NikonF(_)), Some(recorded), Some(built)) =
            (lens.identifier(), lens.recorded_model(), built_text(lens))
        {
            self.lens_built_text_compared += 1;
            self.lens_built_text_differs += usize::from(built != recorded);
        }
        if let Some(size) = metadata.raw_size() {
            *self.raw_sizes.entry((size.width, size.height)).or_default() += 1;
        }
        if let Some(size) = metadata.image_size() {
            *self
                .image_sizes
                .entry((size.width, size.height))
                .or_default() += 1;
        }
    }

    /// How many files record a capture time that another file records too,
    /// sub-seconds and offset included. Two frames of a burst share their
    /// second, and a camera that records hundredths tells them apart: a
    /// change that lost or rounded the sub-seconds would show here.
    fn shared_capture_times(&self) -> usize {
        self.capture_times
            .values()
            .filter(|&&count| count > 1)
            .sum()
    }
}

/// A fine-tuning's two shifts as the library gives them, amber to blue
/// first, each signed as its axis is named and as its numerator and
/// denominator, so that the counts sort.
type Shifts = ((i32, i32), (i32, i32));

/// How the camera was set for the files, in counts: for each setting, how
/// many files have it, and how many have each of its kinds, by the name the
/// library gives the kind, such as "Aperture priority". The flash is
/// counted by whether it fired too. A setting the library names no kinds
/// of is counted by what sets it apart instead: the electronic front
/// curtain setting by whether it was on, the APS-C capture setting by
/// whether it was on and the raw width, Sony's auto ISO by whether it was
/// on, the two on how many bodies, and the fine-tuning by its pair of
/// shifts, since a shift is a step the camera's menu offers, not a value
/// of one picture. The color temperature, a number, is given as the
/// lowest and the highest any file records. Like every other count, these
/// are totals over the files, tied to no file.
#[derive(Default)]
struct SettingsTally {
    exposure_program: usize,
    exposure_programs: BTreeMap<&'static str, usize>,
    metering_mode: usize,
    metering_modes: BTreeMap<&'static str, usize>,
    /// Files with a flash, of which `flash_fired` fired; `flash_modes`
    /// counts the ones with each mode, and `flash_without_mode` the ones
    /// that record none.
    flash: usize,
    flash_fired: usize,
    flash_modes: BTreeMap<&'static str, usize>,
    flash_without_mode: usize,
    /// Flashes with red-eye reduction on; with a return light, of which
    /// `flash_return_light_detected` detected; by source, control and
    /// sync; and with a compensation, of which
    /// `flash_compensation_not_zero` record one other than zero.
    flash_red_eye_reduction: usize,
    flash_return_light: usize,
    flash_return_light_detected: usize,
    flash_source: usize,
    flash_sources: BTreeMap<&'static str, usize>,
    flash_control: usize,
    flash_controls: BTreeMap<&'static str, usize>,
    flash_sync: usize,
    flash_syncs: BTreeMap<&'static str, usize>,
    flash_compensation: usize,
    flash_compensation_not_zero: usize,
    white_balance_mode: usize,
    white_balance_modes: BTreeMap<&'static str, usize>,
    /// Files with a color temperature, and the lowest and the highest
    /// recorded, `None` while no file has one.
    color_temperature: usize,
    color_temperature_range: Option<(u32, u32)>,
    fine_tune: usize,
    fine_tunes: BTreeMap<Shifts, usize>,
    shutter: usize,
    shutters: BTreeMap<&'static str, usize>,
    /// Files with an electronic front curtain setting, of which
    /// `electronic_front_curtain_on` had it on.
    electronic_front_curtain: usize,
    electronic_front_curtain_on: usize,
    image_area: usize,
    image_areas: BTreeMap<&'static str, usize>,
    /// Files with an APS-C capture setting, by the setting and the raw
    /// data's width, and on how many bodies.
    aps_c_capture: BTreeMap<(ApsCCapture, Option<u32>), usize>,
    aps_c_capture_bodies: BTreeSet<Body>,
    /// Files whose image area came from raw-files' table of bodies, not
    /// from a crop code ([`SettingsTally::record_table`]).
    image_area_from_table: usize,
    raw_image_size: usize,
    raw_image_sizes: BTreeMap<&'static str, usize>,
    /// Files whose raw size came from the table of bodies, not from a tag.
    raw_image_size_from_table: usize,
    color_space: usize,
    color_spaces: BTreeMap<&'static str, usize>,
    focus_area_mode: usize,
    focus_area_modes: BTreeMap<&'static str, usize>,
    focus_mode: usize,
    focus_modes: BTreeMap<&'static str, usize>,
    /// Files with AF fine-tune, of which `af_fine_tune_on` had it on, and
    /// `af_fine_tune_tele` gave a value at a zoom's long end too.
    af_fine_tune: usize,
    af_fine_tune_on: usize,
    af_fine_tune_tele: usize,
    /// Files with a stabilization, of which `stabilization_on` had it on;
    /// the modes of those that record one.
    stabilization: usize,
    stabilization_on: usize,
    stabilization_modes: BTreeMap<&'static str, usize>,
    /// Files with auto ISO, of which `auto_iso_on` had it on.
    auto_iso: usize,
    auto_iso_on: usize,
    /// Sony's files with auto ISO, of which `sony_auto_iso_on` had it on,
    /// and on how many bodies.
    sony_auto_iso: usize,
    sony_auto_iso_on: usize,
    sony_auto_iso_bodies: BTreeSet<Body>,
    /// Files with an exposure fine-tuning, of which
    /// `exposure_fine_tune_not_zero` record one other than zero.
    exposure_fine_tune: usize,
    exposure_fine_tune_not_zero: usize,
    release_mode: usize,
    release_modes: BTreeMap<&'static str, usize>,
    bracketing: usize,
    bracketings: BTreeMap<&'static str, usize>,
    /// Files with daylight saving time, of which `daylight_saving_time_on`
    /// had it on.
    daylight_saving_time: usize,
    daylight_saving_time_on: usize,
    /// Files with a preset slot, by slot, and with a kind of fluorescent
    /// lamp, by lamp.
    preset_slot: usize,
    preset_slots: BTreeMap<u32, usize>,
    fluorescent_lamp: usize,
    fluorescent_lamps: BTreeMap<&'static str, usize>,
    /// Files with a raw bit depth, by depth; with a raw compression, by
    /// compression; with a JPEG quality, by step; and with a JPEG
    /// compression, by compression.
    raw_bit_depth: usize,
    raw_bit_depths: BTreeMap<u32, usize>,
    raw_compression: usize,
    raw_compressions: BTreeMap<&'static str, usize>,
    jpeg_quality: usize,
    jpeg_qualities: BTreeMap<&'static str, usize>,
    jpeg_compression: usize,
    jpeg_compressions: BTreeMap<&'static str, usize>,
    /// Files with each of Exif's six values of how the camera processed
    /// the picture, by value; custom rendering by how many files mark a
    /// custom process, `custom_rendered_on`.
    contrast: usize,
    contrasts: BTreeMap<&'static str, usize>,
    saturation: usize,
    saturations: BTreeMap<&'static str, usize>,
    sharpness: usize,
    sharpnesses: BTreeMap<&'static str, usize>,
    scene_capture_type: usize,
    scene_capture_types: BTreeMap<&'static str, usize>,
    custom_rendered: usize,
    custom_rendered_on: usize,
    gain_control: usize,
    gain_controls: BTreeMap<&'static str, usize>,
    /// Files with a picture style, by the maker's word for it, such as
    /// "Picture Control"; the Picture Controls by the version of their
    /// record, which the raw view gives
    /// ([`SettingsTally::record_versions`]); the Picture Controls whose
    /// name equals their base, and those whose name does not, as a name
    /// its owner typed: never the names themselves; and the files by the
    /// maker's word and how many of the style's values it gives.
    picture_style: usize,
    picture_styles: BTreeMap<&'static str, usize>,
    picture_control_versions: BTreeMap<String, usize>,
    picture_control_named_as_base: usize,
    picture_control_named_otherwise: usize,
    picture_style_values: BTreeMap<(&'static str, usize), usize>,
    /// Files with a dynamic range optimization, by the maker's word for
    /// the setting and the step's name, such as ("Active D-Lighting",
    /// "Auto").
    dynamic_range_optimization: usize,
    dynamic_range_optimizations: BTreeMap<(&'static str, &'static str), usize>,
    /// Files with a high dynamic range setting, by the maker's word for it
    /// and whether it was on; and the parts the settings give, by part and
    /// value, such as "strength Auto".
    high_dynamic_range: usize,
    high_dynamic_ranges: BTreeMap<(&'static str, bool), usize>,
    high_dynamic_range_parts: BTreeMap<String, usize>,
    /// Files with a high ISO noise reduction, by step; with a long
    /// exposure and a multi-frame noise reduction, and how many of each
    /// say on.
    high_iso_noise_reduction: usize,
    high_iso_noise_reductions: BTreeMap<&'static str, usize>,
    long_exposure_noise_reduction: usize,
    long_exposure_noise_reduction_on: usize,
    multi_frame_noise_reduction: usize,
    multi_frame_noise_reduction_on: usize,
    /// Files with a vignetting correction and with a distortion
    /// correction, each by the maker's word for the setting and the
    /// value's name, such as ("Vignette control", "Normal"); with a
    /// chromatic aberration compensation, by its name.
    vignetting_correction: usize,
    vignetting_corrections: BTreeMap<(&'static str, &'static str), usize>,
    distortion_correction: usize,
    distortion_corrections: BTreeMap<(&'static str, &'static str), usize>,
    chromatic_aberration_compensation: usize,
    chromatic_aberration_compensations: BTreeMap<&'static str, usize>,
    /// Files with a scene, by the maker's word for the setting and the
    /// scene's name: Nikon's text as the camera writes it, a camera's own
    /// word and never anything a person typed, or the name of Sony's.
    scene: usize,
    scenes: BTreeMap<(&'static str, String), usize>,
}

impl SettingsTally {
    /// Counts the version of the Picture Control record that `file`'s
    /// MakerNote holds, when the file gives a Picture Control: the first
    /// four bytes of 0x0023, else of 0x00BD, as the raw view reads them.
    /// The getters do not give the version.
    fn record_versions<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        /// Nikon's PictureControlData, and the Coolpix bodies' copy.
        const PICTURE_CONTROL: [u16; 2] = [0x0023, 0x00BD];
        let settings = file.metadata().camera_settings();
        if !matches!(
            settings.picture_style(),
            Some(PictureStyle::PictureControl(_))
        ) {
            return;
        }
        let entries = file.entries();
        let version = PICTURE_CONTROL
            .iter()
            .find_map(|&tag| entries.entry(Directory::MakerNote, tag))
            .and_then(|entry| file.read_value(&entry).ok())
            .and_then(|value| {
                let bytes = value.bytes()?;
                Some(String::from_utf8_lossy(bytes.get(..4)?).into_owned())
            })
            .unwrap_or_else(|| "unread".into());
        *self.picture_control_versions.entry(version).or_default() += 1;
    }

    /// Counts whether `file`'s image area and raw size came from raw-files'
    /// table of bodies rather than from a tag the file records. The getters
    /// cannot tell, so the raw view does: an image area given where Nikon's
    /// MakerNote holds no CropHiSpeed (0x001B), or one whose first value is
    /// 0, "off", came from the table; so did a raw size given where the
    /// MakerNote holds no ImageSizeRAW (0x003E). A Sony file never gives
    /// either from the table, and gives neither value at all.
    fn record_table<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        /// Nikon's CropHiSpeed.
        const CROP_HI_SPEED: u16 = 0x001B;
        /// Nikon's ImageSizeRAW.
        const IMAGE_SIZE_RAW: u16 = 0x003E;
        let settings = file.metadata().camera_settings();
        let entries = file.entries();
        if settings.image_area().is_some() {
            let off = match entries.entry(Directory::MakerNote, CROP_HI_SPEED) {
                None => true,
                Some(entry) => matches!(
                    file.read_value(&entry),
                    Ok(Value::Short(values)) if values.first() == Some(&0)
                ),
            };
            self.image_area_from_table += usize::from(off);
        }
        if settings.raw_image_size().is_some()
            && entries
                .entry(Directory::MakerNote, IMAGE_SIZE_RAW)
                .is_none()
        {
            self.raw_image_size_from_table += 1;
        }
    }

    /// Counts the camera settings `metadata` has.
    fn record(&mut self, metadata: &Metadata) {
        /// Counts one more file with the setting, in `total`, and one more
        /// with its kind `name`, in `by_kind`.
        fn count(
            total: &mut usize,
            by_kind: &mut BTreeMap<&'static str, usize>,
            name: &'static str,
        ) {
            *total += 1;
            *by_kind.entry(name).or_default() += 1;
        }
        let settings = metadata.camera_settings();
        if let Some(program) = settings.exposure_program() {
            count(
                &mut self.exposure_program,
                &mut self.exposure_programs,
                program.name(),
            );
        }
        if let Some(mode) = settings.metering_mode() {
            count(
                &mut self.metering_mode,
                &mut self.metering_modes,
                mode.name(),
            );
        }
        if let Some(flash) = settings.flash() {
            self.flash += 1;
            self.flash_fired += usize::from(flash.has_fired());
            match flash.mode() {
                Some(mode) => *self.flash_modes.entry(mode.name()).or_default() += 1,
                None => self.flash_without_mode += 1,
            }
            self.flash_red_eye_reduction += usize::from(flash.red_eye_reduction());
            if let Some(detected) = flash.return_light() {
                self.flash_return_light += 1;
                self.flash_return_light_detected += usize::from(detected);
            }
            if let Some(source) = flash.source() {
                count(
                    &mut self.flash_source,
                    &mut self.flash_sources,
                    source.name(),
                );
            }
            if let Some(control) = flash.control() {
                count(
                    &mut self.flash_control,
                    &mut self.flash_controls,
                    control.name(),
                );
            }
            if let Some(sync) = flash.sync() {
                count(&mut self.flash_sync, &mut self.flash_syncs, sync.name());
            }
            if let Some(compensation) = flash.compensation() {
                self.flash_compensation += 1;
                self.flash_compensation_not_zero += usize::from(compensation.numerator != 0);
            }
        }
        let white_balance = settings.white_balance();
        if let Some(mode) = white_balance.mode() {
            count(
                &mut self.white_balance_mode,
                &mut self.white_balance_modes,
                mode.name(),
            );
        }
        if let Some(temperature) = white_balance.color_temperature() {
            self.color_temperature += 1;
            self.color_temperature_range = Some(match self.color_temperature_range {
                Some((lowest, highest)) => (lowest.min(temperature), highest.max(temperature)),
                None => (temperature, temperature),
            });
        }
        if let Some(fine_tune) = white_balance.fine_tune() {
            let (amber_blue, green_magenta) = (fine_tune.amber_blue(), fine_tune.green_magenta());
            self.fine_tune += 1;
            *self
                .fine_tunes
                .entry((
                    (amber_blue.numerator, amber_blue.denominator),
                    (green_magenta.numerator, green_magenta.denominator),
                ))
                .or_default() += 1;
        }
        if let Some(shutter) = settings.shutter() {
            count(&mut self.shutter, &mut self.shutters, shutter.name());
        }
        if let Some(on) = settings.electronic_front_curtain_setting() {
            self.electronic_front_curtain += 1;
            self.electronic_front_curtain_on += usize::from(on);
        }
        if let Some(area) = settings.image_area() {
            count(&mut self.image_area, &mut self.image_areas, area.name());
        }
        if let Some(setting) = settings.aps_c_capture_setting() {
            let width = metadata.raw_size().map(|size| size.width);
            *self.aps_c_capture.entry((setting, width)).or_default() += 1;
            self.aps_c_capture_bodies.insert(body(metadata.camera()));
        }
        if let Some(size) = settings.raw_image_size() {
            count(
                &mut self.raw_image_size,
                &mut self.raw_image_sizes,
                size.name(),
            );
        }
        if let Some(color_space) = settings.color_space() {
            count(
                &mut self.color_space,
                &mut self.color_spaces,
                color_space.name(),
            );
        }
        if let Some(mode) = settings.focus_area_mode() {
            count(
                &mut self.focus_area_mode,
                &mut self.focus_area_modes,
                mode.name(),
            );
        }
        if let Some(mode) = settings.focus_mode() {
            count(&mut self.focus_mode, &mut self.focus_modes, mode.name());
        }
        if let Some(fine_tune) = settings.af_fine_tune() {
            self.af_fine_tune += 1;
            self.af_fine_tune_on += usize::from(fine_tune.is_on());
            self.af_fine_tune_tele += usize::from(fine_tune.tele_value().is_some());
        }
        if let Some(stabilization) = settings.stabilization() {
            self.stabilization += 1;
            self.stabilization_on += usize::from(stabilization.is_on());
            if let Some(mode) = stabilization.mode() {
                *self.stabilization_modes.entry(mode.name()).or_default() += 1;
            }
        }
        if let Some(on) = settings.auto_iso() {
            self.auto_iso += 1;
            self.auto_iso_on += usize::from(on);
            if metadata.camera().make() == Some(Make::Sony) {
                self.sony_auto_iso += 1;
                self.sony_auto_iso_on += usize::from(on);
                self.sony_auto_iso_bodies.insert(body(metadata.camera()));
            }
        }
        if let Some(fine_tune) = settings.exposure_fine_tune() {
            self.exposure_fine_tune += 1;
            self.exposure_fine_tune_not_zero += usize::from(fine_tune.numerator != 0);
        }
        if let Some(mode) = settings.release_mode() {
            count(&mut self.release_mode, &mut self.release_modes, mode.name());
        }
        if let Some(bracketing) = settings.bracketing() {
            count(
                &mut self.bracketing,
                &mut self.bracketings,
                bracketing.name(),
            );
        }
        if let Some(on) = settings.daylight_saving_time() {
            self.daylight_saving_time += 1;
            self.daylight_saving_time_on += usize::from(on);
        }
        if let Some(slot) = white_balance.preset_slot() {
            self.preset_slot += 1;
            *self.preset_slots.entry(slot).or_default() += 1;
        }
        if let Some(lamp) = white_balance.fluorescent_lamp() {
            count(
                &mut self.fluorescent_lamp,
                &mut self.fluorescent_lamps,
                lamp.name(),
            );
        }
        if let Some(bits) = settings.raw_bit_depth() {
            self.raw_bit_depth += 1;
            *self.raw_bit_depths.entry(bits).or_default() += 1;
        }
        if let Some(compression) = settings.raw_compression() {
            count(
                &mut self.raw_compression,
                &mut self.raw_compressions,
                compression.name(),
            );
        }
        if let Some(quality) = settings.jpeg_quality() {
            count(
                &mut self.jpeg_quality,
                &mut self.jpeg_qualities,
                quality.name(),
            );
        }
        if let Some(compression) = settings.jpeg_compression() {
            count(
                &mut self.jpeg_compression,
                &mut self.jpeg_compressions,
                compression.name(),
            );
        }
        if let Some(contrast) = settings.contrast() {
            count(&mut self.contrast, &mut self.contrasts, contrast.name());
        }
        if let Some(saturation) = settings.saturation() {
            count(
                &mut self.saturation,
                &mut self.saturations,
                saturation.name(),
            );
        }
        if let Some(sharpness) = settings.sharpness() {
            count(&mut self.sharpness, &mut self.sharpnesses, sharpness.name());
        }
        if let Some(scene) = settings.scene_capture_type() {
            count(
                &mut self.scene_capture_type,
                &mut self.scene_capture_types,
                scene.name(),
            );
        }
        if let Some(custom) = settings.custom_rendered() {
            self.custom_rendered += 1;
            self.custom_rendered_on += usize::from(custom);
        }
        if let Some(gain) = settings.gain_control() {
            count(&mut self.gain_control, &mut self.gain_controls, gain.name());
        }
        if let Some(style) = settings.picture_style() {
            count(
                &mut self.picture_style,
                &mut self.picture_styles,
                style.setting_name(),
            );
            let values = match style {
                PictureStyle::PictureControl(control) => {
                    if control.name().is_some() && control.name() == control.base() {
                        self.picture_control_named_as_base += 1;
                    } else {
                        self.picture_control_named_otherwise += 1;
                    }
                    [
                        control.quick_adjust(),
                        control.quick_sharp(),
                        control.sharpening(),
                        control.mid_range_sharpening(),
                        control.clarity(),
                        control.contrast(),
                        control.brightness(),
                        control.saturation(),
                        control.hue(),
                        control.toning_saturation(),
                    ]
                    .iter()
                    .flatten()
                    .count()
                }
                PictureStyle::CreativeStyle(style) => {
                    [style.contrast(), style.saturation(), style.sharpness()]
                        .iter()
                        .flatten()
                        .count()
                }
                PictureStyle::CreativeLook(look) => {
                    [look.contrast(), look.saturation(), look.sharpness()]
                        .iter()
                        .flatten()
                        .count()
                }
                _ => 0,
            };
            *self
                .picture_style_values
                .entry((style.setting_name(), values))
                .or_default() += 1;
        }
        if let Some(optimization) = settings.dynamic_range_optimization() {
            self.dynamic_range_optimization += 1;
            *self
                .dynamic_range_optimizations
                .entry((optimization.setting_name(), optimization.name()))
                .or_default() += 1;
        }
        if let Some(setting) = settings.high_dynamic_range() {
            self.high_dynamic_range += 1;
            *self
                .high_dynamic_ranges
                .entry((setting.setting_name(), setting.is_on()))
                .or_default() += 1;
            let ev = |ev: raw_files::Rational| format!("{ev} EV");
            let parts = match setting {
                HighDynamicRange::Hdr(hdr) => [
                    hdr.strength()
                        .map(|strength| format!("strength {strength}")),
                    hdr.exposure_differential()
                        .map(|differential| match differential {
                            HdrExposureDifferential::Ev(value) => {
                                format!("exposure differential {}", ev(value))
                            }
                            _ => "exposure differential auto".to_string(),
                        }),
                    hdr.smoothing()
                        .map(|smoothing| format!("smoothing {smoothing}")),
                ],
                HighDynamicRange::AutoHdr(auto_hdr) => [
                    auto_hdr
                        .exposure_difference()
                        .map(|difference| match difference {
                            AutoHdrExposureDifference::Ev(value) => {
                                format!("exposure difference {}", ev(value))
                            }
                            _ => "exposure difference auto".to_string(),
                        }),
                    None,
                    None,
                ],
                _ => [None, None, None],
            };
            for part in parts.into_iter().flatten() {
                *self.high_dynamic_range_parts.entry(part).or_default() += 1;
            }
        }
        if let Some(step) = settings.high_iso_noise_reduction() {
            count(
                &mut self.high_iso_noise_reduction,
                &mut self.high_iso_noise_reductions,
                step.name(),
            );
        }
        if let Some(on) = settings.long_exposure_noise_reduction() {
            self.long_exposure_noise_reduction += 1;
            self.long_exposure_noise_reduction_on += usize::from(on);
        }
        if let Some(on) = settings.multi_frame_noise_reduction() {
            self.multi_frame_noise_reduction += 1;
            self.multi_frame_noise_reduction_on += usize::from(on);
        }
        if let Some(correction) = settings.vignetting_correction() {
            self.vignetting_correction += 1;
            *self
                .vignetting_corrections
                .entry((correction.setting_name(), correction.name()))
                .or_default() += 1;
        }
        if let Some(correction) = settings.distortion_correction() {
            self.distortion_correction += 1;
            *self
                .distortion_corrections
                .entry((correction.setting_name(), correction.name()))
                .or_default() += 1;
        }
        if let Some(compensation) = settings.chromatic_aberration_compensation() {
            count(
                &mut self.chromatic_aberration_compensation,
                &mut self.chromatic_aberration_compensations,
                compensation.name(),
            );
        }
        if let Some(scene) = settings.scene() {
            self.scene += 1;
            *self
                .scenes
                .entry((scene.setting_name(), scene.name().to_string()))
                .or_default() += 1;
        }
    }
}

/// What the entries of a section's files hold, counted: for each
/// directory, by the name the library gives it, such as "Exif", how many
/// files have it and how many entries it lists and leaves out over them;
/// how many entries have each field type; and how many values could not be
/// read under the default cap. No tag, no value, no file.
#[derive(Default)]
struct EntriesTally {
    /// Per directory: the files with it, its entries listed and its
    /// entries left out, over those files.
    directories: BTreeMap<String, (usize, usize, u64)>,
    types: BTreeMap<String, usize>,
    /// The directories left out, by the directory that holds the link,
    /// its tag ("next" for a next-directory pointer) and the cause.
    skipped_directories: BTreeMap<String, usize>,
    unreadable_values: usize,
}

impl EntriesTally {
    /// Counts the entries of `file` and reads every value.
    fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        let entries = file.entries();
        for &directory in entries.directories() {
            let counts = self.directories.entry(directory.to_string()).or_default();
            counts.0 += 1;
            counts.1 += entries.in_directory(directory).len();
            counts.2 += u64::from(entries.skipped_entries(directory));
        }
        for skipped in entries.skipped_directories() {
            let tag = skipped
                .tag()
                .map_or_else(|| "next".to_owned(), |tag| format!("{tag:#06X}"));
            let key = format!("{} {tag} {}", skipped.parent(), skipped.kind());
            *self.skipped_directories.entry(key).or_default() += 1;
        }
        for entry in entries {
            *self
                .types
                .entry(entry.field_type().to_string())
                .or_default() += 1;
            if file.read_value(entry).is_err() {
                self.unreadable_values += 1;
            }
        }
    }

    fn print(&self, out: &mut impl Write) -> fmt::Result {
        for (directory, (files, listed, skipped)) in &self.directories {
            writeln!(
                out,
                "directory {directory}: in {files} files, {listed} entries listed, {skipped} left out"
            )?;
        }
        writeln!(out, "entries by field type: {:?}", self.types)?;
        writeln!(out, "directories left out: {:?}", self.skipped_directories)?;
        writeln!(
            out,
            "values that could not be read: {}",
            self.unreadable_values
        )?;
        Ok(())
    }
}

/// The XMP packets the files embed, in counts: the files whose packet
/// raw-files gives, and those that hold one it does not give, by why; of
/// the packets given, their ratings by variant and their IPTC Core values
/// by name. No property's value is kept, nor a number of stars.
#[derive(Default)]
struct XmpTally {
    /// Files whose packet the metadata gives.
    given: usize,
    /// Packets given, by their rating's variant: `rejected`, `unrated`,
    /// `stars`, or `none` where the packet gives no rating.
    ratings: BTreeMap<&'static str, usize>,
    /// Packets given that give each IPTC Core value, by its name, as
    /// `IptcCore`'s getter names it.
    iptc_core: BTreeMap<&'static str, usize>,
    /// Files that hold a packet the metadata does not give, by the message
    /// of the error reading or parsing it gives, its offset left out.
    not_given: BTreeMap<String, usize>,
    /// Raw files whose IFD0 0x02BC is of a type other than BYTE or
    /// UNDEFINED, which gives no packet.
    other_type: usize,
}

impl XmpTally {
    /// Counts the packet of `file`. For a JPEG file, `whole` is the file's
    /// bytes, where the test finds the first XMP segment on its own; a raw
    /// file's packet is its IFD0 0x02BC entry, a value of four bytes or
    /// fewer counted apart, since the reader does not parse it.
    fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>, whole: Option<&[u8]>) {
        if let Some(xmp) = file.metadata().xmp() {
            self.given += 1;
            self.record_typed(xmp);
            return;
        }
        let parsed = match whole {
            Some(bytes) => match first_xmp_packet(bytes) {
                Some(packet) => Xmp::from_bytes(packet).map(drop),
                None => return,
            },
            None => {
                let Some(entry) = file.entries().entry(Directory::Ifd(0), 0x02BC) else {
                    return;
                };
                if !matches!(entry.field_type(), FieldType::Byte | FieldType::Undefined) {
                    self.other_type += 1;
                    return;
                }
                if entry.byte_range().is_none() {
                    // Four bytes or fewer, which the reader does not parse.
                    *self
                        .not_given
                        .entry("a value held in the entry itself".to_owned())
                        .or_default() += 1;
                    return;
                }
                file.read_value(&entry)
                    .and_then(|value| Xmp::from_bytes(value.bytes().unwrap_or_default()))
                    .map(drop)
            }
        };
        let message = match parsed {
            // Not expected: the test parses under the limits the file was
            // opened with.
            Ok(()) => "parses here, yet was not given".to_owned(),
            Err(error) => without_offset(&error),
        };
        *self.not_given.entry(message).or_default() += 1;
    }

    /// Counts the rating's variant and the IPTC Core values of a packet
    /// given.
    fn record_typed(&mut self, xmp: &Xmp) {
        let rating = match xmp.rating() {
            Some(Rating::Rejected) => "rejected",
            Some(Rating::Unrated) => "unrated",
            Some(Rating::Stars(_)) => "stars",
            None => "none",
        };
        *self.ratings.entry(rating).or_default() += 1;
        for name in iptc_core_given(xmp.iptc_core()) {
            *self.iptc_core.entry(name).or_default() += 1;
        }
    }

    fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(out, "XMP packets given: {}", self.given)?;
        writeln!(out, "XMP ratings by variant: {:?}", self.ratings)?;
        writeln!(
            out,
            "XMP IPTC Core values given, by name: {:?}",
            self.iptc_core
        )?;
        writeln!(out, "XMP packets not given, by why: {:?}", self.not_given)?;
        writeln!(
            out,
            "IFD0 0x02BC of a type other than BYTE or UNDEFINED: {}",
            self.other_type
        )?;
        Ok(())
    }
}

/// The message of `error`, without the offset its text ends with.
fn without_offset(error: &raw_files::Error) -> String {
    let text = error.to_string();
    match error.offset() {
        Some(offset) => text
            .strip_suffix(&format!(" at byte {offset}"))
            .unwrap_or(&text)
            .to_owned(),
        None => text,
    }
}

/// The packet of the first APP1 segment of the JPEG file `bytes` whose
/// payload starts with the XMP namespace and a zero byte, found by a walk
/// of the test's own over the segments before the scan; `None` when there
/// is none.
fn first_xmp_packet(bytes: &[u8]) -> Option<&[u8]> {
    const XMP_ID: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
    first_segment(bytes, |code, payload| {
        code == 0xE1 && payload.starts_with(XMP_ID)
    })
    .map(|payload| &payload[XMP_ID.len()..])
}

/// The payload of the first segment of the JPEG file `bytes` before the
/// scan for which `wanted` holds, given the segment's marker code and its
/// payload; `None` when there is none.
fn first_segment(bytes: &[u8], wanted: impl Fn(u8, &[u8]) -> bool) -> Option<&[u8]> {
    let mut pos = 2;
    loop {
        if *bytes.get(pos)? != 0xFF {
            return None;
        }
        match *bytes.get(pos + 1)? {
            0xFF => pos += 1,
            0x01 | 0xD0..=0xD8 => pos += 2,
            0x00 | 0xD9 | 0xDA => return None,
            code => {
                let len = usize::from(u16::from_be_bytes([
                    *bytes.get(pos + 2)?,
                    *bytes.get(pos + 3)?,
                ]));
                let next = pos + 2 + len;
                if len < 2 || next > bytes.len() {
                    return None;
                }
                let payload = &bytes[pos + 4..next];
                if wanted(code, payload) {
                    return Some(payload);
                }
                pos = next;
            }
        }
    }
}

/// The IIM blocks the files embed, in counts: the files whose block
/// raw-files gives, and those that hold one where raw-files looks and give
/// none; of the blocks given, whether 1:90 declares UTF-8, how many hold
/// each dataset, by record and number, the largest number of datasets one
/// block holds, the IPTC Core values they give by name, and the blocks
/// whose date and time created give no date. No dataset's bytes are kept.
#[derive(Default)]
struct IimTally {
    /// Files whose block the metadata gives.
    given: usize,
    /// Blocks given whose 1:90 declares UTF-8.
    utf8: usize,
    /// Blocks given that hold each dataset, by `record:number`, a dataset
    /// repeated in one block counted once.
    datasets: BTreeMap<(u8, u8), usize>,
    /// The most datasets one block given holds.
    most_datasets: usize,
    /// Blocks given that give each IPTC Core value, by its name.
    iptc_core: BTreeMap<&'static str, usize>,
    /// Blocks given that hold 2:55 and 2:60 and give no date created: a
    /// form IIM does not define, or a date that does not exist.
    dates_not_read: usize,
    /// Raw files with IFD0's 0x83BB or 0x8649, and JPEG files with an APP13
    /// segment of Photoshop's, whose metadata gives no block: a list
    /// without resource 1028 among them.
    not_given: usize,
}

impl IimTally {
    /// Counts the block of `file`. For a JPEG file, `whole` is the file's
    /// bytes, where the test looks for a Photoshop segment on its own; a raw
    /// file's places are its IFD0 entries.
    fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>, whole: Option<&[u8]>) {
        if let Some(iim) = file.metadata().iim() {
            self.given += 1;
            self.record_block(iim);
            return;
        }
        let holds_one = match whole {
            Some(bytes) => has_photoshop_segment(bytes),
            None => [0x83BB, 0x8649]
                .into_iter()
                .any(|tag| file.entries().entry(Directory::Ifd(0), tag).is_some()),
        };
        if holds_one {
            self.not_given += 1;
        }
    }

    /// Counts what a block given holds.
    fn record_block(&mut self, iim: &Iim) {
        if iim.is_utf8() {
            self.utf8 += 1;
        }
        let held: BTreeSet<(u8, u8)> = iim.iter().map(|d| (d.record(), d.number())).collect();
        for key in held {
            *self.datasets.entry(key).or_default() += 1;
        }
        self.most_datasets = self.most_datasets.max(iim.len());
        let iptc = iim.iptc_core();
        for name in iptc_core_given(iptc) {
            *self.iptc_core.entry(name).or_default() += 1;
        }
        if iim.dataset(2, 55).is_some()
            && iim.dataset(2, 60).is_some()
            && iptc.date_created().is_none()
        {
            self.dates_not_read += 1;
        }
    }

    fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(out, "IIM blocks given: {}", self.given)?;
        writeln!(out, "IIM blocks declaring UTF-8: {}", self.utf8)?;
        let datasets: Vec<String> = self
            .datasets
            .iter()
            .map(|((record, number), count)| format!("{record}:{number:02}: {count}"))
            .collect();
        writeln!(
            out,
            "IIM blocks holding each dataset: {{{}}}",
            datasets.join(", ")
        )?;
        writeln!(
            out,
            "IIM datasets in the largest block: {}",
            self.most_datasets
        )?;
        writeln!(
            out,
            "IIM IPTC Core values given, by name: {:?}",
            self.iptc_core
        )?;
        writeln!(
            out,
            "IIM blocks whose date and time give no date: {}",
            self.dates_not_read
        )?;
        writeln!(
            out,
            "files holding a block where raw-files looks, none given: {}",
            self.not_given
        )?;
        Ok(())
    }
}

/// The MakerNote records a maker hides, read by the raw view's second
/// read, in counts: the records deciphered, by tag; those it cannot
/// decipher, by tag and the version their first four bytes give; and any
/// other error, by tag and kind. No record's bytes are kept.
#[derive(Default)]
struct DecipheredTally {
    /// Records the second read gives deciphered, by tag.
    deciphered: BTreeMap<u16, usize>,
    /// Records it cannot decipher, an error of kind `Unsupported`, by tag
    /// and version.
    unsupported: BTreeMap<(u16, String), usize>,
    /// Records whose second read fails otherwise, by tag and error kind.
    failed: BTreeMap<(u16, String), usize>,
}

impl DecipheredTally {
    /// Counts the records of `file`'s MakerNote.
    fn record<R: Read + Seek>(&mut self, file: &CameraFile<R>) {
        for entry in file.entries().in_directory(Directory::MakerNote) {
            match file.read_deciphered_value(entry) {
                Ok(Some(_)) => *self.deciphered.entry(entry.tag()).or_default() += 1,
                Ok(None) => {}
                Err(err) if err.kind() == raw_files::ErrorKind::Unsupported => {
                    let version = file
                        .read_value(entry)
                        .ok()
                        .and_then(|value| {
                            let head = value.bytes()?.get(..4)?.to_vec();
                            String::from_utf8(head).ok()
                        })
                        .unwrap_or_default();
                    *self.unsupported.entry((entry.tag(), version)).or_default() += 1;
                }
                Err(err) => {
                    let key = (entry.tag(), err.kind().to_string());
                    *self.failed.entry(key).or_default() += 1;
                }
            }
        }
    }

    fn print(&self, out: &mut impl Write) -> fmt::Result {
        let deciphered: Vec<String> = self
            .deciphered
            .iter()
            .map(|(tag, count)| format!("{tag:#06X}: {count}"))
            .collect();
        writeln!(
            out,
            "records deciphered, by tag: {{{}}}",
            deciphered.join(", ")
        )?;
        let unsupported: Vec<String> = self
            .unsupported
            .iter()
            .map(|((tag, version), count)| format!("{tag:#06X} {version}: {count}"))
            .collect();
        writeln!(
            out,
            "records not deciphered, by tag and version: {{{}}}",
            unsupported.join(", ")
        )?;
        let failed: Vec<String> = self
            .failed
            .iter()
            .map(|((tag, kind), count)| format!("{tag:#06X} {kind}: {count}"))
            .collect();
        writeln!(
            out,
            "records whose deciphered read failed otherwise: {{{}}}",
            failed.join(", ")
        )?;
        Ok(())
    }
}

/// A camera, as the files record it: its Make, Model and serial number.
type CameraKey = (String, String, String);

/// One file's counts, kept to put a camera's files in capture order:
/// when it was taken, its file name, which breaks ties between files
/// taken in the same second, and its four counts.
struct Release {
    time: i128,
    name: String,
    counts: [Option<u32>; 4],
}

/// The names of the four counts, in the order of [`Release::counts`]:
/// the two shutter counts, the picture's place in its burst
/// ([`CameraState::sequence_number`](raw_files::CameraState::sequence_number))
/// and the shots since power-up.
const COUNTS: [&str; 4] = [
    "shutter count",
    "mechanical shutter count",
    "place in a burst",
    "shots since power-up",
];

/// Whether each count of [`COUNTS`] starts again at 1: the place in a
/// burst with each burst, the shots since power-up each time the camera
/// is switched on. The shutter counts never do.
///
/// So the check shows a body whose field is no counter of bursts or of
/// shots, not a reader that is wrong now and then. A 1 read in place of
/// a later frame's number counts as a restart: real bursts start again
/// within [`SAME_RUN`] often, 167 times on my Z 9's files. A reader that
/// always gives 1 only ties, and one that reads the bytes in the wrong
/// order still rises. The unit tests hold the reader to each value, and
/// the sample rows the place in a burst: 3 rows give a later frame's
/// number, the rest 1 or none. One sample row gives the shots since
/// power-up, the ILCE-7M2's file 968, and it gives 4.
const STARTS_AGAIN: [bool; 4] = [false, false, true, true];

/// How far apart two files of one camera may be, in nanoseconds, for a
/// count that starts again at 1 to be judged when it falls to another
/// number: 1.5 s. The frames of a burst lie closer, and on my ILCE-7M2
/// and Z 9 files every fall between two frames that close is a fall to
/// the number 1. A fall between files further apart is a run whose first
/// frames are not among the files, as in a folder that holds some frames
/// of each burst.
const SAME_RUN: i128 = 1_500_000_000;

/// A count may fall from one file to the next in capture order on at most
/// one step in this many of a camera's, before the test fails. A count
/// read at a wrong place falls on far more: my ILCE-7M2's raw files fall
/// on 2 steps in 3,160, and read at another layout's place on 832.
const STEPS_PER_FALL: usize = 100;

/// The fewest steps a camera's count must take before the test judges
/// its falls. On fewer files, one fall says little: a camera whose clock
/// was reset puts its files out of order, and two cameras of a model that
/// record no serial number count as one.
const MIN_STEPS: usize = 20;

/// How each camera's counts move in capture order, in counts: no count,
/// no time, no file name and no Model is printed.
///
/// A camera is its Make, Model and serial number, as the files record
/// them; without a serial number, it is every file of its Model. Its
/// files are sorted by capture time, then by file name, and each step
/// from one file to the next rises, ties or falls. A count that starts
/// again at 1 ([`STARTS_AGAIN`]) restarts where it steps to 1 from
/// another number, and where it falls to another number between files
/// [`SAME_RUN`] or more apart, the step is a gap, not judged. The steps
/// are summed by the maker the library names, such as "Nikon".
#[derive(Default)]
struct CountTally {
    /// The files with a capture time and any of the counts, by camera.
    cameras: BTreeMap<CameraKey, Vec<Release>>,
    /// The maker the library names for each camera, "other" for none.
    makers: BTreeMap<CameraKey, String>,
    /// Files with a count, each count apart.
    with_count: [usize; 4],
    /// Files with a count but no capture time, which cannot be put in
    /// order.
    without_time: usize,
}

/// How a count moves along one camera's files, or the sum over several.
/// Only a count that starts again at 1 restarts or has gaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Steps {
    rises: usize,
    ties: usize,
    falls: usize,
    restarts: usize,
    gaps: usize,
}

impl Steps {
    fn add(&mut self, other: Steps) {
        self.rises += other.rises;
        self.ties += other.ties;
        self.falls += other.falls;
        self.restarts += other.restarts;
        self.gaps += other.gaps;
    }

    /// The steps judged: every step but the gaps.
    fn total(self) -> usize {
        self.rises + self.ties + self.falls + self.restarts
    }

    /// Whether the count takes at least [`MIN_STEPS`] steps, and falls on
    /// more of them than [`STEPS_PER_FALL`] allows.
    fn falls_too_often(self) -> bool {
        self.total() >= MIN_STEPS && self.falls * STEPS_PER_FALL > self.total()
    }
}

impl CountTally {
    /// Keeps the counts of the file `name`, whose metadata is `metadata`.
    fn record(&mut self, metadata: &Metadata, name: &str) {
        let state = metadata.camera_state();
        let counts = [
            state.shutter_count(),
            state.mechanical_shutter_count(),
            state.sequence_number(),
            state.shots_since_power_up(),
        ];
        if counts == [None; 4] {
            return;
        }
        for (with, count) in self.with_count.iter_mut().zip(counts) {
            *with += usize::from(count.is_some());
        }
        let Some(time) = metadata.capture_time() else {
            self.without_time += 1;
            return;
        };
        let camera = metadata.camera();
        let key = (
            camera.recorded_make().unwrap_or_default().to_owned(),
            camera.recorded_model().unwrap_or_default().to_owned(),
            camera.serial_number().unwrap_or_default().to_owned(),
        );
        let maker = camera.make().map_or("other", |make| make.name());
        self.makers.insert(key.clone(), maker.to_owned());
        self.cameras.entry(key).or_default().push(Release {
            time: time.to_local_nanoseconds(),
            name: name.to_owned(),
            counts,
        });
    }

    /// How count `which` of [`COUNTS`] moves along each camera's files in
    /// capture order, by camera, for each camera whose files hold it.
    fn steps(&self, which: usize) -> BTreeMap<&CameraKey, Steps> {
        let mut by_camera = BTreeMap::new();
        for (camera, releases) in &self.cameras {
            let mut order: Vec<&Release> = releases.iter().collect();
            order.sort_by(|a, b| (a.time, &a.name).cmp(&(b.time, &b.name)));
            let counts: Vec<(i128, u32)> = order
                .iter()
                .filter_map(|r| Some((r.time, r.counts[which]?)))
                .collect();
            if counts.is_empty() {
                continue;
            }
            let mut steps = Steps::default();
            for pair in counts.windows(2) {
                let ((before, from), (after, to)) = (pair[0], pair[1]);
                match to.cmp(&from) {
                    std::cmp::Ordering::Greater => steps.rises += 1,
                    std::cmp::Ordering::Equal => steps.ties += 1,
                    std::cmp::Ordering::Less if STARTS_AGAIN[which] && to == 1 => {
                        steps.restarts += 1;
                    }
                    std::cmp::Ordering::Less
                        if STARTS_AGAIN[which] && after - before >= SAME_RUN =>
                    {
                        steps.gaps += 1;
                    }
                    std::cmp::Ordering::Less => steps.falls += 1,
                }
            }
            by_camera.insert(camera, steps);
        }
        by_camera
    }

    /// How many cameras' count `which` falls too often
    /// ([`Steps::falls_too_often`]).
    fn falling(&self, which: usize) -> usize {
        self.steps(which)
            .into_values()
            .filter(|steps| steps.falls_too_often())
            .count()
    }

    fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(
            out,
            "files with a shutter count: {}, a mechanical shutter count: {}, a place in a burst: {}, shots since power-up: {}, any but no capture time: {}",
            self.with_count[0],
            self.with_count[1],
            self.with_count[2],
            self.with_count[3],
            self.without_time
        )?;
        for (which, name) in COUNTS.iter().enumerate() {
            let mut by_maker: BTreeMap<&str, (usize, usize, Steps)> = BTreeMap::new();
            for (camera, steps) in self.steps(which) {
                let (cameras, judged, sum) = by_maker.entry(&self.makers[camera]).or_default();
                *cameras += 1;
                *judged += usize::from(steps.total() >= MIN_STEPS);
                sum.add(steps);
            }
            let rows: Vec<String> = by_maker
                .iter()
                .filter(|(_, (_, _, steps))| *steps != Steps::default())
                .map(|(maker, (cameras, judged, s))| {
                    let restarts = if STARTS_AGAIN[which] {
                        format!(", {} restarts at 1, {} gaps", s.restarts, s.gaps)
                    } else {
                        String::new()
                    };
                    format!(
                        "{maker}: {cameras} cameras, {judged} of at least {MIN_STEPS} steps, {} rises, {} ties, {} falls{restarts}",
                        s.rises, s.ties, s.falls
                    )
                })
                .collect();
            writeln!(
                out,
                "{name} in capture order, by maker: {{{}}}",
                rows.join("; ")
            )?;
        }
        Ok(())
    }
}

/// How many files give a value, with the lowest and the highest of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Spread {
    files: usize,
    /// The lowest and the highest value, `None` until a file gives one.
    range: Option<(i64, i64)>,
}

impl Spread {
    fn record(&mut self, value: Option<i64>) {
        let Some(value) = value else {
            return;
        };
        self.files += 1;
        let (lowest, highest) = self.range.unwrap_or((value, value));
        self.range = Some((lowest.min(value), highest.max(value)));
    }
}

impl std::fmt::Display for Spread {
    /// The count, then the range where there is one: `12, from 14 to 42`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.files)?;
        match self.range {
            Some((lowest, highest)) => write!(f, ", from {lowest} to {highest}"),
            None => Ok(()),
        }
    }
}

/// The fewest turned files with a roll before the test judges how many
/// of them disagree with their orientation. On fewer, one file says
/// little: a camera pointed straight up or down records a roll of its
/// own.
const MIN_TURNED: usize = 20;

/// A roll may disagree with its file's orientation on at most one turned
/// file in this many, before the test fails. A roll read at a wrong place
/// disagrees on every turned file.
const TURNED_PER_DISAGREEMENT: usize = 100;

/// What the files say of the camera's state beside its shutter counts,
/// in counts: the temperatures and the battery level, each with its
/// lowest and highest value, and the camera's angles. No angle is
/// printed.
#[derive(Default)]
struct StateTally {
    /// Files with an ambient temperature, in degrees Celsius.
    ambient_temperature: Spread,
    /// Files with a camera temperature, in degrees Celsius.
    camera_temperature: Spread,
    /// Files with a battery level.
    battery_level: Spread,
    /// Files with a roll, of which `pitch` have a pitch and `yaw` a yaw.
    roll: usize,
    pitch: usize,
    yaw: usize,
    /// Files with a pitch or a yaw and no roll, which the reader never
    /// gives.
    without_roll: usize,
    /// Files with a roll whose orientation is a quarter turn with no
    /// mirror, by body: its recorded Make and Model, never printed.
    turned: BTreeMap<(String, String), Turned>,
}

/// A body's files turned by their orientation that give a roll, of which
/// `agreeing` hold a roll that says the same turn ([`roll_agrees`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Turned {
    files: usize,
    agreeing: usize,
}

impl StateTally {
    fn record(&mut self, metadata: &Metadata) {
        let state = metadata.camera_state();
        self.ambient_temperature
            .record(state.ambient_temperature().map(i64::from));
        self.camera_temperature
            .record(state.camera_temperature().map(i64::from));
        self.battery_level
            .record(state.battery_level().map(i64::from));
        let Some(roll) = state.roll() else {
            self.without_roll += usize::from(state.pitch().is_some() || state.yaw().is_some());
            return;
        };
        self.roll += 1;
        self.pitch += usize::from(state.pitch().is_some());
        self.yaw += usize::from(state.yaw().is_some());
        if let Some(agrees) = roll_agrees(metadata.orientation(), roll) {
            let camera = metadata.camera();
            let body = (
                camera.recorded_make().unwrap_or_default().to_owned(),
                camera.recorded_model().unwrap_or_default().to_owned(),
            );
            let turned = self.turned.entry(body).or_default();
            turned.files += 1;
            turned.agreeing += usize::from(agrees);
        }
    }

    /// The turned files with a roll over every body.
    fn turned_total(&self) -> Turned {
        self.turned
            .values()
            .fold(Turned::default(), |sum, body| Turned {
                files: sum.files + body.files,
                agreeing: sum.agreeing + body.agreeing,
            })
    }

    /// Whether a body has at least [`MIN_TURNED`] turned files with a
    /// roll, and more of them disagree with their orientation than
    /// [`TURNED_PER_DISAGREEMENT`] allows.
    fn roll_disagrees_too_often(&self) -> bool {
        self.turned.values().any(|body| {
            let disagreeing = body.files - body.agreeing;
            body.files >= MIN_TURNED && disagreeing * TURNED_PER_DISAGREEMENT > body.files
        })
    }

    fn print(&self, out: &mut impl Write) -> fmt::Result {
        writeln!(
            out,
            "files with an ambient temperature: {}; a camera temperature: {}; a battery level: {}",
            self.ambient_temperature, self.camera_temperature, self.battery_level
        )?;
        let turned = self.turned_total();
        writeln!(
            out,
            "files with a roll: {}, of which with a pitch: {}, a yaw: {}; turned files with a roll: {}, of which the roll agrees with the orientation: {}",
            self.roll, self.pitch, self.yaw, turned.files, turned.agreeing
        )?;
        Ok(())
    }
}

/// Whether the JPEG file `bytes` holds an APP13 segment whose payload
/// starts with `Photoshop 3.0` and a zero byte, found by the test's own
/// walk over the segments before the scan.
fn has_photoshop_segment(bytes: &[u8]) -> bool {
    first_segment(bytes, |code, payload| {
        code == 0xED && payload.starts_with(b"Photoshop 3.0\0")
    })
    .is_some()
}

/// What the files say about where the camera focused, in counts: the
/// focus point, the list of the points the camera used and the layout of
/// the body's points. No center, no area size and no point number is
/// printed: the area sizes are kept only to count how many different ones
/// there are.
#[derive(Default)]
struct FocusTally {
    with_point: usize,
    without_point: usize,
    /// Focus points by where they came from, by the name the library gives
    /// the origin, such as "Placed from a table".
    origins: BTreeMap<&'static str, usize>,
    /// Files with a list of the points the camera used, of which
    /// `with_primary` mark a primary; `list_sizes` counts the files with
    /// each number of points in their list.
    with_list: usize,
    with_primary: usize,
    list_sizes: BTreeMap<usize, usize>,
    /// Points over every list, of which `numbered_points` have a number.
    list_points: usize,
    numbered_points: usize,
    /// Lists placed from a table that hold one point: a shot whose mask
    /// names no point beside the primary, or a single-point shot. The
    /// library gives both the same list, so they are counted together.
    single_placed: usize,
    /// Files with a layout of the body's points; `layout_sizes` counts the
    /// files whose layout has each number of points.
    with_layout: usize,
    layout_sizes: BTreeMap<usize, usize>,
    /// Files with a layout and no focus point: a body with a table whose
    /// file names no point the library places, which a manual-focus shot,
    /// a point number of 0, a crop the table does not confirm, a
    /// crop-mode JPEG smaller than the crop's window, a JPEG cut to
    /// another shape than the frame's, which the JPEG shape rule refuses,
    /// and a file whose MakerNote is missing or cannot be read all give
    /// alike, so they are counted together.
    layout_without_point: usize,
    /// Files whose list and focus point disagree: a list without a
    /// primary, or a focus point that is not the list's primary, in its
    /// frame and with its origin. The focus point is the list's primary,
    /// so this must stay zero.
    list_not_focus: usize,
    /// Files whose recorded position is not a list of one point without
    /// a number, as the library gives every recorded position: this must
    /// stay zero.
    recorded_not_one_point: usize,
    /// Files whose points are placed from a table and have no layout: the
    /// list and the layout come from the same table, so this must stay
    /// zero.
    placed_without_layout: usize,
    /// Files whose layout is not for the Model they name: the library
    /// finds the table by the Model, so this must stay zero.
    layout_not_for_model: usize,
    /// Files whose points placed from a table are not the layout's, as
    /// [`placed_from`] checks them: this must stay zero.
    placed_not_from_layout: usize,
    /// Files with a layout placed on the picture; `placed_layout_sizes`
    /// counts the files whose placed layout holds each number of points,
    /// and `placed_layout_frames` those whose placed layout has each
    /// frame.
    with_placed_layout: usize,
    placed_layout_sizes: BTreeMap<usize, usize>,
    placed_layout_frames: BTreeMap<(u32, u32), usize>,
    /// Files with a layout and no placed layout: a crop the table does
    /// not confirm, a crop-mode JPEG smaller than the crop's window, a
    /// JPEG cut to another shape than the frame's and a file whose
    /// MakerNote is missing or cannot be read all give it alike, so they
    /// are counted together.
    layout_without_placed: usize,
    /// Files with a placed layout and no layout: both come from the same
    /// table, so this must stay zero.
    placed_layout_without_layout: usize,
    /// Files whose placed layout is not the layout placed in its frame, as
    /// [`placed_layout_from`] checks it: this must stay zero.
    placed_layout_not_from_layout: usize,
    /// Files whose points placed from a table are not on their placed
    /// layout, as [`list_on_placed_layout`] checks them: this must stay
    /// zero.
    list_not_on_placed_layout: usize,
    /// Files whose placed layout, scaled onto their largest preview, has
    /// a point outside it, box included: as for `scaled_outside_frame`,
    /// this must stay zero.
    placed_layout_scaled_outside_frame: usize,
    /// Files with a point of their list outside the list's frame, area
    /// included, checked by hand as for `outside_frame`: this must stay
    /// zero.
    list_outside_frame: usize,
    /// Files whose list could not be placed on their largest preview, or
    /// has a point outside it once placed, area included: as for
    /// `not_scaled` and `scaled_outside_frame`, this must stay zero.
    list_scaled_outside_frame: usize,
    /// Files whose camera confirmed focus; `missed` and `unknown` count
    /// the ones that record a miss and the ones that do not say.
    confirmed: usize,
    missed: usize,
    unknown: usize,
    /// How many points are measured in each frame size.
    frames: BTreeMap<(u32, u32), usize>,
    /// The different sizes of the focus areas, kept to count them.
    area_sizes: BTreeSet<(u32, u32)>,
    /// Files whose point, checked by hand here rather than trusted to the
    /// library, lies outside its frame, area included: the library builds
    /// no focus that does, so this must stay zero.
    outside_frame: usize,
    /// Files whose frame is not their image size, or that record no image
    /// size. Printed, not asserted: a Sony picture taken at another aspect
    /// ratio than the sensor's, or a medium or small raw, differs by design.
    frame_not_image_size: usize,
    /// Files whose point could not be placed on their largest preview. The
    /// library refuses only a frame with a zero side, and a largest preview
    /// with a zero side would be a finding in itself, so this must stay
    /// zero.
    not_scaled: usize,
    /// Files whose point, once placed on their largest preview, lies
    /// outside the preview, area included, checked by hand as for
    /// `outside_frame`: this must stay zero too.
    scaled_outside_frame: usize,
}

impl FocusTally {
    /// Counts what `metadata` says about the focus.
    fn record(&mut self, metadata: &Metadata) {
        let layout = metadata.focus_layout();
        if let Some(layout) = layout {
            self.with_layout += 1;
            *self.layout_sizes.entry(layout.points().len()).or_default() += 1;
            self.layout_without_point += usize::from(metadata.focus().is_none());
            self.layout_not_for_model +=
                usize::from(metadata.camera().recorded_model() != Some(layout.recorded_model()));
        }
        if let Some(list) = metadata.focus_points() {
            self.record_list(list, layout);
        }
        self.record_placed_layout(metadata);
        self.list_not_focus += usize::from(!list_gives_focus(metadata));
        let Some(focus) = metadata.focus() else {
            self.without_point += 1;
            return;
        };
        self.with_point += 1;
        *self.origins.entry(focus.origin().name()).or_default() += 1;
        match focus.in_focus() {
            Some(true) => self.confirmed += 1,
            Some(false) => self.missed += 1,
            None => self.unknown += 1,
        }
        let frame = focus.frame();
        *self.frames.entry((frame.width, frame.height)).or_default() += 1;
        if let Some(size) = focus.size() {
            self.area_sizes.insert((size.width, size.height));
        }
        self.outside_frame += usize::from(!lies_inside(focus.center(), focus.size(), frame));
        self.frame_not_image_size += usize::from(metadata.image_size() != Some(frame));
    }

    /// Counts what `list`, a file's list of the points the camera used,
    /// holds, and checks it against `layout`, the file's layout of the
    /// body's points, when its points are placed from a table.
    fn record_list(&mut self, list: &FocusPoints, layout: Option<FocusLayout>) {
        let points = list.points();
        self.with_list += 1;
        self.with_primary += usize::from(list.primary().is_some());
        *self.list_sizes.entry(points.len()).or_default() += 1;
        self.list_points += points.len();
        self.numbered_points += points
            .iter()
            .filter(|point| point.number().is_some())
            .count();
        self.list_outside_frame += usize::from(
            !points
                .iter()
                .all(|point| lies_inside(point.center(), point.size(), list.frame())),
        );
        match list.origin() {
            FocusOrigin::Recorded => {
                let one_point = matches!(points, [point] if point.number().is_none());
                self.recorded_not_one_point += usize::from(!one_point);
            }
            FocusOrigin::Table => {
                self.single_placed += usize::from(points.len() == 1);
                match layout {
                    Some(layout) => {
                        self.placed_not_from_layout += usize::from(!placed_from(list, &layout));
                    }
                    None => self.placed_without_layout += 1,
                }
            }
            // An origin added to the library after this test is counted
            // above by its name and checked no further.
            _ => {}
        }
    }

    /// Counts the layout `metadata` gives placed on the picture, and checks
    /// it against the layout in the table's frame and against the list of
    /// the points used, when those are placed from a table.
    fn record_placed_layout(&mut self, metadata: &Metadata) {
        let (layout, placed) = (metadata.focus_layout(), metadata.placed_focus_layout());
        match (placed, layout) {
            (Some(placed), layout) => {
                let frame = placed.frame();
                self.with_placed_layout += 1;
                *self
                    .placed_layout_sizes
                    .entry(placed.points().len())
                    .or_default() += 1;
                *self
                    .placed_layout_frames
                    .entry((frame.width, frame.height))
                    .or_default() += 1;
                match layout {
                    Some(layout) => {
                        self.placed_layout_not_from_layout +=
                            usize::from(!placed_layout_from(placed, &layout));
                    }
                    None => self.placed_layout_without_layout += 1,
                }
            }
            (None, Some(_)) => self.layout_without_placed += 1,
            (None, None) => {}
        }
        if let Some(list) = metadata.focus_points()
            && list.origin() == FocusOrigin::Table
        {
            let on = placed.is_some_and(|placed| list_on_placed_layout(list, placed));
            self.list_not_on_placed_layout += usize::from(!on);
        }
    }

    /// Places the focus point, the list and the placed layout of
    /// `metadata` on a largest preview of size `preview`, and counts
    /// whether that worked and kept every point inside the preview.
    fn record_scaled(&mut self, metadata: &Metadata, preview: Size) {
        if let Some(focus) = metadata.focus() {
            match focus.scaled_to(preview) {
                Ok(scaled) => {
                    self.scaled_outside_frame +=
                        usize::from(!lies_inside(scaled.center(), scaled.size(), preview));
                }
                Err(_) => self.not_scaled += 1,
            }
        }
        if let Some(list) = metadata.focus_points() {
            let inside = list.scaled_to(preview).is_ok_and(|scaled| {
                scaled
                    .points()
                    .iter()
                    .all(|point| lies_inside(point.center(), point.size(), preview))
            });
            self.list_scaled_outside_frame += usize::from(!inside);
        }
        if let Some(placed) = metadata.placed_focus_layout() {
            let inside = placed.scaled_to(preview).is_ok_and(|scaled| {
                scaled
                    .points()
                    .iter()
                    .all(|point| lies_inside(point.center(), Some(point.size()), preview))
            });
            self.placed_layout_scaled_outside_frame += usize::from(!inside);
        }
    }
}

/// Whether `metadata`'s focus point is its list's primary, as
/// `Metadata::focus` documents: both absent, or the focus point at the
/// primary's center, with its area and whether focus was confirmed, in the
/// list's frame and with its origin. A list without a primary, which gives
/// no focus point, does not pass.
fn list_gives_focus(metadata: &Metadata) -> bool {
    match (metadata.focus(), metadata.focus_points()) {
        (None, None) => true,
        (Some(focus), Some(list)) => list.primary().is_some_and(|primary| {
            focus.center() == primary.center()
                && focus.size() == primary.size()
                && focus.in_focus() == primary.in_focus()
                && focus.frame() == list.frame()
                && focus.origin() == list.origin()
        }),
        _ => false,
    }
}

/// Whether the points of `list`, placed from a table, are points of
/// `layout`, the body's layout from the same table, as
/// `Metadata::focus_points` and `Metadata::focus_layout` document: each
/// with a number, in rising order, and with the layout's box, its center
/// the layout's moved by the origin of the centered window that the list's
/// frame is in the layout's frame. On a file that is no crop the two
/// frames are the same and nothing moves; on a crop, or on a JPEG whose
/// size shows a window of the frame, such as the D600's Medium JPEG, the
/// window is the layout's frame less twice the origin on each side, so
/// the difference of the two frames is even on both axes and the origin
/// is half of it ([`centered_origin`]). Written out here, as `lies_inside`
/// is, so that the test does not take the library's word for it.
fn placed_from(list: &FocusPoints, layout: &FocusLayout) -> bool {
    let Some(origin) = centered_origin(layout.frame(), list.frame()) else {
        return false;
    };
    // No point is numbered 0, so every first number rises above it.
    let mut previous = 0;
    list.points().iter().all(|point| {
        let Some(number) = point.number() else {
            return false;
        };
        let rises = number > previous;
        previous = number;
        rises
            && layout.point(number).is_some_and(|table| {
                let center = table.center();
                point.size() == Some(table.size())
                    && center.x.checked_sub(origin.x) == Some(point.center().x)
                    && center.y.checked_sub(origin.y) == Some(point.center().y)
            })
    })
}

/// The origin of the centered window `window` in `frame`: half the
/// difference of the two on each axis, when the window is no larger than
/// the frame and the difference is even on both axes; `None` otherwise.
fn centered_origin(frame: Size, window: Size) -> Option<Point> {
    let across = frame.width.checked_sub(window.width)?;
    let down = frame.height.checked_sub(window.height)?;
    (across % 2 == 0 && down % 2 == 0).then_some(Point {
        x: across / 2,
        y: down / 2,
    })
}

/// Whether `placed`, a file's layout placed on its picture, is `layout`,
/// the body's layout in the table's frame, placed in `placed`'s frame, as
/// `Metadata::placed_focus_layout` documents: that frame is the centered
/// window of the layout's frame, as [`centered_origin`] finds it, and the
/// points are every point of the layout, in order, with its number and
/// box, its center moved back by the window's origin, exactly those whose
/// center and box then lie inside the window ([`lies_inside`]). Written
/// out here, as [`placed_from`] is, so that the test does not take the
/// library's word for it.
fn placed_layout_from(placed: &PlacedFocusLayout, layout: &FocusLayout) -> bool {
    let window = placed.frame();
    let Some(origin) = centered_origin(layout.frame(), window) else {
        return false;
    };
    let expected = layout.points().iter().filter_map(|point| {
        let (center, size) = (point.center(), point.size());
        let center = Point {
            x: center.x.checked_sub(origin.x)?,
            y: center.y.checked_sub(origin.y)?,
        };
        lies_inside(center, Some(size), window).then_some((point.number(), center, size))
    });
    let given = placed
        .points()
        .iter()
        .map(|point| (point.number(), point.center(), point.size()));
    expected.eq(given)
}

/// Whether `list`, a file's points placed from a table, lies on `placed`,
/// its layout placed on the picture, as `Metadata::placed_focus_layout`
/// documents: in the same frame, each point at the placed layout's point
/// of its number, with its box.
fn list_on_placed_layout(list: &FocusPoints, placed: &PlacedFocusLayout) -> bool {
    list.frame() == placed.frame()
        && list.points().iter().all(|point| {
            point
                .number()
                .and_then(|number| placed.point(number))
                .is_some_and(|at| point.center() == at.center() && point.size() == Some(at.size()))
        })
}

/// Whether `center` lies inside `frame`, edges included, and so does the
/// area of `size` around it when there is one: on each axis, from the
/// center less half the side, rounded up, to the center plus that half
/// lies between 0 and the frame's side. Written out here, from the rule
/// that `Focus::new` and `Focus::with_size` document, rather than asked
/// of the library, so that the test does not take the library's word for
/// it.
fn lies_inside(center: Point, size: Option<Size>, frame: Size) -> bool {
    let fits = |center: u32, side: u32, frame: u32| {
        let half = side.div_ceil(2);
        half <= center && u64::from(center) + u64::from(half) <= u64::from(frame)
    };
    center.x <= frame.width
        && center.y <= frame.height
        && size.is_none_or(|size| {
            fits(center.x, size.width, frame.width) && fits(center.y, size.height, frame.height)
        })
}

/// What the run found in the files whose extension names one format, in
/// counts.
#[derive(Default)]
struct Tally {
    seen: usize,
    /// Files that could not be opened for reading.
    unreadable: usize,
    opened: usize,
    failures: BTreeMap<String, usize>,
    /// Files whose extension names TIFF that raw-files refuses as a file
    /// of an unknown format: a raw file of a maker raw-files does not
    /// read, or an editor's export of a shape no camera writes. Printed,
    /// not asserted: such a file is no TIFF picture, and the extension is
    /// all they share.
    refused_tiff: usize,
    no_preview: usize,
    /// Files that opened as TIFF whose picture is not among their previews,
    /// none at all included: a picture whose pixels are not three 8-bit RGB
    /// samples, compressed other than as one JPEG stream, in tiles, in planes
    /// or in strips that are not one run is no preview. Printed, not asserted: no camera file of any of
    /// these kinds has been measured, and a person reads the count.
    tiff_picture_not_a_preview: usize,
    /// Previews read that are longer than the default cap on preview
    /// bytes, which reading them under the default limits refuses: a
    /// file's largest, a TIFF picture's pixels or a JPEG file, or another
    /// preview of pixels. Printed, not asserted: the preview is listed as
    /// the file holds it, and a caller raises the cap to read it.
    preview_over_cap: usize,
    /// Files whose extension names TIFF that opened as a raw format with no
    /// preview: an editor's bilevel export under a Nikon or a Sony Make,
    /// which raw-files takes for a raw file. Printed, not asserted: a raw
    /// file renamed `.tif` has its previews.
    named_tiff_raw_without_preview: usize,
    not_whole_jpeg: usize,
    /// Files with a preview of pixels, any of their previews: a TIFF
    /// picture's, or the thumbnail of most NEF files. Printed, not
    /// asserted, with [`not_whole_pixels`](Self::not_whole_pixels).
    with_pixels: usize,
    /// Files whose largest preview is pixels: a TIFF picture's picture, or
    /// the thumbnail of a raw file that holds no JPEG, such as a D1's NEF.
    /// Printed, not asserted, with [`not_whole_pixels`](Self::not_whole_pixels).
    largest_is_pixels: usize,
    /// Previews of pixels, any of a file's, not exactly their size's bytes
    /// as read.
    not_whole_pixels: usize,
    /// NEF files whose largest preview ends before its declared length in
    /// the shape [`ends_early`] accepts: a whole JPEG with up to
    /// [`LEFTOVERS_AFTER_END`] bytes of other data after its end marker.
    /// Printed, not asserted: the D600 and the D3200 write such a preview
    /// about once in 500 files, and a person reads the count, as every
    /// other count here.
    ends_early: usize,
    /// Files that opened as JPEG whose largest preview, the whole file,
    /// holds other data than padding after its last end marker. Printed,
    /// not asserted: the data belongs to the file.
    other_data_after_end: usize,
    /// The formats the files opened as, which differ from the one their
    /// extension names when a file was renamed.
    formats: BTreeMap<Format, usize>,
    /// How many files have each number of previews.
    preview_counts: BTreeMap<usize, usize>,
    /// How many previews have each size, over every preview of every file.
    preview_sizes: BTreeMap<(u32, u32), usize>,
    sizes: BTreeMap<(u32, u32), usize>,
    orientations: BTreeMap<String, usize>,
    metadata: MetadataTally,
    settings: SettingsTally,
    focus: FocusTally,
    entries: EntriesTally,
    xmp: XmpTally,
    iim: IimTally,
    deciphered: DecipheredTally,
    counts: CountTally,
    state: StateTally,
    /// Files whose metadata gives an orientation other than their largest
    /// preview's: both come from the same tag, so this must stay zero.
    orientation_disagreements: usize,
    /// Bytes read by opening each file, before any preview was asked for.
    open_bytes: Vec<u64>,
    shares: Vec<f64>,
}

impl Tally {
    fn fail(&mut self, kind: impl std::fmt::Debug) {
        *self.failures.entry(format!("{kind:?}")).or_default() += 1;
    }

    /// Writes the counts to `out` as one section, under a heading that
    /// names `format`, the format the files' extension names.
    fn print(&self, format: Format, out: &mut impl Write) -> fmt::Result {
        let mut shares = self.shares.clone();
        shares.sort_by(f64::total_cmp);
        let mut open_bytes = self.open_bytes.clone();
        open_bytes.sort_unstable();
        let m = &self.metadata;
        writeln!(out)?;
        writeln!(
            out,
            "== {format}: {} files whose extension names it ==",
            self.seen
        )?;
        writeln!(out, "unreadable: {}", self.unreadable)?;
        writeln!(out, "opened: {}", self.opened)?;
        writeln!(out, "failures by kind: {:?}", self.failures)?;
        // Only a file named as a TIFF is refused apart, and only a file that
        // opened as TIFF may have no preview.
        if format == Format::Tiff {
            writeln!(
                out,
                "refused as a file of an unknown format: {}",
                self.refused_tiff
            )?;
        }
        writeln!(out, "no preview: {}", self.no_preview)?;
        if self.formats.contains_key(&Format::Tiff) {
            writeln!(
                out,
                "TIFF pictures whose picture is no preview: {}",
                self.tiff_picture_not_a_preview
            )?;
        }
        if format == Format::Tiff {
            writeln!(
                out,
                "files opened as a raw format without a preview: {}",
                self.named_tiff_raw_without_preview
            )?;
        }
        writeln!(out, "not a whole JPEG: {}", self.not_whole_jpeg)?;
        // A TIFF picture has previews of pixels, and so do most NEF files:
        // the lines are printed when a file opened as TIFF or any file has
        // one, so a set of files with none prints what it printed.
        if self.formats.contains_key(&Format::Tiff) || self.with_pixels > 0 {
            writeln!(out, "files with a preview of pixels: {}", self.with_pixels)?;
            writeln!(
                out,
                "largest previews of pixels: {}",
                self.largest_is_pixels
            )?;
            writeln!(
                out,
                "pixels not of their size's length: {}",
                self.not_whole_pixels
            )?;
        }
        // Only a picture's own preview has been over the cap, and only a
        // TIFF picture's measured large enough to come near it.
        if self.formats.contains_key(&Format::Tiff) || self.preview_over_cap > 0 {
            writeln!(
                out,
                "previews longer than the cap on preview bytes: {}",
                self.preview_over_cap
            )?;
        }
        // Only a NEF file's preview can end early, and only a file that
        // opened as JPEG can have other data after the end.
        if self.formats.contains_key(&Format::Nef) {
            writeln!(
                out,
                "previews that end before their declared length, by up to {LEFTOVERS_AFTER_END} bytes: {}",
                self.ends_early
            )?;
        }
        if self.formats.contains_key(&Format::Jpeg) {
            writeln!(
                out,
                "files with other data after the last end marker: {}",
                self.other_data_after_end
            )?;
        }
        writeln!(out, "formats the files opened as: {:?}", self.formats)?;
        writeln!(
            out,
            "files by number of previews: {:?}",
            self.preview_counts
        )?;
        writeln!(out, "sizes of all previews: {:?}", self.preview_sizes)?;
        writeln!(out, "largest-preview sizes: {:?}", self.sizes)?;
        writeln!(out, "largest-preview orientations: {:?}", self.orientations)?;
        self.entries.print(out)?;
        self.xmp.print(out)?;
        self.iim.print(out)?;
        self.deciphered.print(out)?;
        self.counts.print(out)?;
        self.state.print(out)?;
        writeln!(
            out,
            "files with a recorded make: {}, a recorded model: {}, software: {}, a serial number: {}",
            m.recorded_make, m.recorded_model, m.software, m.serial_number
        )?;
        let authorship: Vec<String> = AUTHORSHIP_TEXTS
            .iter()
            .zip(m.authorship)
            .map(|(text, count)| format!("{text}: {count}"))
            .collect();
        writeln!(out, "files with {}", authorship.join(", "))?;
        let location: Vec<String> = LOCATION_PARTS
            .iter()
            .zip(m.location)
            .map(|(part, count)| format!("{part}: {count}"))
            .collect();
        writeln!(out, "files with {}", location.join(", "))?;
        writeln!(
            out,
            "files by maker: {:?}, with a recorded make that names no maker: {}",
            m.makers, m.make_without_maker
        )?;
        writeln!(
            out,
            "files with a model's name: {}, with a recorded model but no name: {}",
            m.model, m.recorded_model_without_model
        )?;
        writeln!(
            out,
            "files whose camera's text to show breaks its rules: {}",
            m.display_name_not_by_rule
        )?;
        writeln!(
            out,
            "files with a capture time: {}, of which with sub-seconds: {}, with an offset from UTC: {}",
            m.capture_time, m.with_subseconds, m.with_offset
        )?;
        writeln!(
            out,
            "files whose capture time, sub-seconds included, another file shares: {}",
            m.shared_capture_times()
        )?;
        writeln!(
            out,
            "files with a digitized time: {}, of which other than the capture time: {}",
            m.digitized_time, m.digitized_time_differs
        )?;
        writeln!(
            out,
            "files with an ISO: {}, an exposure time: {}, an f-number: {}, a focal length: {}, a focal length in 35 mm terms: {}, an exposure compensation: {}",
            m.iso,
            m.exposure_time,
            m.f_number,
            m.focal_length,
            m.focal_length_in_35mm_film,
            m.exposure_bias
        )?;
        writeln!(
            out,
            "files with a lens: {}, of which with a recorded model: {}, with a focal-length range: {}",
            m.lens, m.lens_recorded_model, m.lens_focal_range
        )?;
        writeln!(
            out,
            "files with a lens's identifier: {}, by kind: {{{}}}",
            m.lens_identifiers
                .values()
                .map(|count| count.files)
                .sum::<usize>(),
            m.lens_identifiers
                .iter()
                .map(|(kind, count)| {
                    let (files, bodies) = (count.files, count.bodies.len());
                    let identifiers = count.identifiers.len();
                    format!("{kind}: {files}, bodies: {bodies}, distinct: {identifiers}")
                })
                .collect::<Vec<_>>()
                .join("; ")
        )?;
        writeln!(
            out,
            "files with a lens's name: {}, by maker: {:?}",
            m.lens_makers.values().sum::<usize>(),
            m.lens_makers
        )?;
        let menu = &m.menu_settings;
        writeln!(
            out,
            "files with menu settings: {}, bodies: {}, settings: {}, of which named: {}, \
             files by their number of settings: {:?}",
            menu.files,
            menu.bodies.len(),
            menu.settings,
            menu.named,
            menu.by_settings
        )?;
        writeln!(
            out,
            "files with menu settings, by origin: {{{}}}, files whose menu settings have two \
             origins: {}",
            menu.by_origin
                .iter()
                .map(|(origin, files)| format!("{origin}: {files}"))
                .collect::<Vec<_>>()
                .join(", "),
            menu.two_origins
        )?;
        let [read, left_out, refused] = menu.menu_blocks;
        writeln!(
            out,
            "menu blocks, files read / left out / with no list: {read} / {left_out} / {refused}, \
             pairs of body and firmware: {}",
            menu.menu_block_firmware.len()
        )?;
        writeln!(
            out,
            "files with a diffraction compensation, by setting: {{{}}}, bodies: {}, \
             files whose diffraction compensation disagrees with their menu settings: {}",
            menu.diffraction
                .iter()
                .map(|(setting, files)| format!("{setting}: {files}"))
                .collect::<Vec<_>>()
                .join(", "),
            menu.diffraction_bodies.len(),
            menu.diffraction_disagrees
        )?;
        writeln!(
            out,
            "lens identifiers with no name, of those that differ, by kind: {{{}}}",
            m.lens_identifiers
                .iter()
                .map(|(kind, count)| format!("{kind}: {}", count.without_name()))
                .collect::<Vec<_>>()
                .join("; ")
        )?;
        writeln!(
            out,
            "files by the camera's maker and where the lens's text to show comes from: {{{}}}",
            m.lens_texts
                .iter()
                .map(|(maker, counts)| {
                    let counts: Vec<String> = LENS_TEXT_SOURCES
                        .iter()
                        .zip(counts)
                        .map(|(source, files)| format!("{source}: {files}"))
                        .collect();
                    format!("{maker}: {}", counts.join(", "))
                })
                .collect::<Vec<_>>()
                .join("; ")
        )?;
        writeln!(
            out,
            "files with an F-mount identifier, a lens model and a built text: {}, of which the two differ: {}",
            m.lens_built_text_compared, m.lens_built_text_differs
        )?;
        writeln!(out, "raw sizes: {:?}", m.raw_sizes)?;
        writeln!(out, "image sizes: {:?}", m.image_sizes)?;
        let s = &self.settings;
        writeln!(
            out,
            "files with an exposure program: {}, by program: {:?}",
            s.exposure_program, s.exposure_programs
        )?;
        writeln!(
            out,
            "files with a metering mode: {}, by mode: {:?}",
            s.metering_mode, s.metering_modes
        )?;
        writeln!(
            out,
            "files with a flash: {}, of which fired: {}, not fired: {}; by mode: {:?}, without a mode: {}",
            s.flash,
            s.flash_fired,
            s.flash - s.flash_fired,
            s.flash_modes,
            s.flash_without_mode
        )?;
        writeln!(
            out,
            "flashes with red-eye reduction: {}; with a return light: {}, of which detected: {}",
            s.flash_red_eye_reduction, s.flash_return_light, s.flash_return_light_detected
        )?;
        writeln!(
            out,
            "flashes with a source: {}, by source: {:?}; with a control: {}, by control: {:?}",
            s.flash_source, s.flash_sources, s.flash_control, s.flash_controls
        )?;
        writeln!(
            out,
            "flashes with a sync: {}, by sync: {:?}; with a compensation: {}, of which not zero: {}",
            s.flash_sync, s.flash_syncs, s.flash_compensation, s.flash_compensation_not_zero
        )?;
        writeln!(
            out,
            "files with a white balance mode: {}, by mode: {:?}",
            s.white_balance_mode, s.white_balance_modes
        )?;
        match s.color_temperature_range {
            Some((lowest, highest)) => writeln!(
                out,
                "files with a color temperature: {}, lowest: {lowest} K, highest: {highest} K",
                s.color_temperature
            )?,
            None => writeln!(
                out,
                "files with a color temperature: {}",
                s.color_temperature
            )?,
        }
        // Each pair as the library gives it, written as fractions, such as
        // `(-24/4, 0/4): 3`, in the braces a map prints in.
        let fine_tunes: Vec<String> = s
            .fine_tunes
            .iter()
            .map(|(((ab_num, ab_den), (gm_num, gm_den)), count)| {
                format!("({ab_num}/{ab_den}, {gm_num}/{gm_den}): {count}")
            })
            .collect();
        writeln!(
            out,
            "files with a white balance fine-tuning: {}, by shifts, amber to blue then green to magenta: {{{}}}",
            s.fine_tune,
            fine_tunes.join(", ")
        )?;
        writeln!(
            out,
            "files with a shutter: {}, by shutter: {:?}",
            s.shutter, s.shutters
        )?;
        writeln!(
            out,
            "files with an electronic front curtain setting: {}, of which on: {}, off: {}",
            s.electronic_front_curtain,
            s.electronic_front_curtain_on,
            s.electronic_front_curtain - s.electronic_front_curtain_on
        )?;
        writeln!(
            out,
            "files with an image area: {}, of which from the table of bodies: {}, by area: {:?}",
            s.image_area, s.image_area_from_table, s.image_areas
        )?;
        // The files by the setting and the raw width, such as
        // `off 4240: 3`; a JPEG has no raw width.
        let aps_c: Vec<String> = s
            .aps_c_capture
            .iter()
            .map(|((setting, width), count)| {
                let width = width.map_or("no raw".to_owned(), |width| width.to_string());
                let setting = setting.name().to_ascii_lowercase();
                format!("{setting} {width}: {count}")
            })
            .collect();
        writeln!(
            out,
            "files with an APS-C capture setting: {}, of which on: {}, by setting and raw width: {{{}}}, bodies: {}",
            s.aps_c_capture.values().sum::<usize>(),
            s.aps_c_capture
                .iter()
                .filter(|((setting, _), _)| *setting == ApsCCapture::On)
                .map(|(_, count)| count)
                .sum::<usize>(),
            aps_c.join(", "),
            s.aps_c_capture_bodies.len()
        )?;
        writeln!(
            out,
            "files with a raw image size: {}, of which from the table of bodies: {}, by size: {:?}",
            s.raw_image_size, s.raw_image_size_from_table, s.raw_image_sizes
        )?;
        writeln!(
            out,
            "files with a color space: {}, by color space: {:?}",
            s.color_space, s.color_spaces
        )?;
        writeln!(
            out,
            "files with an AF-area mode: {}, by mode: {:?}",
            s.focus_area_mode, s.focus_area_modes
        )?;
        writeln!(
            out,
            "files with a focus mode: {}, by mode: {:?}",
            s.focus_mode, s.focus_modes
        )?;
        writeln!(
            out,
            "files with AF fine-tune: {}, of which on: {}, off: {}",
            s.af_fine_tune,
            s.af_fine_tune_on,
            s.af_fine_tune - s.af_fine_tune_on
        )?;
        writeln!(
            out,
            "files with AF fine-tune at a zoom's long end: {}",
            s.af_fine_tune_tele
        )?;
        writeln!(
            out,
            "files with a stabilization: {}, of which on: {}, by mode: {:?}",
            s.stabilization, s.stabilization_on, s.stabilization_modes
        )?;
        writeln!(
            out,
            "files with auto ISO: {}, of which on: {}",
            s.auto_iso, s.auto_iso_on
        )?;
        writeln!(
            out,
            "Sony files with auto ISO: {}, of which on: {}, bodies: {}",
            s.sony_auto_iso,
            s.sony_auto_iso_on,
            s.sony_auto_iso_bodies.len()
        )?;
        writeln!(
            out,
            "files with an exposure fine-tuning: {}, of which not zero: {}",
            s.exposure_fine_tune, s.exposure_fine_tune_not_zero
        )?;
        writeln!(
            out,
            "files with a release mode: {}, by mode: {:?}",
            s.release_mode, s.release_modes
        )?;
        writeln!(
            out,
            "files with a bracketing: {}, by kind: {:?}",
            s.bracketing, s.bracketings
        )?;
        writeln!(
            out,
            "files with daylight saving time: {}, of which on: {}",
            s.daylight_saving_time, s.daylight_saving_time_on
        )?;
        writeln!(
            out,
            "files with a preset slot: {}, by slot: {:?}; with a fluorescent lamp: {}, by lamp: {:?}",
            s.preset_slot, s.preset_slots, s.fluorescent_lamp, s.fluorescent_lamps
        )?;
        writeln!(
            out,
            "files with a raw bit depth: {}, by depth: {:?}",
            s.raw_bit_depth, s.raw_bit_depths
        )?;
        writeln!(
            out,
            "files with a raw compression: {}, by compression: {:?}",
            s.raw_compression, s.raw_compressions
        )?;
        writeln!(
            out,
            "files with a JPEG quality: {}, by step: {:?}; with a JPEG compression: {}, by compression: {:?}",
            s.jpeg_quality, s.jpeg_qualities, s.jpeg_compression, s.jpeg_compressions
        )?;
        writeln!(
            out,
            "files with a contrast: {}, by direction: {:?}; with a saturation: {}, by direction: {:?}; with a sharpness: {}, by direction: {:?}",
            s.contrast, s.contrasts, s.saturation, s.saturations, s.sharpness, s.sharpnesses
        )?;
        writeln!(
            out,
            "files with a scene capture type: {}, by type: {:?}",
            s.scene_capture_type, s.scene_capture_types
        )?;
        writeln!(
            out,
            "files with custom rendering: {}, of which custom: {}; with a gain control: {}, by adjustment: {:?}",
            s.custom_rendered, s.custom_rendered_on, s.gain_control, s.gain_controls
        )?;
        writeln!(
            out,
            "files with a picture style: {}, by setting: {:?}; Picture Controls by version: {:?}, named as their base: {}, otherwise: {}; by setting and values given: {:?}",
            s.picture_style,
            s.picture_styles,
            s.picture_control_versions,
            s.picture_control_named_as_base,
            s.picture_control_named_otherwise,
            s.picture_style_values
        )?;
        writeln!(
            out,
            "files with a dynamic range optimization: {}, by setting and step: {:?}",
            s.dynamic_range_optimization, s.dynamic_range_optimizations
        )?;
        writeln!(
            out,
            "files with a high dynamic range setting: {}, by setting and whether on: {:?}; parts given: {:?}",
            s.high_dynamic_range, s.high_dynamic_ranges, s.high_dynamic_range_parts
        )?;
        writeln!(
            out,
            "files with a high ISO noise reduction: {}, by step: {:?}; with a long exposure noise reduction: {}, of which on: {}; with a multi-frame noise reduction: {}, of which on: {}",
            s.high_iso_noise_reduction,
            s.high_iso_noise_reductions,
            s.long_exposure_noise_reduction,
            s.long_exposure_noise_reduction_on,
            s.multi_frame_noise_reduction,
            s.multi_frame_noise_reduction_on
        )?;
        writeln!(
            out,
            "files with a vignetting correction: {}, by setting and step: {:?}; with a distortion correction: {}, by setting and choice: {:?}; with a chromatic aberration compensation: {}, by choice: {:?}",
            s.vignetting_correction,
            s.vignetting_corrections,
            s.distortion_correction,
            s.distortion_corrections,
            s.chromatic_aberration_compensation,
            s.chromatic_aberration_compensations
        )?;
        writeln!(
            out,
            "files with a scene: {}, by setting and scene: {:?}",
            s.scene, s.scenes
        )?;
        let f = &self.focus;
        writeln!(
            out,
            "files with a focus point: {}, without: {}",
            f.with_point, f.without_point
        )?;
        writeln!(out, "focus points by origin: {:?}", f.origins)?;
        writeln!(
            out,
            "focus confirmed: true {}, false {}, unknown {}",
            f.confirmed, f.missed, f.unknown
        )?;
        writeln!(out, "focus frames: {:?}", f.frames)?;
        writeln!(out, "distinct focus area sizes: {}", f.area_sizes.len())?;
        writeln!(
            out,
            "files with a list of the focus points used: {}, of which with a primary: {}",
            f.with_list, f.with_primary
        )?;
        writeln!(
            out,
            "files by number of points in their list: {:?}",
            f.list_sizes
        )?;
        writeln!(
            out,
            "points in the lists: {}, of which with a number: {}",
            f.list_points, f.numbered_points
        )?;
        writeln!(
            out,
            "lists of one point placed from a table, a single-point shot or a mask naming no other point, which the library does not tell apart: {}",
            f.single_placed
        )?;
        writeln!(
            out,
            "files with a layout of the body's autofocus points: {}, by number of points: {:?}",
            f.with_layout, f.layout_sizes
        )?;
        writeln!(
            out,
            "files with a layout and no focus point, from manual focus, a point number of 0, a crop the table does not confirm, a crop-mode JPEG smaller than the crop, a JPEG cut to another shape or a MakerNote missing or unreadable, which the library does not tell apart: {}",
            f.layout_without_point
        )?;
        writeln!(
            out,
            "files with a layout placed on the picture: {}, by number of points: {:?}, by frame: {:?}",
            f.with_placed_layout, f.placed_layout_sizes, f.placed_layout_frames
        )?;
        writeln!(
            out,
            "files with a layout and none placed on the picture, from a crop the table does not confirm, a crop-mode JPEG smaller than the crop, a JPEG cut to another shape or a MakerNote missing or unreadable, which the library does not tell apart: {}",
            f.layout_without_placed
        )?;
        writeln!(
            out,
            "files whose focus point lies outside its frame, area included: {}",
            f.outside_frame
        )?;
        writeln!(
            out,
            "files whose focus frame differs from their image size: {}",
            f.frame_not_image_size
        )?;
        writeln!(
            out,
            "files whose focus point could not be scaled onto their largest preview: {}",
            f.not_scaled
        )?;
        writeln!(
            out,
            "files whose focus point, scaled onto their largest preview, lies outside it, area included: {}",
            f.scaled_outside_frame
        )?;
        writeln!(
            out,
            "files whose focus point is not their list's primary, or whose list has none: {}",
            f.list_not_focus
        )?;
        writeln!(
            out,
            "files whose recorded position is not a list of one point without a number: {}",
            f.recorded_not_one_point
        )?;
        writeln!(
            out,
            "files with points placed from a table and no layout: {}",
            f.placed_without_layout
        )?;
        writeln!(
            out,
            "files whose layout is not for the Model they name: {}",
            f.layout_not_for_model
        )?;
        writeln!(
            out,
            "files whose points placed from a table are not their layout's: {}",
            f.placed_not_from_layout
        )?;
        writeln!(
            out,
            "files with a point of their list outside the list's frame, area included: {}",
            f.list_outside_frame
        )?;
        writeln!(
            out,
            "files whose list could not be scaled onto their largest preview, or lies outside it once scaled, area included: {}",
            f.list_scaled_outside_frame
        )?;
        writeln!(
            out,
            "files with a placed layout and no layout: {}",
            f.placed_layout_without_layout
        )?;
        writeln!(
            out,
            "files whose placed layout is not their layout placed in its frame: {}",
            f.placed_layout_not_from_layout
        )?;
        writeln!(
            out,
            "files whose points placed from a table are not on their placed layout: {}",
            f.list_not_on_placed_layout
        )?;
        writeln!(
            out,
            "files whose placed layout, scaled onto their largest preview, lies outside it, box included: {}",
            f.placed_layout_scaled_outside_frame
        )?;
        writeln!(
            out,
            "files whose metadata orientation differs from their largest preview's: {}",
            self.orientation_disagreements
        )?;
        if let (Some(median), Some(max)) = (open_bytes.get(open_bytes.len() / 2), open_bytes.last())
        {
            writeln!(
                out,
                "bytes read by open alone, median: {median} ({} KiB), maximum: {max} ({} KiB)",
                median / 1024,
                max / 1024
            )?;
        }
        if let (Some(median), Some(max)) = (shares.get(shares.len() / 2), shares.last()) {
            writeln!(
                out,
                "bytes read by open and the largest preview, as a share of the file, median: {median:.2} %, maximum: {max:.2} %"
            )?;
        }
        Ok(())
    }
}

/// Calls `visit` for every file under `dir`, without following symlinks;
/// returns how many entries could not be read.
fn walk(dir: &Path, visit: &mut impl FnMut(PathBuf)) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 1;
    };
    let mut unreadable = 0;
    for entry in entries {
        let Ok(entry) = entry else {
            unreadable += 1;
            continue;
        };
        let Ok(kind) = entry.file_type() else {
            unreadable += 1;
            continue;
        };
        if kind.is_dir() {
            unreadable += walk(&entry.path(), visit);
        } else if kind.is_file() {
            visit(entry.path());
        }
    }
    unreadable
}

/// What the bytes of a largest preview hold, as `wholeness` finds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wholeness {
    /// A whole JPEG: the end marker, then nothing but padding.
    Whole,
    /// A whole JPEG in a NEF file's preview that ends before its declared
    /// length in the shape [`ends_early`] accepts: its own end marker is
    /// followed by other data, at most [`LEFTOVERS_AFTER_END`] bytes of it.
    EndsEarly,
    /// A whole JPEG file whose last end marker is followed by data other
    /// than padding.
    OtherDataAfterEnd,
    /// Not a whole JPEG.
    NotWhole,
}

/// How many bytes of other data may follow the end marker of a NEF file's
/// preview before the preview is not whole. The D600 and the D3200 write,
/// about once in 500 files, a preview whose declared length is 2 more
/// than a multiple of 512 while the image ends 513 bytes earlier, with
/// the write buffer's leftovers after it, as
/// `docs/formats/nef/container-and-previews.md` records in its section
/// on generational quirks; the image is whole and a decoder stops at the
/// marker. One byte more is not a case any file has shown.
const LEFTOVERS_AFTER_END: usize = 513;

/// Whether `bytes`, a RAW file's preview of `format` that holds other
/// data after its last end marker, has the shape of the D600's and the
/// D3200's habit, and so ends early rather than failing. Three things
/// must hold, each one a part of what those files show: the file is a
/// NEF; the declared length is 2 more than a multiple of 512, as a count
/// of 512-byte blocks plus 2 would be; and at most
/// [`LEFTOVERS_AFTER_END`] bytes follow the image's own end marker, the
/// one [`main_image_end`] finds by walking the segments from the start,
/// so that, within this check, an end marker lying among the leftovers,
/// which the write buffer may well hold, neither shortens the measure
/// nor passes a longer overrun. (Leftovers that end in an end marker, or
/// in one and then `FF` bytes, never reach this check: [`wholeness`]
/// judges a RAW preview whole by its last end marker, as before.) A scan
/// cut short and followed by leftovers that hold an end marker cannot be
/// told from a whole one without decoding the image; the three
/// conditions together make that a rare coincidence. Any other raw
/// preview, and any other shape, stays as strict as before.
fn ends_early(bytes: &[u8], format: Format) -> bool {
    format == Format::Nef
        && bytes.len() % 512 == 2
        && main_image_end(bytes)
            .is_some_and(|own_end| bytes.len() - (own_end + 2) <= LEFTOVERS_AFTER_END)
}

/// Whether `bytes`, the largest preview of a file that opened as `format`,
/// are a whole JPEG: `expected_len` bytes long, as the preview says,
/// starting with the start marker `FF D8 FF`, and holding the end marker
/// `FF D9` with nothing after its last one but padding, or, in a file that
/// opened as JPEG, with other data after it, or, in a NEF file's preview
/// of the shape [`ends_early`] accepts, with leftovers after it.
///
/// A file that opened as JPEG must also hold its own image's end marker,
/// which [`main_image_end`] looks for after the image's first scan. Its
/// Exif segment may hold a thumbnail, and its MakerNote a preview, each
/// with an end marker of its own; a file cut inside its image, or whose
/// bytes after the Exif segment were lost to zeros, still holds those, and
/// a thumbnail's end marker must not stand for the image's. A RAW file's
/// preview is judged whole by its last end marker alone: it is one JPEG
/// that the reader found by its offset and length, and its last bytes are
/// the ones that show whether that range holds all of it. Only when other
/// data follows that marker does [`ends_early`] look for the image's own
/// end marker, to measure the leftovers from it.
///
/// Two kinds of padding are known. Some Sony cameras write `FF` fill
/// bytes after the end marker, inside the length the file declares: the
/// main preview of the NEX-5's and SLT-A55V's ARW files is followed by 51
/// of them, as `docs/formats/arw/container-and-previews.md` records under
/// "Bytes after the end-of-image marker". So `FF` is padding in any
/// format. And a JPEG file's largest preview is, on camera files, the file
/// itself, every byte of it, which some Sony cameras pad with zeros after
/// the last end marker, up to a multiple of 64 KiB. So zeros are padding
/// too, for a file that opened as JPEG and only for one: no preview a RAW
/// file embeds is known to end in zeros, so zeros there are other data,
/// like any other byte.
///
/// Since that preview is the whole file, other data after its last end
/// marker, such as a record a website appends to the files it serves,
/// belongs to the file, not to a range the reader chose: it is counted
/// apart, not as a failure. In a RAW file's preview, other data is a
/// failure, unless the preview has the shape the D600 and the D3200
/// write, which [`ends_early`] judges: then the preview ends early, which
/// is counted apart too.
fn wholeness(bytes: &[u8], expected_len: u64, format: Format) -> Wholeness {
    let starts_whole = u64::try_from(bytes.len()).is_ok_and(|len| len == expected_len)
        && bytes.starts_with(&[0xFF, 0xD8, 0xFF]);
    if !starts_whole {
        return Wholeness::NotWhole;
    }
    let jpeg_file = format == Format::Jpeg;
    if jpeg_file && main_image_end(bytes).is_none() {
        return Wholeness::NotWhole;
    }
    // In a JPEG file this is at or after its image's end marker.
    let Some(end_marker) = bytes.windows(2).rposition(|pair| pair == [0xFF, 0xD9]) else {
        return Wholeness::NotWhole;
    };
    let is_padding = |byte: u8| byte == 0xFF || (byte == 0x00 && jpeg_file);
    let after_end = &bytes[end_marker + 2..];
    if after_end.iter().all(|&byte| is_padding(byte)) {
        Wholeness::Whole
    } else if jpeg_file {
        Wholeness::OtherDataAfterEnd
    } else if ends_early(bytes, format) {
        Wholeness::EndsEarly
    } else {
        Wholeness::NotWhole
    }
}

/// Where the end marker of the image of `bytes`, a JPEG file or a RAW
/// file's preview, lies, or `None` when it has none. Walked here rather
/// than asked of the library, so that the test does not take the
/// library's word for it.
///
/// The walk goes from the start marker over the marker segments to the
/// first scan header (SOS, `FF DA`): each segment is `FF`, its code and a
/// two-byte big-endian length that counts itself and the payload, and
/// skipping a segment by its length steps over everything inside it, a
/// thumbnail's end marker included. `FF` fill bytes may come before a
/// marker, and a restart marker (`FF D0` to `FF D7`) or TEM (`FF 01`) has
/// no length. Anything else ends the walk with `None`: a byte other than
/// `FF` where a marker should be, a second start marker, an end marker
/// before any scan, a length below 2 or running past the end, or no scan
/// at all. Every step moves forward, so the walk ends.
///
/// After the scan header comes the entropy-coded data, in which an `FF`
/// byte is followed by a stuffed `00` or a restart marker, neither of them
/// `FF D9`; so the first `FF D9` after the scan header ends the image. A
/// progressive JPEG's later scans and their tables lie before it.
fn main_image_end(bytes: &[u8]) -> Option<usize> {
    let mut pos = 2;
    let scan_start = loop {
        if *bytes.get(pos)? != 0xFF {
            return None;
        }
        match *bytes.get(pos + 1)? {
            0xFF => pos += 1,
            0x01 | 0xD0..=0xD7 => pos += 2,
            0x00 | 0xD8 | 0xD9 => return None,
            code => {
                let len = usize::from(u16::from_be_bytes([
                    *bytes.get(pos + 2)?,
                    *bytes.get(pos + 3)?,
                ]));
                let next = pos + 2 + len;
                if len < 2 || next > bytes.len() {
                    return None;
                }
                if code == 0xDA {
                    break next;
                }
                pos = next;
            }
        }
    };
    let offset = bytes[scan_start..]
        .windows(2)
        .position(|pair| pair == [0xFF, 0xD9])?;
    Some(scan_start + offset)
}

/// Opens `path`, whose extension names `named`, counts its metadata, reads
/// its largest preview and records what happened.
///
/// A file named as a TIFF that raw-files refuses as a file of an unknown
/// format is counted apart, not as a failure. So is a file that opens as
/// TIFF and whose picture is not among its previews; a largest preview
/// longer than the default cap on preview bytes; and a file named as a TIFF
/// that opens as a raw format with no preview, as an editor's bilevel
/// export under a Nikon Make does.
fn check(path: &Path, named: Format, tally: &mut Tally) {
    let (Ok(file), Ok(metadata)) = (File::open(path), fs::metadata(path)) else {
        tally.unreadable += 1;
        return;
    };
    let bytes_read = Rc::new(Cell::new(0));
    let reader = CountingReader {
        file,
        bytes_read: Rc::clone(&bytes_read),
    };
    let camera_file = match CameraFile::from_reader(reader) {
        Ok(camera_file) => camera_file,
        Err(error)
            if named == Format::Tiff && error.kind() == raw_files::ErrorKind::UnknownFormat =>
        {
            tally.refused_tiff += 1;
            return;
        }
        Err(error) => {
            tally.fail(error.kind());
            return;
        }
    };
    tally.opened += 1;
    tally.open_bytes.push(bytes_read.get());
    let format = camera_file.format();
    *tally.formats.entry(format).or_default() += 1;
    *tally
        .preview_counts
        .entry(camera_file.previews().len())
        .or_default() += 1;
    for preview in camera_file.previews() {
        *tally
            .preview_sizes
            .entry((preview.size().width, preview.size().height))
            .or_default() += 1;
    }
    tally.metadata.record(camera_file.metadata());
    tally.settings.record(camera_file.metadata());
    tally.settings.record_table(&camera_file);
    tally.settings.record_versions(&camera_file);
    tally.focus.record(camera_file.metadata());
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    tally.counts.record(camera_file.metadata(), &name);
    tally.state.record(camera_file.metadata());
    tally.entries.record(&camera_file);
    // A file on TIFF keeps its packet and its IIM block in IFD0's entries,
    // a JPEG file in segments of its own.
    if format != Format::Jpeg {
        tally.xmp.record(&camera_file, None);
        tally.iim.record(&camera_file, None);
    }
    // The records a maker hides are read last, at each way out, so that
    // reading them adds nothing to the bytes counted for the preview.
    let image_size = camera_file.metadata().image_size();
    if format == Format::Tiff
        && !camera_file.previews().iter().any(|preview| {
            preview.format() == PreviewFormat::Rgb8 && Some(preview.size()) == image_size
        })
    {
        tally.tiff_picture_not_a_preview += 1;
    }
    let Some(preview) = camera_file.largest_preview() else {
        if format == Format::Tiff {
            // Counted above.
        } else if named == Format::Tiff && format.is_raw() {
            tally.named_tiff_raw_without_preview += 1;
        } else {
            tally.no_preview += 1;
        }
        tally.deciphered.record(&camera_file);
        return;
    };
    if preview.orientation() != camera_file.metadata().orientation() {
        tally.orientation_disagreements += 1;
    }
    tally
        .focus
        .record_scaled(camera_file.metadata(), preview.size());
    *tally
        .sizes
        .entry((preview.size().width, preview.size().height))
        .or_default() += 1;
    *tally
        .orientations
        .entry(format!("{:?}", preview.orientation()))
        .or_default() += 1;
    if preview.format() == PreviewFormat::Rgb8 {
        tally.largest_is_pixels += 1;
    }
    match camera_file.read_preview(&preview) {
        Ok(bytes) => {
            // A JPEG file's own preview starts at its first byte, as no
            // other does, and is the whole file, where the test finds its
            // XMP segment. Its largest preview is that one, unless an MPF
            // image is as large, in which case the file is read again.
            if format == Format::Jpeg {
                if preview.byte_range().start == 0 {
                    tally.xmp.record(&camera_file, Some(&bytes));
                    tally.iim.record(&camera_file, Some(&bytes));
                } else if let Ok(whole) = fs::read(path) {
                    tally.xmp.record(&camera_file, Some(&whole));
                    tally.iim.record(&camera_file, Some(&whole));
                }
            }
            if preview.format() == PreviewFormat::Rgb8 {
                let size = preview.size();
                let pixels = u64::from(size.width) * u64::from(size.height) * 3;
                if u64::try_from(bytes.len()).ok() != Some(pixels) {
                    tally.not_whole_pixels += 1;
                }
            } else {
                match wholeness(&bytes, preview.byte_len(), format) {
                    Wholeness::Whole => {}
                    Wholeness::EndsEarly => tally.ends_early += 1,
                    Wholeness::OtherDataAfterEnd => tally.other_data_after_end += 1,
                    Wholeness::NotWhole => tally.not_whole_jpeg += 1,
                }
            }
        }
        Err(error) => {
            // A failed allocation is a LimitExceeded too, and a failure.
            if preview.byte_len() > raw_files::Limits::default().max_preview_bytes() {
                tally.preview_over_cap += 1;
            } else {
                tally.fail(error.kind());
            }
            tally.deciphered.record(&camera_file);
            check_pixels(&camera_file, tally);
            return;
        }
    }
    if metadata.len() > 0 {
        tally
            .shares
            .push(100.0 * bytes_read.get() as f64 / metadata.len() as f64);
    }
    tally.deciphered.record(&camera_file);
    check_pixels(&camera_file, tally);
}

/// Counts `camera_file` among the files with a preview of pixels when it
/// has one, and checks each such preview but the largest, which [`check`]
/// reads: it must read whole, exactly its width times its height times 3
/// bytes. A preview over the default cap is counted apart, as a largest
/// one is.
///
/// [`check`] calls it last, at each way out after the largest preview is
/// read, as it reads the records a maker hides, so that reading these
/// previews adds nothing to the bytes counted for opening the file and
/// reading its largest preview. A file without a preview has none.
fn check_pixels<R: Read + Seek>(camera_file: &CameraFile<R>, tally: &mut Tally) {
    let largest = camera_file.largest_preview();
    let previews: Vec<_> = camera_file
        .previews()
        .iter()
        .filter(|preview| preview.format() == PreviewFormat::Rgb8)
        .collect();
    if previews.is_empty() {
        return;
    }
    tally.with_pixels += 1;
    let others: Vec<_> = previews
        .into_iter()
        .filter(|preview| Some(**preview) != largest)
        .collect();
    for preview in others {
        match camera_file.read_preview(preview) {
            Ok(bytes) => {
                let size = preview.size();
                let pixels = u64::from(size.width) * u64::from(size.height) * 3;
                if u64::try_from(bytes.len()).ok() != Some(pixels) {
                    tally.not_whole_pixels += 1;
                }
            }
            // Over the cap, it is listed as the file holds it, as a
            // largest preview over the cap is: counted apart.
            Err(_) if preview.byte_len() > raw_files::Limits::default().max_preview_bytes() => {
                tally.preview_over_cap += 1;
            }
            Err(error) => tally.fail(error.kind()),
        }
    }
}

/// Writes the whole output to `out`: the totals over the folder, then a
/// section for each format in `tallies`.
fn report(
    out: &mut impl Write,
    tallies: &BTreeMap<Format, Tally>,
    apple_double: usize,
    unreadable_entries: usize,
) -> fmt::Result {
    writeln!(
        out,
        "files of a format raw-files reads: {}",
        tallies.values().map(|tally| tally.seen).sum::<usize>()
    )?;
    writeln!(
        out,
        "AppleDouble files skipped, whose name starts with `._` and whose extension names a format: {apple_double}"
    )?;
    writeln!(out, "entries that could not be read: {unreadable_entries}")?;
    for (format, tally) in tallies {
        tally.print(*format, out)?;
    }
    Ok(())
}

#[test]
#[ignore = "reads a folder of your own camera files; see the module documentation"]
fn every_file_of_the_local_corpus_opens_and_gives_a_whole_jpeg() {
    let Some(dir) = env::var_os("RAW_FILES_LOCAL_CORPUS").filter(|dir| !dir.is_empty()) else {
        println!("RAW_FILES_LOCAL_CORPUS is not set; nothing to check");
        return;
    };
    // The walk counts a folder it cannot read and goes on, which for the
    // folder itself would leave nothing to check and every count at zero.
    if let Err(error) = fs::read_dir(&dir) {
        panic!("the folder RAW_FILES_LOCAL_CORPUS names cannot be read: {error}");
    }
    let mut paths = Vec::new();
    let mut apple_double = 0;
    let unreadable_entries = walk(Path::new(&dir), &mut |path| {
        let format = path
            .extension()
            .and_then(|ext| Format::from_extension(&ext.to_string_lossy()));
        let Some(format) = format else {
            return;
        };
        // macOS writes a file's extended attributes, on a disk that cannot
        // hold them, to a file of the same name with `._` before it: not a
        // photo, though its extension names a format.
        if path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("._"))
        {
            apple_double += 1;
        } else {
            paths.push((format, path));
        }
    });
    // One tally for each format the extensions name, in the order of the
    // formats, so that a folder of one format prints one section.
    let mut tallies: BTreeMap<Format, Tally> = BTreeMap::new();
    for (format, path) in paths {
        let tally = tallies.entry(format).or_default();
        tally.seen += 1;
        check(&path, format, tally);
    }

    // Written whole into a string first, as the test of what the output
    // never holds writes it, then printed, where `cargo test` keeps it
    // unless the test fails or `--nocapture` asks for it.
    let mut output = String::new();
    report(&mut output, &tallies, apple_double, unreadable_entries)
        .expect("writing to a String never fails");
    print!("{output}");

    assert!(
        !tallies.is_empty(),
        "no file of a format raw-files reads under RAW_FILES_LOCAL_CORPUS"
    );
    assert_eq!(unreadable_entries, 0, "some entries could not be read");
    for (format, tally) in &tallies {
        assert_eq!(tally.unreadable, 0, "some {format} files could not be read");
        assert!(
            tally.failures.is_empty(),
            "some {format} files failed to open or read"
        );
        assert_eq!(tally.no_preview, 0, "some {format} files have no preview");
        assert_eq!(
            tally.entries.unreadable_values, 0,
            "some values of {format} files' entries could not be read"
        );
        assert_eq!(
            tally.metadata.display_name_not_by_rule, 0,
            "some {format} files' camera's text to show breaks its rules"
        );
        assert_eq!(
            tally.metadata.lens_built_text_differs, 0,
            "some {format} files' lens's built text differs from the lens model they record"
        );
        assert_eq!(
            tally.metadata.menu_settings.diffraction_disagrees, 0,
            "some {format} files' diffraction compensation differs from their menu settings' item"
        );
        assert_eq!(
            tally.metadata.menu_settings.two_origins, 0,
            "some {format} files' menu settings come from two places"
        );
        assert_eq!(
            tally.orientation_disagreements, 0,
            "some {format} files' metadata orientation differs from their preview's"
        );
        for (which, name) in COUNTS.iter().enumerate() {
            assert_eq!(
                tally.counts.falling(which),
                0,
                "the {name} of some cameras' {format} files, of at least {MIN_STEPS} steps, falls in capture order on more than one step in {STEPS_PER_FALL}"
            );
        }
        assert_eq!(
            tally.state.without_roll, 0,
            "some {format} files give a pitch or a yaw and no roll"
        );
        assert!(
            !tally.state.roll_disagrees_too_often(),
            "the roll of more than one in {TURNED_PER_DISAGREEMENT} of one body's {format} files turned by their orientation, of at least {MIN_TURNED}, says another turn"
        );
        assert_eq!(
            tally.not_whole_jpeg, 0,
            "some largest previews of {format} files are not whole JPEGs"
        );
        assert_eq!(
            tally.not_whole_pixels, 0,
            "some previews of pixels of {format} files are not of their size's length"
        );
        assert_eq!(
            tally.focus.outside_frame, 0,
            "some focus points of {format} files lie outside their frame"
        );
        assert_eq!(
            tally.focus.not_scaled, 0,
            "some focus points of {format} files could not be scaled onto their largest preview"
        );
        assert_eq!(
            tally.focus.scaled_outside_frame, 0,
            "some focus points of {format} files, scaled onto their largest preview, lie outside it"
        );
        let f = &tally.focus;
        assert_eq!(
            f.list_outside_frame, 0,
            "some {format} files have a point of their list outside the list's frame"
        );
        assert_eq!(
            f.list_scaled_outside_frame, 0,
            "some {format} files' list could not be scaled onto their largest preview, or lies outside it"
        );
        assert_eq!(
            f.list_not_focus, 0,
            "some {format} files' focus point is not their list's primary"
        );
        assert_eq!(
            f.recorded_not_one_point, 0,
            "some recorded positions of {format} files are not a list of one point without a number"
        );
        assert_eq!(
            f.placed_without_layout, 0,
            "some {format} files have points placed from a table and no layout"
        );
        assert_eq!(
            f.layout_not_for_model, 0,
            "some {format} files' layout is not for the Model they name"
        );
        assert_eq!(
            f.placed_not_from_layout, 0,
            "some {format} files' points placed from a table are not their layout's"
        );
        assert_eq!(
            f.placed_layout_without_layout, 0,
            "some {format} files have a placed layout and no layout"
        );
        assert_eq!(
            f.placed_layout_not_from_layout, 0,
            "some {format} files' placed layout is not their layout placed in its frame"
        );
        assert_eq!(
            f.list_not_on_placed_layout, 0,
            "some {format} files' points placed from a table are not on their placed layout"
        );
        assert_eq!(
            f.placed_layout_scaled_outside_frame, 0,
            "some {format} files' placed layout, scaled onto their largest preview, lies outside it"
        );
    }
}

#[test]
fn the_settings_tally_counts_the_aps_c_capture_setting_by_raw_width_and_its_bodies() {
    use raw_files::{Camera, CameraSettings};

    // Two raw files of one body with the setting off, one of them cropped,
    // one with it on, a JPEG, and a file with no setting.
    let file = |model: &str, setting: Option<ApsCCapture>, width: Option<u32>| {
        let mut settings = CameraSettings::default();
        if let Some(setting) = setting {
            settings = settings.with_aps_c_capture_setting(setting);
        }
        let mut metadata = Metadata::default()
            .with_camera(Camera::default().with_recorded_model(model))
            .with_camera_settings(settings);
        if let Some(width) = width {
            metadata = metadata.with_raw_size(Size {
                width,
                height: 2832,
            });
        }
        metadata
    };
    let mut tally = SettingsTally::default();
    for metadata in [
        file("ILCE-7S", Some(ApsCCapture::Off), Some(4240)),
        file("ILCE-7S", Some(ApsCCapture::Off), Some(4240)),
        file("ILCE-7S", Some(ApsCCapture::Off), Some(2816)),
        file("ILCE-7M2", Some(ApsCCapture::On), Some(3936)),
        file("ILCE-7M2", Some(ApsCCapture::Off), None),
        file("ILCE-9", None, Some(6000)),
    ] {
        tally.record(&metadata);
    }
    assert_eq!(
        tally.aps_c_capture,
        BTreeMap::from([
            ((ApsCCapture::Off, None), 1),
            ((ApsCCapture::Off, Some(2816)), 1),
            ((ApsCCapture::Off, Some(4240)), 2),
            ((ApsCCapture::On, Some(3936)), 1),
        ])
    );
    assert_eq!(tally.aps_c_capture_bodies.len(), 2);
}

#[test]
fn the_settings_tally_counts_sonys_auto_iso_and_its_bodies() {
    use raw_files::{Camera, CameraSettings};

    // Sony files of two bodies, with auto ISO on and off, one with none,
    // and a Nikon file, counted in the total alone.
    let file = |make: &str, model: &str, on: Option<bool>| {
        let mut settings = CameraSettings::default();
        if let Some(on) = on {
            settings = settings.with_auto_iso(on);
        }
        Metadata::default()
            .with_camera(
                Camera::default()
                    .with_recorded_make(make)
                    .with_recorded_model(model),
            )
            .with_camera_settings(settings)
    };
    let mut tally = SettingsTally::default();
    for metadata in [
        file("SONY", "ILCE-7M2", Some(true)),
        file("SONY", "ILCE-7M2", Some(true)),
        file("SONY", "ILCE-7M2", Some(false)),
        file("SONY", "ILCE-6700", Some(true)),
        file("SONY", "ILCE-9", None),
        file("NIKON CORPORATION", "NIKON Z 9", Some(true)),
    ] {
        tally.record(&metadata);
    }
    assert_eq!((tally.auto_iso, tally.auto_iso_on), (5, 4));
    assert_eq!((tally.sony_auto_iso, tally.sony_auto_iso_on), (4, 3));
    assert_eq!(tally.sony_auto_iso_bodies.len(), 2);
}

#[test]
fn the_settings_tally_counts_the_makernote_settings() {
    use raw_files::{
        AfFineTune, Bracketing, CameraSettings, FocusAreaMode, FocusMode, ImageArea, RawImageSize,
        ReleaseMode, Shutter, SignedRational, Stabilization, StabilizationMode, WhiteBalance,
        WhiteBalanceFineTune,
    };

    let shift = |numerator, denominator| SignedRational {
        numerator,
        denominator,
    };
    let zero = shift(0, 4);
    let towards_amber = WhiteBalanceFineTune::new(shift(-24, 4), zero);
    // Three files with a color temperature each, neither the first the
    // lowest nor the highest, so that both ends of the range must move;
    // the first two with the same shift, the third with another; the
    // electronic front curtain setting on, off and on, so that on and off
    // differ in count. A fourth file has none of the settings.
    let first = CameraSettings::default()
        .with_white_balance(
            WhiteBalance::default()
                .with_color_temperature(4_000)
                .with_fine_tune(towards_amber),
        )
        .with_electronic_front_curtain_setting(true)
        .with_shutter(Shutter::Mechanical)
        .with_image_area(ImageArea::ApsC)
        .with_raw_image_size(RawImageSize::Small)
        .with_focus_area_mode(FocusAreaMode::Auto)
        .with_focus_mode(FocusMode::Continuous)
        .with_af_fine_tune(AfFineTune::on().with_value(-3).with_tele_value(2))
        .with_stabilization(Stabilization::on().with_mode(StabilizationMode::Sport))
        .with_auto_iso(true)
        .with_exposure_fine_tune(shift(-3, 6))
        .with_release_mode(ReleaseMode::Continuous)
        .with_bracketing(Bracketing::Off)
        .with_daylight_saving_time(true);
    let second = CameraSettings::default()
        .with_white_balance(
            WhiteBalance::default()
                .with_color_temperature(3_050)
                .with_fine_tune(towards_amber),
        )
        .with_electronic_front_curtain_setting(false)
        .with_focus_area_mode(FocusAreaMode::Zone)
        .with_focus_mode(FocusMode::Continuous)
        .with_af_fine_tune(AfFineTune::off())
        .with_stabilization(Stabilization::on())
        .with_auto_iso(false)
        .with_exposure_fine_tune(shift(0, 6))
        .with_release_mode(ReleaseMode::Continuous)
        .with_bracketing(Bracketing::WhiteBalance)
        .with_daylight_saving_time(false);
    let third = CameraSettings::default()
        .with_white_balance(
            WhiteBalance::default()
                .with_color_temperature(5_200)
                .with_fine_tune(WhiteBalanceFineTune::new(zero, zero)),
        )
        .with_electronic_front_curtain_setting(true)
        .with_focus_area_mode(FocusAreaMode::Auto)
        .with_focus_mode(FocusMode::Manual)
        .with_af_fine_tune(AfFineTune::off())
        .with_stabilization(Stabilization::off())
        .with_auto_iso(false)
        .with_release_mode(ReleaseMode::Single)
        .with_daylight_saving_time(false);
    let fourth = CameraSettings::default();
    let mut tally = SettingsTally::default();
    for settings in [first, second, third, fourth.clone()] {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!(tally.color_temperature, 3);
    assert_eq!(tally.color_temperature_range, Some((3_050, 5_200)));

    assert_eq!(tally.fine_tune, 3);
    assert_eq!(
        tally.fine_tunes,
        BTreeMap::from([(((-24, 4), (0, 4)), 2), (((0, 4), (0, 4)), 1)])
    );

    assert_eq!(tally.electronic_front_curtain, 3);
    assert_eq!(tally.electronic_front_curtain_on, 2);

    assert_eq!(
        (tally.shutter, tally.image_area, tally.raw_image_size),
        (1, 1, 1)
    );
    assert_eq!(tally.shutters, BTreeMap::from([("Mechanical", 1)]));
    assert_eq!(tally.image_areas, BTreeMap::from([("APS-C", 1)]));
    assert_eq!(tally.raw_image_sizes, BTreeMap::from([("Small", 1)]));

    // The AF-area mode: two files in auto area, one in zone, one with
    // none; the focus mode, two in continuous AF and one in manual
    // focus; AF fine-tune on one file, a zoom tuned at both ends, and off
    // on two.
    assert_eq!(tally.focus_area_mode, 3);
    assert_eq!(
        tally.focus_area_modes,
        BTreeMap::from([("Auto area", 2), ("Zone", 1)])
    );
    assert_eq!(tally.focus_mode, 3);
    assert_eq!(
        tally.focus_modes,
        BTreeMap::from([("Continuous AF", 2), ("Manual focus", 1)])
    );
    assert_eq!(
        (
            tally.af_fine_tune,
            tally.af_fine_tune_on,
            tally.af_fine_tune_tele
        ),
        (3, 1, 1)
    );

    // Stabilization on two files, one in sport mode and one with no mode,
    // and off on one; auto ISO on one of three; the exposure fine-tuning
    // on two, one of them zero; the release mode continuous on two and a
    // single frame on one; the bracketing off on one and white balance on
    // one; daylight saving time on one of three.
    assert_eq!((tally.stabilization, tally.stabilization_on), (3, 2));
    assert_eq!(tally.stabilization_modes, BTreeMap::from([("Sport", 1)]));
    assert_eq!((tally.auto_iso, tally.auto_iso_on), (3, 1));
    assert_eq!(
        (tally.exposure_fine_tune, tally.exposure_fine_tune_not_zero),
        (2, 1)
    );
    assert_eq!(tally.release_mode, 3);
    assert_eq!(
        tally.release_modes,
        BTreeMap::from([("Continuous", 2), ("Single frame", 1)])
    );
    assert_eq!(tally.bracketing, 2);
    assert_eq!(
        tally.bracketings,
        BTreeMap::from([("Off", 1), ("White balance", 1)])
    );
    assert_eq!(
        (tally.daylight_saving_time, tally.daylight_saving_time_on),
        (3, 1)
    );

    // Files without a color temperature leave the range empty.
    let mut without_color_temperature = SettingsTally::default();
    without_color_temperature.record(&Metadata::default().with_camera_settings(fourth));
    assert_eq!(without_color_temperature.color_temperature, 0);
    assert_eq!(without_color_temperature.color_temperature_range, None);
}

#[test]
fn the_settings_tally_counts_what_the_table_of_bodies_gave() {
    // Committed files: the D600's FX frame, crop code 0 and no
    // ImageSizeRAW, both from the table; its DX frame, crop code 2, the
    // raw size alone from the table; its JPEG, the image area alone; and a
    // Z 9 file, whose tags give both.
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let cases = [
        ("nikon-d600/frame-01.nef", (1, 1)),
        ("nikon-d600/frame-49.nef", (0, 1)),
        ("nikon-d600/frame-04.jpg", (1, 0)),
        ("nikon-z9-dx.nef", (0, 0)),
    ];
    let mut total = SettingsTally::default();
    for (name, from_table) in cases {
        let file = CameraFile::open(fixtures.join(name)).unwrap();
        let settings = file.metadata().camera_settings();
        assert!(settings.image_area().is_some(), "{name}");
        let mut tally = SettingsTally::default();
        tally.record_table(&file);
        total.record_table(&file);
        assert_eq!(
            (tally.image_area_from_table, tally.raw_image_size_from_table),
            from_table,
            "{name}"
        );
    }
    assert_eq!(
        (total.image_area_from_table, total.raw_image_size_from_table),
        (2, 2)
    );
}

#[test]
fn the_settings_tally_counts_the_flash() {
    use raw_files::{CameraSettings, Flash, FlashControl, FlashSource, FlashSync, SignedRational};

    let ev = |numerator, denominator| SignedRational {
        numerator,
        denominator,
    };
    // A flash unit that fired, everything recorded; a built-in flash with
    // red-eye reduction, its return light not detected, a compensation of
    // zero; a flash that did not fire, with a sync alone; and a file with
    // no flash.
    let unit = Flash::fired()
        .with_return_light(true)
        .with_source(FlashSource::External)
        .with_control(FlashControl::Manual)
        .with_sync(FlashSync::RearCurtain)
        .with_compensation(ev(-2, 6));
    let built_in = Flash::fired()
        .with_red_eye_reduction(true)
        .with_return_light(false)
        .with_source(FlashSource::BuiltIn)
        .with_control(FlashControl::Ttl)
        .with_sync(FlashSync::FrontCurtain)
        .with_compensation(ev(0, 6));
    let not_fired = Flash::not_fired().with_sync(FlashSync::FrontCurtain);
    let mut tally = SettingsTally::default();
    for flash in [Some(unit), Some(built_in), Some(not_fired), None] {
        let settings = match flash {
            Some(flash) => CameraSettings::default().with_flash(flash),
            None => CameraSettings::default(),
        };
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!((tally.flash, tally.flash_fired), (3, 2));
    assert_eq!(tally.flash_red_eye_reduction, 1);
    assert_eq!(
        (tally.flash_return_light, tally.flash_return_light_detected),
        (2, 1)
    );
    assert_eq!(tally.flash_source, 2);
    assert_eq!(
        tally.flash_sources,
        BTreeMap::from([("Built-in", 1), ("External", 1)])
    );
    assert_eq!(tally.flash_control, 2);
    assert_eq!(
        tally.flash_controls,
        BTreeMap::from([("Manual", 1), ("TTL", 1)])
    );
    assert_eq!(tally.flash_sync, 3);
    assert_eq!(
        tally.flash_syncs,
        BTreeMap::from([("Front curtain", 2), ("Rear curtain", 1)])
    );
    assert_eq!(
        (tally.flash_compensation, tally.flash_compensation_not_zero),
        (2, 1)
    );
}

#[test]
fn the_settings_tally_counts_the_image_quality_and_the_white_balance_parts() {
    use raw_files::{
        CameraSettings, FluorescentLamp, JpegCompression, JpegQuality, RawCompression, WhiteBalance,
    };

    // Two lossless 14-bit raw files, one from preset slot 1; a 12-bit
    // raw file with no compression the library names; a Nikon JPEG, fine
    // and compressed for quality, under a cool white lamp; a Sony JPEG,
    // extra fine, from preset slot 1 too; and a file with none of these.
    let lossless = CameraSettings::default()
        .with_raw_bit_depth(14)
        .with_raw_compression(RawCompression::Lossless);
    let files = [
        lossless
            .clone()
            .with_white_balance(WhiteBalance::default().with_preset_slot(1)),
        lossless,
        CameraSettings::default().with_raw_bit_depth(12),
        CameraSettings::default()
            .with_jpeg_quality(JpegQuality::Fine)
            .with_jpeg_compression(JpegCompression::OptimalQuality)
            .with_white_balance(
                WhiteBalance::default().with_fluorescent_lamp(FluorescentLamp::CoolWhite),
            ),
        CameraSettings::default()
            .with_jpeg_quality(JpegQuality::ExtraFine)
            .with_white_balance(WhiteBalance::default().with_preset_slot(1)),
        CameraSettings::default(),
    ];
    let mut tally = SettingsTally::default();
    for settings in files {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!(tally.raw_bit_depth, 3);
    assert_eq!(tally.raw_bit_depths, BTreeMap::from([(12, 1), (14, 2)]));
    assert_eq!(tally.raw_compression, 2);
    assert_eq!(
        tally.raw_compressions,
        BTreeMap::from([("Lossless compressed", 2)])
    );
    assert_eq!(tally.jpeg_quality, 2);
    assert_eq!(
        tally.jpeg_qualities,
        BTreeMap::from([("Extra fine", 1), ("Fine", 1)])
    );
    assert_eq!(tally.jpeg_compression, 1);
    assert_eq!(
        tally.jpeg_compressions,
        BTreeMap::from([("Optimal quality", 1)])
    );
    assert_eq!(tally.preset_slot, 2);
    assert_eq!(tally.preset_slots, BTreeMap::from([(1, 2)]));
    assert_eq!(tally.fluorescent_lamp, 1);
    assert_eq!(
        tally.fluorescent_lamps,
        BTreeMap::from([("Cool white fluorescent", 1)])
    );
}

#[test]
fn the_settings_tally_counts_exifs_processing_values() {
    use raw_files::{
        CameraSettings, Contrast, GainControl, Saturation, SceneCaptureType, Sharpness,
    };

    // A Nikon file of the Picture Control Landscape, processed hard and
    // marked custom, with a high gain up; a file of every normal value;
    // a phone's file whose scene and rendering codes Exif reserves, so
    // that it gives only its directions; and a file with none of them.
    let files = [
        CameraSettings::default()
            .with_contrast(Contrast::Hard)
            .with_saturation(Saturation::High)
            .with_sharpness(Sharpness::Hard)
            .with_scene_capture_type(SceneCaptureType::Landscape)
            .with_custom_rendered(true)
            .with_gain_control(GainControl::HighGainUp),
        CameraSettings::default()
            .with_contrast(Contrast::Normal)
            .with_saturation(Saturation::Normal)
            .with_sharpness(Sharpness::Normal)
            .with_scene_capture_type(SceneCaptureType::Standard)
            .with_custom_rendered(false)
            .with_gain_control(GainControl::NoAdjustment),
        CameraSettings::default()
            .with_contrast(Contrast::Normal)
            .with_saturation(Saturation::Low)
            .with_sharpness(Sharpness::Soft),
        CameraSettings::default(),
    ];
    let mut tally = SettingsTally::default();
    for settings in files {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }

    assert_eq!(tally.contrast, 3);
    assert_eq!(
        tally.contrasts,
        BTreeMap::from([("Hard", 1), ("Normal", 2)])
    );
    assert_eq!(tally.saturation, 3);
    assert_eq!(
        tally.saturations,
        BTreeMap::from([("High", 1), ("Low", 1), ("Normal", 1)])
    );
    assert_eq!(tally.sharpness, 3);
    assert_eq!(
        tally.sharpnesses,
        BTreeMap::from([("Hard", 1), ("Normal", 1), ("Soft", 1)])
    );
    assert_eq!(tally.scene_capture_type, 2);
    assert_eq!(
        tally.scene_capture_types,
        BTreeMap::from([("Landscape", 1), ("Standard", 1)])
    );
    assert_eq!((tally.custom_rendered, tally.custom_rendered_on), (2, 1));
    assert_eq!(tally.gain_control, 2);
    assert_eq!(
        tally.gain_controls,
        BTreeMap::from([("High gain up", 1), ("None", 1)])
    );
}

#[test]
fn the_metadata_tally_counts_the_makers_and_the_names() {
    // Two Nikon bodies, one with a name and one without; a Sony body with
    // a name; a Make that names no maker, with a Model; a Model alone,
    // which gives neither a maker nor a name; and a file with neither.
    let cameras = [
        Camera::default()
            .with_recorded_make("NIKON CORPORATION")
            .with_recorded_model("NIKON Z 9"),
        Camera::default()
            .with_recorded_make("NIKON CORPORATION")
            .with_recorded_model("NIKON D7200"),
        Camera::default()
            .with_recorded_make("SONY")
            .with_recorded_model("ILCE-7M2"),
        Camera::default()
            .with_recorded_make("Sony")
            .with_recorded_model("ILCE-7M2"),
        Camera::default().with_recorded_model("NIKON Z 9"),
        Camera::default(),
    ];
    let mut tally = MetadataTally::default();
    for camera in cameras {
        tally.record(&Metadata::default().with_camera(camera));
    }
    assert_eq!(tally.makers, BTreeMap::from([("Nikon", 2), ("Sony", 1)]));
    assert_eq!(tally.make_without_maker, 1);
    assert_eq!(tally.model, 2);
    assert_eq!(tally.recorded_model_without_model, 3);
    assert_eq!((tally.recorded_make, tally.recorded_model), (4, 5));
    assert_eq!(tally.display_name_not_by_rule, 0);
}

#[test]
fn the_metadata_tally_counts_the_lens_identifiers_by_kind() {
    let camera = |model: &str| Camera::default().with_recorded_model(model);
    let files = [
        // One lens on two bodies, and another on one of them.
        ("D600", Some(LensIdentifier::NikonF([1; 8]))),
        ("D7200", Some(LensIdentifier::NikonF([1; 8]))),
        ("D600", Some(LensIdentifier::NikonF([2; 8]))),
        // One number in three kinds.
        ("Z 9", Some(LensIdentifier::NikonZ(1))),
        ("ILCE-9", Some(LensIdentifier::SonyE(1))),
        ("DSLR-A100", Some(LensIdentifier::SonyA(1))),
        ("D1", None),
    ];
    let mut tally = MetadataTally::default();
    for (model, identifier) in files {
        let lens = match identifier {
            Some(identifier) => Lens::default().with_identifier(identifier),
            None => Lens::default(),
        };
        tally.record(
            &Metadata::default()
                .with_camera(camera(model))
                .with_lens(lens),
        );
    }
    let counts: Vec<_> = tally
        .lens_identifiers
        .iter()
        .map(|(kind, count)| {
            (
                *kind,
                count.files,
                count.bodies.len(),
                count.identifiers.len(),
            )
        })
        .collect();
    assert_eq!(
        counts,
        [
            ("Nikon F", 3, 2, 2),
            ("Nikon Z", 1, 1, 1),
            ("Sony A", 1, 1, 1),
            ("Sony E", 1, 1, 1),
        ]
    );
    // A lens with an identifier alone is a lens.
    assert_eq!(tally.lens, 6);
}

#[test]
fn the_metadata_tally_counts_the_menu_settings_and_their_bodies() {
    // The bank, named, then the flash sync speed, not named.
    let bank = MenuSetting::new(
        MenuItem::ShootingMenuBank,
        1,
        MenuSettingOrigin::SettingsRecord,
    )
    .with_value_name("A");
    let speed = MenuSetting::new(
        MenuItem::FlashSyncSpeed,
        4,
        MenuSettingOrigin::SettingsRecord,
    );
    let settings = |count: usize| {
        [bank.clone(), speed.clone()]
            .into_iter()
            .take(count)
            .fold(MenuSettings::default(), MenuSettings::with_setting)
    };
    let files = [("D6", 2), ("D6", 2), ("Z 6", 1), ("Z 9", 0)];
    let mut tally = MetadataTally::default();
    for (model, count) in files {
        tally.record(
            &Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_menu_settings(settings(count)),
        );
    }
    let menu = &tally.menu_settings;
    assert_eq!((menu.files, menu.bodies.len()), (3, 2));
    assert_eq!((menu.settings, menu.named), (5, 3));
    assert_eq!(menu.by_settings, BTreeMap::from([(1, 1), (2, 2)]));
    assert_eq!(
        menu.by_origin,
        BTreeMap::from([(MenuSettingOrigin::SettingsRecord, 3)])
    );
    assert_eq!(menu.two_origins, 0);
}

#[test]
fn the_metadata_tally_counts_the_menu_settings_by_origin_and_a_list_of_two_origins() {
    let setting = |item, origin| MenuSetting::new(item, 0, origin);
    let list = |origins: &[MenuSettingOrigin]| {
        let items = [MenuItem::ShootingMenuBank, MenuItem::FlashSyncSpeed];
        items
            .into_iter()
            .zip(origins)
            .fold(MenuSettings::default(), |list, (item, &origin)| {
                list.with_setting(setting(item, origin))
            })
    };
    let record = MenuSettingOrigin::SettingsRecord;
    let block = MenuSettingOrigin::MenuBlock;
    // A record's list, two block's lists, and a list of both, which the
    // corpus check refuses.
    let lists = [
        list(&[record, record]),
        list(&[block, block]),
        list(&[block]),
        list(&[record, block]),
    ];
    let mut tally = MetadataTally::default();
    for settings in lists {
        tally.record(&Metadata::default().with_menu_settings(settings));
    }
    let menu = &tally.menu_settings;
    assert_eq!(menu.files, 4);
    assert_eq!(menu.by_origin, BTreeMap::from([(record, 1), (block, 2)]));
    assert_eq!(menu.two_origins, 1);
    let mut output = String::new();
    let tally = Tally {
        metadata: tally,
        ..Tally::default()
    };
    report(&mut output, &BTreeMap::from([(Format::Nef, tally)]), 0, 0)
        .expect("writing to a String never fails");
    let line = "files with menu settings, by origin: {Settings record: 1, Menu block: 2}, \
                files whose menu settings have two origins: 1";
    assert!(output.contains(line), "{output}");
}

#[test]
fn the_metadata_tally_counts_the_menu_blocks_and_their_bodies_and_firmware() {
    let one = MenuSettings::default().with_setting(MenuSetting::new(
        MenuItem::ShootingMenuBank,
        0,
        MenuSettingOrigin::MenuBlock,
    ));
    let files = [
        // Read, refused, read at a measured firmware; one left out; one
        // read on another body; a body that writes no block.
        ("NIKON Z 9", "Ver.05.30", true),
        ("NIKON Z 9", "Ver.05.30", false),
        ("NIKON Z 9", "Ver.05.30", true),
        ("NIKON Z 9", "Ver.05.20", false),
        ("NIKON Z 8", "Ver.01.00", true),
        ("NIKON Z 6_2", "Ver.01.00", true),
    ];
    let mut tally = MetadataTally::default();
    for (model, software, read) in files {
        let settings = if read {
            one.clone()
        } else {
            MenuSettings::default()
        };
        tally.record(
            &Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_software(software)
                .with_menu_settings(settings),
        );
    }
    let menu = &tally.menu_settings;
    assert_eq!(menu.menu_blocks, [3, 1, 1]);
    assert_eq!(menu.menu_block_firmware.len(), 3);
}

#[test]
fn the_metadata_tally_counts_diffraction_compensation_and_where_it_disagrees() {
    let item = |value: i64| {
        MenuSettings::default().with_setting(MenuSetting::new(
            MenuItem::DiffractionCompensation,
            value,
            MenuSettingOrigin::MenuBlock,
        ))
    };
    let set = |setting: DiffractionCompensation| {
        CameraSettings::default().with_diffraction_compensation(setting)
    };
    let files = [
        // On twice and off once, each from its item; a code that gives
        // none; then an "off" with no list, an "on" beside a 0 and no
        // value beside a 1, which disagree.
        ("NIKON Z 9", item(1), set(DiffractionCompensation::On)),
        ("NIKON Z 9", item(1), set(DiffractionCompensation::On)),
        ("NIKON Z 8", item(0), set(DiffractionCompensation::Off)),
        ("NIKON Z 8", item(2), CameraSettings::default()),
        (
            "NIKON D6",
            MenuSettings::default(),
            set(DiffractionCompensation::Off),
        ),
        ("NIKON Z6_3", item(0), set(DiffractionCompensation::On)),
        ("NIKON Z6_3", item(1), CameraSettings::default()),
        // A 1 of another place, which counts its codes apart, and no
        // value: they agree, since the setting is read from a block alone.
        (
            "NIKON D6",
            MenuSettings::default().with_setting(MenuSetting::new(
                MenuItem::DiffractionCompensation,
                1,
                MenuSettingOrigin::SettingsRecord,
            )),
            CameraSettings::default(),
        ),
    ];
    let mut tally = MetadataTally::default();
    for (model, menu, settings) in files {
        tally.record(
            &Metadata::default()
                .with_camera(Camera::default().with_recorded_model(model))
                .with_menu_settings(menu)
                .with_camera_settings(settings),
        );
    }
    let menu = &tally.menu_settings;
    let counts: Vec<_> = menu
        .diffraction
        .iter()
        .map(|(setting, &files)| (setting.name(), files))
        .collect();
    assert_eq!(counts, [("Off", 2), ("On", 3)]);
    assert_eq!(menu.diffraction_bodies.len(), 4);
    assert_eq!(menu.diffraction_disagrees, 3);
}

/// A recorded Model, Software, serial number and lens model that no other
/// text of the test holds, so that any of them found in the output was
/// printed from a file.
const MARKED_MODEL: &str = "Model-4f1c9e";
const MARKED_SOFTWARE: &str = "Software-b37a02";
const MARKED_SERIAL: &str = "Serial-9d06e5";
const MARKED_LENS: &str = "Lens-60c2d8";

#[test]
fn the_output_holds_no_text_a_file_records() {
    // The files:
    // - a Sony file with auto ISO and an APS-C capture setting;
    // - a Nikon file with a diffraction compensation;
    // - two files of a Z 9, a body that writes a menu block, which is
    //   counted only on those bodies, so the Z 9's own Model is looked
    //   for too.
    // All have the marked Software, serial number and lens model, and the
    // first two the marked Model. Each has a capture time, a shutter count
    // and a roll on a turned picture. The tally of the counts keeps each
    // camera's Make, Model and serial number, and the Z 9's two files give
    // a step, so a row of the counts in capture order is printed. The
    // tally of the roll keeps each body's Make and Model.
    let file = |make: &str, model: &str, count: u8| {
        let time = DateTime::new(2024, 5, 1, 8, 20, count).unwrap();
        Metadata::default()
            .with_camera(
                Camera::default()
                    .with_recorded_make(make)
                    .with_recorded_model(model)
                    .with_serial_number(MARKED_SERIAL),
            )
            .with_lens(Lens::default().with_recorded_model(MARKED_LENS))
            .with_software(MARKED_SOFTWARE)
            .with_capture_time(time)
            .with_orientation(Orientation::Rotate270)
            .with_camera_state(rolled(90).with_shutter_count(u32::from(count)))
    };
    let sony = file("SONY", MARKED_MODEL, 1)
        .with_raw_size(Size {
            width: 3936,
            height: 2624,
        })
        .with_camera_settings(
            CameraSettings::default()
                .with_auto_iso(true)
                .with_aps_c_capture_setting(ApsCCapture::On),
        );
    let nikon = file("NIKON CORPORATION", MARKED_MODEL, 2)
        .with_menu_settings(MenuSettings::default().with_setting(MenuSetting::new(
            MenuItem::DiffractionCompensation,
            1,
            MenuSettingOrigin::MenuBlock,
        )))
        .with_camera_settings(
            CameraSettings::default().with_diffraction_compensation(DiffractionCompensation::On),
        );
    let z9 = |count| file("NIKON CORPORATION", "NIKON Z 9", count);
    let mut tally = Tally::default();
    for metadata in [sony, nikon, z9(3), z9(4)] {
        tally.seen += 1;
        tally.opened += 1;
        tally.metadata.record(&metadata);
        tally.settings.record(&metadata);
        tally.focus.record(&metadata);
        tally.counts.record(&metadata, "file.nef");
        tally.state.record(&metadata);
    }
    assert_eq!(tally.counts.cameras.len(), 3);
    assert_eq!(tally.state.turned.len(), 3);
    let mut output = String::new();
    report(&mut output, &BTreeMap::from([(Format::Nef, tally)]), 0, 0)
        .expect("writing to a String never fails");

    for text in [
        MARKED_MODEL,
        MARKED_SOFTWARE,
        MARKED_SERIAL,
        MARKED_LENS,
        "NIKON Z 9",
        "SONY",
        "NIKON CORPORATION",
    ] {
        assert!(
            !output.contains(text),
            "the output holds the recorded text {text:?}:\n{output}"
        );
    }
    // The lines that keep a body to count counted the files, so the test
    // above looked where a Model, a firmware or a serial number would
    // have been.
    for line in [
        "Sony files with auto ISO: 1, of which on: 1, bodies: 1",
        "files with an APS-C capture setting: 1, of which on: 1, \
         by setting and raw width: {on 3936: 1}, bodies: 1",
        "files with a diffraction compensation, by setting: {On: 1}, bodies: 1,",
        "menu blocks, files read / left out / with no list: 0 / 2 / 0, \
         pairs of body and firmware: 1",
        "Nikon: 2 cameras, 0 of at least 20 steps, 1 rises",
    ] {
        assert!(output.contains(line), "no line {line:?} in:\n{output}");
    }
}

#[test]
fn the_metadata_tally_counts_the_named_lenses_by_maker() {
    let files = [
        // A lens the table names, twice; a Sigma it names; one it does not.
        LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]),
        LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]),
        LensIdentifier::NikonF([0x9E, 0x38, 0x11, 0x29, 0x34, 0x3C, 0x4B, 0x06]),
        LensIdentifier::NikonF([1; 8]),
        // An E-mount lens it names, and an A-mount number, which it never
        // names.
        LensIdentifier::SonyE(32824),
        LensIdentifier::SonyA(32824),
    ];
    let mut tally = MetadataTally::default();
    for identifier in files {
        tally.record(&Metadata::default().with_lens(Lens::default().with_identifier(identifier)));
    }
    let makers: Vec<_> = tally
        .lens_makers
        .iter()
        .map(|(&maker, &files)| (maker, files))
        .collect();
    assert_eq!(makers, [("Nikon", 2), ("Sigma", 1), ("Sony", 1)]);
    let without_name: Vec<_> = tally
        .lens_identifiers
        .iter()
        .map(|(&kind, count)| (kind, count.without_name()))
        .collect();
    // Of the three F-mount identifiers that differ, one has no name.
    assert_eq!(without_name, [("Nikon F", 1), ("Sony A", 1), ("Sony E", 0)]);
}

/// A 50 mm f/1.4 lens's range, with the identifier and model given.
fn fifty(identifier: Option<LensIdentifier>, model: Option<&str>) -> Lens {
    let fraction = |n, d| Rational::new(n, d).unwrap();
    let mut lens = Lens::default()
        .with_min_focal_length(fraction(500, 10))
        .with_max_focal_length(fraction(500, 10))
        .with_f_number_at_min_focal_length(fraction(14, 10))
        .with_f_number_at_max_focal_length(fraction(14, 10));
    if let Some(identifier) = identifier {
        lens = lens.with_identifier(identifier);
    }
    if let Some(model) = model {
        lens = lens.with_recorded_model(model);
    }
    lens
}

#[test]
fn the_metadata_tally_counts_where_each_lens_text_comes_from() {
    let named = LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA2, 0x06]);
    let unnamed = LensIdentifier::NikonF([0xA0, 0x54, 0x50, 0x50, 0x0C, 0x0C, 0xA3, 0x06]);
    let nikon = Camera::default().with_recorded_make("NIKON CORPORATION");
    let sony = Camera::default().with_recorded_make("SONY");
    let files = [
        // A named lens, with and without a model; a model; a built text;
        // and nothing.
        (nikon.clone(), fifty(Some(named), Some("50mm f/1.4G"))),
        (nikon.clone(), fifty(Some(named), None)),
        (nikon.clone(), fifty(Some(unnamed), Some("50mm f/1.4G"))),
        (nikon.clone(), fifty(Some(unnamed), None)),
        (nikon.clone(), Lens::default()),
        // A Sony body's fixed lens, and an A-mount number alone; a body
        // whose maker the library does not recognize.
        (sony.clone(), fifty(None, None)),
        (
            sony,
            Lens::default().with_identifier(LensIdentifier::SonyA(24)),
        ),
        (Camera::default(), fifty(None, Some("x"))),
    ];
    let mut tally = MetadataTally::default();
    for (camera, lens) in files {
        tally.record(&Metadata::default().with_camera(camera).with_lens(lens));
    }
    assert_eq!(
        tally.lens_texts,
        BTreeMap::from([
            ("Nikon", [2, 1, 1, 1]),
            ("Sony", [0, 0, 1, 1]),
            (NO_MAKER, [0, 1, 0, 0]),
        ])
    );
    // The two F-mount files with a model: the named lens's is compared
    // too, and both agree.
    assert_eq!(tally.lens_built_text_compared, 2);
    assert_eq!(tally.lens_built_text_differs, 0);
}

#[test]
fn the_metadata_tally_counts_a_built_text_that_differs_from_the_model() {
    let mut tally = MetadataTally::default();
    let files = [
        // Lens type 6 builds `50mm f/1.4G`; type 2 builds a D.
        fifty(
            Some(LensIdentifier::NikonF([1, 0, 0, 0, 0, 0, 0, 6])),
            Some("50mm f/1.4G"),
        ),
        fifty(
            Some(LensIdentifier::NikonF([1, 0, 0, 0, 0, 0, 0, 2])),
            Some("50mm f/1.4G"),
        ),
        // A model with another identifier, or none, is not compared.
        fifty(Some(LensIdentifier::NikonZ(1)), Some("x")),
        fifty(None, Some("x")),
        // Nor is an F-mount lens with no whole range.
        Lens::default()
            .with_identifier(LensIdentifier::NikonF([1; 8]))
            .with_recorded_model("x"),
    ];
    for lens in files {
        tally.record(&Metadata::default().with_lens(lens));
    }
    assert_eq!(
        (
            tally.lens_built_text_compared,
            tally.lens_built_text_differs
        ),
        (2, 1)
    );
}

#[test]
fn the_metadata_tally_counts_each_authorship_text() {
    // Each text alone, the owner among them; a file with all eight; and a
    // file with none.
    let alone = [
        Authorship::default().with_artist("Claude Monet"),
        Authorship::default().with_copyright("Copyright Claude Monet"),
        Authorship::default().with_photographer("Camille Pissarro"),
        Authorship::default().with_editor("Alfred Sisley"),
        Authorship::default().with_title("Impression, soleil levant"),
        Authorship::default().with_description("The port of Le Havre"),
        Authorship::default().with_comment("Painted at dawn"),
    ];
    let all = Authorship::default()
        .with_artist("Claude Monet")
        .with_copyright("Copyright Claude Monet")
        .with_photographer("Camille Pissarro")
        .with_editor("Alfred Sisley")
        .with_title("Impression, soleil levant")
        .with_description("The port of Le Havre")
        .with_comment("Painted at dawn");
    let owner = Camera::default().with_owner_name("Paul Cézanne");
    let mut tally = MetadataTally::default();
    for authorship in alone {
        tally.record(&Metadata::default().with_authorship(authorship));
    }
    tally.record(&Metadata::default().with_camera(owner.clone()));
    tally.record(&Metadata::default().with_authorship(all).with_camera(owner));
    tally.record(&Metadata::default());
    assert_eq!(tally.authorship, [2; 8]);
}

#[test]
fn the_metadata_tally_counts_a_location_and_each_of_its_parts() {
    // A made-up position: the Eiffel Tower's.
    let fraction = |numerator, denominator| Rational::new(numerator, denominator).unwrap();
    let position = Location::new(
        Latitude::north(fraction(48, 1), fraction(514_933, 10_000), fraction(0, 1)).unwrap(),
        Longitude::east(fraction(2, 1), fraction(176_700, 10_000), fraction(0, 1)).unwrap(),
    );
    let altitude = Altitude::above(fraction(35, 1)).unwrap();
    let time = DateTime::new(2024, 5, 1, 8, 20, 30)
        .and_then(|time| time.with_offset_minutes(0))
        .unwrap();
    let direction = Direction::new(fraction(275, 1), North::Magnetic).unwrap();
    // A different number of files for each part, so that a part counted
    // in another's place shows: the datum on four files, the direction on
    // three, the time on two, the altitude on one; then the position alone
    // and a file without a location.
    let with_datum = position.with_map_datum("WGS-84");
    let with_direction = with_datum.clone().with_image_direction(direction);
    let with_time = with_direction.clone().with_time(time);
    let with_altitude = with_time.clone().with_altitude(altitude);
    let mut tally = MetadataTally::default();
    for location in [
        with_altitude,
        with_time,
        with_direction,
        with_datum,
        Location::new(
            Latitude::south(fraction(33, 1), fraction(51, 1), fraction(25, 1)).unwrap(),
            Longitude::east(fraction(151, 1), fraction(12, 1), fraction(55, 1)).unwrap(),
        ),
    ] {
        tally.record(&Metadata::default().with_location(location));
    }
    tally.record(&Metadata::default());
    assert_eq!(tally.location, [5, 1, 2, 3, 4]);
}

#[test]
fn the_metadata_tally_counts_the_digitized_times_and_those_that_differ() {
    // A digitized time equal to the capture time; one later; one on a file
    // without a capture time; and a file with a capture time alone.
    let taken = DateTime::new(2020, 7, 28, 16, 57, 7).unwrap();
    let stored = DateTime::new(2020, 8, 7, 16, 27, 4).unwrap();
    let mut tally = MetadataTally::default();
    for metadata in [
        Metadata::default()
            .with_capture_time(taken)
            .with_digitized_time(taken),
        Metadata::default()
            .with_capture_time(taken)
            .with_digitized_time(stored),
        Metadata::default().with_digitized_time(stored),
        Metadata::default().with_capture_time(taken),
    ] {
        tally.record(&metadata);
    }
    assert_eq!((tally.digitized_time, tally.digitized_time_differs), (3, 2));
}

/// Three points of a 39-point layout in a 6016 × 4016 frame, from the
/// record of the Nikon D600 in the NEF format notes: 1, the center, 13 and
/// 38, each with its 164 × 164 box.
static THREE_POINTS: [raw_files::FocusLayoutPoint; 3] = {
    use raw_files::FocusLayoutPoint;
    const BOX: Size = Size {
        width: 164,
        height: 164,
    };
    [
        FocusLayoutPoint::new(1, Point { x: 3008, y: 2007 }, BOX),
        FocusLayoutPoint::new(13, Point { x: 2768, y: 1503 }, BOX),
        FocusLayoutPoint::new(38, Point { x: 1812, y: 1705 }, BOX),
    ]
};

/// A list placed from a table in `frame`: one point for each number and
/// center of `points`, in their order, each with the 164 × 164 box, the
/// one at index `primary` the primary.
fn placed_list(frame: Size, points: &[(u16, Point)], primary: usize) -> FocusPoints {
    use raw_files::FocusPoint;
    let size = Size {
        width: 164,
        height: 164,
    };
    let mut list = FocusPoints::new(frame, FocusOrigin::Table).unwrap();
    for &(number, center) in points {
        list = list
            .with_point(FocusPoint::new(center).with_number(number).with_size(size))
            .unwrap();
    }
    list.with_primary_index(primary).unwrap()
}

#[test]
fn the_focus_tally_counts_the_lists_and_layouts_and_checks_them_against_each_other() {
    use raw_files::{Focus, FocusPoint};

    let full = Size {
        width: 6016,
        height: 4016,
    };
    let layout = FocusLayout::new("NIKON D600", full, &THREE_POINTS).unwrap();
    let d600 = || {
        Metadata::default()
            .with_camera(Camera::default().with_recorded_model("NIKON D600"))
            .with_focus_layout(layout)
    };
    // An auto-area shot naming points 13 and 38, the primary 38; a DX
    // shot naming 38 alone, in the 3936 × 2624 window of origin
    // (1040, 696); a recorded position on a body without a table; and a
    // shot of the body with a table that names no point.
    let auto_area = placed_list(
        full,
        &[
            (13, Point { x: 2768, y: 1503 }),
            (38, Point { x: 1812, y: 1705 }),
        ],
        1,
    );
    let window = Size {
        width: 3936,
        height: 2624,
    };
    let dx = placed_list(window, &[(38, Point { x: 772, y: 1009 })], 0);
    let recorded = Focus::new(full, Point { x: 343, y: 343 }, FocusOrigin::Recorded)
        .unwrap()
        .with_size(Size {
            width: 540,
            height: 540,
        })
        .unwrap();
    let files = [
        d600().with_focus_points(auto_area),
        d600().with_focus_points(dx),
        Metadata::default().with_focus(recorded),
        d600(),
    ];
    let mut tally = FocusTally::default();
    for metadata in &files {
        tally.record(metadata);
        tally.record_scaled(metadata, full);
    }

    assert_eq!((tally.with_point, tally.without_point), (3, 1));
    assert_eq!(
        tally.origins,
        BTreeMap::from([("Recorded", 1), ("Placed from a table", 2)])
    );
    assert_eq!((tally.with_list, tally.with_primary), (3, 3));
    assert_eq!(tally.list_sizes, BTreeMap::from([(1, 2), (2, 1)]));
    assert_eq!((tally.list_points, tally.numbered_points), (4, 3));
    assert_eq!(tally.single_placed, 1);
    assert_eq!(
        (tally.with_layout, tally.layout_sizes.clone()),
        (3, BTreeMap::from([(3, 3)]))
    );
    assert_eq!(tally.layout_without_point, 1);
    let failures = |tally: &FocusTally| {
        [
            tally.list_not_focus,
            tally.recorded_not_one_point,
            tally.placed_without_layout,
            tally.layout_not_for_model,
            tally.placed_not_from_layout,
            tally.list_outside_frame,
            tally.list_scaled_outside_frame,
        ]
    };
    assert_eq!(failures(&tally), [0; 7]);

    // Each of these breaks one rule, and is counted under it alone. The
    // rules of the points inside the frame and the preview cannot be
    // broken here: `FocusPoints::with_point` refuses such a point.
    let one = |center| [(38, center)];
    let at_38 = Point { x: 1812, y: 1705 };
    let unmarked = FocusPoints::new(full, FocusOrigin::Table)
        .unwrap()
        .with_point(FocusPoint::new(at_38).with_number(38).with_size(Size {
            width: 164,
            height: 164,
        }))
        .unwrap();
    let two_recorded = FocusPoints::new(full, FocusOrigin::Recorded)
        .unwrap()
        .with_point(FocusPoint::new(at_38))
        .unwrap()
        .with_point(FocusPoint::new(at_38))
        .unwrap()
        .with_primary_index(0)
        .unwrap();
    let numbered_recorded = FocusPoints::new(full, FocusOrigin::Recorded)
        .unwrap()
        .with_point(FocusPoint::new(at_38).with_number(38))
        .unwrap()
        .with_primary_index(0)
        .unwrap();
    let off_by_one = Point { x: 1813, y: 1705 };
    let out_of_order = placed_list(full, &[(38, at_38), (13, Point { x: 2768, y: 1503 })], 0);
    // A window whose difference from the frame is odd across, which no
    // origin gives.
    let odd_window = Size {
        width: 3937,
        height: 2624,
    };
    let broken: [(Metadata, usize); 9] = [
        (d600().with_focus_points(unmarked), 0),
        (Metadata::default().with_focus_points(two_recorded), 1),
        (Metadata::default().with_focus_points(numbered_recorded), 1),
        (
            Metadata::default().with_focus_points(placed_list(full, &one(at_38), 0)),
            2,
        ),
        (
            Metadata::default()
                .with_camera(Camera::default().with_recorded_model("NIKON D610"))
                .with_focus_layout(layout),
            3,
        ),
        (
            d600().with_focus_points(placed_list(full, &one(off_by_one), 0)),
            4,
        ),
        (d600().with_focus_points(out_of_order), 4),
        (
            d600().with_focus_points(placed_list(odd_window, &one(Point { x: 772, y: 1009 }), 0)),
            4,
        ),
        (
            d600().with_focus_points(
                FocusPoints::new(full, FocusOrigin::Table)
                    .unwrap()
                    .with_point(FocusPoint::new(at_38).with_size(Size {
                        width: 164,
                        height: 164,
                    }))
                    .unwrap()
                    .with_primary_index(0)
                    .unwrap(),
            ),
            4,
        ),
    ];
    for (index, (metadata, rule)) in broken.iter().enumerate() {
        let mut tally = FocusTally::default();
        tally.record(metadata);
        tally.record_scaled(metadata, full);
        let mut expected = [0; 7];
        expected[*rule] = 1;
        assert_eq!(failures(&tally), expected, "broken file {index}");
    }
}

#[test]
fn the_focus_tally_checks_the_placed_layout_against_the_layout_and_the_list() {
    use raw_files::FocusLayoutPoint;

    let full = Size {
        width: 6016,
        height: 4016,
    };
    let window = Size {
        width: 3936,
        height: 2624,
    };
    let layout = FocusLayout::new("NIKON D600", full, &THREE_POINTS).unwrap();
    let d600 = || {
        Metadata::default()
            .with_camera(Camera::default().with_recorded_model("NIKON D600"))
            .with_focus_layout(layout)
    };
    let box_164 = Size {
        width: 164,
        height: 164,
    };
    // The three points placed in `frame` at these centers, in that order.
    let placed = |frame: Size, centers: &[(u16, u32, u32)]| {
        let points = centers
            .iter()
            .map(|&(number, x, y)| FocusLayoutPoint::new(number, Point { x, y }, box_164))
            .collect();
        PlacedFocusLayout::new(frame, points).unwrap()
    };
    let on_full = placed(full, &[(1, 3008, 2007), (13, 2768, 1503), (38, 1812, 1705)]);
    let on_dx = placed(window, &[(1, 1968, 1311), (13, 1728, 807), (38, 772, 1009)]);
    // A window of 2536 by 2624, at the origin (1740, 696): point 38, at
    // 72 across, has its box cross the left edge, and is left out.
    let narrow = Size {
        width: 2536,
        height: 2624,
    };
    let on_narrow = placed(narrow, &[(1, 1268, 1311), (13, 1028, 807)]);
    let auto_area = placed_list(
        full,
        &[
            (13, Point { x: 2768, y: 1503 }),
            (38, Point { x: 1812, y: 1705 }),
        ],
        1,
    );
    let dx = placed_list(window, &[(38, Point { x: 772, y: 1009 })], 0);
    // An FX shot and a DX shot with their placed layouts, a shot in the
    // narrow window with no list, and a shot with a layout and no placed
    // layout.
    let files = [
        d600()
            .with_focus_points(auto_area.clone())
            .with_placed_focus_layout(on_full.clone()),
        d600()
            .with_focus_points(dx.clone())
            .with_placed_focus_layout(on_dx.clone()),
        d600().with_placed_focus_layout(on_narrow),
        d600(),
    ];
    let mut tally = FocusTally::default();
    for metadata in &files {
        tally.record(metadata);
        tally.record_scaled(metadata, full);
    }
    assert_eq!(tally.with_placed_layout, 3);
    assert_eq!(tally.placed_layout_sizes, BTreeMap::from([(2, 1), (3, 2)]));
    assert_eq!(
        tally.placed_layout_frames,
        BTreeMap::from([((2536, 2624), 1), ((3936, 2624), 1), ((6016, 4016), 1)])
    );
    assert_eq!(tally.layout_without_placed, 1);
    let failures = |tally: &FocusTally| {
        [
            tally.placed_layout_without_layout,
            tally.placed_layout_not_from_layout,
            tally.list_not_on_placed_layout,
            tally.placed_layout_scaled_outside_frame,
        ]
    };
    assert_eq!(failures(&tally), [0; 4]);

    // Each of these breaks one rule, and is counted under it alone. The
    // rule of the points inside the preview cannot be broken here:
    // `PlacedFocusLayout::scaled_to` keeps no point outside it.
    let broken: [(Metadata, usize); 7] = [
        (
            Metadata::default().with_placed_focus_layout(on_full.clone()),
            0,
        ),
        // A point of the layout missing, with its box inside the frame.
        (
            d600().with_placed_focus_layout(placed(full, &[(1, 3008, 2007), (38, 1812, 1705)])),
            1,
        ),
        // A center a pixel off.
        (
            d600().with_placed_focus_layout(placed(
                full,
                &[(1, 3008, 2007), (13, 2768, 1503), (38, 1813, 1705)],
            )),
            1,
        ),
        // A window whose difference from the frame is odd across.
        (
            d600().with_placed_focus_layout(placed(
                Size {
                    width: 3937,
                    height: 2624,
                },
                &[(1, 1968, 1311), (13, 1728, 807), (38, 772, 1009)],
            )),
            1,
        ),
        // The narrow window with a point 38, which it leaves out: at its
        // own center, 72 across, its box crosses the left edge, so here
        // it lies at 82, where no point of the layout lands.
        (
            d600().with_placed_focus_layout(placed(
                Size {
                    width: 2536,
                    height: 2624,
                },
                &[(1, 1268, 1311), (13, 1028, 807), (38, 82, 1009)],
            )),
            1,
        ),
        // A list placed from a table with no placed layout, and one in
        // another frame than the placed layout's.
        (d600().with_focus_points(auto_area), 2),
        (
            d600()
                .with_focus_points(dx)
                .with_placed_focus_layout(on_full),
            2,
        ),
    ];
    for (index, (metadata, rule)) in broken.iter().enumerate() {
        let mut tally = FocusTally::default();
        tally.record(metadata);
        tally.record_scaled(metadata, full);
        let mut expected = [0; 4];
        expected[*rule] = 1;
        assert_eq!(failures(&tally), expected, "broken file {index}");
    }
}

// The tests of `wholeness` and `main_image_end`, on JPEG files in
// miniature built here: run with every `cargo test`, since they need no
// folder of files.

/// A marker segment: `FF`, `code`, the two-byte length and `payload`.
fn segment(code: u8, payload: &[u8]) -> Vec<u8> {
    let len = u16::try_from(payload.len() + 2).expect("a payload of a segment's size");
    let mut bytes = vec![0xFF, code];
    bytes.extend_from_slice(&len.to_be_bytes());
    bytes.extend_from_slice(payload);
    bytes
}

/// An Exif segment's payload in miniature: its header, then a thumbnail
/// with a scan header and an end marker of its own, as a camera's holds.
const EXIF_WITH_THUMBNAIL: &[u8] = &[
    b'E', b'x', b'i', b'f', 0, 0, // the Exif header
    0xFF, 0xD8, 0xFF, 0xDA, 0x00, 0x02, 0x12, 0x34, 0xFF, 0xD9, // the thumbnail
];

/// A JPEG file in miniature: the start marker, an Exif segment holding a
/// thumbnail, a scan header, `scan` as the entropy-coded data, and the end
/// marker.
fn jpeg_file(scan: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xE1, EXIF_WITH_THUMBNAIL));
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(scan);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}

/// Where the scan header starts in the bytes of `jpeg_file`: after the
/// start marker and the Exif segment, its marker and length included.
const SCAN_HEADER_AT: usize = 2 + 4 + EXIF_WITH_THUMBNAIL.len();

/// Entropy-coded data in miniature.
const SCAN: &[u8] = &[0x12, 0x34, 0x56, 0x78];

/// `wholeness` of all of `bytes`, which are as long as expected.
fn wholeness_of(bytes: &[u8], format: Format) -> Wholeness {
    wholeness(bytes, bytes.len() as u64, format)
}

#[test]
fn a_whole_jpeg_file_is_whole() {
    assert_eq!(
        wholeness_of(&jpeg_file(SCAN), Format::Jpeg),
        Wholeness::Whole
    );
}

#[test]
fn zeros_after_a_jpeg_files_end_are_padding() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(&[0x00; 64]);
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn ff_fill_after_a_jpeg_files_end_is_padding() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(&[0xFF; 51]);
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn ff_fill_before_a_marker_is_stepped_over() {
    let whole = jpeg_file(SCAN);
    // Two fill bytes before the scan header.
    let (before, after) = whole.split_at(SCAN_HEADER_AT);
    let bytes = [before, &[0xFF, 0xFF], after].concat();
    assert_eq!(main_image_end(&bytes), Some(bytes.len() - 2));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn other_data_after_a_jpeg_files_end_is_counted_apart() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(b"a record appended to the file");
    assert_eq!(
        wholeness_of(&bytes, Format::Jpeg),
        Wholeness::OtherDataAfterEnd
    );
}

#[test]
fn a_jpeg_file_cut_inside_its_scan_is_not_whole_despite_its_thumbnails_end_marker() {
    let whole = jpeg_file(SCAN);
    // Cut two bytes into the entropy-coded data, which follows the scan
    // header's 10 bytes; the thumbnail's end marker lies before.
    let cut = &whole[..SCAN_HEADER_AT + 10 + 2];
    assert!(cut.windows(2).any(|pair| pair == [0xFF, 0xD9]));
    assert_eq!(wholeness_of(cut, Format::Jpeg), Wholeness::NotWhole);
}

#[test]
fn a_jpeg_file_zero_filled_after_its_exif_segment_is_not_whole() {
    let mut bytes = jpeg_file(SCAN);
    bytes[SCAN_HEADER_AT..].fill(0x00);
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::NotWhole);
}

#[test]
fn stuffed_bytes_and_restart_markers_do_not_end_the_scan() {
    // A stuffed `FF 00`, then a restart marker, inside the scan.
    let scan = [0x12, 0xFF, 0x00, 0x34, 0xFF, 0xD0, 0x56];
    let bytes = jpeg_file(&scan);
    assert_eq!(main_image_end(&bytes), Some(bytes.len() - 2));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn the_image_ends_at_its_own_end_marker_not_a_later_images() {
    // An image after the main one, as an MPF list holds, ends later.
    let main = jpeg_file(SCAN);
    let bytes = [&main[..], &jpeg_file(SCAN)].concat();
    assert_eq!(main_image_end(&bytes), Some(main.len() - 2));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::Whole);
}

#[test]
fn bytes_without_an_end_marker_are_not_whole() {
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(SCAN);
    assert!(!bytes.windows(2).any(|pair| pair == [0xFF, 0xD9]));
    assert_eq!(wholeness_of(&bytes, Format::Jpeg), Wholeness::NotWhole);
    assert_eq!(wholeness_of(&bytes, Format::Nef), Wholeness::NotWhole);
}

#[test]
fn bytes_of_another_length_than_expected_are_not_whole() {
    let bytes = jpeg_file(SCAN);
    for len in [bytes.len() - 1, bytes.len() + 1] {
        for format in [Format::Jpeg, Format::Nef] {
            assert_eq!(wholeness(&bytes, len as u64, format), Wholeness::NotWhole);
        }
    }
}

#[test]
fn bytes_without_a_start_marker_are_not_whole() {
    let bytes = jpeg_file(SCAN);
    for format in [Format::Jpeg, Format::Nef] {
        assert_eq!(wholeness_of(&bytes[2..], format), Wholeness::NotWhole);
    }
}

#[test]
fn ff_fill_after_a_raw_previews_end_is_padding() {
    let mut bytes = jpeg_file(SCAN);
    bytes.extend_from_slice(&[0xFF; 51]);
    assert_eq!(wholeness_of(&bytes, Format::Nef), Wholeness::Whole);
}

/// `count` bytes of other data, neither `FF` nor zero, as a write
/// buffer's leftovers might read.
fn leftovers(count: usize) -> Vec<u8> {
    (0..count).map(|i| 1 + (i % 254) as u8).collect()
}

/// A raw preview in the shape the D600 and the D3200 write: a whole JPEG,
/// its scan padded so that the image's bytes plus `after` make a length
/// `residue` more than a multiple of 512, then `after` as the leftovers.
/// The nine files have `residue` 2, as a count of blocks plus 2 gives.
fn preview_ending_early(after: &[u8], residue: usize) -> Vec<u8> {
    let image = jpeg_file(SCAN);
    let padding = (512 + residue - (image.len() + after.len()) % 512) % 512;
    let mut bytes = jpeg_file(&[SCAN, &vec![0x12; padding]].concat());
    bytes.extend_from_slice(after);
    assert_eq!(bytes.len() % 512, residue);
    bytes
}

#[test]
fn a_nef_preview_with_leftovers_after_its_end_ends_early_up_to_the_bound() {
    // Zeros are other data in a raw preview, not padding, so they are
    // leftovers too.
    for count in [10, LEFTOVERS_AFTER_END] {
        for after in [leftovers(count), vec![0x00; count]] {
            let bytes = preview_ending_early(&after, 2);
            assert_eq!(
                wholeness_of(&bytes, Format::Nef),
                Wholeness::EndsEarly,
                "{count} bytes after the end"
            );
            // Another raw format's preview stays strict.
            assert_eq!(wholeness_of(&bytes, Format::Arw), Wholeness::NotWhole);
        }
        // A JPEG file's own bytes after the end are other data, as before.
        assert_eq!(
            wholeness_of(&preview_ending_early(&leftovers(count), 2), Format::Jpeg),
            Wholeness::OtherDataAfterEnd
        );
    }
}

#[test]
fn a_nef_preview_with_more_leftovers_than_the_bound_is_not_whole() {
    let bytes = preview_ending_early(&leftovers(LEFTOVERS_AFTER_END + 1), 2);
    assert_eq!(wholeness_of(&bytes, Format::Nef), Wholeness::NotWhole);
}

#[test]
fn a_nef_preview_whose_declared_length_is_not_2_past_a_block_is_not_whole() {
    for residue in [1, 3] {
        let bytes = preview_ending_early(&leftovers(LEFTOVERS_AFTER_END), residue);
        assert_eq!(
            wholeness_of(&bytes, Format::Nef),
            Wholeness::NotWhole,
            "a length {residue} more than a multiple of 512"
        );
    }
}

#[test]
fn the_leftovers_are_measured_from_the_images_own_end_marker() {
    // Leftovers that hold an end marker of their own, near their end:
    // within the bound from the image's own marker they end early, and
    // one byte beyond it they fail, though the last marker lies nearer.
    for (count, expected) in [
        (LEFTOVERS_AFTER_END, Wholeness::EndsEarly),
        (LEFTOVERS_AFTER_END + 1, Wholeness::NotWhole),
    ] {
        let mut after = leftovers(count);
        after.splice(count - 4..count - 2, [0xFF, 0xD9]);
        let bytes = preview_ending_early(&after, 2);
        assert_eq!(
            wholeness_of(&bytes, Format::Nef),
            expected,
            "{count} bytes after the end"
        );
    }
}

#[test]
fn the_settings_tally_counts_the_picture_style() {
    use raw_files::{
        CameraSettings, CreativeLook, CreativeStyle, PictureControl, PictureControlValue,
    };

    // A preset, a control with a typed name, an unnamed control, a
    // Creative Style with two values, a Creative Look with three, and a
    // file with no style.
    let auto = PictureControlValue::Auto;
    let styles = [
        Some(PictureStyle::from(
            PictureControl::default()
                .with_name("STANDARD")
                .with_base("STANDARD")
                .with_sharpening(auto)
                .with_contrast(auto),
        )),
        Some(PictureStyle::from(
            PictureControl::default()
                .with_name("MINE")
                .with_base("VIVID")
                .with_sharpening(auto)
                .with_contrast(auto),
        )),
        Some(PictureStyle::from(PictureControl::default())),
        Some(PictureStyle::from(
            CreativeStyle::default()
                .with_name("Vivid")
                .with_contrast(0)
                .with_sharpness(0),
        )),
        Some(PictureStyle::from(
            CreativeLook::default()
                .with_contrast(0)
                .with_saturation(0)
                .with_sharpness(4),
        )),
        None,
    ];
    let mut tally = SettingsTally::default();
    for style in styles {
        let settings = match style {
            Some(style) => CameraSettings::default().with_picture_style(style),
            None => CameraSettings::default(),
        };
        tally.record(&Metadata::default().with_camera_settings(settings));
    }
    assert_eq!(tally.picture_style, 5);
    assert_eq!(
        tally.picture_styles,
        BTreeMap::from([
            ("Creative Look", 1),
            ("Creative Style", 1),
            ("Picture Control", 3)
        ])
    );
    assert_eq!(tally.picture_control_named_as_base, 1);
    assert_eq!(tally.picture_control_named_otherwise, 2);
    assert_eq!(
        tally.picture_style_values,
        BTreeMap::from([
            (("Creative Look", 3), 1),
            (("Creative Style", 2), 1),
            (("Picture Control", 0), 1),
            (("Picture Control", 2), 2),
        ])
    );

    // The versions, from the raw view: my D600's JPEG holds 0100 and my
    // Z 9's 0310; the stripped NEF holds no record and gives no style.
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut tally = SettingsTally::default();
    for name in [
        "nikon-d600/frame-04.jpg",
        "nikon-z9-fx.jpg",
        "nikon-z9-dx.jpg",
        "nikon-z9-dx.nef",
    ] {
        let file = CameraFile::open(fixtures.join(name)).unwrap();
        tally.record_versions(&file);
    }
    assert_eq!(
        tally.picture_control_versions,
        BTreeMap::from([("0100".to_string(), 1), ("0310".to_string(), 2)])
    );
}

#[test]
fn the_settings_tally_counts_the_dynamic_range_and_noise_settings() {
    use raw_files::{
        ActiveDLighting, AutoHdr, CameraSettings, DRangeOptimizer, Hdr, HdrStrength,
        HighIsoNoiseReduction, Rational,
    };

    // Each maker's settings as a file of each might give them, one file
    // with Auto HDR on at 2.5 EV, and a file with none.
    let nikon = CameraSettings::default()
        .with_dynamic_range_optimization(ActiveDLighting::Auto.into())
        .with_high_dynamic_range(Hdr::on().with_strength(HdrStrength::Auto).into())
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::Normal)
        .with_long_exposure_noise_reduction(true);
    let sony = CameraSettings::default()
        .with_dynamic_range_optimization(DRangeOptimizer::Auto.into())
        .with_high_dynamic_range(AutoHdr::off().into())
        .with_high_iso_noise_reduction(HighIsoNoiseReduction::Normal)
        .with_long_exposure_noise_reduction(false)
        .with_multi_frame_noise_reduction(false);
    let halves = Rational {
        numerator: 5,
        denominator: 2,
    };
    let sony_hdr = CameraSettings::default().with_high_dynamic_range(
        AutoHdr::on()
            .with_exposure_difference(AutoHdrExposureDifference::Ev(halves))
            .into(),
    );
    let mut tally = SettingsTally::default();
    for settings in [nikon, sony, sony_hdr, CameraSettings::default()] {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }
    assert_eq!(tally.dynamic_range_optimization, 2);
    assert_eq!(
        tally.dynamic_range_optimizations,
        BTreeMap::from([
            (("Active D-Lighting", "Auto"), 1),
            (("D-Range Optimizer", "Auto"), 1)
        ])
    );
    assert_eq!(tally.high_dynamic_range, 3);
    assert_eq!(
        tally.high_dynamic_ranges,
        BTreeMap::from([
            (("Auto HDR", false), 1),
            (("Auto HDR", true), 1),
            (("HDR", true), 1)
        ])
    );
    assert_eq!(
        tally.high_dynamic_range_parts,
        BTreeMap::from([
            ("exposure difference 5/2 EV".to_string(), 1),
            ("strength Auto".to_string(), 1)
        ])
    );
    assert_eq!(tally.high_iso_noise_reduction, 2);
    assert_eq!(
        tally.high_iso_noise_reductions,
        BTreeMap::from([("Normal", 2)])
    );
    assert_eq!(tally.long_exposure_noise_reduction, 2);
    assert_eq!(tally.long_exposure_noise_reduction_on, 1);
    assert_eq!(tally.multi_frame_noise_reduction, 1);
    assert_eq!(tally.multi_frame_noise_reduction_on, 0);
}

#[test]
fn the_settings_tally_counts_the_lens_corrections_and_the_scene() {
    use raw_files::{
        AutoDistortionControl, CameraSettings, LensCompensation, Scene, SceneSelection,
        VignetteControl,
    };

    // Each maker's settings as a file of each might give them, two Nikon
    // files in one auto mode, and a file with none.
    let nikon = CameraSettings::default()
        .with_vignetting_correction(VignetteControl::Normal.into())
        .with_distortion_correction(AutoDistortionControl::On.into())
        .with_scene(Scene::SceneMode("AUTO".to_string()));
    let sony = CameraSettings::default()
        .with_vignetting_correction(LensCompensation::Auto.into())
        .with_distortion_correction(LensCompensation::Off.into())
        .with_chromatic_aberration_compensation(LensCompensation::Auto)
        .with_scene(SceneSelection::IntelligentAuto.into());
    let mut tally = SettingsTally::default();
    for settings in [nikon.clone(), nikon, sony, CameraSettings::default()] {
        tally.record(&Metadata::default().with_camera_settings(settings));
    }
    assert_eq!(tally.vignetting_correction, 3);
    assert_eq!(
        tally.vignetting_corrections,
        BTreeMap::from([
            (("Shading Comp.", "Auto"), 1),
            (("Vignette control", "Normal"), 2)
        ])
    );
    assert_eq!(tally.distortion_correction, 3);
    assert_eq!(
        tally.distortion_corrections,
        BTreeMap::from([
            (("Auto distortion control", "On"), 2),
            (("Distortion Comp.", "Off"), 1)
        ])
    );
    assert_eq!(tally.chromatic_aberration_compensation, 1);
    assert_eq!(
        tally.chromatic_aberration_compensations,
        BTreeMap::from([("Auto", 1)])
    );
    assert_eq!(tally.scene, 3);
    assert_eq!(
        tally.scenes,
        BTreeMap::from([
            (("Scene Selection", "Intelligent auto".to_string()), 1),
            (("Scene mode", "AUTO".to_string()), 2)
        ])
    );
}

/// A packet of one property, a rating of 3.
const XMP_PACKET: &str = "<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\
    <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\
    <rdf:Description rdf:about=\"\" xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\" \
    xmp:Rating=\"3\"/></rdf:RDF></x:xmpmeta>";

/// A little-endian TIFF file in miniature whose IFD0 holds Nikon's Make
/// and `packet` under 0x02BC as field type `typ`, BYTE, UNDEFINED or
/// LONG, with the count that covers it: a NEF to the reader.
fn nef_with_packet(typ: u16, packet: &[u8]) -> Vec<u8> {
    let make = b"NIKON CORPORATION\0";
    // The header, IFD0's count, two entries and the next-IFD pointer, then
    // the Make's value and the packet.
    let make_at: u32 = 8 + 2 + 2 * 12 + 4;
    let packet_at = make_at + make.len() as u32;
    let mut bytes = vec![b'I', b'I', 42, 0, 8, 0, 0, 0, 2, 0];
    for (tag, typ, count, at) in [
        (0x010F_u16, 2_u16, make.len() as u32, make_at),
        (
            0x02BC,
            typ,
            packet.len() as u32 / if typ == 4 { 4 } else { 1 },
            packet_at,
        ),
    ] {
        bytes.extend_from_slice(&tag.to_le_bytes());
        bytes.extend_from_slice(&typ.to_le_bytes());
        bytes.extend_from_slice(&count.to_le_bytes());
        bytes.extend_from_slice(&at.to_le_bytes());
    }
    bytes.extend_from_slice(&[0; 4]);
    bytes.extend_from_slice(make);
    bytes.extend_from_slice(packet);
    bytes
}

/// A JPEG file in miniature that opens as JPEG: an XMP segment holding
/// `packet` when there is one, a frame header of 16 by 16, the scan and
/// the end marker.
fn jpeg_with_packet(packet: Option<&[u8]>) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8];
    if let Some(packet) = packet {
        let mut payload = b"http://ns.adobe.com/xap/1.0/\0".to_vec();
        payload.extend_from_slice(packet);
        bytes.extend(segment(0xE1, &payload));
    }
    bytes.extend(segment(0xC0, &[8, 0, 16, 0, 16, 1, 1, 0x11, 0]));
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(SCAN);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}

#[test]
fn the_xmp_tally_counts_the_packets_given_and_why_others_are_not() {
    let good = XMP_PACKET.as_bytes();
    // `</rdf:RDF>` written `</rdf:RDX>`: the end tags no longer match.
    let broken = XMP_PACKET.replace("</rdf:RDF>", "</rdf:RDX>");
    let broken = broken.as_bytes();
    let byte = 1;
    let long = 4;
    let files = [
        (nef_with_packet(byte, good), false),
        (nef_with_packet(7, broken), false),
        (nef_with_packet(long, &good[..good.len() / 4 * 4]), false),
        (nef_with_packet(byte, b"<a/>"), false),
        (jpeg_with_packet(Some(good)), true),
        (jpeg_with_packet(Some(broken)), true),
        (jpeg_with_packet(None), true),
    ];
    let mut tally = XmpTally::default();
    for (bytes, is_jpeg) in &files {
        let file = CameraFile::from_reader(io::Cursor::new(bytes.clone())).unwrap();
        assert_eq!(file.format().is_raw(), !is_jpeg);
        tally.record(&file, is_jpeg.then_some(&bytes[..]));
    }
    assert_eq!(tally.given, 2);
    assert_eq!(tally.ratings, BTreeMap::from([("stars", 2)]));
    assert!(tally.iptc_core.is_empty());
    assert_eq!(
        tally.not_given,
        BTreeMap::from([
            ("a value held in the entry itself".to_owned(), 1),
            ("an end tag does not match its start tag".to_owned(), 2),
        ])
    );
    assert_eq!(tally.other_type, 1);
    // The test's walk finds the packet where the library does.
    let jpeg = jpeg_with_packet(Some(good));
    assert_eq!(first_xmp_packet(&jpeg), Some(good));
    assert_eq!(first_xmp_packet(&jpeg_with_packet(None)), None);
}

#[test]
fn the_xmp_tally_counts_ratings_by_variant_and_iptc_core_values_by_name() {
    use raw_files::namespaces::{DC, PHOTOSHOP, XMP};
    let mut tally = XmpTally::default();
    for xmp in [
        Xmp::default().with_property(XMP, "Rating", "-1"),
        Xmp::default().with_property(XMP, "Rating", "0"),
        Xmp::default().with_property(XMP, "Rating", "0"),
        Xmp::default()
            .with_property(XMP, "Rating", "2.5")
            .with_property(DC, "creator", "Claude Monet")
            .with_property(PHOTOSHOP, "City", "Le Havre"),
        Xmp::default().with_property(DC, "creator", "Berthe Morisot"),
        Xmp::default().with_property(XMP, "Rating", "9"),
    ] {
        tally.record_typed(&xmp);
    }
    assert_eq!(
        tally.ratings,
        BTreeMap::from([("none", 2), ("rejected", 1), ("stars", 1), ("unrated", 2)])
    );
    assert_eq!(
        tally.iptc_core,
        BTreeMap::from([("city", 1), ("creators", 2)])
    );
}

/// A JPEG file whose APP13 segment of Photoshop's holds `resources`.
fn jpeg_with_resources(resources: &[u8]) -> Vec<u8> {
    let mut payload = b"Photoshop 3.0\0".to_vec();
    payload.extend_from_slice(resources);
    let mut bytes = vec![0xFF, 0xD8];
    bytes.extend(segment(0xED, &payload));
    bytes.extend(segment(0xC0, &[8, 0, 16, 0, 16, 1, 1, 0x11, 0]));
    bytes.extend(segment(0xDA, &[1, 1, 0x00, 0, 63, 0]));
    bytes.extend_from_slice(SCAN);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}

#[test]
fn the_iim_tally_counts_blocks_datasets_and_files_with_none_given() {
    use support::iim_blocks::{dataset, resource};
    let utf8_block = [
        dataset(1, 90, b"\x1B\x25\x47"),
        dataset(2, 25, b"harbor"),
        dataset(2, 25, b"sunrise"),
        dataset(2, 80, b"Claude Monet"),
    ]
    .concat();
    // A date in a form IIM does not define.
    let latin_block = [dataset(2, 55, b"1872-5-13"), dataset(2, 60, b"07:30:00")].concat();
    let files = [
        jpeg_with_resources(&resource(1028, b"", &utf8_block)),
        jpeg_with_resources(&resource(1028, b"", &utf8_block)),
        jpeg_with_resources(&resource(1028, b"", &latin_block)),
        // A list without the block, and a damaged block.
        jpeg_with_resources(&resource(1005, b"", &[0; 4])),
        jpeg_with_resources(&resource(1028, b"", b"\x1D")),
        jpeg_with_packet(None),
    ];
    let mut tally = IimTally::default();
    for bytes in &files {
        let file = CameraFile::from_reader(io::Cursor::new(bytes.clone())).unwrap();
        tally.record(&file, Some(&bytes[..]));
    }
    assert_eq!(tally.given, 3);
    assert_eq!(tally.utf8, 2);
    assert_eq!(
        tally.datasets,
        BTreeMap::from([
            ((1, 90), 2),
            ((2, 25), 2),
            ((2, 55), 1),
            ((2, 60), 1),
            ((2, 80), 2)
        ])
    );
    assert_eq!(tally.most_datasets, 4);
    assert_eq!(
        tally.iptc_core,
        BTreeMap::from([("creators", 2), ("keywords", 2)])
    );
    assert_eq!(tally.dates_not_read, 1);
    assert_eq!(tally.not_given, 2);
    // A raw file counts its IFD0 entries.
    let mut raw = IimTally::default();
    let file = CameraFile::from_reader(io::Cursor::new(nef_with_packet(1, XMP_PACKET.as_bytes())))
        .unwrap();
    raw.record(&file, None);
    assert_eq!((raw.given, raw.not_given), (0, 0));
}

#[test]
fn the_deciphered_tally_counts_records_by_tag_and_version() {
    use support::nef::nikon_makernote_with;
    use support::tiff_builder::{Order, TiffBuilder};
    // A Sony file whose 0x9050 and 0x9400 are enciphered records, and a
    // plain tag; a Nikon file whose ColorBalance is at 0602, which no
    // measured file holds, and whose LensData is at a plain version.
    let mut sony = TiffBuilder::new(Order::Little);
    let (ifd0, exif, makernote) = (sony.ifd(), sony.ifd(), sony.ifd());
    sony.ascii(ifd0, 0x010F, "SONY");
    sony.exif(ifd0, exif);
    sony.undefined(makernote, 0x9050, &[0; 8])
        .undefined(makernote, 0x9400, &[0; 8])
        .byte(makernote, 0x201B, &[3]);
    sony.undefined_ifd(exif, 0x927C, makernote);
    let (block, _) = nikon_makernote_with(Order::Big, [0x02, 0x11], None, |inner, ifd| {
        inner
            .undefined(ifd, 0x0097, b"0602 colors")
            .undefined(ifd, 0x0098, b"0101 a lens");
    });
    let mut nikon = TiffBuilder::new(Order::Big);
    let (ifd0, exif) = (nikon.ifd(), nikon.ifd());
    nikon.ascii(ifd0, 0x010F, "NIKON CORPORATION");
    nikon.exif(ifd0, exif);
    let blob = nikon.blob(&block);
    nikon.undefined_blob(exif, 0x927C, blob);

    let mut tally = DecipheredTally::default();
    for bytes in [sony.build().bytes, nikon.build().bytes] {
        tally.record(&CameraFile::from_bytes(&bytes).unwrap());
    }
    assert_eq!(tally.deciphered, BTreeMap::from([(0x9050, 1), (0x9400, 1)]));
    assert_eq!(
        tally.unsupported,
        BTreeMap::from([((0x0097, "0602".to_owned()), 1)])
    );
    assert!(tally.failed.is_empty());
}

/// The metadata of a file whose orientation is `orientation` and whose
/// camera's state is `state`.
fn held(orientation: Orientation, state: raw_files::CameraState) -> Metadata {
    Metadata::default()
        .with_orientation(orientation)
        .with_camera_state(state)
}

/// A camera's state with a roll of `degrees` whole degrees, as a Nikon
/// file stores it, over 65,536.
fn rolled(degrees: u32) -> raw_files::CameraState {
    let roll = Rational::new(degrees * 65_536, 65_536).unwrap();
    raw_files::CameraState::default().with_roll(roll)
}

#[test]
fn the_state_tally_counts_each_value_with_its_lowest_and_highest() {
    let mut tally = StateTally::default();
    let empty = raw_files::CameraState::default;
    for state in [
        empty()
            .with_ambient_temperature(25)
            .with_camera_temperature(31),
        empty().with_ambient_temperature(-4).with_battery_level(108),
        empty().with_ambient_temperature(12),
        empty().with_battery_level(0),
        empty(),
    ] {
        tally.record(&held(Orientation::NoTransforms, state));
    }
    let spread = |files, range| Spread { files, range };
    assert_eq!(tally.ambient_temperature, spread(3, Some((-4, 25))));
    assert_eq!(tally.camera_temperature, spread(1, Some((31, 31))));
    assert_eq!(tally.battery_level, spread(2, Some((0, 108))));
    assert_eq!(tally.ambient_temperature.to_string(), "3, from -4 to 25");
    assert_eq!(Spread::default().to_string(), "0");
    assert_eq!((tally.roll, tally.pitch, tally.yaw), (0, 0, 0));
}

#[test]
fn the_state_tally_judges_the_roll_of_the_turned_files_alone() {
    let mut tally = StateTally::default();
    let angle = |degrees: u32| Rational::new(degrees * 65_536, 65_536).unwrap();
    // Upright, mirrored and upside-down files are counted, not judged,
    // whatever their roll: 180 is a picture taken upside down, 90 one
    // taken with the rotation setting off.
    for (orientation, degrees) in [
        (Orientation::NoTransforms, 1),
        (Orientation::NoTransforms, 180),
        (Orientation::NoTransforms, 90),
        (Orientation::Rotate90FlipH, 0),
        (Orientation::Rotate180, 0),
    ] {
        tally.record(&held(orientation, rolled(degrees)));
    }
    assert_eq!((tally.roll, tally.turned_total().files), (5, 0));
    // A picture to turn 270 degrees clockwise holds a roll near 90, and
    // one to turn 90 a roll near 270.
    for (orientation, degrees, agrees) in [
        (Orientation::Rotate270, 90, true),
        (Orientation::Rotate270, 46, true),
        (Orientation::Rotate270, 134, true),
        (Orientation::Rotate90, 270, true),
        (Orientation::Rotate270, 270, false),
        (Orientation::Rotate90, 90, false),
        (Orientation::Rotate90, 1, false),
        (Orientation::Rotate270, 359, false),
        (Orientation::Rotate270, 136, false),
    ] {
        let before = tally.turned_total();
        tally.record(&held(orientation, rolled(degrees)));
        assert_eq!(
            tally.turned_total(),
            Turned {
                files: before.files + 1,
                agreeing: before.agreeing + usize::from(agrees),
            },
            "{orientation:?}, {degrees}"
        );
    }
    // The pitch and the yaw are counted beside a roll, and a file that
    // gives either without a roll is counted apart.
    let all = rolled(2).with_pitch(angle(358)).with_yaw(angle(120));
    tally.record(&held(Orientation::NoTransforms, all));
    let no_roll = raw_files::CameraState::default().with_pitch(angle(3));
    tally.record(&held(Orientation::NoTransforms, no_roll));
    assert_eq!((tally.roll, tally.pitch, tally.yaw), (15, 1, 1));
    assert_eq!(tally.without_roll, 1);
}

#[test]
fn a_roll_that_disagrees_on_more_than_one_turned_file_in_a_hundred_fails() {
    // `agreeing` turned files whose roll says the orientation's turn,
    // and `disagreeing` whose roll is near 0, as one read at a wrong
    // place is.
    let tally_of = |agreeing: usize, disagreeing: usize| {
        let mut tally = StateTally::default();
        for _ in 0..agreeing {
            tally.record(&held(Orientation::Rotate270, rolled(90)));
        }
        for _ in 0..disagreeing {
            tally.record(&held(Orientation::Rotate270, rolled(0)));
        }
        tally
    };
    // One in 100 is allowed, two are not.
    assert!(!tally_of(100, 0).roll_disagrees_too_often());
    assert!(!tally_of(99, 1).roll_disagrees_too_often());
    assert!(tally_of(98, 2).roll_disagrees_too_often());
    // A wrong place: every turned file disagrees.
    assert!(tally_of(0, 20).roll_disagrees_too_often());
    // Fewer than 20 turned files are not judged.
    assert!(!tally_of(0, 19).roll_disagrees_too_often());
    assert!(!tally_of(10, 9).roll_disagrees_too_often());
    assert!(tally_of(10, 10).roll_disagrees_too_often());
    // No turned file at all.
    assert!(!StateTally::default().roll_disagrees_too_often());
    // Each body is judged apart: one read at a wrong place fails among
    // the agreeing files of another.
    let mut tally = tally_of(10_000, 0);
    for _ in 0..MIN_TURNED {
        let metadata = held(Orientation::Rotate270, rolled(0))
            .with_camera(Camera::default().with_recorded_model("NIKON Z 30"));
        tally.record(&metadata);
    }
    assert!(tally.roll_disagrees_too_often());
}

/// The metadata of a file of the camera of serial number `serial`, an
/// ILCE-7M2, taken `second` seconds into a day, whose counts are
/// `counts`.
fn released(serial: &str, second: u8, counts: [Option<u32>; 2]) -> Metadata {
    let mut state = raw_files::CameraState::default();
    if let Some(count) = counts[0] {
        state = state.with_shutter_count(count);
    }
    if let Some(count) = counts[1] {
        state = state.with_mechanical_shutter_count(count);
    }
    Metadata::default()
        .with_camera(
            Camera::default()
                .with_recorded_make("SONY")
                .with_recorded_model("ILCE-7M2")
                .with_serial_number(serial),
        )
        .with_capture_time(DateTime::new(2025, 7, 11, 16, second / 60, second % 60).unwrap())
        .with_camera_state(state)
}

#[test]
fn the_count_tally_orders_by_time_then_file_name_and_each_camera_apart() {
    let mut tally = CountTally::default();
    // Recorded out of order: two files of one second, which their names
    // order, and a second camera, whose files would fall between the
    // first's were the two one camera.
    tally.record(&released("1", 2, [Some(12), None]), "DSC00012.ARW");
    tally.record(&released("1", 1, [Some(11), None]), "DSC00011.ARW");
    tally.record(&released("1", 1, [Some(10), None]), "DSC00010.ARW");
    tally.record(&released("2", 1, [Some(30), None]), "DSC00030.ARW");
    tally.record(&released("2", 3, [Some(31), None]), "DSC00031.ARW");
    // The time comes before the name: the file numbers of a third camera
    // start again after 9999, and its counts still rise.
    tally.record(&released("3", 5, [Some(100), None]), "DSC09999.ARW");
    tally.record(&released("3", 6, [Some(101), None]), "DSC00001.ARW");
    // A bracket's next picture, made from the same exposure, holds the
    // same count: a tie.
    tally.record(&released("1", 2, [Some(12), None]), "DSC00016.ARW");
    // No time: counted, not ordered.
    tally.record(
        &Metadata::default()
            .with_camera_state(raw_files::CameraState::default().with_shutter_count(1)),
        "DSC00001.ARW",
    );
    // No count: not counted.
    tally.record(&released("1", 4, [None, None]), "DSC00014.ARW");
    assert_eq!(tally.with_count, [9, 0, 0, 0]);
    assert_eq!(tally.without_time, 1);
    let steps: Vec<Steps> = tally.steps(0).into_values().collect();
    let rises = |rises, ties| Steps {
        rises,
        ties,
        ..Steps::default()
    };
    assert_eq!(steps, [rises(2, 1), rises(1, 0), rises(1, 0)]);
    assert_eq!(tally.falling(0), 0);
    // No file holds the mechanical count: no camera has its steps.
    assert!(tally.steps(1).is_empty());
}

/// The metadata of a file of an ILCE-7M2 taken `millis` milliseconds
/// into a minute, whose place in its burst is `place` and whose shots
/// since power-up are `shots`.
fn framed(millis: u32, place: Option<u32>, shots: Option<u32>) -> Metadata {
    let mut state = raw_files::CameraState::default();
    if let Some(place) = place {
        state = state.with_sequence_number(place);
    }
    if let Some(shots) = shots {
        state = state.with_shots_since_power_up(shots);
    }
    let second = u8::try_from(millis / 1_000).unwrap();
    let time = DateTime::new(2025, 7, 11, 16, 0, second)
        .unwrap()
        .with_subseconds(millis % 1_000 * 1_000_000, 3)
        .unwrap();
    Metadata::default()
        .with_camera(
            Camera::default()
                .with_recorded_make("SONY")
                .with_recorded_model("ILCE-7M2")
                .with_serial_number("1"),
        )
        .with_capture_time(time)
        .with_camera_state(state)
}

#[test]
fn a_count_that_starts_again_restarts_at_one_and_falls_only_within_a_run() {
    let mut tally = CountTally::default();
    // A burst of three frames, a second burst at once, and a third whose
    // first frame the folder lacks, two seconds on: a gap. Then a fall
    // from 3 to 2 within a run, which no camera writes.
    for (millis, place) in [
        (0, 1),
        (300, 2),
        (600, 3),
        (900, 1),
        (1_200, 2),
        (1_500, 3),
        (3_500, 2),
        (3_800, 3),
        (4_100, 2),
    ] {
        tally.record(&framed(millis, Some(place), None), &format!("{millis}"));
    }
    let steps = tally.steps(2).into_values().next().unwrap();
    assert_eq!(
        steps,
        Steps {
            rises: 5,
            ties: 0,
            falls: 1,
            restarts: 1,
            gaps: 1,
        }
    );
    assert_eq!(steps.total(), 7);
    assert_eq!(tally.with_count, [0, 0, 9, 0]);
    // The shots since power-up are judged the same way, apart.
    let mut tally = CountTally::default();
    for (millis, shots) in [(0, 7), (500, 1), (5_000, 1), (5_400, 4), (5_800, 3)] {
        tally.record(&framed(millis, None, Some(shots)), &format!("{millis}"));
    }
    let steps = tally.steps(3).into_values().next().unwrap();
    assert_eq!(
        (steps.restarts, steps.ties, steps.rises, steps.falls),
        (1, 1, 1, 1)
    );
    assert!(tally.steps(2).is_empty());
    // A shutter count never starts again: a step to 1, or a fall between
    // files far apart, is a fall.
    let mut tally = CountTally::default();
    tally.record(&released("1", 1, [Some(5), None]), "DSC00005.ARW");
    tally.record(&released("1", 2, [Some(1), None]), "DSC00001.ARW");
    tally.record(&released("1", 30, [Some(0), None]), "DSC00000.ARW");
    let steps = tally.steps(0).into_values().next().unwrap();
    assert_eq!((steps.falls, steps.restarts, steps.gaps), (2, 0, 0));
}

#[test]
fn a_place_in_a_burst_that_falls_within_runs_too_often_fails() {
    // 21 frames 0.1 s apart: 20 steps, each a rise but `falls` of them.
    let tally_with = |falls: &[u32]| {
        let mut tally = CountTally::default();
        for frame in 0..=20_u32 {
            let place = if falls.contains(&frame) { 2 } else { frame + 5 };
            tally.record(&framed(frame * 100, Some(place), None), &format!("{frame}"));
        }
        tally
    };
    assert_eq!(tally_with(&[]).falling(2), 0);
    assert_eq!(
        tally_with(&[10])
            .steps(2)
            .into_values()
            .next()
            .unwrap()
            .falls,
        1
    );
    assert_eq!(tally_with(&[10]).falling(2), 1);
    assert_eq!(tally_with(&[10]).falling(0), 0);
}

#[test]
fn a_count_that_falls_on_more_than_one_step_in_a_hundred_fails() {
    // 101 files, 100 steps: one fall is allowed, a second is not. The
    // mechanical count is checked on its own.
    let tally_with = |falls: &[u8], mechanical_falls: &[u8]| {
        let mut tally = CountTally::default();
        for second in 0..=100_u8 {
            let count = |fall: &[u8]| {
                Some(u32::from(second) * 10 - if fall.contains(&second) { 15 } else { 0 })
            };
            tally.record(
                &released("1", second, [count(falls), count(mechanical_falls)]),
                &format!("DSC{second:05}.ARW"),
            );
        }
        tally
    };
    let one = tally_with(&[50], &[]);
    assert_eq!(one.steps(0).into_values().next().unwrap().falls, 1);
    assert_eq!(one.falling(0), 0);
    let two = tally_with(&[50, 70], &[]);
    assert_eq!(two.falling(0), 1);
    assert_eq!(two.falling(1), 0);
    let mechanical = tally_with(&[], &[20, 30]);
    assert_eq!(mechanical.falling(0), 0);
    assert_eq!(mechanical.falling(1), 1);
}

#[test]
fn a_camera_of_fewer_than_twenty_steps_is_not_judged() {
    // 20 files, 19 steps, falling on every second: printed, not judged.
    // One file more, and the same falls fail.
    let tally_of = |files: u8| {
        let mut tally = CountTally::default();
        for second in 0..files {
            let count = 100 + u32::from(second) * 10 - if second % 2 == 1 { 15 } else { 0 };
            tally.record(
                &released("1", second, [Some(count), None]),
                &format!("DSC{second:05}.ARW"),
            );
        }
        tally
    };
    let nineteen = tally_of(20);
    assert_eq!(nineteen.steps(0).into_values().next().unwrap().falls, 10);
    assert_eq!(nineteen.falling(0), 0);
    assert_eq!(tally_of(21).falling(0), 1);
}

/// A TIFF picture whose picture, of 270,000,000 bytes, is longer than the
/// default cap on preview bytes, 268,435,456, lies in a sparse file: on
/// Unix, extending a file writes none of its bytes, so the test allocates
/// nothing large.
#[cfg(unix)]
#[test]
fn a_picture_longer_than_the_cap_on_preview_bytes_is_counted_and_fails_nothing() {
    let (width, height) = (10_000u32, 9_000u32);
    let length = width * height * 3;
    let mut sample = support::tiff_picture::sample("DSCompany", "Example");
    let ifd0 = sample.ifd0;
    // ImageWidth, ImageLength, StripOffsets and StripByteCounts: one strip.
    sample
        .builder
        .remove(ifd0, 0x0100)
        .remove(ifd0, 0x0101)
        .remove(ifd0, 0x0111)
        .remove(ifd0, 0x0117)
        .long(ifd0, 0x0100, &[width])
        .long(ifd0, 0x0101, &[height])
        .long(ifd0, 0x0111, &[support::tiff_picture::PICTURE_AT])
        .long(ifd0, 0x0117, &[length]);
    let dir = env::temp_dir().join(format!("raw-files-corpus-cap-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("large.tif");
    fs::write(&path, sample.bytes()).unwrap();
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_len(u64::from(support::tiff_picture::PICTURE_AT) + u64::from(length))
        .unwrap();

    let mut tally = Tally::default();
    tally.seen += 1;
    check(&path, Format::Tiff, &mut tally);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(tally.formats, BTreeMap::from([(Format::Tiff, 1)]));
    assert_eq!(tally.preview_over_cap, 1);
    assert_eq!(tally.tiff_picture_not_a_preview, 0);
    assert!(tally.failures.is_empty(), "{:?}", tally.failures);

    let mut output = String::new();
    report(&mut output, &BTreeMap::from([(Format::Tiff, tally)]), 0, 0).unwrap();
    assert!(
        output.contains("previews longer than the cap on preview bytes: 1\n"),
        "{output}"
    );
}

#[test]
fn a_tiff_file_refused_or_whose_picture_is_no_preview_is_counted_and_fails_nothing() {
    // A TIFF picture, whose largest preview is its picture; a Nikon one
    // whose picture is smaller than its MakerNote's JPEG, and still among
    // its previews; one in YCbCr, whose picture is no preview, though its
    // thumbnail is; a TIFF file of no format raw-files reads, as a Canon
    // raw file named `.tif` is; and an editor's bilevel export the NEF
    // reader takes.
    let dir = env::temp_dir().join(format!("raw-files-corpus-tiff-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let picture = dir.join("picture.tif");
    fs::write(
        &picture,
        support::tiff_picture::sample("DSCompany", "Example").bytes(),
    )
    .unwrap();
    let nikon = dir.join("nikon.tif");
    fs::write(&nikon, support::nikon_tiff::nikon_tiff((96, 64)).0).unwrap();
    let ycbcr = dir.join("ycbcr.tif");
    let mut sample = support::tiff_picture::sample("DSCompany", "Example");
    sample
        .builder
        .remove(sample.ifd0, 0x0106)
        .short(sample.ifd0, 0x0106, &[6]);
    fs::write(&ycbcr, sample.bytes()).unwrap();
    let refused = dir.join("refused.tif");
    let mut builder = support::tiff_builder::TiffBuilder::new(support::tiff_builder::Order::Little);
    let ifd0 = builder.ifd();
    builder
        .ascii(ifd0, 0x010F, "Canon")
        .long(ifd0, 0x00FE, &[1]);
    fs::write(&refused, builder.build().bytes).unwrap();

    // An editor's bilevel export under Nikon's Make, of one 1-bit sample,
    // which the NEF reader still takes: its first IFD fails the picture's
    // point 2, which asks for samples of 8, 16 or 32 bits. With its 8-bit
    // thumbnail, the NEF reader gives that as its preview, as it gives a
    // NEF's; without one, it has none, which is counted.
    let mut bilevel = support::tiff_picture::sample("NIKON CORPORATION", "NIKON D7100");
    bilevel
        .builder
        .remove(bilevel.ifd0, 0x0102)
        .short(bilevel.ifd0, 0x0102, &[1])
        .remove(bilevel.ifd0, 0x0115)
        .short(bilevel.ifd0, 0x0115, &[1])
        .remove(bilevel.ifd0, 0x0106)
        .short(bilevel.ifd0, 0x0106, &[0]);
    let bytes = bilevel.bytes();
    let with_thumbnail = CameraFile::from_bytes(&bytes).unwrap();
    assert_eq!(with_thumbnail.format(), Format::Nef);
    let previews: Vec<_> = with_thumbnail
        .previews()
        .iter()
        .map(|preview| (preview.format(), preview.size()))
        .collect();
    assert_eq!(
        previews,
        [(
            PreviewFormat::Rgb8,
            Size {
                width: 80,
                height: 60
            }
        )]
    );
    let export = dir.join("export.tif");
    bilevel.builder.next(bilevel.ifd0, None);
    fs::write(&export, bilevel.bytes()).unwrap();

    let mut tally = Tally::default();
    for path in [&picture, &nikon, &ycbcr, &refused, &export] {
        tally.seen += 1;
        check(path, Format::Tiff, &mut tally);
    }
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(tally.opened, 4);
    assert_eq!(
        tally.formats,
        BTreeMap::from([(Format::Nef, 1), (Format::Tiff, 3)])
    );
    assert_eq!(tally.refused_tiff, 1);
    assert_eq!(tally.tiff_picture_not_a_preview, 1);
    // The sample, the Nikon picture, whose pixels are read through a
    // handle of their own as its largest preview is a JPEG, and the one in
    // YCbCr, by its thumbnail.
    assert_eq!(tally.with_pixels, 3);
    // The sample's picture, and the thumbnail of the one in YCbCr.
    assert_eq!(tally.largest_is_pixels, 2);
    assert_eq!(tally.not_whole_pixels, 0);
    assert_eq!(tally.not_whole_jpeg, 0);
    assert_eq!(tally.named_tiff_raw_without_preview, 1);
    assert!(tally.failures.is_empty(), "{:?}", tally.failures);
    assert_eq!(tally.no_preview, 0);

    let mut output = String::new();
    report(&mut output, &BTreeMap::from([(Format::Tiff, tally)]), 0, 0).unwrap();
    assert!(
        output.contains("refused as a file of an unknown format: 1\n"),
        "{output}"
    );
    assert!(
        output.contains("TIFF pictures whose picture is no preview: 1\n"),
        "{output}"
    );
    assert!(
        output.contains("files with a preview of pixels: 3\n"),
        "{output}"
    );
    assert!(
        output.contains("largest previews of pixels: 2\n"),
        "{output}"
    );
    assert!(
        output.contains("pixels not of their size's length: 0\n"),
        "{output}"
    );
    assert!(
        output.contains("files opened as a raw format without a preview: 1\n"),
        "{output}"
    );
    // A file named as a NEF is never refused apart: the line is the TIFF
    // section's alone.
    let mut nef = String::new();
    report(
        &mut nef,
        &BTreeMap::from([(Format::Nef, Tally::default())]),
        0,
        0,
    )
    .unwrap();
    assert!(!nef.contains("refused as a file"), "{nef}");
    assert!(!nef.contains("TIFF pictures"), "{nef}");
    assert!(!nef.contains("opened as a raw format"), "{nef}");
    assert!(!nef.contains("pixels not of"), "{nef}");
}
