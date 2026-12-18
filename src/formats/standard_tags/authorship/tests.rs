// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::read;
use super::super::testing::{In, too_long, too_long_of, with_text, z9_except, z9_expected};
use super::*;
use crate::containers::tiff::tags::*;
use crate::formats::testing;
use crate::metadata::Metadata;
use crate::tiff_builder::{IfdId, TiffBuilder, UNDEFINED};

/// The authorship read from a file whose IFD0 holds what `ifd0` adds
/// and whose Exif IFD holds what `exif` adds, given the builder and
/// that IFD's ID.
fn authorship_of(
    ifd0: impl FnOnce(&mut TiffBuilder, IfdId),
    exif: impl FnOnce(&mut TiffBuilder, IfdId),
) -> Authorship {
    let (mut src, tree) = testing::file(|builder, ifd| {
        let exif_ifd = builder.ifd();
        builder.exif(ifd, exif_ifd);
        ifd0(builder, ifd);
        exif(builder, exif_ifd);
    });
    read(&mut src, &tree).unwrap().metadata.authorship
}

/// The artist read from a file whose IFD0's Artist is `artist`, as
/// ASCII with the NUL the builder adds.
fn artist(artist: &str) -> Option<String> {
    authorship_of(
        |builder, ifd0| {
            builder.ascii(ifd0, ARTIST, artist);
        },
        |_, _| {},
    )
    .artist
}

/// The description read from a file whose IFD0's ImageDescription is
/// `description`, as ASCII with the NUL the builder adds.
fn description_of(description: &str) -> Option<String> {
    authorship_of(
        |builder, ifd0| {
            builder.ascii(ifd0, IMAGE_DESCRIPTION, description);
        },
        |_, _| {},
    )
    .description
}

/// The comment read from a file whose Exif IFD's UserComment is
/// `bytes`, of type UNDEFINED.
fn comment_of(bytes: &[u8]) -> Option<String> {
    authorship_of(
        |_, _| {},
        |builder, exif| {
            builder.undefined(exif, USER_COMMENT, bytes);
        },
    )
    .comment
}

/// `text` after the code `code`, padded with `pad` to 36 bytes, as
/// Nikon stores a UserComment in 44 bytes.
fn nikon_comment(code: &[u8; 8], text: &str, pad: u8) -> Vec<u8> {
    let mut bytes = code.to_vec();
    bytes.extend_from_slice(text.as_bytes());
    bytes.resize(44, pad);
    bytes
}

#[test]
fn a_file_with_every_authorship_text_gives_each_in_its_place() {
    let authorship = authorship_of(
        |builder, ifd0| {
            builder
                .ascii(ifd0, ARTIST, "Claude Monet")
                .ascii(ifd0, COPYRIGHT, "Copyright Claude Monet")
                .ascii(ifd0, IMAGE_DESCRIPTION, "The port of Le Havre");
        },
        |builder, exif| {
            builder
                .ascii(exif, PHOTOGRAPHER, "Camille Pissarro")
                .ascii(exif, IMAGE_EDITOR, "Alfred Sisley")
                .utf8(exif, IMAGE_TITLE, "Impression, soleil levant")
                .undefined(exif, USER_COMMENT, b"ASCII\0\0\0Painted at dawn");
        },
    );
    assert_eq!(
        authorship,
        Authorship::default()
            .with_artist("Claude Monet")
            .with_copyright("Copyright Claude Monet")
            .with_photographer("Camille Pissarro")
            .with_editor("Alfred Sisley")
            .with_title("Impression, soleil levant")
            .with_description("The port of Le Havre")
            .with_comment("Painted at dawn")
    );
}

#[test]
fn an_artist_is_read_from_the_fields_nikon_and_sony_write() {
    // Nikon's 37 bytes, with the builder's NUL: unset, a NUL first or
    // all spaces; set, the text padded with spaces.
    let nikon = |text: &str| format!("{text:<36}");
    assert_eq!(artist(&nikon("\0")), None);
    assert_eq!(artist(&nikon("")), None);
    assert_eq!(
        artist(&nikon("Claude Monet")).as_deref(),
        Some("Claude Monet")
    );
    // Sony's: exactly the text and its NUL.
    assert_eq!(artist("Claude Monet").as_deref(), Some("Claude Monet"));
    // A painter's name past ASCII, in UTF-8.
    let utf8 = authorship_of(
        |builder, ifd0| {
            builder.utf8(ifd0, ARTIST, "Édouard Manet");
        },
        |_, _| {},
    );
    assert_eq!(utf8.artist(), Some("Édouard Manet"));
}

