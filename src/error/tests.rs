// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use std::error::Error as _;

const fn assert_traits<T: Send + Sync + 'static>() {}
const _: () = assert_traits::<Error>();

#[test]
fn result_is_small() {
    assert!(size_of::<Result<u64>>() <= 16);
}

// Every category, in the order of its declaration. The `match` has no
// wildcard arm, so a category added later does not compile until it is
// named here, beside the list it belongs in. Once it is in the list, the
// test of the names fails until its name is listed there.
fn all_kinds() -> [ErrorKind; 5] {
    let all = [
        ErrorKind::Io,
        ErrorKind::UnknownFormat,
        ErrorKind::Unsupported,
        ErrorKind::Malformed,
        ErrorKind::LimitExceeded,
    ];
    for kind in all {
        match kind {
            ErrorKind::Io
            | ErrorKind::UnknownFormat
            | ErrorKind::Unsupported
            | ErrorKind::Malformed
            | ErrorKind::LimitExceeded => {}
        }
    }
    all
}

#[test]
fn every_kind_name_is_the_one_documented_and_display_writes_it() {
    // The names are stable once released: a program may show, store or
    // count by them, so a changed one fails here. `assert_names` wants
    // sentence case; these are lowercase, to read before an error's
    // text, so they are checked here.
    let names: Vec<&str> = all_kinds().map(ErrorKind::name).to_vec();
    assert_eq!(
        names,
        [
            "I/O error",
            "unknown format",
            "unsupported file",
            "malformed file",
            "limit exceeded",
        ]
    );
    for kind in all_kinds() {
        let name = kind.name();
        assert_eq!(kind.to_string(), name, "{kind:?}");
        assert!(name.is_ascii(), "{kind:?}");
        assert!(!name.ends_with('.'), "{kind:?}");
        // No capital letter, but those of the abbreviation "I/O".
        let rest = name.strip_prefix("I/O").unwrap_or(name);
        assert!(!rest.contains(|c: char| c.is_ascii_uppercase()), "{kind:?}");
    }
    let distinct: std::collections::HashSet<&str> = names.iter().copied().collect();
    assert_eq!(distinct.len(), names.len(), "{names:?}");
}

#[test]
fn kinds_order_as_they_are_listed() {
    crate::testing::assert_ordered(&all_kinds());
}

#[test]
fn an_errors_text_does_not_name_its_category() {
    // An error's own text is its message and offset, with no category
    // put before it, so that a caller can write "category: text".
    let errors = [
        Error::unknown_format("not a TIFF file"),
        Error::unsupported("lossy compression"),
        Error::malformed("bad tag", 12),
        Error::limit("preview too large", 1 << 40),
    ];
    for err in errors {
        let text = err.to_string();
        assert!(!text.starts_with(err.kind().name()), "{text}");
    }
    // An I/O error's message is "I/O error", its category's name: its
    // text is that message alone, never "I/O error: I/O error".
    let err = Error::from(io::Error::other("disk on fire"));
    assert_eq!(err.to_string(), "I/O error");
    let err = Error::io_at(io::Error::from(io::ErrorKind::UnexpectedEof), 7);
    assert_eq!(err.to_string(), "I/O error at byte 7");
}

#[test]
fn display_without_offset() {
    let err = Error::unsupported("lossy compression");
    assert_eq!(err.to_string(), "lossy compression");
}

#[test]
fn display_with_offset() {
    let err = Error::malformed(String::from("IFD runs past the end"), 4096);
    assert_eq!(err.to_string(), "IFD runs past the end at byte 4096");
}

#[test]
fn display_leaves_out_the_source() {
    let err = Error::from(io::Error::other("disk on fire"));
    assert_eq!(err.to_string(), "I/O error");
}

#[test]
fn getters() {
    let err = Error::malformed("bad tag", 12);
    assert_eq!(err.kind(), ErrorKind::Malformed);
    assert_eq!(err.offset(), Some(12));

    let err = Error::limit("preview too large", 1 << 40);
    assert_eq!(err.kind(), ErrorKind::LimitExceeded);
    assert_eq!(err.offset(), Some(1 << 40));

    let err = Error::unknown_format("not a TIFF file");
    assert_eq!(err.kind(), ErrorKind::UnknownFormat);
    assert_eq!(err.offset(), None);

    let err = Error::unsupported("lossy compression");
    assert_eq!(err.kind(), ErrorKind::Unsupported);
    assert_eq!(err.offset(), None);

    let err = Error::from(io::Error::from(io::ErrorKind::UnexpectedEof));
    assert_eq!(err.kind(), ErrorKind::Io);
    assert_eq!(err.offset(), None);
}

#[test]
fn source_is_the_io_error() {
    let err = Error::from(io::Error::other("disk on fire"));
    let source = err.source().expect("an I/O error keeps its source");
    let source = source
        .downcast_ref::<io::Error>()
        .expect("the source is the io::Error");
    assert_eq!(source.kind(), io::ErrorKind::Other);
    assert_eq!(source.to_string(), "disk on fire");
}

#[test]
fn constructed_error_has_no_source() {
    assert!(Error::malformed("bad tag", 12).source().is_none());
}

fn into_io(err: Error) -> io::Error {
    err.into()
}

