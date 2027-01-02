// SPDX-License-Identifier: GPL-3.0-or-later

//! Canon MakerNotes built in code, for the unit tests of Canon's reader and for
//! the integration tests, which put them into whole files
//! (`tests/support/canon_files.rs`).
//!
//! [`rf`] is laid out as a body with an RF lens writes one, [`older`] as an early DSLR
//! does, and [`compact`] as a PowerShot. The names, the texts, the serial number and the settings are made
//! up.

use super::tiff_builder::{IfdId, Order, TiffBuilder};

/// Writes a MakerNote's entries into a directory.
pub type Note = fn(&mut TiffBuilder, IfdId);

/// The tags of the entries that the notes here hold.
pub const CAMERA_SETTINGS: u16 = 0x0001;
pub const SHOT_INFO: u16 = 0x0004;
pub const OWNER_NAME: u16 = 0x0009;
pub const SERIAL_NUMBER: u16 = 0x000C;
pub const SERIAL_NUMBER_FORMAT: u16 = 0x0015;
pub const AF_INFO: u16 = 0x0012;
pub const AF_INFO_2: u16 = 0x0026;
pub const WB_INFO: u16 = 0x0029;
pub const TIME_INFO: u16 = 0x0035;
pub const AF_INFO_3: u16 = 0x003C;
pub const FILE_INFO: u16 = 0x0093;
pub const LENS_MODEL: u16 = 0x0095;
pub const ASPECT_INFO: u16 = 0x009A;
pub const PROCESSING_INFO: u16 = 0x00A0;
pub const COLOR_SPACE: u16 = 0x00B4;
pub const SENSOR_INFO: u16 = 0x00E0;
pub const COLOR_DATA: u16 = 0x4001;
pub const AF_MICRO_ADJ: u16 = 0x4013;
pub const USER_PICTURE_STYLES: u16 = 0x4008;
pub const VIGNETTING_CORR_2: u16 = 0x4016;
pub const LIGHTING_OPT: u16 = 0x4018;
pub const MULTI_EXP: u16 = 0x4021;
pub const HDR_INFO: u16 = 0x4025;
pub const FOCUS_BRACKETING_INFO: u16 = 0x4053;
pub const LEVEL_INFO: u16 = 0x4059;

/// The number of the RF lens of [`rf`].
pub const RF_NUMBER: u16 = 303;

/// The number of the EF lens of [`older`].
pub const EF_NUMBER: u16 = 45;

/// The serial number of [`older`], which has nine digits.
pub const SERIAL: u32 = 330_113_864;

/// A record of `count` SHORTs: number 0 is its length in bytes, `numbers` are each
/// at their place, and every other number is 0.
pub fn record(count: usize, numbers: &[(usize, u16)]) -> Vec<u16> {
    let mut record = vec![0; count];
    record[0] = u16::try_from(count * 2).unwrap();
    for &(place, number) in numbers {
        record[place] = number;
    }
    record
}

/// The same of `count` LONGs.
pub fn long_record(count: usize, numbers: &[(usize, u32)]) -> Vec<u32> {
    let mut record = vec![0; count];
    record[0] = u32::try_from(count * 4).unwrap();
    for &(place, number) in numbers {
        record[place] = number;
    }
    record
}

/// A ColorData of `count` numbers, whose first is `version`: `numbers` are each at their
/// place, and every other number is 1, which is no level of a file.
pub fn color_data(version: i16, count: usize, numbers: &[(usize, u16)]) -> Vec<u16> {
    let mut record = vec![1; count];
    record[0] = version.cast_unsigned();
    with(record, numbers)
}

