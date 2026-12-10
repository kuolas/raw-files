// SPDX-License-Identifier: GPL-3.0-or-later

//! ShotInfo, the Nikon MakerNote record of how the picture was shot
//! ([`SHOT_INFO`]): what of it raw-files reads, the camera's roll, pitch
//! and yaw, through the file's key ([`cipher`](super::cipher)).
//!
//! The record starts with its version, four ASCII digits, and is
//! encrypted after them at most versions. Its layout goes with the body
//! and changes with the firmware, so its head holds offsets to its parts.
//! One of them points at the orientation record: three 32-bit
//! little-endian numbers, the camera's roll, pitch and yaw. Each is a
//! number of degrees from 0 up to 360, in fixed point with 16 bits after
//! the point.
//!
//! A wrong place gives a wrong value, never an error, so the angles are
//! read only on a body whose files single out the place of that offset
//! (ADR025). An upright file cannot: it holds a roll near 0 at more than
//! one place. A file turned a quarter turn can: its roll must be near 90
//! or 270 degrees, as its Exif orientation says. [`PLACES`] lists the
//! bodies whose turned files agree at one place, and at no other.
//!
//! Nothing in a file can check the angles as they are read. A file shot
//! with the camera's rotation setting off records an upright orientation
//! whatever its roll, so the orientation cannot. The record's version
//! stands in for the firmware instead (ADR025): the angles are read
//! where ShotInfo carries the version the body's measured files write,
//! on any firmware. The offset follows the orientation record as ShotInfo
//! grows from one firmware to the next, and its own place stays. A
//! firmware that kept the version and moved the offset's place would
//! give wrong angles.
//!
//! Only the bytes read are decrypted: the head through the offset, and
//! the twelve bytes it points at. The cipher's stream gives the byte for
//! any position ([`Key::apply_at`]), so the tens of kilobytes between
//! them are neither read nor decrypted.
//!
//! The NEF notes give the places, the check and the files behind them
//! (`docs/formats/nef/makernote-and-metadata.md`, section 7).

use std::io::{Read, Seek};

use super::SHOT_INFO;
use super::cipher::{Encryption, Key, encryption, version};
use crate::containers::tiff::Ifd;
use crate::error::Result;
use crate::io::Source;
use crate::rational::Rational;

/// Each body whose turned files single out the place of the offset to
/// the orientation record: the Model its Exif records, the version its
/// measured files' ShotInfo carries, as a number, and the place of the
/// offset, a 32-bit little-endian number.
const PLACES: &[(&str, u16, usize)] = &[
    ("NIKON D7200", 236, 132),
    ("NIKON Z 30", 807, 152),
    ("NIKON Z 9", 805, 132),
];

/// What one degree is in the numbers of the orientation record: 2^16.
const DEGREE: u32 = 65_536;

/// The first number that is no angle: 360 degrees.
const FULL_TURN: u32 = 360 * DEGREE;

/// How many bytes the orientation record holds: three 32-bit numbers.
const RECORD_LEN: u32 = 12;

/// The camera's angles as a ShotInfo records them, each in degrees, the
/// stored number over 2^16, and `None` where the file gives none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Angles {
    /// How far the camera was turned about the axis of its lens.
    pub(super) roll: Option<Rational>,
    /// How far the camera was tilted up or down.
    pub(super) pitch: Option<Rational>,
    /// The third angle, which the documentation calls the yaw.
    pub(super) yaw: Option<Rational>,
}

/// The camera's angles that the ShotInfo of `ifd`, a Nikon MakerNote
/// IFD, holds, decrypted with `key`, in the file of the body whose Model
/// is `model`.
///
/// None of them when the body is not one [`PLACES`] lists, or the file
/// records no Model; when the file gives no key; when there is no
/// ShotInfo of type UNDEFINED or BYTE, or it carries another version
/// than the body's measured files write; when the offset does not lie
/// after its own place, or the record it points at does not lie inside
/// ShotInfo; and when the three numbers are all zero, or the roll is no
/// angle. A pitch or a yaw that is no angle is `None` on its own: the
/// D7200 records the roll alone.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    key: Option<Key>,
) -> Result<Angles> {
    Ok(angles(src, ifd, model, key)?.unwrap_or_default())
}

