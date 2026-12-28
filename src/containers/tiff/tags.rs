// SPDX-License-Identifier: GPL-3.0-or-later

//! The numbers of the TIFF and Exif tags the crate reads.
//!
//! A tag says what an entry of an IFD means; its number is how the file
//! names it. Each constant here is documented with what the tag is for, so
//! that the code reading it can use the name alone. Only the tags something
//! reads are listed, in the order of their numbers: a tag joins this list
//! with its first reader.
//!
//! A constant takes its number from the public one of [`crate::tags`] that
//! names the same tag, so that each number is written once; its docs here
//! say what a reader does with the tag. A tag no specification names would
//! keep a number of its own.

/// The rule the file follows, as text (InteroperabilityIndex), read from
/// the Interoperability IFD, the one IFD where tag 0x0001 has this
/// meaning. `R98` is a DCF basic file and `R03` a DCF option file, which is
/// how a file in Adobe RGB names its color space when its ColorSpace says
/// only "uncalibrated".
pub(crate) const INTEROP_INDEX: u16 = crate::tags::interop::INTEROPERABILITY_INDEX;

/// Whether the latitude lies north or south of the equator
/// (GPSLatitudeRef), as the text `N` or `S`, read from the GPS IFD. The
/// GPS IFD's tags number from 0x0000, so their numbers repeat other
/// directories': each has its meaning in the GPS IFD alone.
pub(crate) const GPS_LATITUDE_REF: u16 = crate::tags::gps::GPS_LATITUDE_REF;

/// The latitude (GPSLatitude), as three fractions of type RATIONAL,
/// degrees, minutes and seconds, read from the GPS IFD.
pub(crate) const GPS_LATITUDE: u16 = crate::tags::gps::GPS_LATITUDE;

/// Whether the longitude lies east or west of the prime meridian
/// (GPSLongitudeRef), as the text `E` or `W`, read from the GPS IFD.
pub(crate) const GPS_LONGITUDE_REF: u16 = crate::tags::gps::GPS_LONGITUDE_REF;

/// The longitude (GPSLongitude), as three fractions of type RATIONAL,
/// degrees, minutes and seconds, read from the GPS IFD.
pub(crate) const GPS_LONGITUDE: u16 = crate::tags::gps::GPS_LONGITUDE;

/// Whether the altitude lies above or below its reference
/// (GPSAltitudeRef), as one BYTE, read from the GPS IFD: 0 and 2 above, 1
/// and 3 below.
pub(crate) const GPS_ALTITUDE_REF: u16 = crate::tags::gps::GPS_ALTITUDE_REF;

/// The altitude in meters (GPSAltitude), as one fraction of type
/// RATIONAL, read from the GPS IFD.
pub(crate) const GPS_ALTITUDE: u16 = crate::tags::gps::GPS_ALTITUDE;

/// The time of day in UTC (GPSTimeStamp), as three fractions of type
/// RATIONAL, hours, minutes and seconds, read from the GPS IFD.
pub(crate) const GPS_TIME_STAMP: u16 = crate::tags::gps::GPS_TIME_STAMP;

/// The north the image direction counts from (GPSImgDirectionRef), as the
/// text `T` for true north or `M` for magnetic north, read from the GPS
/// IFD.
pub(crate) const GPS_IMG_DIRECTION_REF: u16 = crate::tags::gps::GPS_IMG_DIRECTION_REF;

/// The direction the camera faced (GPSImgDirection), as one fraction of
/// type RATIONAL, in degrees from 0 to 359.99, read from the GPS IFD.
pub(crate) const GPS_IMG_DIRECTION: u16 = crate::tags::gps::GPS_IMG_DIRECTION;

/// The geodetic datum the position is given in (GPSMapDatum), as text,
/// such as `WGS-84`, read from the GPS IFD.
pub(crate) const GPS_MAP_DATUM: u16 = crate::tags::gps::GPS_MAP_DATUM;

/// The date in UTC (GPSDateStamp), as the text `YYYY:MM:DD`, read from the
/// GPS IFD.
pub(crate) const GPS_DATE_STAMP: u16 = crate::tags::gps::GPS_DATE_STAMP;

