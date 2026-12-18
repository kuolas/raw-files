// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the picture was taken, from the GPS IFD: its position, with the
//! altitude, the GPS time, the image direction and the map datum (ADR011).
//!
//! What the cameras write in these tags is in the format notes:
//! `docs/formats/nef/makernote-and-metadata.md`, section 8.9, and
//! `docs/formats/arw/makernote-and-metadata.md`, section 9.9.

use std::io::{Read, Seek};

use super::{rules, text};
use crate::containers::tiff::Ifd;
use crate::datetime::DateTime;
use crate::error::Result;
use crate::io::Source;
use crate::metadata::location::{Altitude, Direction, Latitude, Location, Longitude, North};

/// Where the picture was taken, from the GPS IFD `gps`: its position, with
/// the altitude, the GPS time, the image direction and the map datum.
///
/// The position needs GPSLatitudeRef `N` or `S` and GPSLongitudeRef `E` or
/// `W`, each read by [`text`], and GPSLatitude and GPSLongitude, each
/// exactly three RATIONALs that [`Latitude`] or [`Longitude`] accepts.
/// Without one there is no location, and no other GPS value is read. The
/// other parts each need both their tags, and a part whose tags are missing
/// or damaged is `None` alone:
///
/// - the altitude, GPSAltitude, exactly one RATIONAL with a denominator
///   above zero. It is above its reference for a GPSAltitudeRef, exactly
///   one BYTE, of 0 or 2, and below it for 1 or 3 ([`Altitude`]);
/// - the time, GPSDateStamp, of type ASCII, and GPSTimeStamp, exactly
///   three RATIONALs, as [`DateTime::from_gps`] reads them;
/// - the image direction, GPSImgDirection, exactly one RATIONAL that
///   [`Direction`] accepts, below 360°, from the north GPSImgDirectionRef
///   names, read by [`text`]: `T` true, `M` magnetic, and no default;
/// - the map datum, GPSMapDatum, read by [`text`]; blank is `None`.
///
/// GPSVersionID, GPSStatus and the other GPS tags are not read.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn location<R: Read + Seek>(src: &mut Source<R>, gps: &Ifd) -> Result<Option<Location>> {
    let latitude = match text(src, gps, rules::GPS_LATITUDE_REF)?.as_deref() {
        Some("N") => Latitude::north,
        Some("S") => Latitude::south,
        _ => return Ok(None),
    };
    let Some(latitude) = gps
        .get(src, rules::GPS_LATITUDE)?
        .and_then(|[degrees, minutes, seconds]| latitude(degrees, minutes, seconds).ok())
    else {
        return Ok(None);
    };
    let longitude = match text(src, gps, rules::GPS_LONGITUDE_REF)?.as_deref() {
        Some("E") => Longitude::east,
        Some("W") => Longitude::west,
        _ => return Ok(None),
    };
    let Some(longitude) = gps
        .get(src, rules::GPS_LONGITUDE)?
        .and_then(|[degrees, minutes, seconds]| longitude(degrees, minutes, seconds).ok())
    else {
        return Ok(None);
    };

    let altitude = match gps.held(rules::GPS_ALTITUDE_REF) {
        Some([0 | 2]) => gps
            .get(src, rules::GPS_ALTITUDE)?
            .and_then(|[m]| Altitude::above(m).ok()),
        Some([1 | 3]) => gps
            .get(src, rules::GPS_ALTITUDE)?
            .and_then(|[m]| Altitude::below(m).ok()),
        _ => None,
    };
    let time = match gps.get(src, rules::GPS_DATE_STAMP)? {
        Some(date) => gps.get(src, rules::GPS_TIME_STAMP)?.and_then(|time| {
            DateTime::from_gps(
                &date,
                time.map(|fraction| (fraction.numerator, fraction.denominator)),
            )
        }),
        None => None,
    };
    let north = match text(src, gps, rules::GPS_IMG_DIRECTION_REF)?.as_deref() {
        Some("T") => Some(North::True),
        Some("M") => Some(North::Magnetic),
        _ => None,
    };
    let image_direction = match north {
        Some(north) => gps
            .get(src, rules::GPS_IMG_DIRECTION)?
            .and_then(|[degrees]| Direction::new(degrees, north).ok()),
        None => None,
    };
    Ok(Some(Location {
        altitude,
        time,
        image_direction,
        map_datum: text(src, gps, rules::GPS_MAP_DATUM)?,
        ..Location::new(latitude, longitude)
    }))
}

#[cfg(test)]
mod tests;