/// The WBInfo of a PowerShot G9, whose set of four numbers at `place` is `set`: green,
/// red, blue and green. The place counts 32-bit numbers, and every other one is 1.
pub fn wb_info(place: usize, set: [i32; 4]) -> Vec<u8> {
    let mut numbers = [1; 512];
    numbers[place..place + 4].copy_from_slice(&set);
    numbers
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

/// The SensorInfo of raw data of `size`, in which the picture's first column and row and
/// its last ones are `borders`. It bounds no masked border.
pub fn sensor_info(size: (u16, u16), borders: [u16; 4]) -> Vec<u16> {
    let [left, top, right, bottom] = borders;
    record(
        17,
        &[
            (1, size.0),
            (2, size.1),
            (5, left),
            (6, top),
            (7, right),
            (8, bottom),
        ],
    )
}

/// `record` with `numbers`, each at its place.
pub fn with(mut record: Vec<u16>, numbers: &[(usize, u16)]) -> Vec<u16> {
    for &(place, number) in numbers {
        record[place] = number;
    }
    record
}

/// `number` as Canon stores a negative one in a SHORT.
pub const fn signed(number: i16) -> u16 {
    number.cast_unsigned()
}

/// `text`, filled with NULs up to `len` bytes less the one the builder adds, as
/// Canon fills its texts.
pub fn padded(text: &str, len: usize) -> String {
    format!("{text:\0<width$}", width = len - 1)
}

/// The CameraSettings of a lens of 24 to 105 mm, whose number is `lens`, in
/// `units` to a millimeter.
pub fn settings(count: usize, lens: u16, units: u16) -> Vec<u16> {
    record(
        count,
        &[(22, lens), (23, 105 * units), (24, 24 * units), (25, units)],
    )
}

/// What a focus record holds beside its AF-area mode.
#[derive(Clone, Copy)]
pub struct FocusAreas<'a> {
    /// The size of a picture, which the record gives before that of its frame.
    pub picture: (u16, u16),
    /// The size of the frame that the areas lie in.
    pub frame: (u16, u16),
    /// The number of valid areas, as the record gives it.
    pub valid: u16,
    /// Each area that the record has room for: its width and height, then X and Y of its
    /// center, from the middle of the frame. AFInfo gives the first's size to all.
    pub areas: &'a [(u16, u16, i16, i16)],
    /// The areas in focus, by number.
    pub in_focus: &'a [usize],
    /// The areas selected. AFInfo does not hold them.
    pub selected: &'a [usize],
    /// The number of the primary area, 65535 for none.
    pub primary: u16,
}

impl FocusAreas<'_> {
    /// The numbers that both forms start with, but for AFInfo2's first two.
    fn head(&self) -> Vec<u16> {
        let areas = u16::try_from(self.areas.len()).unwrap();
        let (picture, frame) = (self.picture, self.frame);
        vec![areas, self.valid, picture.0, picture.1, frame.0, frame.1]
    }

    /// One bit for each area of the record, set for `areas`.
    fn bits(&self, areas: &[usize]) -> Vec<u16> {
        let mut words = vec![0; self.areas.len().div_ceil(16)];
        for area in areas {
            words[area / 16] |= 1 << (area % 16);
        }
        words
    }

    /// X of every center, then Y of every center.
    fn centers(&self) -> impl Iterator<Item = u16> {
        let xs = self.areas.iter().map(|area| signed(area.2));
        xs.chain(self.areas.iter().map(|area| signed(area.3)))
    }

    /// The record as AFInfo2 and AFInfo3 are laid out, under the AF-area mode `mode`. A
    /// run of numbers that no part here names, one bit an area, lies before the primary.
    pub fn record(&self, mode: u16) -> Vec<u16> {
        let mut record = vec![0, mode];
        record.extend(self.head());
        record.extend(self.areas.iter().map(|area| area.0));
        record.extend(self.areas.iter().map(|area| area.1));
        record.extend(self.centers());
        record.extend(self.bits(self.in_focus));
        record.extend(self.bits(self.selected));
        record.extend(self.bits(&[]));
        record.push(self.primary);
        record[0] = u16::try_from(record.len() * 2).unwrap();
        record
    }

    /// The same as AFInfo is laid out.
    pub fn old_record(&self) -> Vec<u16> {
        let mut record = self.head();
        record.extend([self.areas[0].0, self.areas[0].1]);
        record.extend(self.centers());
        record.extend(self.bits(self.in_focus));
        record.push(self.primary);
        record
    }
}