/// Whether the image an IFD describes is the full-resolution image, a
/// reduced-resolution copy of it, or a page of several (NewSubfileType): a
/// bit field, 0 for the full-resolution image.
pub(crate) const NEW_SUBFILE_TYPE: u16 = crate::tags::tiff::NEW_SUBFILE_TYPE;

/// The width in pixels of the image an IFD describes (ImageWidth), as a
/// SHORT or a LONG: read from the IFD of the raw data, its raw size, and
/// from IFD0 to tell whether the file is a picture.
pub(crate) const IMAGE_WIDTH: u16 = crate::tags::tiff::IMAGE_WIDTH;

/// The height in pixels of the image an IFD describes (ImageLength), as a
/// SHORT or a LONG: read from the IFD of the raw data, its raw size, and
/// from IFD0 to tell whether the file is a picture.
pub(crate) const IMAGE_LENGTH: u16 = crate::tags::tiff::IMAGE_LENGTH;

/// How many bits each sample of the image's pixels holds, one value per
/// sample (BitsPerSample).
pub(crate) const BITS_PER_SAMPLE: u16 = crate::tags::tiff::BITS_PER_SAMPLE;

/// How the image's data is compressed (Compression): 1 for none, 6 and 7
/// for JPEG, and values of the vendors' own.
pub(crate) const COMPRESSION: u16 = crate::tags::tiff::COMPRESSION;

/// What the image's samples mean (PhotometricInterpretation): RGB, YCbCr,
/// a color filter array of sensor data, and so on.
pub(crate) const PHOTOMETRIC_INTERPRETATION: u16 = crate::tags::tiff::PHOTOMETRIC_INTERPRETATION;

/// What the picture shows, as free text (ImageDescription), read from
/// IFD0: a description its author wrote, or a text some cameras write by
/// themselves whatever the picture.
pub(crate) const IMAGE_DESCRIPTION: u16 = crate::tags::tiff::IMAGE_DESCRIPTION;

/// The manufacturer of the camera that wrote the file, as text (Make), read
/// from IFD0: what tells one vendor's files from another's.
pub(crate) const MAKE: u16 = crate::tags::tiff::MAKE;

/// The model of the camera that wrote the file, as text (Model), read from
/// IFD0, such as `NIKON Z 9`.
pub(crate) const MODEL: u16 = crate::tags::tiff::MODEL;

/// Where each strip of the image's data starts, as absolute offsets
/// (StripOffsets).
pub(crate) const STRIP_OFFSETS: u16 = crate::tags::tiff::STRIP_OFFSETS;

/// What a viewer must do to the stored pixels to show the image upright
/// (Orientation): one of the eight Exif values.
pub(crate) const ORIENTATION: u16 = crate::tags::tiff::ORIENTATION;

/// How many samples each pixel of the image holds (SamplesPerPixel), as a
/// SHORT: 3 for a picture in RGB or YCbCr.
pub(crate) const SAMPLES_PER_PIXEL: u16 = crate::tags::tiff::SAMPLES_PER_PIXEL;

/// How many rows of the image each strip holds but the last, which holds what
/// is left (RowsPerStrip): all of them when the tag is missing.
pub(crate) const ROWS_PER_STRIP: u16 = crate::tags::tiff::ROWS_PER_STRIP;

/// How many bytes each strip of the image's data takes, one value per
/// strip (StripByteCounts).
pub(crate) const STRIP_BYTE_COUNTS: u16 = crate::tags::tiff::STRIP_BYTE_COUNTS;

/// Whether a pixel's samples lie together, 1, or each sample in a plane of
/// its own, 2 (PlanarConfiguration): 1 when the tag is missing.
pub(crate) const PLANAR_CONFIGURATION: u16 = crate::tags::tiff::PLANAR_CONFIGURATION;