#[test]
fn a_description_is_free_text_with_its_line_breaks() {
    let long = "A".repeat(300);
    assert_eq!(description_of(&long), Some(long.clone()));
    let utf8 = authorship_of(
        |builder, ifd0| {
            builder.utf8(ifd0, IMAGE_DESCRIPTION, &"é".repeat(300));
        },
        |_, _| {},
    );
    assert_eq!(utf8.description(), Some("é".repeat(300).as_str()));
    assert_eq!(
        description_of("  The port of Le Havre\r\nat sunrise\n  ").as_deref(),
        Some("The port of Le Havre\r\nat sunrise\n")
    );
    // Newer Sony bodies' 32 spaces are no text.
    assert_eq!(description_of(&" ".repeat(31)), None);
}

#[test]
fn a_cameras_placeholder_is_no_description() {
    // In 9 bytes, as the DSLR-A200 to A900 write it, and padded with
    // spaces to 32, as the DSLR-A100, the NEX and SLT bodies do.
    assert_eq!(description_of("SONY DSC"), None);
    assert_eq!(description_of(&format!("{:<31}", "SONY DSC")), None);
    // Whatever the Make: the file says nothing of it here.
    let in_utf8 = authorship_of(
        |builder, ifd0| {
            builder.utf8(ifd0, IMAGE_DESCRIPTION, "SONY DSC");
        },
        |_, _| {},
    );
    assert_eq!(in_utf8.description(), None);
    // Matched whole and with its case: inside a longer text, or in
    // another case, it is a description.
    assert_eq!(
        description_of("SONY DSC The port of Le Havre").as_deref(),
        Some("SONY DSC The port of Le Havre")
    );
    assert_eq!(description_of("Sony DSC").as_deref(), Some("Sony DSC"));
}

#[test]
fn ifd0s_texts_are_read_from_ifd0_alone() {
    // Sony copies ImageDescription, Artist and Copyright into IFD1 and
    // IFD2; a file holding them in IFD1 alone gives none.
    let (mut src, tree) = testing::file(|builder, ifd0| {
        let ifd1 = builder.ifd();
        builder
            .next(ifd0, Some(ifd1))
            .short(ifd0, ORIENTATION, &[1]);
        builder
            .ascii(ifd1, IMAGE_DESCRIPTION, "The port of Le Havre")
            .ascii(ifd1, ARTIST, "Claude Monet")
            .ascii(ifd1, COPYRIGHT, "Copyright Claude Monet");
    });
    let metadata = read(&mut src, &tree).unwrap().metadata;
    assert_eq!(metadata.authorship(), &Authorship::default());
}

#[test]
fn the_exif_texts_are_not_read_from_ifd0() {
    let authorship = authorship_of(
        |builder, ifd0| {
            builder
                .ascii(ifd0, PHOTOGRAPHER, "Camille Pissarro")
                .ascii(ifd0, IMAGE_EDITOR, "Alfred Sisley")
                .ascii(ifd0, IMAGE_TITLE, "Impression, soleil levant")
                .undefined(ifd0, USER_COMMENT, b"ASCII\0\0\0Painted at dawn");
        },
        |_, _| {},
    );
    assert_eq!(authorship, Authorship::default());
}

#[test]
fn a_comment_under_the_ascii_code_is_its_text() {
    // Nikon's 44 bytes: the text ending at a NUL, or padded with
    // spaces; unset, 36 NULs or 36 spaces.
    let text = "Painted at dawn";
    assert_eq!(
        comment_of(&nikon_comment(ASCII_CODE, text, 0)).as_deref(),
        Some(text)
    );
    assert_eq!(
        comment_of(&nikon_comment(ASCII_CODE, &format!("{text}\0junk"), b' ')).as_deref(),
        Some(text)
    );
    assert_eq!(
        comment_of(&nikon_comment(ASCII_CODE, text, b' ')).as_deref(),
        Some(text)
    );
    assert_eq!(comment_of(&nikon_comment(ASCII_CODE, "", 0)), None);
    assert_eq!(comment_of(&nikon_comment(ASCII_CODE, "", b' ')), None);
    // Free text: past 255 bytes, with its line breaks.
    let long = format!("{}\n{}", "A".repeat(200), "B".repeat(200));
    let mut bytes = ASCII_CODE.to_vec();
    bytes.extend_from_slice(long.as_bytes());
    assert_eq!(comment_of(&bytes), Some(long));
}