/// The focus areas of [`rf`]: of its three valid ones, the second and the third are in
/// focus. The first alone lies below the middle.
pub const RF_AREAS: FocusAreas = FocusAreas {
    picture: (6000, 4000),
    frame: (6000, 4000),
    valid: 3,
    areas: &[
        (360, 300, -390, -1365),
        (360, 300, 390, 1024),
        (360, 300, 780, 1024),
        (0, 0, 0, 0),
    ],
    in_focus: &[1, 2],
    selected: &[0, 1, 2],
    primary: u16::MAX,
};

/// The focus areas of [`compact`], in a frame where each axis has a unit of its own. The
/// second is the primary.
pub const COMPACT_AREAS: FocusAreas = FocusAreas {
    picture: (6000, 4000),
    frame: (100, 1000),
    valid: 2,
    areas: &[(10, 123, 10, -123), (10, 123, 20, -123)],
    in_focus: &[0, 1],
    selected: &[],
    primary: 1,
};

/// The part that [`rf`]'s aspect ratio of 1:1 keeps of the picture of 6000 by 4000
/// pixels that a built CR3 says it holds: its corner and its size.
pub const SQUARE: [u32; 4] = [1000, 0, 4000, 4000];

/// The MakerNote of a body with an RF lens: no serial number and no name of an
/// owner, and entries out of the order of their tags. The camera was set to:
///
/// - continuous drive, in which the picture is the second of its burst, AI Servo AF in live view and the whole area;
/// - a color temperature of 6000 K, corrected by 9 steps to blue and 4 to green;
/// - the electronic shutter, stabilization, Adobe RGB, and no bracketing;
/// - a flash unit with E-TTL, at -1 2/3 EV;
/// - AF Microadjustment by lens, by +2, daylight saving time, and a ratio of 1:1;
/// - the second Picture Style of the photographer's own, made from Landscape, with a
///   sharpness of 4, 2 and 3, a contrast of -1 and a saturation of +2;
/// - the Auto Lighting Optimizer high, Highlight tone priority, HDR shooting (PQ), and
///   no HDR Mode;
/// - the corrections of peripheral illumination and chromatic aberration, which were
///   made, that of distortion, which was not, and the Digital Lens Optimizer;
/// - Dual Pixel RAW, anti-flicker shooting, nine exposures merged by their average, a
///   Clarity of -1, and the scene food;
/// - high ISO noise reduction high, and long exposure noise reduction auto;
/// - auto ISO, a small raw of the medium size, and a JPEG of the quality superfine.
///
/// It focused on two areas, side by side and above the middle.
///
/// The camera had a temperature of 25 degrees, was turned 3.5 degrees clockwise and looked
/// up by 2.1.
pub fn rf(tiff: &mut TiffBuilder, ifd: IfdId) {
    let camera = with(
        settings(73, 61182, 1),
        &[
            (3, 5),
            (5, 8),
            (11, 68),
            (7, 257),
            (13, signed(-1)),
            (14, 2),
            (16, 15),
            (29, 0x4008),
            (34, 257),
            (46, 1),
            (51, signed(-1)),
            (52, 1),
        ],
    );
    let [left, top, width, height] = SQUARE;
    let processing = record(
        19,
        &[
            (2, 4),
            (9, 6000),
            (10, 34),
            (12, signed(-9)),
            (13, 4),
            (14, 2),
            (15, 3),
        ],
    );
    tiff.unsorted(ifd)
        .short(
            ifd,
            FILE_INFO,
            &record(
                91,
                &[
                    (14, signed(-1)),
                    (15, signed(-1)),
                    (23, 2),
                    (32, 1),
                    (61, RF_NUMBER),
                ],
            ),
        )
        .short(
            ifd,
            SHOT_INFO,
            &record(
                34,
                &[(7, 9), (9, 2), (12, 153), (15, signed(-52)), (26, 248)],
            ),
        )
        .short(ifd, PROCESSING_INFO, &processing)
        .short(ifd, USER_PICTURE_STYLES, &[135, 131, 65])
        .short(ifd, AF_INFO_2, &RF_AREAS.record(22))
        .short(ifd, COLOR_SPACE, &[2])
        .long(ifd, TIME_INFO, &[16, 60, 20, 60])
        .long(ifd, AF_MICRO_ADJ, &[20, 2, 20, 10, u32::MAX])
        .long(
            ifd,
            LIGHTING_OPT,
            &long_record(14, &[(2, 2), (3, 1), (4, 1), (5, 2), (10, 1), (11, 1)]),
        )
        .long(ifd, VIGNETTING_CORR_2, &long_record(10, &[(5, 1), (6, 1)]))
        .long(ifd, MULTI_EXP, &long_record(5, &[(1, 1), (2, 1), (3, 9)]))
        .long(ifd, HDR_INFO, &long_record(9, &[]))
        .long(ifd, FOCUS_BRACKETING_INFO, &[36, 0, 0, 0, 0, 0, 0, 0, 0])
        .long(ifd, LEVEL_INFO, &long_record(10, &[(4, 3565), (5, 21)]))
        .long(ifd, ASPECT_INFO, &[1, width, height, left, top])
        .ascii(ifd, OWNER_NAME, &padded("", 32))
        .short(ifd, CAMERA_SETTINGS, &camera)
        .ascii(ifd, LENS_MODEL, &padded("RF24-105mm F4 L IS USM", 138));
}