/// How many places of luma go with one sample of chroma, across and down
/// (YCbCrSubSampling), read from the directory of a YCbCr raw.
pub(crate) const Y_CB_CR_SUB_SAMPLING: u16 = crate::tags::tiff::Y_CB_CR_SUB_SAMPLING;

/// The numbers of black and white in the luma, and of no color and full color
/// in each chroma (ReferenceBlackWhite), read from the directory of a YCbCr
/// raw.
pub(crate) const REFERENCE_BLACK_WHITE: u16 = crate::tags::tiff::REFERENCE_BLACK_WHITE;

/// The name and version of the firmware or program that wrote the file, as
/// text (Software), read from IFD0. A camera writes its firmware version
/// there, such as `Ver.01.00`, and a program that rewrites the file its own
/// name.
pub(crate) const SOFTWARE: u16 = crate::tags::tiff::SOFTWARE;

/// The name of the main person who made the picture, as text (Artist),
/// read from IFD0.
pub(crate) const ARTIST: u16 = crate::tags::tiff::ARTIST;

/// How the numbers of an image's samples are written (SampleFormat): 1 for
/// whole numbers without a sign, as when the tag is missing, and 3 for
/// floating-point ones.
pub(crate) const SAMPLE_FORMAT: u16 = crate::tags::tiff::SAMPLE_FORMAT;

/// The width in pixels of each tile of an image stored in tiles
/// (TileWidth).
pub(crate) const TILE_WIDTH: u16 = crate::tags::tiff::TILE_WIDTH;

/// The height in pixels of each tile of an image stored in tiles
/// (TileLength).
pub(crate) const TILE_LENGTH: u16 = crate::tags::tiff::TILE_LENGTH;

/// Where each tile of an image stored in tiles starts (TileOffsets).
pub(crate) const TILE_OFFSETS: u16 = crate::tags::tiff::TILE_OFFSETS;

/// How many bytes each tile of an image stored in tiles takes
/// (TileByteCounts).
pub(crate) const TILE_BYTE_COUNTS: u16 = crate::tags::tiff::TILE_BYTE_COUNTS;

/// The offsets of an IFD's child IFDs (SubIFDs), which describe further
/// images of the file.
pub(crate) const SUB_IFDS: u16 = crate::tags::tiff::SUB_IFDS;

/// The tables of a JPEG-compressed image (JPEGTables), which TIFF
/// Technical Note 2 lets a writer keep out of every strip: a strip of
/// such an image is a stream without its tables, which no decoder reads
/// alone. Its presence is all the preview finder asks. [`crate::tags`]
/// has no constant for it, as for [`XMP`].
pub(crate) const JPEG_TABLES: u16 = 0x015B;

/// Where an embedded JPEG stream starts, as an absolute offset
/// (JPEGInterchangeFormat): how most RAW files point at a preview.
pub(crate) const JPEG_INTERCHANGE_FORMAT: u16 = crate::tags::tiff::JPEG_INTERCHANGE_FORMAT;

/// How many bytes the embedded JPEG stream that
/// [`JPEG_INTERCHANGE_FORMAT`] points at takes
/// (JPEGInterchangeFormatLength).
pub(crate) const JPEG_INTERCHANGE_FORMAT_LENGTH: u16 =
    crate::tags::tiff::JPEG_INTERCHANGE_FORMAT_LENGTH;

/// The XMP packet a TIFF file embeds, read from IFD0: XMP Part 3's "XMP
/// metadata tag", of type UNDEFINED or BYTE, its value the packet's bytes
/// in UTF-8 (Table 13, p. 19). [`crate::tags`] has no constant for it, as
/// none of the documents its names come from names it, so the number is
/// written here.
pub(crate) const XMP: u16 = 0x02BC;

/// How many rows and columns the pattern of the color filter array repeats
/// after (CFARepeatPatternDim), as two SHORTs, read from the IFD of the raw
/// data. TIFF/EP names it, whose tags [`crate::tags`] does not list.
pub(crate) const CFA_REPEAT_PATTERN_DIM: u16 = 0x828D;

