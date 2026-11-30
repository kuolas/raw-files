// SPDX-License-Identifier: MIT OR Apache-2.0

//! The lens's identifier and firmware, from Sony's MakerNote.
//!
//! A Sony file names its lens by a number, which a table of lenses is
//! keyed by (ADR016), and an E-mount lens reports its firmware's version.
//! Neither is a standard tag, and nothing public gives the identifier
//! yet; the firmware is [`Lens::firmware`](crate::Lens::firmware).
//!
//! An E-mount lens's number is held only in records Sony enciphers
//! ([`cipher`]). 0x940C holds it at bytes 9 and 10, and the firmware at
//! bytes 20 and 21. A wrong place gives a wrong value, never an error, so
//! 0x940C's number is read only where a second record names the same
//! one for an E-mount lens (ADR025):
//!
//! - 0x9050, on the bodies of its layouts a and b ([`record_9050`]);
//! - else 0x9416, of the newer bodies: byte 74 is 2, E-mount, and the
//!   number is at bytes 75 and 76.
//!
//! The two records' agreement is the file's own check, as 0x9050's exposure
//! time is for its fields (ADR025), so neither record is tied to a list of
//! bodies: a wrong place in either would have to hold, by chance, an
//! E-mount mark and the same 16-bit number, not 0, as the other's. A body
//! whose records were never measured is read the same way, file by file.
//! Where both name a lens, 0x9050 agrees with 0x940C on every measured
//! file, and 0x9416 on every one but the ILME-FX2's, which the check leaves
//! out; so do the bodies whose 0x9416 holds no lens at these places, such
//! as the ILCE-7M5, whose places the documentation gives otherwise. A
//! number of 0, behind a lens that reports none, is no number.
//!
//! A lens that is not E-mount is named, plainly, by 0xB027, LensType: an
//! A-mount lens on an A-mount body or behind Sony's adapter, or a lens
//! behind another maker's adapter that reports such a number. 65535,
//! which E-mount bodies record for every E-mount lens, names none. No
//! measured file names both kinds; where one did, the E-mount number
//! would be taken.
//!
//! The ARW notes give the places, the checks and the files behind them
//! (`docs/formats/arw/makernote-and-metadata.md`, sections 4 and 9.5).
//!
//! [`cipher`]: super::cipher
//! [`record_9050`]: super::record_9050

use std::io::{Read, Seek};

use crate::container::tiff::Ifd;
use crate::error::Result;
use crate::formats::makernote::Cipher;
use crate::io::Source;
use crate::metadata::{FirmwareVersion, LensIdentifier};

use super::rules;

/// The Sony MakerNote tag of the record that holds the E-mount lens's
/// number and firmware: UNDEFINED bytes, enciphered.
const LENS_RECORD: u16 = 0x940C;

/// Where 0x940C holds the lens's number, a little-endian 16-bit number.
const LENS_RECORD_NUMBER_AT: usize = 9;

/// Where 0x940C holds the lens's firmware, a little-endian 16-bit number.
const LENS_RECORD_FIRMWARE_AT: usize = 20;

/// The Sony MakerNote tag of the newer bodies' record that names the
/// lens a second time: UNDEFINED bytes, enciphered.
const RECORD_9416: u16 = 0x9416;

/// Where 0x9416 holds the lens's mount, the number right after it.
const RECORD_9416_MOUNT_AT: usize = 74;

/// The lens mount byte of 0x9416 for an E-mount lens.
const E_MOUNT: u8 = 2;

/// 0xB027's value for an E-mount lens, which names none.
const NO_LENS_TYPE: u32 = 65535;

/// The lens values a Sony file gives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SonyLens {
    pub(super) identifier: Option<LensIdentifier>,
    pub(super) firmware: Option<FirmwareVersion>,
}

/// The lens values of the Sony MakerNote IFD `ifd`, deciphered by
/// `cipher`, whose 0x9050 names `from_9050` as its E-mount lens's number,
/// if it does.
///
/// [`LensIdentifier::SonyE`] and the firmware when 0x940C's number is not
/// 0 and equals `from_9050`, or else 0x9416's for an E-mount lens. Else
/// [`LensIdentifier::SonyA`] from 0xB027, with no firmware, unless it is
/// 65535. A record of a type other than UNDEFINED or BYTE gives none of
/// its values, and one too short for a field gives no value of it; under
/// a `cipher` other than Sony's, only 0xB027 is read. A firmware of 0 is
/// none.
///
/// # Errors
///
/// `Io` when the reader fails.
pub(super) fn read<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
    from_9050: Option<u16>,
) -> Result<SonyLens> {
    if let Some(lens) = e_mount(src, ifd, cipher, from_9050)? {
        return Ok(lens);
    }
    let identifier = ifd
        .held(rules::LENS_TYPE)
        .and_then(|[number]| (number != NO_LENS_TYPE).then_some(LensIdentifier::SonyA(number)));
    Ok(SonyLens {
        identifier,
        firmware: None,
    })
}