/// What [`read`] gives, `None` where it gives nothing.
fn angles<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    model: Option<&str>,
    key: Option<Key>,
) -> Result<Option<Angles>> {
    let (Some(model), Some(key)) = (model, key) else {
        return Ok(None);
    };
    let Some(&(_, listed, place)) = PLACES.iter().find(|&&(body, _, _)| body == model) else {
        return Ok(None);
    };
    // The head, through the offset.
    let Ok(head_len) = u32::try_from(place + 4) else {
        return Ok(None);
    };
    let Some(mut head) = ifd.head(src, SHOT_INFO, head_len)? else {
        return Ok(None);
    };
    if version(&head) != Some(listed) {
        return Ok(None);
    }
    let Some(Encryption::From(from)) = encryption(SHOT_INFO, &head) else {
        return Ok(None);
    };
    key.apply(&mut head, from);
    // An offset into the head points at no record: 0, as a ShotInfo
    // without the record holds, among them.
    let Some(offset) = le_u32(&head, place).filter(|&offset| offset >= head_len) else {
        return Ok(None);
    };
    let Some(mut record) = ifd.part(src, SHOT_INFO, offset, RECORD_LEN)? else {
        return Ok(None);
    };
    let Ok(at) = usize::try_from(offset) else {
        return Ok(None);
    };
    key.apply_at(&mut record, from, at);
    let (Some(roll), Some(pitch), Some(yaw)) =
        (le_u32(&record, 0), le_u32(&record, 4), le_u32(&record, 8))
    else {
        return Ok(None);
    };
    if [roll, pitch, yaw] == [0; 3] {
        return Ok(None);
    }
    // The roll is the one angle the files check: a record whose roll is
    // no angle is not the orientation record.
    let Some(roll) = angle(roll) else {
        return Ok(None);
    };
    Ok(Some(Angles {
        roll: Some(roll),
        pitch: angle(pitch),
        yaw: angle(yaw),
    }))
}

/// The 32-bit little-endian number at byte `at` of `bytes`; `None` when
/// they end before it does.
pub(super) fn le_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let number = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(number.try_into().ok()?))
}

/// The angle that `stored`, a number of the orientation record, holds, in
/// degrees: the number over 2^16, as stored. `None` for 360 degrees or
/// more, which is no angle, as the `FFFFFFFF` the D7200 leaves where it
/// records no pitch and no yaw.
fn angle(stored: u32) -> Option<Rational> {
    (stored < FULL_TURN).then_some(Rational {
        numerator: stored,
        denominator: DEGREE,
    })
}

#[cfg(test)]
mod tests {
    use super::super::testing::{self, ORDERS, exif_file, read_file, tags_block, whole};
    use super::*;
    use crate::tiff_builder::Order;

    /// A key the tests encrypt with, as a camera would.
    const KEY: Key = Key::new(0x1B, 0x4E);

    /// 90.5 degrees, 358.25 degrees and 271 degrees, as stored.
    const ROLL: u32 = 90 * DEGREE + DEGREE / 2;
    const PITCH: u32 = 358 * DEGREE + DEGREE / 4;
    const YAW: u32 = 271 * DEGREE;

    /// `stored` as the angle read from it.
    fn degrees(stored: u32) -> Option<Rational> {
        Some(Rational {
            numerator: stored,
            denominator: DEGREE,
        })
    }

    /// [`testing::shot_info`] encrypted with [`KEY`].
    fn shot_info(
        version: &[u8; 4],
        len: usize,
        offset: (usize, u32),
        record: (usize, [u32; 3]),
    ) -> Vec<u8> {
        testing::shot_info(KEY, version, len, offset, record)
    }

    /// A Z 9's ShotInfo of 3,000 bytes whose offset points at byte 2,500,
    /// where the three angles are.
    fn z9_shot_info() -> Vec<u8> {
        shot_info(b"0805", 3000, (132, 2500), (2500, [ROLL, PITCH, YAW]))
    }