/// The color of each place of that pattern (CFAPattern), as one byte each,
/// in rows from the top, read from the IFD of the raw data. TIFF/EP names
/// it too. Exif's own CFAPattern is another tag, 0xA302.
pub(crate) const CFA_PATTERN: u16 = 0x828E;

/// The IIM block a TIFF file embeds, read from IFD0: XMP Part 3's "IPTC
/// dataset" tag (Table 12, p. 19), whose value is the block's bytes, of
/// whatever type it is written. [`crate::tags`] has no constant for it,
/// as for [`XMP`].
pub(crate) const IPTC: u16 = 0x83BB;

/// Photoshop's image resources a TIFF file embeds, read from IFD0, which
/// can repeat the IIM block as resource 1028 (XMP Part 3, Table 12, p. 19,
/// and §3.1.3, p. 66). [`crate::tags`] has no constant for it, as for
/// [`XMP`].
pub(crate) const PHOTOSHOP: u16 = 0x8649;

/// The copyright notice of whoever holds the rights to the picture, as
/// text (Copyright), read from IFD0.
pub(crate) const COPYRIGHT: u16 = crate::tags::tiff::COPYRIGHT;

/// How long the shutter was open, in seconds, as a fraction of type
/// RATIONAL (ExposureTime), read from the Exif IFD, such as 10/3200 for
/// 1/320 s.
pub(crate) const EXPOSURE_TIME: u16 = crate::tags::exif::EXPOSURE_TIME;

/// The f-number the picture was taken at, as a fraction of type RATIONAL
/// (FNumber), read from the Exif IFD, such as 900/100 for f/9.
pub(crate) const F_NUMBER: u16 = crate::tags::exif::F_NUMBER;

/// The offset of the IFD that holds the Exif capture metadata (Exif IFD
/// Pointer), read from IFD0.
pub(crate) const EXIF_IFD: u16 = crate::tags::tiff::EXIF_IFD_POINTER;

/// How the camera chose the exposure, as a SHORT (ExposureProgram), read
/// from the Exif IFD. 1 is manual, 2 program, 3 aperture priority and 4
/// shutter priority; 5 to 8 are programs biased toward a kind of subject,
/// and 0 is "not defined".
pub(crate) const EXPOSURE_PROGRAM: u16 = crate::tags::exif::EXPOSURE_PROGRAM;

/// The offset of IFD0's GPS IFD (GPS Info IFD Pointer), the directory
/// that holds where the picture was taken, as Exif's GPS tags record it.
pub(crate) const GPS_IFD: u16 = crate::tags::tiff::GPS_INFO_IFD_POINTER;

/// The sensitivity the picture was taken at, as a SHORT or a LONG
/// (PhotographicSensitivity, called ISOSpeedRatings before Exif 2.3), read
/// from the Exif IFD: the ISO. Exif writes 65535 for a sensitivity of 65535
/// or more.
pub(crate) const PHOTOGRAPHIC_SENSITIVITY: u16 = crate::tags::exif::PHOTOGRAPHIC_SENSITIVITY;

/// The recommended exposure index of the camera as ISO 12232 defines it,
/// as a LONG (RecommendedExposureIndex), read from the Exif IFD: what
/// gives the ISO when PhotographicSensitivity cannot.
pub(crate) const RECOMMENDED_EXPOSURE_INDEX: u16 = crate::tags::exif::RECOMMENDED_EXPOSURE_INDEX;

/// The ISO speed of the camera as ISO 12232 defines it, as a LONG
/// (ISOSpeed), read from the Exif IFD: what gives the ISO when neither
/// PhotographicSensitivity nor RecommendedExposureIndex can.
pub(crate) const ISO_SPEED: u16 = crate::tags::exif::ISO_SPEED;

/// When the picture was taken, as the camera's clock showed it, as text in
/// the form `YYYY:MM:DD HH:MM:SS` (DateTimeOriginal), read from the Exif
/// IFD: the capture time.
pub(crate) const DATE_TIME_ORIGINAL: u16 = crate::tags::exif::DATE_TIME_ORIGINAL;