/// The E-mount lens's values, when 0x940C's number is checked as
/// [`read`] says; `None` otherwise.
fn e_mount<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
    from_9050: Option<u16>,
) -> Result<Option<SonyLens>> {
    let Some(record) = deciphered(src, ifd, cipher, LENS_RECORD, LENS_RECORD_FIRMWARE_AT + 2)?
    else {
        return Ok(None);
    };
    let Some(number) = le_u16(&record, LENS_RECORD_NUMBER_AT).filter(|&number| number != 0) else {
        return Ok(None);
    };
    if from_9050 != Some(number) && from_9416(src, ifd, cipher)? != Some(number) {
        return Ok(None);
    }
    let firmware = le_u16(&record, LENS_RECORD_FIRMWARE_AT)
        .filter(|&version| version != 0)
        .map(|version| {
            let [minor, major] = version.to_le_bytes();
            FirmwareVersion { major, minor }
        });
    Ok(Some(SonyLens {
        identifier: Some(LensIdentifier::SonyE(number)),
        firmware,
    }))
}

/// The E-mount lens's number 0x9416 names: `None` when the record is
/// missing or too short, names a lens of another mount, or the number 0.
fn from_9416<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
) -> Result<Option<u16>> {
    let Some(record) = deciphered(src, ifd, cipher, RECORD_9416, RECORD_9416_MOUNT_AT + 3)? else {
        return Ok(None);
    };
    if record.get(RECORD_9416_MOUNT_AT) != Some(&E_MOUNT) {
        return Ok(None);
    }
    Ok(le_u16(&record, RECORD_9416_MOUNT_AT + 1).filter(|&number| number != 0))
}

/// The first `len` bytes of the record `tag` of `ifd`, deciphered by
/// `cipher`: `None` when there is no such record of type UNDEFINED or
/// BYTE, or `cipher` is not Sony's. The record may be shorter than `len`.
fn deciphered<R: Read + Seek>(
    src: &mut Source<R>,
    ifd: &Ifd,
    cipher: Cipher,
    tag: u16,
    len: usize,
) -> Result<Option<Vec<u8>>> {
    let len = u32::try_from(len).expect("a record's head is short");
    let Some(mut record) = ifd.head(src, tag, len)? else {
        return Ok(None);
    };
    Ok(cipher.decipher(tag, &mut record)?.then_some(record))
}

/// The little-endian 16-bit number `record` holds at `at`; `None` when
/// the record is too short for it.
fn le_u16(record: &[u8], at: usize) -> Option<u16> {
    let &[low, high] = record.get(at..at + 2)? else {
        return None;
    };
    Some(u16::from_le_bytes([low, high]))
}

/// The lens each Sony sample file of `tests/samples.tsv` gives, read from
/// the file as it was downloaded. The identifier has no public getter, so
/// the integration tests cannot see it: these tests open the samples from
/// inside the library, as the Nikon reader's do.
#[cfg(test)]
mod samples {
    use super::*;
    use crate::file::CameraFile;
    use crate::testing::{listed_samples, sample};
    use LensIdentifier::{SonyA, SonyE};

    /// A firmware version, as the samples hold them.
    const fn firmware(major: u8, minor: u8) -> Option<FirmwareVersion> {
        Some(FirmwareVersion { major, minor })
    }

    /// A row of [`SAMPLES`]: a file's name, whether it is of the large
    /// tier, as `tests/samples.tsv` says, and the identifier and the
    /// firmware it gives.
    type Row = (
        &'static str,
        bool,
        Option<LensIdentifier>,
        Option<FirmwareVersion>,
    );

