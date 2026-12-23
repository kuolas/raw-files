// SPDX-License-Identifier: GPL-3.0-or-later

//! The levels and the white balance's gains of a Sony file's raw data, read
//! by `CameraFile::read_raw_image` from tiny files built in code
//! ([`support::built_raw`], [`support::sony_private`]).
//!
//! The black level and the gains come from Sony's encrypted directory, the
//! white level from the directory of the raw data. A value or a block that is
//! missing, damaged or out of range costs only what it holds, and never the
//! image.
//!
//! A file of a body that raw-files measured gives the measured white level
//! where it records none.

mod support;

use std::io::{self, Cursor, Read, Seek, SeekFrom};

use raw_files::{
    BlackLevels, CameraFile, CfaColor, ErrorKind, Limits, Mosaic, Options, RawImage, Size,
    WhiteBalanceGains,
};
use support::built_raw::{CFA_PATTERN, RawFile, words};
use support::sony_private::{
    BLACK_LEVEL, EncryptedBlock, KEY, R1_BLACK_LEVEL, R1_KEY, R1_WB_GRBG_LEVELS, SONY_WHITE_LEVEL,
    Shorts, WB_RGGB_LEVELS, plain,
};
use support::tiff_builder::{IfdId, Order, SHORT, SSHORT, TiffBuilder};

/// The DNG standard's WhiteLevel, in the directory of the raw data.
const WHITE_LEVEL: u16 = 0xC61D;

/// Where a file's encrypted directory is, unless a test says otherwise: past
/// its strip, on no even boundary.
const AT: u32 = 4099;

/// The entries of an encrypted directory: black levels that differ by place,
/// so that their order shows, and gains of 2.5 and 1.25.
const ENTRIES: [Shorts; 3] = [
    (BLACK_LEVEL, SHORT, &[512, 513, 514, 515]),
    (WB_RGGB_LEVELS, SSHORT, &[2560, 1024, 1024, 1280]),
    (SONY_WHITE_LEVEL, SHORT, &[15360; 3]),
];

/// The mosaic of the file `bytes`.
fn mosaic(bytes: &[u8]) -> Mosaic {
    match CameraFile::from_bytes(bytes).unwrap().read_raw_image() {
        Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
        other => panic!("no mosaic: {other:?}"),
    }
}

/// A file of eight samples whose encrypted directory is `encrypted`.
fn file(encrypted: EncryptedBlock) -> RawFile {
    RawFile {
        encrypted: Some(encrypted),
        ..RawFile::sony((4, 2), vec![words(Order::Little, &[1000; 8])])
    }
}

/// The mosaic of a file whose encrypted directory holds `entries`.
fn with_entries(entries: &[Shorts]) -> Mosaic {
    mosaic(&file(EncryptedBlock::new(AT, KEY, entries)).build())
}

/// The mosaic of a file with no encrypted directory, whose raw directory
/// `change` changes.
fn with_raw_directory(change: impl FnOnce(&mut TiffBuilder, IfdId)) -> Mosaic {
    let file = RawFile::sony((4, 2), vec![words(Order::Little, &[1000; 8])]);
    mosaic(&file.build_with(change))
}

/// Four black levels, in rows from the top.
fn black(levels: [f32; 4]) -> Option<BlackLevels> {
    let tile = Size {
        width: 2,
        height: 2,
    };
    Some(BlackLevels::new(tile, &levels).unwrap())
}

/// Gains of `red` and `blue`, green's 1.
fn gains(red: f32, blue: f32) -> Option<WhiteBalanceGains> {
    let gains = WhiteBalanceGains::default()
        .with_gain(CfaColor::Red, red)
        .and_then(|gains| gains.with_gain(CfaColor::Green, 1.0))
        .and_then(|gains| gains.with_gain(CfaColor::Blue, blue));
    Some(gains.unwrap())
}

/// Asserts that `mosaic` is whole and has neither black level nor gains.
#[track_caller]
fn assert_no_levels(mosaic: &Mosaic, what: &str) {
    assert_eq!(mosaic.samples().len(), 8, "{what}");
    assert_eq!(mosaic.damage(), None, "{what}");
    assert_eq!(mosaic.recorded_black_levels(), None, "{what}");
    assert_eq!(mosaic.black_levels(), None, "{what}");
    assert_eq!(mosaic.white_balance_gains(), None, "{what}");
}

#[test]
fn the_encrypted_directory_gives_the_black_level_and_the_gains() {
    // Early in the file, and past the blocks a reader has cached.
    for at in [AT, 200_001] {
        let mosaic = mosaic(&file(EncryptedBlock::new(at, KEY, &ENTRIES)).build());
        let levels = black([512.0, 513.0, 514.0, 515.0]);
        assert_eq!(mosaic.recorded_black_levels().cloned(), levels, "{at}");
        assert_eq!(mosaic.black_levels().cloned(), levels, "{at}");
        assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25), "{at}");
        // Sony's own white level is not where the samples clip.
        assert_eq!(mosaic.recorded_white_level(), None, "{at}");
        assert_eq!(mosaic.white_level(), None, "{at}");
    }
}