/// When the picture was stored as digital data, as text in the form
/// `YYYY:MM:DD HH:MM:SS` (DateTimeDigitized), read from the Exif IFD: the
/// digitized time. A camera writes the capture time here too, unless it
/// writes the picture later, as when it makes a JPEG from a raw file.
pub(crate) const DATE_TIME_DIGITIZED: u16 = crate::tags::exif::DATE_TIME_DIGITIZED;

/// The offset from UTC of the camera's clock when the picture was taken,
/// as text in the form `+HH:MM` or `-HH:MM` (OffsetTimeOriginal), read from
/// the Exif IFD.
pub(crate) const OFFSET_TIME_ORIGINAL: u16 = crate::tags::exif::OFFSET_TIME_ORIGINAL;

/// The offset from UTC of the camera's clock when the picture was stored
/// as digital data, as text in the form `+HH:MM` or `-HH:MM`
/// (OffsetTimeDigitized), read from the Exif IFD.
pub(crate) const OFFSET_TIME_DIGITIZED: u16 = crate::tags::exif::OFFSET_TIME_DIGITIZED;

/// The exposure compensation chosen, in EV, as a fraction of type
/// SRATIONAL (ExposureBiasValue), read from the Exif IFD, such as -3/10;
/// 0/6 means no compensation.
pub(crate) const EXPOSURE_BIAS_VALUE: u16 = crate::tags::exif::EXPOSURE_BIAS_VALUE;

/// How the camera metered the light, as a SHORT (MeteringMode), read from
/// the Exif IFD. 1 to 6 are average, center-weighted average, spot,
/// multi-spot, pattern and partial metering, 255 is another mode, and 0 is
/// "unknown".
pub(crate) const METERING_MODE: u16 = crate::tags::exif::METERING_MODE;

/// The kind of light the white balance was set for, as a SHORT
/// (LightSource), read from the Exif IFD: such as 1 daylight, 3 tungsten
/// or 11 shade; 0 is "unknown". It says which manual white balance was
/// chosen when [`WHITE_BALANCE`] says manual.
pub(crate) const LIGHT_SOURCE: u16 = crate::tags::exif::LIGHT_SOURCE;

/// The flash, as a SHORT of bits (Flash), read from the Exif IFD. Bit 0
/// says whether it fired, bits 3 and 4 give its mode, and bit 5 says that
/// the camera has no flash function. Bits 1, 2 and 6 say whether its
/// return light was detected and whether red-eye reduction was on, and
/// bits 7 to 15 are reserved.
pub(crate) const FLASH: u16 = crate::tags::exif::FLASH;

/// The focal length the picture was taken at, in millimeters, as a
/// fraction of type RATIONAL (FocalLength), read from the Exif IFD. It is
/// the lens's actual focal length, such as 180/10, not its 35 mm
/// equivalent.
pub(crate) const FOCAL_LENGTH: u16 = crate::tags::exif::FOCAL_LENGTH;

/// How far away the subject was, in meters, as a fraction of type
/// RATIONAL (SubjectDistance), read from the Exif IFD. A numerator of
/// 0xFFFFFFFF means infinity and one of 0 a distance not known (CIPA
/// DC-008-2026, 4.6.6.7.18, p. 60).
pub(crate) const SUBJECT_DISTANCE: u16 = crate::tags::exif::SUBJECT_DISTANCE;

/// A comment on the picture (UserComment), read from the Exif IFD: of
/// type UNDEFINED, 8 bytes naming the characters that follow, then the
/// text.
pub(crate) const USER_COMMENT: u16 = crate::tags::exif::USER_COMMENT;

/// The fraction of a second of the capture time, as text holding its
/// digits alone (SubSecTimeOriginal), read from the Exif IFD.
pub(crate) const SUB_SEC_TIME_ORIGINAL: u16 = crate::tags::exif::SUB_SEC_TIME_ORIGINAL;

/// The fraction of a second of the digitized time, as text holding its
/// digits alone (SubSecTimeDigitized), read from the Exif IFD.
pub(crate) const SUB_SEC_TIME_DIGITIZED: u16 = crate::tags::exif::SUB_SEC_TIME_DIGITIZED;