    /// Each Sony sample file: its name in `raw-samples/`, whether it is of
    /// the large tier, and the identifier and the firmware it gives,
    /// generated by a tool written apart from the reader, from the raw
    /// view's deciphered records. An E-mount lens gives its number where
    /// 0x940C and 0x9050 or 0x9416 agree: not on the ILCE-7RM2's raws,
    /// whose 0x940C holds 0, nor on the ILCE-7RM3's pixel-shift files,
    /// whose 0x9050 holds 0, nor on the ILCE-7M5 and ILCE-1M2, whose
    /// 0x9416 differs. The ILCE-7S's manual lens and the compacts give
    /// none. The A-mount bodies, the DSLR-A100 among them, give their
    /// 0xB027.
    #[rustfmt::skip]
    const SAMPLES: [Row; 40] = [
        ("sony-slt-a55.arw", false, Some(SonyA(30)), None),
        ("sony-ilce-7rm2-compressed.arw", false, None, None),
        ("sony-ilce-7rm2-uncompressed.arw", false, None, None),
        ("sony-dsc-f828.srf", false, None, None),
        ("sony-nex-5.arw", false, None, None),
        ("sony-ilce-9-compressed.arw", false, Some(SonyE(32808)), firmware(1, 2)),
        ("sony-ilce-9-uncompressed.arw", false, Some(SonyE(32808)), firmware(1, 2)),
        ("sony-ilce-7s.arw", false, None, None),
        ("sony-dslr-a200.arw", false, Some(SonyA(129)), None),
        ("sony-dslr-a100.arw", false, Some(SonyA(40)), None),
        ("sony-dslr-a700.arw", false, Some(SonyA(44)), None),
        ("sony-dsc-rx100m6-1x1.arw", false, None, None),
        ("sony-dsc-rx100m6-16x9.arw", false, None, None),
        ("sony-dsc-r1.sr2", false, None, None),
        ("sony-ilce-7rm3-pixel-shift.arw", false, None, None),
        ("sony-ilce-7rm3.arq", true, None, None),
        ("sony-slt-a99.arw", false, Some(SonyA(45)), None),
        ("sony-ilce-1-lossless.arw", false, Some(SonyE(32850)), firmware(2, 4)),
        ("sony-ilce-7sm3.arw", false, Some(SonyE(32805)), firmware(1, 3)),
        ("sony-dsc-rx100.arw", false, None, None),
        ("sony-dslr-a900.arw", false, Some(SonyA(24)), None),
        ("sony-ilce-6700-lossless.arw", false, Some(SonyE(32853)), firmware(1, 2)),
        ("sony-ilce-7m4-lossless-l.arw", false, Some(SonyE(32868)), firmware(1, 0)),
        ("sony-ilce-7m4-lossless-m.arw", false, Some(SonyE(32868)), firmware(1, 0)),
        ("sony-ilce-7m4-lossless-s.arw", false, Some(SonyE(32868)), firmware(1, 0)),
        ("sony-ilce-7m4-uncompressed-apsc.arw", false, Some(SonyE(32868)), firmware(1, 0)),
        ("sony-ilce-7m4-compressed-apsc.arw", false, Some(SonyE(32868)), firmware(1, 0)),
        ("sony-ilce-9m3-compressed.arw", false, Some(SonyE(32808)), firmware(1, 2)),
        ("sony-ilce-9m3-lossless-s.arw", false, Some(SonyE(32808)), firmware(1, 2)),
        ("sony-ilce-1m2-lossy-apsc.arw", false, None, None),
        ("sony-ilce-7m5-compressed-hq.arw", false, None, None),
        ("sony-ilce-7m5-compressed.arw", false, None, None),
        ("sony-ilce-7m5-lossless-apsc.arw", false, None, None),
        ("sony-ilce-7m5-compressed-hq-apsc.arw", false, None, None),
        ("sony-ilce-7m5-compressed-apsc.arw", false, None, None),
        ("sony-ilce-7m3.jpg", false, Some(SonyE(50503)), firmware(5, 0)),
        ("sony-ilce-7rm2.jpg", false, Some(SonyE(32805)), firmware(1, 3)),
        ("sony-dsc-rx100m4.jpg", false, None, None),
        ("sony-ilce-6000.jpg", false, Some(SonyE(32791)), firmware(1, 2)),
        ("sony-dslr-a100.jpg", false, Some(SonyA(29)), None),
    ];

    #[test]
    fn the_sample_files_give_their_lens() {
        for (name, large, identifier, firmware) in SAMPLES {
            let Some(path) = sample(name, large) else {
                continue;
            };
            let file = CameraFile::open(&path).unwrap();
            let lens = &file.metadata().lens;
            assert_eq!(lens.identifier, identifier, "{name}: the identifier");
            assert_eq!(lens.firmware(), firmware, "{name}: the firmware");
        }
    }

    /// The table lists every Sony file of `tests/samples.tsv`, in its
    /// order and with its tier, checked only in the repository
    /// ([`listed_samples`]).
    #[test]
    fn every_sony_sample_has_a_row() {
        let Some(listed) = listed_samples("sony") else {
            return;
        };
        let rows: Vec<(String, bool)> = SAMPLES
            .iter()
            .map(|&(name, large, ..)| (name.to_owned(), large))
            .collect();
        assert_eq!(rows, listed);
    }
}