    /// The angles [`read`] gives for a file in byte order `order` of the
    /// body `model` whose MakerNote holds `record` as its ShotInfo, read
    /// with `key`.
    fn angles_of(order: Order, model: Option<&str>, record: &[u8], key: Option<Key>) -> Angles {
        let block = tags_block(order, |inner, ifd| {
            inner.undefined(ifd, SHOT_INFO, record);
        })
        .0;
        let (mut src, makernote, _) = read_file(exif_file(order, &block, whole(&block), |_, _| {}));
        let ifd = makernote.tagged().expect("a tagged MakerNote");
        read(&mut src, ifd, model, key).unwrap()
    }

    /// [`angles_of`] a little-endian file, read with [`KEY`].
    fn keyed(model: &str, record: &[u8]) -> Angles {
        angles_of(Order::Little, Some(model), record, Some(KEY))
    }

    /// All three angles, as [`z9_shot_info`] holds them.
    fn all_three() -> Angles {
        Angles {
            roll: degrees(ROLL),
            pitch: degrees(PITCH),
            yaw: degrees(YAW),
        }
    }

    #[test]
    fn the_angles_are_read_where_the_bodys_offset_points() {
        // Each body's version and the place of its offset. The numbers
        // are little-endian whatever the file's byte order.
        for order in ORDERS {
            for (model, version, place) in [
                ("NIKON Z 9", b"0805", 132),
                ("NIKON D7200", b"0236", 132),
                ("NIKON Z 30", b"0807", 152),
            ] {
                let record = shot_info(version, 3000, (place, 2500), (2500, [ROLL, PITCH, YAW]));
                assert_eq!(
                    angles_of(order, Some(model), &record, Some(KEY)),
                    all_three(),
                    "{order:?}, {model}"
                );
            }
        }
    }

    #[test]
    fn an_angle_is_the_stored_number_over_65536() {
        // 0 degrees, which a level camera may record, and the largest
        // number under a full turn.
        let record = shot_info(b"0805", 3000, (132, 2500), (2500, [0, 1, FULL_TURN - 1]));
        let angles = keyed("NIKON Z 9", &record);
        assert_eq!(angles.roll, degrees(0));
        assert_eq!(angles.pitch, degrees(1));
        assert_eq!(angles.yaw, degrees(FULL_TURN - 1));
        let roll = all_three().roll.unwrap();
        assert_eq!((roll.numerator, roll.denominator), (5_931_008, 65_536));
        assert!((roll.to_f64() - 90.5).abs() < 1e-12);
    }

    #[test]
    fn a_pitch_or_a_yaw_that_is_no_angle_is_none_on_its_own() {
        // As the D7200 records it: the roll, then FFFFFFFF twice.
        let d7200 = shot_info(
            b"0236",
            3000,
            (132, 2500),
            (2500, [ROLL, u32::MAX, u32::MAX]),
        );
        assert_eq!(
            keyed("NIKON D7200", &d7200),
            Angles {
                roll: degrees(ROLL),
                pitch: None,
                yaw: None
            }
        );
        // A full turn is no angle either.
        let full = shot_info(b"0805", 3000, (132, 2500), (2500, [ROLL, FULL_TURN, YAW]));
        assert_eq!(
            keyed("NIKON Z 9", &full),
            Angles {
                roll: degrees(ROLL),
                pitch: None,
                yaw: degrees(YAW)
            }
        );
    }

    #[test]
    fn a_record_of_zeros_or_with_no_roll_gives_no_angle() {
        let zeros = shot_info(b"0805", 3000, (132, 2500), (2500, [0; 3]));
        assert_eq!(keyed("NIKON Z 9", &zeros), Angles::default());
        // A roll of a full turn or more, beside a sound pitch and yaw.
        for roll in [FULL_TURN, u32::MAX] {
            let record = shot_info(b"0805", 3000, (132, 2500), (2500, [roll, PITCH, YAW]));
            assert_eq!(keyed("NIKON Z 9", &record), Angles::default(), "{roll}");
        }
    }