/// The camera maker's own metadata block, whose layout each vendor defines
/// (MakerNote): an Exif tag, read from the Exif IFD, whose value is the
/// block's bytes.
pub(crate) const MAKER_NOTE: u16 = crate::tags::exif::MAKER_NOTE;

/// The color space of the picture, as a SHORT (ColorSpace), read from the
/// Exif IFD: 1 for sRGB, and 65535, "uncalibrated", for any other, which
/// the [`INTEROP_INDEX`] may then name.
pub(crate) const COLOR_SPACE: u16 = crate::tags::exif::COLOR_SPACE;

/// The width in pixels of a compressed picture (PixelXDimension), as a
/// SHORT or a LONG, read from the Exif IFD. Exif gives it to a JPEG file
/// alone, so in a TIFF file it tells a raw file from a picture.
pub(crate) const PIXEL_X_DIMENSION: u16 = crate::tags::exif::PIXEL_X_DIMENSION;

/// The height in pixels of a compressed picture (PixelYDimension), as a
/// SHORT or a LONG, read from the Exif IFD beside [`PIXEL_X_DIMENSION`].
pub(crate) const PIXEL_Y_DIMENSION: u16 = crate::tags::exif::PIXEL_Y_DIMENSION;

/// The offset of the Interoperability IFD (Interoperability IFD Pointer),
/// read from the Exif IFD: the IFD whose InteroperabilityIndex
/// ([`INTEROP_INDEX`]) names the rule the file follows.
pub(crate) const INTEROP_IFD: u16 = crate::tags::exif::INTEROPERABILITY_IFD_POINTER;

/// Whether the camera processed the picture in a special way, as a SHORT
/// (CustomRendered), read from the Exif IFD: 0 normal process and 1 custom
/// process.
pub(crate) const CUSTOM_RENDERED: u16 = crate::tags::exif::CUSTOM_RENDERED;

/// How the camera set the exposure, as a SHORT (ExposureMode), read from
/// the Exif IFD: 0 auto exposure, 1 manual exposure and 2 auto bracket,
/// which raw-files reads as exposure bracketing.
pub(crate) const EXPOSURE_MODE: u16 = crate::tags::exif::EXPOSURE_MODE;

/// Whether the white balance was set automatically or by hand, as a SHORT
/// (WhiteBalance), read from the Exif IFD: 0 auto, 1 manual, the kind of
/// light then in [`LIGHT_SOURCE`].
pub(crate) const WHITE_BALANCE: u16 = crate::tags::exif::WHITE_BALANCE;

/// The focal length in 35 mm terms, in whole millimeters, as a SHORT
/// (FocalLengthIn35mmFilm), read from the Exif IFD. It is the focal length
/// that would give the same field of view on a 35 mm film camera, such as
/// 75 for 50 mm on a DX body. Exif writes 0 for one the camera did not
/// know.
pub(crate) const FOCAL_LENGTH_IN_35MM_FILM: u16 = crate::tags::exif::FOCAL_LENGTH_IN_35MM_FILM;

/// The type of scene the camera was set for, as a SHORT
/// (SceneCaptureType), read from the Exif IFD: 0 standard, 1 landscape, 2
/// portrait and 3 night scene.
pub(crate) const SCENE_CAPTURE_TYPE: u16 = crate::tags::exif::SCENE_CAPTURE_TYPE;

/// The degree of overall gain adjustment, as a SHORT (GainControl), read
/// from the Exif IFD: 0 none, 1 low gain up, 2 high gain up, 3 low gain
/// down and 4 high gain down.
pub(crate) const GAIN_CONTROL: u16 = crate::tags::exif::GAIN_CONTROL;

/// The direction of the contrast processing the camera applied, as a
/// SHORT (Contrast), read from the Exif IFD: 0 normal, 1 soft and 2 hard.
pub(crate) const CONTRAST: u16 = crate::tags::exif::CONTRAST;