#[test]
fn a_reader_that_fails_at_the_levels_gives_no_image_without_them() {
    /// Fails every read from `FAILS_FROM` on: past the samples and every
    /// directory but the encrypted one.
    struct Fails(Cursor<Vec<u8>>);
    const FAILS_FROM: u64 = 100_000;
    impl Read for Fails {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.0.position() >= FAILS_FROM {
                return Err(io::Error::from(io::ErrorKind::PermissionDenied));
            }
            self.0.read(buf)
        }
    }
    impl Seek for Fails {
        fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
            self.0.seek(to)
        }
    }
    let bytes = file(EncryptedBlock::new(200_001, KEY, &ENTRIES)).build();
    assert!(mosaic(&bytes).black_levels().is_some());
    let file = CameraFile::from_reader(Fails(Cursor::new(bytes))).unwrap();
    assert_eq!(file.read_raw_image().unwrap_err().kind(), ErrorKind::Io);
}

#[test]
fn a_dsc_r1s_levels_come_from_its_own_tags() {
    let entries: [Shorts; 2] = [
        (R1_BLACK_LEVEL, SHORT, &[514, 511, 512, 513]),
        (R1_WB_GRBG_LEVELS, SHORT, &[256, 640, 320, 256]),
    ];
    let file = RawFile {
        model: "DSC-R1",
        strips: vec![words(Order::Big, &[1000; 8])],
        ..file(EncryptedBlock::new(AT, R1_KEY, &entries))
    };
    let mosaic = mosaic(&file.build_with(|builder, raw| {
        builder
            .remove(raw, CFA_PATTERN)
            .byte(raw, CFA_PATTERN, &[1, 0, 2, 1]);
    }));
    let levels = black([514.0, 511.0, 512.0, 513.0]);
    assert_eq!(mosaic.recorded_black_levels().cloned(), levels);
    assert_eq!(mosaic.black_levels().cloned(), levels);
    assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25));
}

#[test]
fn the_white_level_is_the_raw_directorys() {
    let recorded = |level: u16| {
        let mosaic = with_raw_directory(|builder, raw| {
            builder.short(raw, WHITE_LEVEL, &[level]);
        });
        (mosaic.recorded_white_level(), mosaic.white_level())
    };
    assert_eq!(recorded(16383), (Some(16383.0), Some(16383.0)));
    assert_eq!(recorded(16380), (Some(16380.0), Some(16380.0)));
    assert_eq!(recorded(16384), (Some(16384.0), None), "above every sample");
    assert_eq!(recorded(0), (None, None));

    type Change = fn(&mut TiffBuilder, IfdId);
    let cases: [(&str, Change); 3] = [
        ("none", |_, _| {}),
        ("two", |builder, raw| {
            builder.short(raw, WHITE_LEVEL, &[16383; 2]);
        }),
        ("of type LONG", |builder, raw| {
            builder.long(raw, WHITE_LEVEL, &[16383]);
        }),
    ];
    for (what, change) in cases {
        let mosaic = with_raw_directory(change);
        assert_eq!(mosaic.recorded_white_level(), None, "{what}");
        assert_eq!(mosaic.white_level(), None, "{what}");
        assert_no_levels(&mosaic, what);
    }
}

#[test]
fn a_block_that_gives_no_directory_costs_the_levels_and_not_the_image() {
    let good = EncryptedBlock::new(AT, KEY, &ENTRIES);
    let len = u32::try_from(good.bytes.len()).unwrap();
    let declared = |offset, len, key: &[u8]| EncryptedBlock {
        offset,
        len,
        key: key.to_vec(),
        ..good.clone()
    };
    // The first value past the block's end, and before its start: at offsets
    // from the block, as a reader that rebased them twice would want them.
    let outside = |at| EncryptedBlock::of_plain(AT, KEY, plain(at, &ENTRIES));
    let mut unknown_type = plain(AT, &ENTRIES);
    unknown_type[4] = 200;
    let mut cases = vec![
        ("another key", declared(AT, len, &R1_KEY)),
        ("a key of three bytes", declared(AT, len, &KEY[..3])),
        (
            "a key of five bytes",
            declared(AT, len, b"\x11\x22\x33\x44\x55"),
        ),
        ("an offset in the block", declared(AT + 4, len - 4, &KEY)),
        ("an offset past the file", declared(1 << 20, len, &KEY)),
        ("the last offset", declared(u32::MAX, len, &KEY)),
        ("the last length", declared(AT, u32::MAX, &KEY)),
        ("a length past the file", declared(AT, len + 1, &KEY)),
        (
            "a length that cuts the last value",
            declared(AT, len - 1, &KEY),
        ),
        ("a value past the block", outside(AT + 1000)),
        ("a value before the block", outside(AT - 1000)),
        ("offsets from the block's start", outside(0)),
        (
            "an entry of no known type",
            EncryptedBlock::of_plain(AT, KEY, unknown_type),
        ),
        ("no entries", EncryptedBlock::new(AT, KEY, &[])),
    ];
    for short in 0..8 {
        cases.push(("a tiny block", declared(AT, short, &KEY)));
    }
    for (what, block) in cases {
        let bytes = file(block).build_with(|builder, raw| {
            builder.short(raw, WHITE_LEVEL, &[16383]);
        });
        let mosaic = mosaic(&bytes);
        assert_no_levels(&mosaic, what);
        assert_eq!(mosaic.white_level(), Some(16383.0), "{what}");
    }
}