    #[test]
    fn a_body_not_listed_or_another_version_gives_no_angle() {
        let record = z9_shot_info();
        assert_eq!(keyed("NIKON Z 9", &record), all_three());
        // Bodies whose documented place no turned file singles out, a
        // body of another maker, and a file with no Model.
        for model in ["NIKON Z 8", "NIKON D810", "NIKON Z 6_2", "ILCE-7M2"] {
            assert_eq!(keyed(model, &record), Angles::default(), "{model}");
        }
        assert_eq!(
            angles_of(Order::Little, None, &record, Some(KEY)),
            Angles::default()
        );
        // A listed body whose ShotInfo carries another body's version, a
        // version no file holds, and no version.
        assert_eq!(keyed("NIKON D7200", &record), Angles::default());
        for version in [b"0806", b"0236", b"0899", b"\0\0\0\0"] {
            let other = shot_info(version, 3000, (132, 2500), (2500, [ROLL, PITCH, YAW]));
            assert_eq!(keyed("NIKON Z 9", &other), Angles::default(), "{version:?}");
        }
        // The Z 30's place on a Z 9, whose own place holds no offset.
        let at_152 = shot_info(b"0805", 3000, (152, 2500), (2500, [ROLL, PITCH, YAW]));
        assert_eq!(keyed("NIKON Z 9", &at_152), Angles::default());
    }

    #[test]
    fn a_file_with_no_key_or_another_key_gives_no_angle() {
        let record = z9_shot_info();
        assert_eq!(
            angles_of(Order::Little, Some("NIKON Z 9"), &record, None),
            Angles::default()
        );
        // Another key decrypts the offset to a number past the record.
        assert_eq!(
            angles_of(
                Order::Little,
                Some("NIKON Z 9"),
                &record,
                Some(Key::new(0x1B, 0x4F))
            ),
            Angles::default()
        );
        // The record left plain, as if it were not encrypted, holds the
        // offset and the angles where they are read: it is decrypted all
        // the same, and gives none.
        let mut plain = record.clone();
        KEY.apply(&mut plain, 4);
        assert_eq!(keyed("NIKON Z 9", &plain), Angles::default());
    }

    #[test]
    fn an_offset_that_points_at_no_record_gives_no_angle() {
        // Into the head, at three numbers that would pass as angles; the
        // offset's own place; and the first byte after the head, which is
        // read. 0, as a ShotInfo without the record holds, points at the
        // version's digits, which are no angle either way.
        for (offset, read) in [(0, false), (8, false), (132, false), (136, true)] {
            let at = if offset == 8 { 8 } else { 136 };
            let record = shot_info(b"0805", 3000, (132, offset), (at, [ROLL, PITCH, YAW]));
            let expected = if read { all_three() } else { Angles::default() };
            assert_eq!(keyed("NIKON Z 9", &record), expected, "{offset}");
        }
        // The record's last twelve bytes, and an offset one byte further,
        // past the end, and far past it.
        let last = shot_info(b"0805", 3000, (132, 2988), (2988, [ROLL, PITCH, YAW]));
        assert_eq!(keyed("NIKON Z 9", &last), all_three());
        for offset in [2989, 3000, 4_000_000, u32::MAX] {
            let record = shot_info(b"0805", 3000, (132, offset), (2988, [ROLL, PITCH, YAW]));
            assert_eq!(keyed("NIKON Z 9", &record), Angles::default(), "{offset}");
        }
    }

    #[test]
    fn a_shot_info_too_short_for_its_offset_gives_no_angle() {
        // A ShotInfo that ends inside the offset, as the 148 bytes of
        // some D7200 JPEGs would if they were shorter still.
        let record = z9_shot_info();
        assert_eq!(keyed("NIKON Z 9", &record[..135]), Angles::default());
        assert_eq!(keyed("NIKON Z 9", &record[..4]), Angles::default());
        assert_eq!(keyed("NIKON Z 9", &[]), Angles::default());
    }

    #[test]
    fn the_bodies_are_listed_once() {
        let mut bodies: Vec<&str> = PLACES.iter().map(|&(body, _, _)| body).collect();
        bodies.sort_unstable();
        bodies.dedup();
        assert_eq!(bodies.len(), PLACES.len());
    }
}