/// The direction of the saturation processing the camera applied, as a
/// SHORT (Saturation), read from the Exif IFD: 0 normal, 1 low saturation
/// and 2 high saturation.
pub(crate) const SATURATION: u16 = crate::tags::exif::SATURATION;

/// The direction of the sharpening the camera applied, as a SHORT
/// (Sharpness), read from the Exif IFD: 0 normal, 1 soft and 2 hard.
pub(crate) const SHARPNESS: u16 = crate::tags::exif::SHARPNESS;

/// The owner of the camera, as text (CameraOwnerName), read from the Exif
/// IFD: set in the camera, and in principle never rewritten.
pub(crate) const CAMERA_OWNER_NAME: u16 = crate::tags::exif::CAMERA_OWNER_NAME;

/// The serial number of the camera body, as text (BodySerialNumber), read
/// from the Exif IFD.
pub(crate) const BODY_SERIAL_NUMBER: u16 = crate::tags::exif::BODY_SERIAL_NUMBER;

/// The lens's range, as four fractions of type RATIONAL
/// (LensSpecification), read from the Exif IFD: its shortest and longest
/// focal length in millimeters, then the f-number of its widest aperture at
/// each. A 14-30 mm f/4 gives 140/10, 300/10, 400/100 and 400/100. A value
/// of 0/0 is one the camera did not know.
pub(crate) const LENS_SPECIFICATION: u16 = crate::tags::exif::LENS_SPECIFICATION;

/// The manufacturer of the lens, as text (LensMake), read from the Exif
/// IFD.
pub(crate) const LENS_MAKE: u16 = crate::tags::exif::LENS_MAKE;

/// The lens's model name, as text (LensModel), read from the Exif IFD,
/// such as `NIKKOR Z 14-30mm f/4 S`.
pub(crate) const LENS_MODEL: u16 = crate::tags::exif::LENS_MODEL;

/// The serial number of the lens, as text (LensSerialNumber), read from
/// the Exif IFD.
pub(crate) const LENS_SERIAL_NUMBER: u16 = crate::tags::exif::LENS_SERIAL_NUMBER;

/// The picture's title, as text (ImageTitle), read from the Exif IFD.
pub(crate) const IMAGE_TITLE: u16 = crate::tags::exif::IMAGE_TITLE;

/// The name of the photographer, as text (Photographer), read from the
/// Exif IFD.
pub(crate) const PHOTOGRAPHER: u16 = crate::tags::exif::PHOTOGRAPHER;

/// The name of the main person who edited the picture, as text
/// (ImageEditor), read from the Exif IFD.
pub(crate) const IMAGE_EDITOR: u16 = crate::tags::exif::IMAGE_EDITOR;

/// The version of the DNG specification a DNG file follows (DNGVersion),
/// read from IFD0: present in every DNG, and in the DNG-based files of
/// some makers.
pub(crate) const DNG_VERSION: u16 = crate::tags::tiff::DNG_VERSION;

/// The oldest version of the DNG specification a reader of the file may
/// follow (DNGBackwardVersion), read from IFD0.
pub(crate) const DNG_BACKWARD_VERSION: u16 = crate::tags::tiff::DNG_BACKWARD_VERSION;

/// Where the visible image starts in the raw data, as two numbers, the
/// column then the row (DefaultCropOrigin, from the DNG specification),
/// read from the IFD of the raw data. Its type is SHORT, LONG or RATIONAL.
pub(crate) const DEFAULT_CROP_ORIGIN: u16 = crate::tags::tiff::DEFAULT_CROP_ORIGIN;

/// The size of the visible image in the raw data, as two numbers, the
/// width then the height (DefaultCropSize, from the DNG specification),
/// read from the IFD of the raw data. Its type is SHORT, LONG or RATIONAL.
pub(crate) const DEFAULT_CROP_SIZE: u16 = crate::tags::tiff::DEFAULT_CROP_SIZE;

/// The part of the sensor that light reaches, from whose corner a DNG's
/// default crop counts: its top, left, bottom and right. In the IFD of the
/// raw data.
pub(crate) const ACTIVE_AREA: u16 = crate::tags::tiff::ACTIVE_AREA;