#[test]
fn a_block_over_the_cap_on_one_value_is_not_read() {
    let block = EncryptedBlock::new(AT, KEY, &ENTRIES);
    let len = u64::from(block.len);
    let bytes = file(block).build();
    let capped = |cap| {
        let limits = Limits::default().with_max_value_bytes(cap);
        let options = Options::new().with_limits(limits);
        match options.from_bytes(&bytes).unwrap().read_raw_image() {
            Ok(Some(RawImage::Mosaic(mosaic))) => mosaic,
            other => panic!("no mosaic: {other:?}"),
        }
    };
    assert!(capped(len).black_levels().is_some());
    assert_no_levels(&capped(len - 1), "one byte less");
}

#[test]
fn a_black_level_above_every_sample_is_only_a_recorded_one() {
    let at = |last| with_entries(&[(BLACK_LEVEL, SHORT, &[512, 512, 512, last])]);
    let highest = at(16383);
    assert_eq!(highest.black_levels(), highest.recorded_black_levels());
    let above = at(16384);
    assert_eq!(
        above.recorded_black_levels().cloned(),
        black([512.0, 512.0, 512.0, 16384.0])
    );
    assert_eq!(above.black_levels(), None);
}

#[test]
fn a_value_that_breaks_its_rule_costs_itself_alone() {
    let gain = ENTRIES[1];
    for (what, entry) in [
        ("three", (BLACK_LEVEL, SHORT, &[512; 3][..])),
        ("five", (BLACK_LEVEL, SHORT, &[512; 5])),
        ("of type SSHORT", (BLACK_LEVEL, SSHORT, &[512; 4])),
    ] {
        let mosaic = with_entries(&[entry, gain]);
        assert_eq!(mosaic.recorded_black_levels(), None, "{what}");
        assert_eq!(mosaic.white_balance_gains(), gains(2.5, 1.25), "{what}");
    }
    let black_level = ENTRIES[0];
    for (what, typ, levels) in [
        ("no red", SSHORT, &[0, 1024, 1024, 1280][..]),
        ("no green", SSHORT, &[2560, 0, 0, 1280]),
        ("no blue", SSHORT, &[2560, 1024, 1024, 0]),
        ("red below zero", SSHORT, &[-2560, 1024, 1024, 1280]),
        ("all below zero", SSHORT, &[-2560, -1024, -1024, -1280]),
        ("three", SSHORT, &[2560, 1024, 1280]),
        ("of type SHORT", SHORT, &[2560, 1024, 1024, 1280]),
    ] {
        let mosaic = with_entries(&[black_level, (WB_RGGB_LEVELS, typ, levels)]);
        assert_eq!(mosaic.white_balance_gains(), None, "{what}");
        assert!(mosaic.black_levels().is_some(), "{what}");
    }
}

#[test]
fn a_measured_white_level_stands_in_for_one_the_file_does_not_record() {
    // The ILCE-7M2 records a black level and no white one. The level is that
    // of `docs/formats/measured-levels.md`.
    let file = RawFile {
        model: "ILCE-7M2",
        iso: Some(100),
        ..file(EncryptedBlock::new(AT, KEY, &ENTRIES))
    };
    let measured = mosaic(&file.build());
    assert_eq!(measured.white_level(), Some(16383.0));
    assert_eq!(measured.recorded_white_level(), None);
    let levels = black([512.0, 513.0, 514.0, 515.0]);
    assert_eq!(measured.black_levels().cloned(), levels);
    assert_eq!(measured.recorded_black_levels().cloned(), levels);

    // A recorded one comes first.
    let recorded = mosaic(&file.build_with(|builder, raw| {
        builder.short(raw, WHITE_LEVEL, &[16000]);
    }));
    assert_eq!(recorded.white_level(), Some(16000.0));
    assert_eq!(recorded.recorded_white_level(), Some(16000.0));

    // A file that no measured row covers has none: another body's, and one
    // that records no ISO.
    for (model, iso) in [("ILCE-7RM2", Some(100)), ("ILCE-7M2", None)] {
        let other = RawFile {
            model,
            iso,
            ..file.clone()
        };
        assert_eq!(mosaic(&other.build()).white_level(), None, "{model}");
    }
}
