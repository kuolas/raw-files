// SPDX-License-Identifier: GPL-3.0-or-later

//! What reading the raw data of each downloaded DNG sample must give.
//! `every_dng_samples_raw_data_is_refused` checks them.

use crate::support::samples::refusals::DNG;
use crate::support::samples::{Raw, SampleRaw};

/// The raw data of every DNG sample, which raw-files does not decode yet.
pub(crate) const RAW: &[SampleRaw] = &[
    SampleRaw {
        file: "canon-eos-60d-mosaic-jpeg.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "canon-eos-5d-mark-iii-mosaic-jpeg.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "sigma-fp-8bit.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "plustek-opticfilm-8100.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "canon-eos-1d-x-linear.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "lg-h870.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "xiaomi-hm-note-1lte.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "leica-m8.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "raspberry-pi-imx477.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "blackmagic-micro-cinema-camera-lossless.dng",
        raw: Raw::Unsupported(DNG),
    },
    SampleRaw {
        file: "blackmagic-micro-cinema-camera-lossy.dng",
        raw: Raw::Unsupported(DNG),
    },
];