/// Whether the places of a DNG's color filter pattern are in a rectangular grid,
/// 1, or in one of the staggered ones (CFALayout): 1 when the tag is missing.
pub(crate) const CFA_LAYOUT: u16 = crate::tags::tiff::CFA_LAYOUT;

/// The color of each plane of a DNG's colors, by the numbers of CFAPattern
/// (CFAPlaneColor): red, green and blue when the tag is missing. In the IFD of
/// the raw data.
pub(crate) const CFA_PLANE_COLOR: u16 = crate::tags::tiff::CFA_PLANE_COLOR;

/// How many rows and columns the tile of a DNG's black level has
/// (BlackLevelRepeatDim): one of each when the tag is missing. In the IFD of the
/// raw data, as the four tags below.
pub(crate) const BLACK_LEVEL_REPEAT_DIM: u16 = crate::tags::tiff::BLACK_LEVEL_REPEAT_DIM;

/// The number that stands for no light at each place of that tile (BlackLevel).
/// The tile starts at the corner of the active area.
pub(crate) const BLACK_LEVEL: u16 = crate::tags::tiff::BLACK_LEVEL;

/// How far the black level of each column of the active area is from the tile's
/// (BlackLevelDeltaH).
pub(crate) const BLACK_LEVEL_DELTA_H: u16 = crate::tags::tiff::BLACK_LEVEL_DELTA_H;

/// The same for each row (BlackLevelDeltaV).
pub(crate) const BLACK_LEVEL_DELTA_V: u16 = crate::tags::tiff::BLACK_LEVEL_DELTA_V;

/// The number at which a sample is saturated (WhiteLevel).
pub(crate) const WHITE_LEVEL: u16 = crate::tags::tiff::WHITE_LEVEL;

/// The color that a neutral gray has in a DNG's samples, under the light of the
/// shot (AsShotNeutral): a number for each plane of color. In IFD0.
pub(crate) const AS_SHOT_NEUTRAL: u16 = crate::tags::tiff::AS_SHOT_NEUTRAL;

/// The sample that each stored number stands for, in a DNG whose raw data is
/// stored on another scale than a linear one (LinearizationTable). In the IFD
/// of the raw data.
pub(crate) const LINEARIZATION_TABLE: u16 = crate::tags::tiff::LINEARIZATION_TABLE;

/// The steps of processing that a DNG asks a reader to do on the numbers as
/// stored, before the linearization table (OpcodeList1). In the IFD of the raw
/// data, as the next two.
pub(crate) const OPCODE_LIST1: u16 = crate::tags::tiff::OPCODE_LIST1;

/// Those to do on the samples once the levels have scaled them (OpcodeList2).
pub(crate) const OPCODE_LIST2: u16 = crate::tags::tiff::OPCODE_LIST2;

/// Those to do on the picture once it is demosaiced (OpcodeList3).
pub(crate) const OPCODE_LIST3: u16 = crate::tags::tiff::OPCODE_LIST3;

/// The sides of the blocks that group the samples of a DNG's tile
/// (SubTileBlockSize): 1 and 1 when the tag is missing.
pub(crate) const SUB_TILE_BLOCK_SIZE: u16 = crate::tags::tiff::SUB_TILE_BLOCK_SIZE;

/// In how many fields the rows of a DNG's image are stored, one after the other
/// (RowInterleaveFactor): 1 when the tag is missing.
pub(crate) const ROW_INTERLEAVE_FACTOR: u16 = crate::tags::tiff::ROW_INTERLEAVE_FACTOR;

/// The same of the columns (ColumnInterleaveFactor).
pub(crate) const COLUMN_INTERLEAVE_FACTOR: u16 = crate::tags::tiff::COLUMN_INTERLEAVE_FACTOR;

/// A maker's private data block (DNGPrivateData), read from IFD0, where
/// Sony writes the offset of its SR2Private directory.
pub(crate) const DNG_PRIVATE_DATA: u16 = crate::tags::tiff::DNG_PRIVATE_DATA;
