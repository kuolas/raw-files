// SPDX-License-Identifier: GPL-3.0-or-later

//! The reader run over a folder of your own camera files, RAW, JPEG and
//! TIFF.
//! It shows whether raw-files copes with cameras and settings that the
//! tests' own files do not cover.
//!
//! These files hold two kinds of test:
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
//! preview of pixels, the value of every entry, and the raw data.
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
//!   preview of pixels, but for six cases, counted and not failed: a file
//!   named as a TIFF that raw-files refuses as a file of an unknown format,
//!   which is no TIFF picture, such as a raw file of another maker named
//!   `.tif`; a file that opens as TIFF whose picture is not among its
//!   previews, as a picture whose pixels are not three 8-bit RGB samples,
//!   compressed other than as one JPEG stream, in tiles, in planes or in
//!   strips that are not one run (below), with no preview at all included;
//!   a preview longer than the default cap on preview bytes, which the
//!   default limits refuse to read; and a file named as a TIFF that opens
//!   as a raw format with no preview, as an editor's bilevel export under a
//!   Nikon or a Sony Make does, which raw-files takes for a raw file; a
//!   DNG with no preview, as many are written; and a CR3 with no preview, as
//!   one whose pictures are HEVC is;
//! - every box of a file built from boxes can be read, but for one longer than
//!   the default cap on a box, which is counted;
//! - every entry's value can be read, but for one longer than the default
//!   cap on a value, which is counted;
//! - the camera's text to show follows its rules (below);
//! - the lens's text built from its range equals the lens model the file
//!   records, on every file but a DNG with an F-mount identifier (below);
//! - the diffraction compensation is the one the list of menu settings
//!   gives as its item: off for 0, on for 1, else none;
//! - every raw image has the metadata's raw size, and its crop the image
//!   size. Raw data that is not decoded, or that reports damage, is counted
//!   and not failed;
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
//! encrypted record, at a place that goes with the body. Some Canon files
//! record it in a plain record of their own, and no measured one is turned a
//! quarter turn. A file whose
//! orientation is a quarter turn, with no mirror, checks the place: its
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
//! A DNG made from a NEF has the identifier too, and a lens model that the
//! program that made it wrote. Lightroom writes `70.0-300.0 mm f/4.5-5.6` for
//! a lens of which the D7200 records no model. So on a DNG the two are
//! compared and counted, and may differ.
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
//! marker fails a RAW file's preview. In a JPEG file it is only counted, and
//! so it is in a DNG's preview, whose declared length some writers round up.
//!
//! One shape is counted and not failed: a NEF preview that ends early.
//! Its declared length is 2 more than a multiple of 512, and up to 513
//! bytes of other data follow the image's own end marker. The D600 and
//! the D3200 sometimes write it
//! (`docs/formats/nef/container-and-previews.md`, section 5).
//!
//! A preview of pixels has no marker: it is whole when it is exactly its width
//! times its height times the bytes of a pixel, as read: 3, or 6 for
//! `PreviewFormat::SensorRgb16`.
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
//! - Every list marks a primary, but for a recorded one with several points
//!   in focus, as Canon's.
//! - The focus point is that primary, in the list's frame and with its
//!   origin.
//! - A recorded list has one point without a number, or several, each in focus.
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
//!   of its own. How many raw and TIFF files hold IFD0's 0x02BC of
//!   another type than BYTE or UNDEFINED. Of the packets given, how many give each
//!   variant of the rating, or none, and how many give each IPTC Core
//!   value, by its name: never a number of stars or a text.
//! - **The IIM blocks**: how many files give one. How many give none but
//!   have what one is read from: IFD0's 0x83BB or 0x8649 in a raw or a
//!   TIFF file, an APP13 segment of Photoshop's in a JPEG file. Of the
//!   blocks given, how many declare UTF-8, and how many hold each dataset,
//!   by its record and number. How many give each IPTC Core value, by its
//!   name. How many hold a date and a time created that give no date. The
//!   number of datasets in the largest block: never a dataset's bytes.
//! - **The raw data**: how many files hold none; how many images decode, and
//!   how many of them report damage, by how the data is stored and what it
//!   decodes to; how many files are not decoded, by the layout; and how
//!   many are not read otherwise, by the kind of error.
//! - **The records a maker hides**: how many of the MakerNote's records
//!   are given deciphered, by tag. How many cannot be deciphered, by tag
//!   and the version their first four bytes give. How many fail to be
//!   read otherwise, by tag and kind of error: never a record's bytes.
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
//!
//! # The files
//!
//! These tallies are in files of their own, each with the unit tests it has:
//!
//! - `metadata.rs`: the metadata;
//! - `settings.rs`: the camera settings;
//! - `entries.rs`: the entries and their directories;
//! - `xmp.rs`: the XMP packets;
//! - `iim.rs`: the IIM blocks;
//! - `deciphered.rs`: the MakerNote records a maker hides;
//! - `raw.rs`: the raw data;
//! - `counts.rs`: the counts in capture order;
//! - `state.rs`: the rest of the camera's state;
//! - `focus.rs`: the focus point, the points used and the layout.
//!
//! `wholeness.rs` holds the scan for a JPEG's end, with its tests.