/// The MakerNote of an early DSLR: the serial number and the owner's name are here
/// alone, and there is no FileInfo. The camera was set to a self-timer of ten seconds,
/// manual focus, ISO 200, daylight and exposure bracketing, and fired its own flash at
/// +1/3 EV. It records no stabilization
/// and no temperature.
pub fn older(tiff: &mut TiffBuilder, ifd: IfdId) {
    let camera = with(
        settings(46, EF_NUMBER, 1),
        &[
            (2, 100),
            (7, 3),
            (11, 1),
            (16, 0x40C8),
            (29, 0x2008),
            (34, signed(-1)),
        ],
    );
    let shot = record(34, &[(7, 1), (15, 12), (16, signed(-1)), (26, 252)]);
    // One size for nine areas, none of them in focus.
    let areas = FocusAreas {
        valid: 9,
        areas: &[(182, 182, 0, 0); 9],
        in_focus: &[],
        ..RF_AREAS
    };
    tiff.short(ifd, CAMERA_SETTINGS, &camera)
        .short(ifd, SHOT_INFO, &shot)
        .short(ifd, AF_INFO, &areas.old_record())
        .ascii(ifd, OWNER_NAME, &padded("Claude Monet", 32))
        .long(ifd, SERIAL_NUMBER, &[SERIAL])
        .long(ifd, SERIAL_NUMBER_FORMAT, &[0xA000_0000])
        .ascii(ifd, LENS_MODEL, &padded("EF24-105mm f/4L IS USM", 64));
}

/// The MakerNote of a compact, as far as the focus goes: the camera's kind, one-shot AF
/// and the focus record of its own.
pub fn compact(tiff: &mut TiffBuilder, ifd: IfdId) {
    let camera = with(settings(48, 0xFFFF, 100), &[(7, 4)]);
    tiff.short(ifd, CAMERA_SETTINGS, &camera)
        .short(ifd, SHOT_INFO, &record(34, &[(26, 250)]))
        .short(ifd, AF_INFO_3, &COMPACT_AREAS.record(6));
}

/// `note` as a TIFF structure of its own, as the `CMT3` box of a CR3 holds one.
pub fn structure(note: Note) -> Vec<u8> {
    let mut tiff = TiffBuilder::new(Order::Little);
    let ifd = tiff.ifd();
    note(&mut tiff, ifd);
    tiff.build().bytes
}
