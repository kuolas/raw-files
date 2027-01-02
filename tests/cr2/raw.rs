// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded CR2 sample must give.
//! `every_cr2_samples_raw_data_is_refused_by_name` checks it.

use crate::support::samples::refusals::{CANON_MOSAIC, CANON_SMALL_RAW};
use crate::support::samples::{Raw, SampleRaw};

/// The raw data of every CR2 sample: none is decoded yet.
pub(crate) const RAW: &[SampleRaw] = &[
    SampleRaw {
        file: "canon-eos-40d-small-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    SampleRaw {
        file: "canon-eos-digital-rebel-xt.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-20d.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-kiss-f.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-50d-small-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    SampleRaw {
        file: "canon-powershot-g12.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-40d.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-powershot-g9.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-50d-medium-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    SampleRaw {
        file: "canon-powershot-s100.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-7d-mark-ii-medium-raw.cr2",
        raw: Raw::Unsupported(CANON_SMALL_RAW),
    },
    SampleRaw {
        file: "canon-eos-1100d.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-powershot-g7-x.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-m10.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-5d-mark-iv.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
    SampleRaw {
        file: "canon-eos-5d-mark-iv-dual-pixel-raw.cr2",
        raw: Raw::Unsupported(CANON_MOSAIC),
    },
];