#[test]
fn a_comment_under_any_other_code_is_none() {
    // The undefined code of eight NULs, JIS, UNICODE, and a code Exif
    // does not list, each followed by a text.
    for code in [
        b"\0\0\0\0\0\0\0\0",
        b"JIS\0\0\0\0\0",
        b"UNICODE\0",
        b"ASCII\0\0X",
        b"ascii\0\0\0",
    ] {
        assert_eq!(
            comment_of(&nikon_comment(code, "Painted at dawn", 0)),
            None,
            "{code:?}"
        );
    }
}

#[test]
fn a_comment_no_longer_than_its_code_or_of_another_type_is_none() {
    assert_eq!(comment_of(b"ASCII\0\0"), None);
    assert_eq!(comment_of(ASCII_CODE), None);
    assert_eq!(comment_of(b""), None);
    for metadata in [
        with_text(In::Exif, |builder, exif| {
            builder.ascii(exif, USER_COMMENT, "ASCII\0\0\0Painted at dawn");
        }),
        with_text(In::Exif, |builder, exif| {
            builder.byte(exif, USER_COMMENT, b"ASCII\0\0\0Painted at dawn");
        }),
    ] {
        assert_eq!(metadata.authorship().comment(), None);
    }
}

#[test]
fn a_damaged_authorship_text_costs_no_other_value() {
    type Damage = fn(&mut TiffBuilder, IfdId, IfdId);
    let texts: [(u16, Damage); 7] = [
        (ARTIST, |builder, ifd0, _| too_long(builder, ifd0, ARTIST)),
        (COPYRIGHT, |builder, ifd0, _| {
            too_long(builder, ifd0, COPYRIGHT)
        }),
        (IMAGE_DESCRIPTION, |builder, ifd0, _| {
            too_long(builder, ifd0, IMAGE_DESCRIPTION);
        }),
        (PHOTOGRAPHER, |builder, _, exif| {
            too_long(builder, exif, PHOTOGRAPHER)
        }),
        (IMAGE_EDITOR, |builder, _, exif| {
            too_long(builder, exif, IMAGE_EDITOR)
        }),
        (IMAGE_TITLE, |builder, _, exif| {
            too_long(builder, exif, IMAGE_TITLE)
        }),
        (USER_COMMENT, |builder, _, exif| {
            too_long_of(builder, exif, USER_COMMENT, UNDEFINED, 1);
        }),
    ];
    let whole = Authorship::default()
        .with_artist("Claude Monet")
        .with_copyright("Copyright Claude Monet")
        .with_description("The port of Le Havre")
        .with_photographer("Camille Pissarro")
        .with_editor("Alfred Sisley")
        .with_title("Impression, soleil levant")
        .with_comment("Painted at dawn");
    for (damaged, damage) in texts {
        let metadata = z9_except(0, |builder, ifd0, exif| {
            let add = |tag| tag != damaged;
            if add(ARTIST) {
                builder.ascii(ifd0, ARTIST, "Claude Monet");
            }
            if add(COPYRIGHT) {
                builder.ascii(ifd0, COPYRIGHT, "Copyright Claude Monet");
            }
            if add(IMAGE_DESCRIPTION) {
                builder.ascii(ifd0, IMAGE_DESCRIPTION, "The port of Le Havre");
            }
            if add(PHOTOGRAPHER) {
                builder.ascii(exif, PHOTOGRAPHER, "Camille Pissarro");
            }
            if add(IMAGE_EDITOR) {
                builder.ascii(exif, IMAGE_EDITOR, "Alfred Sisley");
            }
            if add(IMAGE_TITLE) {
                builder.ascii(exif, IMAGE_TITLE, "Impression, soleil levant");
            }
            if add(USER_COMMENT) {
                builder.undefined(exif, USER_COMMENT, b"ASCII\0\0\0Painted at dawn");
            }
            damage(builder, ifd0, exif);
        });
        let mut expected = whole.clone();
        match damaged {
            ARTIST => expected.artist = None,
            COPYRIGHT => expected.copyright = None,
            IMAGE_DESCRIPTION => expected.description = None,
            PHOTOGRAPHER => expected.photographer = None,
            IMAGE_EDITOR => expected.editor = None,
            IMAGE_TITLE => expected.title = None,
            _ => expected.comment = None,
        }
        assert_eq!(
            metadata,
            Metadata {
                authorship: expected,
                ..z9_expected()
            },
            "{damaged:#06X}"
        );
    }
}