#[test]
fn into_io_error_kinds() {
    let cases = [
        (Error::malformed("m", 1), io::ErrorKind::InvalidData),
        (Error::unknown_format("u"), io::ErrorKind::InvalidData),
        (Error::limit("l", 2), io::ErrorKind::InvalidData),
        (Error::unsupported("s"), io::ErrorKind::Unsupported),
        (
            Error::from(io::Error::from(io::ErrorKind::UnexpectedEof)),
            io::ErrorKind::UnexpectedEof,
        ),
        (
            Error::new(ErrorKind::Io, Cow::Borrowed("i"), None, None),
            io::ErrorKind::Other,
        ),
    ];
    for (err, expected) in cases {
        let kind = err.kind();
        assert_eq!(into_io(err).kind(), expected, "{kind:?}");
    }
}

#[test]
fn into_io_error_wraps_our_error() {
    let io_err = into_io(Error::malformed("bad tag", 12));
    let inner = io_err
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Error>())
        .expect("the io::Error wraps our Error");
    assert_eq!(inner.kind(), ErrorKind::Malformed);
    assert_eq!(inner.offset(), Some(12));
    assert_eq!(io_err.to_string(), "bad tag at byte 12");
}

#[test]
fn into_io_error_returns_the_original() {
    let io_err = into_io(Error::from(io::Error::other("disk on fire")));
    assert_eq!(io_err.to_string(), "disk on fire");
    assert_eq!(io_err.kind(), io::ErrorKind::Other);
    assert!(
        io_err
            .get_ref()
            .and_then(|inner| inner.downcast_ref::<Error>())
            .is_none(),
        "the original is not wrapped"
    );

    let io_err = into_io(Error::from(io::Error::from(io::ErrorKind::UnexpectedEof)));
    assert_eq!(io_err.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn io_at_keeps_the_offset_and_the_source() {
    let err = Error::io_at(io::Error::from(io::ErrorKind::UnexpectedEof), 7);
    assert_eq!(err.kind(), ErrorKind::Io);
    assert_eq!(err.offset(), Some(7));
    assert_eq!(err.to_string(), "I/O error at byte 7");
    let source = err
        .source()
        .and_then(|source| source.downcast_ref::<io::Error>())
        .expect("the source is the io::Error");
    assert_eq!(source.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn into_io_error_keeps_the_offset() {
    let err = Error::io_at(io::Error::from(io::ErrorKind::UnexpectedEof), 7);
    let io_err = into_io(err);
    assert_eq!(io_err.kind(), io::ErrorKind::UnexpectedEof);
    let inner = io_err
        .get_ref()
        .and_then(|inner| inner.downcast_ref::<Error>())
        .expect("the io::Error wraps our Error");
    assert_eq!(inner.offset(), Some(7));
}

#[test]
fn a_wrapped_error_converts_back_unchanged() {
    let err = Error::from(into_io(Error::malformed("IFD runs past the end", 4096)));
    assert_eq!(err.kind(), ErrorKind::Malformed);
    assert_eq!(err.offset(), Some(4096));
    assert_eq!(err.to_string(), "IFD runs past the end at byte 4096");
    assert!(err.source().is_none(), "{err:?}");
}
#[test]
fn a_wrapped_io_error_keeps_its_offset() {
    let err = Error::io_at(io::Error::from(io::ErrorKind::UnexpectedEof), 7);
    let err = Error::from(into_io(err));
    assert_eq!(err.kind(), ErrorKind::Io);
    assert_eq!(err.offset(), Some(7));
    assert_eq!(err.to_string(), "I/O error at byte 7");
    let source = err
        .source()
        .and_then(|source| source.downcast_ref::<io::Error>())
        .expect("the source is still the reader's io::Error");
    assert_eq!(source.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn skip_damage_keeps_a_value_and_a_failing_reader() {
    assert_eq!(skip_damage(Ok(7)).ok(), Some(Some(7)));
    let err = skip_damage::<u8>(Err(Error::io_at(io::Error::other("gone"), 3)))
        .expect_err("a failing reader stays an error");
    assert_eq!(err.kind(), ErrorKind::Io);
    assert_eq!(err.offset(), Some(3));
}

#[test]
fn damage_kind_keeps_a_cap_and_calls_other_damage_malformed() {
    assert_eq!(damage_kind(Ok(7)).ok(), Some(Ok(7)));
    for kind in all_kinds() {
        let err = Error::new(kind, Cow::Borrowed("damage"), Some(5), None);
        let expected = match kind {
            ErrorKind::Io => None,
            ErrorKind::LimitExceeded => Some(Err(ErrorKind::LimitExceeded)),
            _ => Some(Err(ErrorKind::Malformed)),
        };
        assert_eq!(damage_kind::<u8>(Err(err)).ok(), expected, "{kind}");
    }
}

#[test]
fn skip_damage_turns_every_other_kind_into_none() {
    for kind in all_kinds() {
        if kind == ErrorKind::Io {
            continue;
        }
        let err = Error::new(kind, Cow::Borrowed("damage"), Some(5), None);
        assert_eq!(skip_damage::<u8>(Err(err)).ok(), Some(None), "{kind}");
    }
}