mod counts;
mod deciphered;
mod entries;
mod focus;
mod iim;
mod metadata;
mod raw;
mod settings;
mod state;
#[path = "../support/mod.rs"]
mod support;
mod wholeness;
mod xmp;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::env;
use std::fmt::{self, Write};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use counts::{COUNTS, CountTally, MIN_STEPS, STEPS_PER_FALL};
use deciphered::DecipheredTally;
use entries::EntriesTally;
use focus::FocusTally;
use iim::IimTally;
use metadata::{AUTHORSHIP_TEXTS, LENS_TEXT_SOURCES, LOCATION_PARTS, MetadataTally};
use raw::RawTally;
use raw_files::{
    ApsCCapture, Camera, CameraFile, CameraSettings, DateTime, FileBox, Format, Lens, MenuItem,
    MenuSetting, MenuSettingOrigin, MenuSettings, Metadata, Orientation, PreviewFormat, Rational,
    Size,
};
use settings::SettingsTally;
use state::{MIN_TURNED, StateTally, TURNED_PER_DISAGREEMENT};
use support::jpeg_stub::segment;
use wholeness::{LEFTOVERS_AFTER_END, Wholeness, wholeness};
use xmp::XmpTally;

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

/// What the run found in the files whose extension names one format, in
/// counts.
#[derive(Default)]
struct Tally {
    seen: usize,
    /// Files that could not be opened for reading.
    unreadable: usize,
    opened: usize,
    failures: BTreeMap<String, usize>,
    /// Files whose extension names TIFF or CR2 that raw-files refuses as a file
    /// of an unknown format: a raw file of a maker raw-files does not
    /// read, an editor's export of a shape no camera writes, or one of the three
    /// public files named `.cr2` that have no TIFF header. Printed,
    /// not asserted: such a file is no TIFF picture and no CR2, and the extension
    /// is all they share.
    refused_unknown: usize,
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
    /// Files that opened as DNG and hold no preview, which the format lets a
    /// file leave out.
    dng_without_preview: usize,
    /// Files that opened as CR3 and hold no preview, as one whose pictures are
    /// HEVC. Printed, not asserted.
    cr3_without_preview: usize,
    /// How many files list each number of boxes, of those that list any.
    box_counts: BTreeMap<usize, usize>,
    /// Boxes longer than the default cap on one. Printed, not asserted: a
    /// file's `mdat` is.
    boxes_over_cap: usize,
    /// Boxes under the cap that could not be read.
    unreadable_boxes: usize,
    not_whole_jpeg: usize,
    /// Files with a preview of pixels, any of their previews: a TIFF
    /// picture's, the thumbnail of most NEF files, or a CR2's sensor values.
    /// Printed, not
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
    /// the shape [`ends_early`](mod@wholeness) accepts: a whole JPEG with up to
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
    raw: RawTally,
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
        // Only a file named as a TIFF or a CR2 is refused apart, and only a file
        // that opened as TIFF may have no preview.
        if matches!(format, Format::Tiff | Format::Cr2) {
            writeln!(
                out,
                "refused as a file of an unknown format: {}",
                self.refused_unknown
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
        if self.formats.contains_key(&Format::Dng) {
            writeln!(
                out,
                "DNG files without a preview: {}",
                self.dng_without_preview
            )?;
        }
        if self.formats.contains_key(&Format::Cr3) {
            writeln!(
                out,
                "CR3 files without a preview: {}",
                self.cr3_without_preview
            )?;
            writeln!(out, "files by number of boxes: {:?}", self.box_counts)?;
            writeln!(
                out,
                "boxes longer than the cap on one: {}",
                self.boxes_over_cap
            )?;
            writeln!(
                out,
                "boxes that could not be read: {}",
                self.unreadable_boxes
            )?;
        }
        writeln!(out, "not a whole JPEG: {}", self.not_whole_jpeg)?;
        // A TIFF picture has previews of pixels, as most NEF files and every CR2 do:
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
        // opened as JPEG or as DNG can have other data after the end.
        if self.formats.contains_key(&Format::Nef) {
            writeln!(
                out,
                "previews that end before their declared length, by up to {LEFTOVERS_AFTER_END} bytes: {}",
                self.ends_early
            )?;
        }
        if self.formats.contains_key(&Format::Jpeg) || self.other_data_after_end > 0 {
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
        self.raw.print(out)?;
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
                .map(|(&on, files)| format!("{}: {files}", if on { "on" } else { "off" }))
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
            "files with a high ISO noise reduction: {}, by step: {:?}; with a long exposure noise reduction: {}, by choice: {:?}; with a multi-frame noise reduction: {}, of which on: {}",
            s.high_iso_noise_reduction,
            s.high_iso_noise_reductions,
            s.long_exposure_noise_reduction,
            s.long_exposure_noise_reductions,
            s.multi_frame_noise_reduction,
            s.multi_frame_noise_reduction_on
        )?;
        writeln!(
            out,
            "files with a vignetting correction: {}, by setting and step: {:?}; with a distortion correction: {}, by setting and choice: {:?}; with a chromatic aberration correction: {}, by setting and choice: {:?}",
            s.vignetting_correction,
            s.vignetting_corrections,
            s.distortion_correction,
            s.distortion_corrections,
            s.chromatic_aberration_correction,
            s.chromatic_aberration_corrections
        )?;
        writeln!(
            out,
            "files with a setting of one maker's alone, by getter and value: {:?}",
            s.one_makers_settings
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
            "files whose focus point is not their list's primary, or whose list lacks one it should have: {}",
            f.list_not_focus
        )?;
        writeln!(
            out,
            "files whose recorded points are not one without a number, or several in focus: {}",
            f.recorded_not_as_given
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

/// Counts the boxes of `camera_file` and reads each, into `tally`. A file that
/// is not built from boxes adds nothing.
fn check_boxes(camera_file: &CameraFile<CountingReader>, tally: &mut Tally) {
    let mut listed = 0;
    let mut boxes: Vec<&FileBox> = camera_file.boxes().iter().collect();
    while let Some(file_box) = boxes.pop() {
        listed += 1;
        let payload = file_box.payload_range();
        if payload.end - payload.start > raw_files::Limits::default().max_box_bytes() {
            tally.boxes_over_cap += 1;
        } else if camera_file.read_box(file_box).is_err() {
            tally.unreadable_boxes += 1;
        }
        boxes.extend(file_box.children());
    }
    if listed > 0 {
        *tally.box_counts.entry(listed).or_default() += 1;
    }
}

/// Opens `path`, whose extension names `named`, counts its metadata, reads
/// its largest preview and records what happened.
///
/// A file named as a TIFF or a CR2 that raw-files refuses as a file of an unknown
/// format is counted apart, not as a failure. So is a file that opens as
/// TIFF and whose picture is not among its previews; a largest preview
/// longer than the default cap on preview bytes; a file named as a TIFF
/// that opens as a raw format with no preview, as an editor's bilevel
/// export under a Nikon Make does; and a DNG or a CR3 with no preview.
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
            if matches!(named, Format::Tiff | Format::Cr2)
                && error.kind() == raw_files::ErrorKind::UnknownFormat =>
        {
            tally.refused_unknown += 1;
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
    // The records a maker hides and the raw data are read last, at each way
    // out, so that reading them adds nothing to the bytes counted for the preview.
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
        } else if format == Format::Dng {
            tally.dng_without_preview += 1;
        } else if format == Format::Cr3 {
            tally.cr3_without_preview += 1;
        } else {
            tally.no_preview += 1;
        }
        tally.deciphered.record(&camera_file);
        tally.raw.record(&camera_file);
        check_boxes(&camera_file, tally);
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
            if let Some(length) = pixels_length(&preview) {
                if u64::try_from(bytes.len()).ok() != Some(length) {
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
            tally.raw.record(&camera_file);
            check_boxes(&camera_file, tally);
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
    tally.raw.record(&camera_file);
    check_boxes(&camera_file, tally);
    check_pixels(&camera_file, tally);
}

/// How many bytes `preview` must have when it is pixels, from its size: 3 for
/// each, or 6 for the sensor's values of 16 bits. `None` for a JPEG.
fn pixels_length(preview: &raw_files::Preview) -> Option<u64> {
    let bytes = match preview.format() {
        PreviewFormat::Jpeg => return None,
        PreviewFormat::Rgb8 | PreviewFormat::SensorRgb8 => 3,
        PreviewFormat::SensorRgb16 => 6,
        other => panic!("a kind of preview this test does not know: {other}"),
    };
    Some(preview.size().area() * bytes)
}

/// Counts `camera_file` among the files with a preview of pixels when it
/// has one, and checks each such preview but the largest, which [`check`]
/// reads: it must read whole, exactly the bytes of its size
/// ([`pixels_length`]). A preview over the default cap is counted apart, as a
/// largest one is.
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
        .filter_map(|preview| Some((preview, pixels_length(preview)?)))
        .collect();
    if previews.is_empty() {
        return;
    }
    tally.with_pixels += 1;
    let others: Vec<_> = previews
        .into_iter()
        .filter(|&(preview, _)| Some(*preview) != largest)
        .collect();
    for (preview, length) in others {
        match camera_file.read_preview(preview) {
            Ok(bytes) => {
                if u64::try_from(bytes.len()).ok() != Some(length) {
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
            tally.unreadable_boxes, 0,
            "some boxes of {format} files could not be read"
        );
        assert_eq!(
            tally.entries.unreadable_values, 0,
            "some values of {format} files' entries could not be read"
        );
        assert_eq!(
            tally.raw.disagreements, 0,
            "some raw images of {format} files are not of the size the metadata gives"
        );
        assert_eq!(
            tally.metadata.display_name_not_by_rule, 0,
            "some {format} files' camera's text to show breaks its rules"
        );
        // The program that made a DNG from a NEF writes a lens model of its own.
        if *format != Format::Dng {
            assert_eq!(
                tally.metadata.lens_built_text_differs, 0,
                "some {format} files' lens's built text differs from the lens model they record"
            );
        }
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
            f.recorded_not_as_given, 0,
            "some recorded lists of {format} files are not one point without a number, or several in focus"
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
        .with_camera_settings(CameraSettings::default().with_diffraction_compensation(true));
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
        "files with a diffraction compensation, by setting: {on: 1}, bodies: 1,",
        "menu blocks, files read / left out / with no list: 0 / 2 / 0, \
         pairs of body and firmware: 1",
        "Nikon: 2 cameras, 0 of at least 20 steps, 1 rises",
    ] {
        assert!(output.contains(line), "no line {line:?} in:\n{output}");
    }
}

/// Entropy-coded data in miniature.
const SCAN: &[u8] = &[0x12, 0x34, 0x56, 0x78];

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

/// A camera's state with a roll of `degrees` whole degrees, as a Nikon
/// file stores it, over 65,536.
fn rolled(degrees: u32) -> raw_files::CameraState {
    let roll = Rational::new(degrees * 65_536, 65_536).unwrap();
    raw_files::CameraState::default().with_roll(roll)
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
    assert_eq!(tally.refused_unknown, 1);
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

#[test]
fn a_cr3_is_counted_with_its_boxes_and_fails_nothing() {
    use support::cr3::{BoxBuilder, cr3, file, first_mut, hevc_cr3};
    let dir = env::temp_dir().join(format!("raw-files-corpus-cr3-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut boxes = hevc_cr3();
    let over_cap = raw_files::Limits::default().max_box_bytes() + 1;
    first_mut(&mut boxes, b"mdat").before = vec![0; usize::try_from(over_cap).unwrap()];
    boxes.push(BoxBuilder::new(b"free"));
    let path = dir.join("small.cr3");
    fs::write(&path, file(&boxes)).unwrap();
    let mut tally = Tally::default();
    check(&path, Format::Cr3, &mut tally);
    // One with JPEG pictures is not among those without a preview.
    let mut with_previews = Tally::default();
    fs::write(&path, file(&cr3())).unwrap();
    check(&path, Format::Cr3, &mut with_previews);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(with_previews.cr3_without_preview, 0);
    assert_eq!(with_previews.preview_counts, BTreeMap::from([(3, 1)]));
    assert_eq!(with_previews.not_whole_jpeg, 0);
    assert_eq!(with_previews.orientation_disagreements, 0);
    assert_eq!(tally.formats, BTreeMap::from([(Format::Cr3, 1)]));
    assert_eq!((tally.cr3_without_preview, tally.no_preview), (1, 0));
    assert_eq!((tally.boxes_over_cap, tally.unreadable_boxes), (1, 0));
    let listed: usize = boxes.iter().map(BoxBuilder::count).sum();
    assert_eq!(tally.box_counts, BTreeMap::from([(listed, 1)]));

    let mut output = String::new();
    report(&mut output, &BTreeMap::from([(Format::Cr3, tally)]), 0, 0).unwrap();
    assert!(
        output.contains("CR3 files without a preview: 1\n"),
        "{output}"
    );
    assert!(
        output.contains(&format!("files by number of boxes: {{{listed}: 1}}\n")),
        "{output}"
    );
}

#[test]
fn a_dng_without_a_preview_is_counted_and_fails_nothing() {
    let dir = env::temp_dir().join(format!("raw-files-corpus-dng-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let mut tally = Tally::default();
    // A DNG of one directory, with nothing but its version.
    let mut bare = support::tiff_builder::TiffBuilder::new(support::tiff_builder::Order::Little);
    let ifd0 = bare.ifd();
    bare.byte(ifd0, 0xC612, &[1, 4, 0, 0]);
    let path = dir.join("bare.dng");
    fs::write(&path, bare.build().bytes).unwrap();
    check(&path, Format::Dng, &mut tally);
    fs::remove_dir_all(&dir).unwrap();
    assert_eq!(tally.formats, BTreeMap::from([(Format::Dng, 1)]));
    assert_eq!(tally.dng_without_preview, 1);
    assert_eq!(tally.no_preview, 0);

    let mut output = String::new();
    report(&mut output, &BTreeMap::from([(Format::Dng, tally)]), 0, 0).unwrap();
    assert!(
        output.contains("DNG files without a preview: 1\n"),
        "{output}"
    );
}
