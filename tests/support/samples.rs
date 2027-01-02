// SPDX-License-Identifier: GPL-3.0-or-later

//! Where the integration tests find the real sample files of
//! `tests/samples.tsv`, which files of each format the list names, and the
//! checks that one opens with exactly the previews expected of it and
//! gives exactly the metadata expected of it, its focus point among it;
//! and [`check_every`], which runs such a check on every file of a table
//! and names every file that fails. The committed files of
//! `tests/fixtures/` are checked by the same tables and checks, from their
//! own [`Folder`].
//!
//! The sample files are too large to commit, so `scripts/fetch-samples.sh`
//! downloads them, the RAW files from raw.pixls.us and the JPEG files from
//! Wikimedia Commons, and a test whose file is absent skips with a note
//! rather than failing: the suite runs offline. `RAW_FILES_REQUIRE_SAMPLES=1`
//! makes it fail instead ([`path`]).

use std::any::Any;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::ffi::OsStr;
use std::io::{Read, Seek};
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use raw_files::{
    ActiveDLighting, ApsCCapture, AutoDistortionControl, AutoHdrExposureDifference,
    AutoLightingOptimizer, BlackLevels, Bracketing, Camera, CameraFile, CanonPictureStyleKind,
    CfaColor, ChromaticAberrationCorrection, ColorSpace, Contrast, DRangeOptimizer,
    DigitalLensOptimizer, Directory, DistortionCorrection, DynamicRangeOptimization, ErrorKind,
    ExposureProgram, FieldType, FirmwareVersion, FlashControl, FlashMode, FlashSource, FlashSync,
    FluorescentLamp, FocusAreaMode, FocusLayoutPoint, FocusMode, FocusOrigin, FocusPoints, Format,
    GainControl, HdrExposureDifferential, HdrSmoothing, HdrStrength, HighDynamicRange,
    HighIsoNoiseReduction, HighlightTonePriority, ImageArea, IptcCore, JpegCompression,
    JpegQuality, LensAberrationCorrection, LensCompensation, LensIdentifier,
    LongExposureNoiseReduction, Make, MenuItem, MenuSettingOrigin, Metadata, MeteringMode, Mosaic,
    Orientation, PictureControlValue, PictureStyle, Point, Preview, PreviewFormat, Rating,
    Rational, RawCompression, RawImage, RawImageSize, Rectangle, ReleaseMode, Saturation, Scene,
    SceneCaptureType, SceneSelection, Sharpness, Shutter, SignedRational, Size, SonyPictureStyle,
    SpecialSceneMode, StabilizationMode, VignetteControl, VignettingCorrection, WhiteBalanceMode,
};

/// The path of the sample file `name`, or `None`, with a note on stderr,
/// when it has not been downloaded. The files are in `RAW_FILES_SAMPLES`
/// (relative to the current directory, which under `cargo test` is the
/// crate's root), or in `raw-samples` at the crate's root when it is unset,
/// where `scripts/fetch-samples.sh` puts them: a folder that git ignores and
/// that `cargo clean` leaves alone.
///
/// With `RAW_FILES_REQUIRE_SAMPLES=1`, a missing file panics with the note
/// instead, as [`missing_fails`] decides from the file's [`tier`], so that a
/// run meant to read the samples cannot pass without them.
pub fn path(name: &str) -> Option<PathBuf> {
    let dir = match env::var_os("RAW_FILES_SAMPLES") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => Path::new(env!("CARGO_MANIFEST_DIR")).join("raw-samples"),
    };
    let path = dir.join(name);
    if path.is_file() {
        return Some(path);
    }
    let note = format!(
        "sample file {} is missing; scripts/fetch-samples.sh downloads it",
        path.display()
    );
    let require = require_switch(env::var_os("RAW_FILES_REQUIRE_SAMPLES").as_deref());
    // Set to 1, as `scripts/fetch-samples.sh` reads it.
    let large = env::var_os("RAW_FILES_LARGE").is_some_and(|value| value == "1");
    if missing_fails(tier(name), require, large) {
        panic!("{note}, and RAW_FILES_REQUIRE_SAMPLES=1 requires it");
    }
    eprintln!("skipped: {note}");
    None
}

/// The folder that holds the file of a table's row: the downloaded
/// samples, or the committed fixtures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    /// The folder of [`path`], from which a file not downloaded skips.
    Samples,
    /// `tests/fixtures/`, from which a missing file fails: it is committed.
    Fixtures,
}

impl Folder {
    /// The path of the file `name` in this folder, or `None` when it is a
    /// sample that has not been downloaded.
    fn path(self, name: &str) -> Option<PathBuf> {
        match self {
            Self::Samples => path(name),
            Self::Fixtures => Some(super::fixtures::fixture(name)),
        }
    }
}

/// Whether `RAW_FILES_REQUIRE_SAMPLES`, of the value `value`, asks for the
/// samples: `1` does, and unset or empty does not, as CI leaves it on macOS
/// and Windows. Any other value panics: read as off, a `true` or a `yes`
/// would leave the samples optional without a word.
pub fn require_switch(value: Option<&OsStr>) -> bool {
    match value.map(OsStr::to_str) {
        None | Some(Some("")) => false,
        Some(Some("1")) => true,
        Some(Some(other)) => {
            panic!("RAW_FILES_REQUIRE_SAMPLES is {other:?}; set it to 1, or leave it unset")
        }
        Some(None) => {
            panic!("RAW_FILES_REQUIRE_SAMPLES is not UTF-8; set it to 1, or leave it unset")
        }
    }
}

/// The tier of a sample file, as the tier column of `tests/samples.tsv`
/// gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// A file `scripts/fetch-samples.sh` always fetches.
    Normal,
    /// A file it fetches only with `RAW_FILES_LARGE=1`, such as the ARQ.
    Large,
}

/// The tier `tests/samples.tsv` lists for the file `name`. A name the list
/// does not hold counts as normal.
pub fn tier(name: &str) -> Tier {
    // The columns are checked as `listed` checks them, so that a column
    // moved in the list fails here rather than giving every file the
    // normal tier.
    let mut lines = LIST.lines();
    let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
    assert_eq!(header, COLUMNS);
    for line in lines.filter(|line| !line.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), COLUMNS.len(), "{line}");
        if fields[3] == name {
            return match fields[4] {
                "normal" => Tier::Normal,
                "large" => Tier::Large,
                other => panic!("{name}: an unknown tier {other} in tests/samples.tsv"),
            };
        }
    }
    Tier::Normal
}

/// Whether a missing sample file of `tier` fails its test rather than
/// skipping. It fails only when `RAW_FILES_REQUIRE_SAMPLES=1` asks for the
/// samples (`require`). A large file fails only when `RAW_FILES_LARGE=1`
/// is set too (`large`), since without it `scripts/fetch-samples.sh` does
/// not fetch one.
pub fn missing_fails(tier: Tier, require: bool, large: bool) -> bool {
    require && (tier == Tier::Normal || large)
}

/// The list of sample files, `tests/samples.tsv`, compiled in, so that a
/// test of the list runs without any download.
const LIST: &str = include_str!("../samples.tsv");

/// The columns of `tests/samples.tsv`, in order: the site a file comes
/// from, `raw.pixls.us`, `rawdb` or `commons`; its id there, a number on
/// raw.pixls.us, the file's path on RawDB and its name on Wikimedia
/// Commons; its format, the name of the file in `raw-samples/`, its tier,
/// `normal` or `large`; its SHA-256; its license, with the author for a
/// license that asks for credit; its URL; and its mirror, the file's URL on
/// RawDB, or `-` when it has none.
const COLUMNS: [&str; 9] = [
    "source", "id", "format", "file", "tier", "sha256", "license", "url", "mirror",
];

/// The files `tests/samples.tsv` lists of `format`, as its format column
/// names it (`nef`, `arw`, `jpeg`, `dng`, `cr3` or `cr2`), each with its tier, for the
/// tests that check that the list and the tables of a format name the same
/// files. Checks that the list starts with the header line of [`COLUMNS`],
/// that every line has as many columns, from one of the three sources, that
/// a mirror is on RawDB, and that no file name is listed twice anywhere in
/// the list, whatever its format or tier: every file is saved under its name in one folder,
/// `raw-samples/` or the one `RAW_FILES_SAMPLES` names ([`path`]), so two
/// lines with one name would be one local file.
pub fn listed(format: &str) -> BTreeSet<(&'static str, &'static str)> {
    let mut lines = LIST.lines();
    let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
    assert_eq!(header, COLUMNS);
    let mut names = BTreeSet::new();
    let mut listed = BTreeSet::new();
    for line in lines.filter(|line| !line.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), COLUMNS.len(), "{line}");
        assert!(
            matches!(fields[0], "raw.pixls.us" | "rawdb" | "commons"),
            "{line}: an unknown source"
        );
        assert!(
            fields[8] == "-" || fields[8].starts_with("https://rawdb.dnglab.org/api/download/"),
            "{line}: a mirror that is not on RawDB"
        );
        assert!(names.insert(fields[3]), "{line}: listed twice");
        if fields[2] == format {
            listed.insert((fields[3], fields[4]));
        }
    }
    listed
}

/// Checks that each of a format's tables of expected values, named in a
/// failure by the first item of its pair, holds the files
/// `tests/samples.tsv` lists of `format`, each with its tier, each once,
/// and no other file.
pub fn check_tables(format: &str, tables: &[(&str, Vec<(&'static str, &'static str)>)]) {
    let listed = listed(format);
    for (what, files) in tables {
        let expected: BTreeSet<(&str, &str)> = files.iter().copied().collect();
        assert_eq!(
            expected.len(),
            files.len(),
            "a file is in the tables of {what} twice"
        );
        let unexpected: Vec<_> = listed.difference(&expected).collect();
        let unlisted: Vec<_> = expected.difference(&listed).collect();
        assert!(
            unexpected.is_empty() && unlisted.is_empty(),
            "listed without expected {what}: {unexpected:?}; \
             expected {what} but not listed: {unlisted:?}"
        );
    }
}

/// Checks that a format's tables of the committed fixtures, of previews
/// and of metadata, name the same files in the same order, so that no
/// fixture has a row in one and not the other.
pub fn check_fixture_tables(previews: &[Sample], metadata: &[SampleMetadata]) {
    let previews: Vec<&str> = previews.iter().map(|sample| sample.file).collect();
    let metadata: Vec<&str> = metadata.iter().map(|expected| expected.file).collect();
    assert_eq!(
        previews, metadata,
        "the fixtures' tables of previews and of metadata"
    );
}

/// One preview a sample file holds, as the notes on its format record it
/// and the reader must report it. A row names it by its variant alone,
/// such as `Jpeg { .. }` or `Rgb8 { .. }`, which this module also exports.
pub enum Stored {
    /// A JPEG: its size in pixels from its own frame header, where its
    /// bytes are, and how many bytes the declared length runs past the
    /// end-of-image marker (a preview can be padded, as some Sony files'
    /// are: the thumbnails of the DSLR-A200, A700 and A900 and the 1616 by
    /// 1080 previews of the SLT-A55 and NEX-5, see the ARW notes; and a
    /// JPEG file's own preview, the whole file, which runs through the
    /// zeros that some Sony bodies write after the last image, see the
    /// JPEG notes).
    Jpeg {
        width: u32,
        height: u32,
        offset: u64,
        len: u64,
        after_eoi: u64,
    },
    /// Pixels, `PreviewFormat::Rgb8`: the size its directory gives, and
    /// where its one run of strips starts. Its length is the size's, width
    /// × height × 3 bytes, as a NEF's thumbnail in IFD0 is.
    Rgb8 {
        width: u32,
        height: u32,
        offset: u64,
    },
    /// The sensor's own values, `PreviewFormat::SensorRgb8`, of 3 bytes a
    /// pixel, as the third directory of some CR2 files holds them.
    SensorRgb8 {
        width: u32,
        height: u32,
        offset: u64,
    },
    /// The same as `PreviewFormat::SensorRgb16`, of 6 bytes a pixel, as the
    /// other CR2 files hold them.
    SensorRgb16 {
        width: u32,
        height: u32,
        offset: u64,
    },
}

pub use Stored::{Jpeg, Rgb8, SensorRgb8, SensorRgb16};

impl Stored {
    /// The preview's size in pixels.
    fn size(&self) -> Size {
        let (Self::Jpeg { width, height, .. }
        | Self::Rgb8 { width, height, .. }
        | Self::SensorRgb8 { width, height, .. }
        | Self::SensorRgb16 { width, height, .. }) = *self;
        Size { width, height }
    }

    /// The preview's kind, where its bytes start, and how many there are.
    fn place(&self) -> (PreviewFormat, u64, u64) {
        let pixels = self.size().area();
        match *self {
            Jpeg { offset, len, .. } => (PreviewFormat::Jpeg, offset, len),
            Rgb8 { offset, .. } => (PreviewFormat::Rgb8, offset, pixels * 3),
            SensorRgb8 { offset, .. } => (PreviewFormat::SensorRgb8, offset, pixels * 3),
            SensorRgb16 { offset, .. } => (PreviewFormat::SensorRgb16, offset, pixels * 6),
        }
    }
}

/// A sample file of `tests/samples.tsv`, or a committed fixture, and what
/// opening it must give: its
/// previews, smallest first, none for a file in which the reader finds
/// none, and the orientation IFD0 gives them all.
pub struct Sample {
    pub file: &'static str,
    pub orientation: Orientation,
    pub previews: &'static [Stored],
}

/// The stored size of each preview, in order.
pub fn sizes(previews: &[Preview]) -> Vec<Size> {
    previews.iter().map(Preview::size).collect()
}

/// What reading the raw data of a sample file must give
/// ([`CameraFile::read_raw_image`]).
pub struct SampleRaw {
    pub file: &'static str,
    pub raw: Raw,
}

/// The image a sample's raw data decodes to, or the layout it is refused as,
/// one of [`refusals`].
pub enum Raw {
    Mosaic(SampleMosaic),
    /// A mosaic too, in a build with the Cargo feature `jpeg-xs`. Any other build
    /// refuses it as [`refusals::HIGH_EFFICIENCY`].
    HighEfficiency(SampleMosaic),
    YCbCr(SampleYCbCr),
    /// Red, green and blue at each pixel.
    Linear(SampleLinear),
    /// One sample a pixel, with no color filter.
    Monochrome(SampleLinear),
    Unsupported(&'static str),
}

/// The mosaic of a sample file: what the image says of itself, and its
/// samples by their [`hash`].
pub struct SampleMosaic {
    pub size: (u32, u32),
    pub bit_depth: u32,
    pub pattern: &'static str,
    /// Left, top, width and height.
    pub default_crop: Option<[u32; 4]>,
    /// The four black levels to develop with, then as the file records them.
    /// `None` when it records none.
    pub black_levels: Option<([f32; 4], [f32; 4])>,
    /// The white level to develop with, then as the file records it. `None`
    /// when it records none. A CR2 gives the recorded one alone.
    pub white_level: Option<(Option<f32>, f32)>,
    /// The levels raw-files measured, where the file records none.
    pub measured: Option<Measured>,
    /// The gains of red, green and blue.
    pub gains: Option<[f32; 3]>,
    pub hash: u64,
    /// The samples out of range, those missing, and where the first is.
    pub damage: Option<(u64, u64, u64)>,
}

/// The luma and chroma of a sample file: what the image says of itself, and its
/// samples by the [`hash`] of those of its three planes, one after the other.
pub struct SampleYCbCr {
    pub size: (u32, u32),
    pub bit_depth: u32,
    /// "4:2:2" or "4:2:0".
    pub subsampling: &'static str,
    /// Left, top, width and height.
    pub default_crop: Option<[u32; 4]>,
    pub chroma_zero: Option<f32>,
    pub hash: u64,
}

/// The linear raw of a sample file, of three samples a pixel or of one: what the
/// image says of itself, and its samples by their [`hash`]. Its levels are the
/// same at every place and for every sample of a pixel.
pub struct SampleLinear {
    pub size: (u32, u32),
    pub bit_depth: u32,
    /// Left, top, width and height.
    pub active_area: Option<[u32; 4]>,
    /// The same.
    pub default_crop: Option<[u32; 4]>,
    /// The black level to develop with, then as the file records it, if it does.
    pub black_level: (f32, Option<f32>),
    /// The same of the white level.
    pub white_level: (f32, Option<f32>),
    /// The gains of red, green and blue. `None` with no color filter.
    pub gains: Option<[f32; 3]>,
    pub hash: u64,
    /// The samples out of range, those missing, and where the first is.
    pub damage: Option<(u64, u64, u64)>,
}

/// The levels of a sample's body that raw-files measured on sample files
/// (`docs/formats/measured-levels.md`).
pub struct Measured {
    /// The black level of every place. `None` when the file records one.
    pub black_level: Option<f32>,
    pub white_level: f32,
}

/// What a refusal says the raw data is, one text a layout, so that a change
/// of wording is one line here.
pub mod refusals {
    pub const HIGH_EFFICIENCY: &str = "compressed as High Efficiency";
    /// High Efficiency by its first four bytes, and not by the rest of its header.
    /// Only a build with the Cargo feature `jpeg-xs` reads that far.
    pub const HIGH_EFFICIENCY_HEADER: &str =
        "compressed as High Efficiency with a header that raw-files does not know";
    pub const NIKON_PACKED_12_PADDED: &str = "12-bit samples packed ten to 16 bytes";
    pub const PACKED_12: &str = "12-bit samples in 1.5 bytes each";
    pub const NIKON_PACKED_12_ROWS: &str = "12-bit samples in rows padded to 16 bytes";
    pub const NIKON_PACKED_14: &str = "14-bit samples in rows padded to 16 bytes";
    pub const ARW_6: &str = "compressed as ARW 6.0";
    pub const FOUR_SAMPLES: &str = "four samples a pixel, merged from several shots";
    pub const ENCRYPTED: &str = "encrypted, as in SRF files";
    pub const DNG_OTHER_JPEG: &str =
        "a DNG's, in JPEG of another kind than the lossless one with Huffman codes";
    pub const CANON_SMALL_RAW: &str = "a CR2's small raw, in lossless JPEG";
    pub const DNG_VC5: &str = "VC-5, the compression of GoPro's GPR files";

    /// The whole text of the error that refuses raw data as `layout`. Without
    /// the Cargo feature `jpeg-xs`, that of High Efficiency names the feature.
    pub fn text(layout: &str) -> String {
        if layout == HIGH_EFFICIENCY && !cfg!(feature = "jpeg-xs") {
            return format!(
                "the raw data is {layout}, which this build does not decode: the Cargo \
                 feature `jpeg-xs` is off"
            );
        }
        format!("the raw data is {layout}, which this version does not decode")
    }
}

/// The 64-bit FNV-1a hash of `samples`, each as two bytes, the low one
/// first, in the order of the image.
///
/// It is the published algorithm, so that a script can work out the same
/// number from another reader's output. The standard library's own hasher
/// may change from one release to the next.
pub fn hash(samples: &[u16]) -> u64 {
    hash_bytes(samples.iter().flat_map(|sample| sample.to_le_bytes()))
}

/// The hash of balanced samples, as [`hash`]: each as the four bytes of its
/// bits. It is the same on every platform, since Rust's `f32` rounds each
/// `-`, `/` and `*` as IEEE 754 has it, and no balanced sample is a NaN.
pub fn hash_balanced(samples: &[f32]) -> u64 {
    hash_bytes(samples.iter().flat_map(|sample| sample.to_le_bytes()))
}

/// The 64-bit FNV-1a hash of `bytes`.
fn hash_bytes(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The mosaic the raw data of the sample `file` decodes to, or `None` when
/// the file has not been downloaded.
pub fn mosaic(file: &str) -> Option<Mosaic> {
    match CameraFile::open(path(file)?).unwrap().read_raw_image() {
        Ok(Some(RawImage::Mosaic(mosaic))) => Some(mosaic),
        other => panic!("{file}: {other:?}"),
    }
}

/// Checks that the raw data of `expected`'s file decodes to exactly the
/// image expected of it, or is refused as the layout expected. The image is
/// of the metadata's raw size, and its crop of the image size. The file lists
/// one raw frame, which reads as the same image or the same error. Does nothing
/// when the file has not been downloaded.
pub fn check_raw(expected: &SampleRaw) {
    check_raw_frames(expected, None);
}

/// [`check_raw`] of a file that lists two raw frames when `second` is given. The second
/// must decode to exactly that image, of the frame's own size.
pub fn check_raw_frames(expected: &SampleRaw, second: Option<&Raw>) {
    let Some(path) = path(expected.file) else {
        return;
    };
    let label = expected.file;
    let file = CameraFile::open(&path).unwrap();
    let raw = file.read_raw_image();
    let (frame, later) = file.raw_frames().split_first().expect(label);
    assert_eq!(later.len(), usize::from(second.is_some()), "{label}");
    for (frame, expected) in later.iter().zip(second) {
        let image = file.read_raw_frame(frame).unwrap();
        check_image(&image, expected, frame.size(), &file, label);
    }
    assert_eq!(Some(frame.size()), file.metadata().raw_size(), "{label}");
    match (file.read_raw_frame(frame), &raw) {
        (Ok(frame), Ok(Some(image))) => assert!(frame == *image, "{label}: the raw frame"),
        (Err(frame), Err(error)) => assert_eq!(
            (frame.kind(), frame.to_string()),
            (error.kind(), error.to_string()),
            "{label}"
        ),
        _ => panic!("{label}: the raw frame does not read as the raw image does"),
    }
    let refusal = match &expected.raw {
        Raw::Unsupported(layout) => Some(*layout),
        Raw::HighEfficiency(_) if !cfg!(feature = "jpeg-xs") => Some(refusals::HIGH_EFFICIENCY),
        _ => None,
    };
    let image = match (raw, refusal) {
        (Err(error), Some(layout)) => {
            assert_eq!(error.kind(), ErrorKind::Unsupported, "{label}: {error}");
            assert_eq!(error.to_string(), refusals::text(layout), "{label}");
            return;
        }
        (Ok(Some(image)), None) => image,
        (other, _) => panic!("{label}: {other:?}"),
    };
    check_image(&image, &expected.raw, frame.size(), &file, label);
}

/// Checks that `image`, the raw frame of `frame_size` that the sample `file` holds, is
/// exactly `expected`, and that its crop has the metadata's image size. `label` names the
/// sample.
fn check_image(
    image: &RawImage,
    expected: &Raw,
    frame_size: Size,
    file: &CameraFile<impl Read + Seek>,
    label: &str,
) {
    let size = image.size();
    let crop = image.default_crop();
    let given_crop = crop.map(sides);
    let given_damage = image.damage().map(|damage| {
        (
            damage.out_of_range_samples(),
            damage.missing_samples(),
            damage.offset().unwrap(),
        )
    });
    let (hash, expected_size, expected_hash, expected_crop, damage) = match (image, expected) {
        (RawImage::Mosaic(mosaic), Raw::Mosaic(expected) | Raw::HighEfficiency(expected)) => {
            assert_eq!(mosaic.bit_depth(), expected.bit_depth, "{label}: the depth");
            let pattern = mosaic.pattern().to_string();
            assert_eq!(pattern, expected.pattern, "{label}: the pattern");
            check_levels(mosaic, expected, file.format(), label);
            (
                hash(mosaic.samples().as_u16().unwrap()),
                expected.size,
                expected.hash,
                expected.default_crop,
                expected.damage,
            )
        }
        (RawImage::YCbCr(image), Raw::YCbCr(expected)) => {
            assert_eq!(image.bit_depth(), expected.bit_depth, "{label}: the depth");
            let subsampling = image.subsampling().name();
            assert_eq!(subsampling, expected.subsampling, "{label}: the chroma");
            let zero = image.chroma_zero();
            assert_eq!(zero, expected.chroma_zero, "{label}: the chroma's zero");
            let planes = [image.luma(), image.chroma_blue(), image.chroma_red()];
            let samples = planes.map(|plane| plane.samples().as_u16().unwrap());
            (
                hash(&samples.concat()),
                expected.size,
                expected.hash,
                expected.default_crop,
                None,
            )
        }
        (RawImage::LinearRaw(image), Raw::Linear(expected)) => {
            assert_eq!(image.bit_depth(), expected.bit_depth, "{label}: the depth");
            let colors = [CfaColor::Red, CfaColor::Green, CfaColor::Blue];
            assert_eq!(image.colors(), colors, "{label}: the colors");
            let each = |levels: &[BlackLevels]| -> Vec<f32> {
                let levels = levels.iter();
                levels.map(|level| one_level(level, label)).collect()
            };
            check_linear_levels(
                expected,
                [image.black_levels(), image.recorded_black_levels()]
                    .map(|levels| levels.map(each)),
                [image.white_levels(), image.recorded_white_levels()]
                    .map(|levels| levels.map(<[f32]>::to_vec)),
                3,
                label,
            );
            let gains = image.white_balance_gains();
            let gains = gains.map(|gains| colors.map(|color| gains.gain(color).unwrap()));
            assert_eq!(gains, expected.gains, "{label}: the gains");
            let area = image.active_area().map(sides);
            assert_eq!(area, expected.active_area, "{label}: the active area");
            (
                hash(image.samples().as_u16().unwrap()),
                expected.size,
                expected.hash,
                expected.default_crop,
                expected.damage,
            )
        }
        (RawImage::Monochrome(image), Raw::Monochrome(expected)) => {
            assert_eq!(image.bit_depth(), expected.bit_depth, "{label}: the depth");
            check_linear_levels(
                expected,
                [image.black_levels(), image.recorded_black_levels()]
                    .map(|levels| levels.map(|levels| vec![one_level(levels, label)])),
                [image.white_level(), image.recorded_white_level()]
                    .map(|level| level.map(|level| vec![level])),
                1,
                label,
            );
            assert_eq!(expected.gains, None, "{label}: no color has a gain");
            let area = image.active_area().map(sides);
            assert_eq!(area, expected.active_area, "{label}: the active area");
            (
                hash(image.samples().as_u16().unwrap()),
                expected.size,
                expected.hash,
                expected.default_crop,
                expected.damage,
            )
        }
        _ => panic!("{label}: an image of another kind, or one not expected: {image:?}"),
    };
    let given_size = (size.width, size.height);
    assert_eq!(given_size, expected_size, "{label}: the size");
    assert_eq!(given_crop, expected_crop, "{label}: the crop");
    assert_eq!(given_damage, damage, "{label}: the damage");
    assert_eq!(
        hash, expected_hash,
        "{label}: the samples, whose hash is {hash:#018x}"
    );
    assert_eq!(size, frame_size, "{label}: the raw frame's size");
    if let Some(crop) = crop {
        assert_eq!(
            Some(crop.size),
            file.metadata().image_size(),
            "{label}: the image size"
        );
    }
}

/// The left, top, width and height of `rectangle`.
pub fn sides(rectangle: Rectangle) -> [u32; 4] {
    let (corner, size) = (rectangle.top_left, rectangle.size);
    [corner.x, corner.y, size.width, size.height]
}

/// Checks the crop of the aspect ratio of each file of `metadata`, in a build with the
/// samples: the one of `crops`, by the file, as [`sides`] gives it. A file that `crops`
/// does not name gives none.
pub fn check_aspect_crops(metadata: &[SampleMetadata], crops: &[(&str, [u32; 4])]) {
    for (file, _) in crops {
        assert!(metadata.iter().any(|row| row.file == *file), "{file}");
    }
    check_every(
        metadata,
        |expected| expected.file,
        |expected| {
            let Some(path) = path(expected.file) else {
                return;
            };
            let opened = CameraFile::open(path).unwrap();
            let crop = opened.metadata().aspect_crop().map(sides);
            let row = crops.iter().find(|(file, _)| *file == expected.file);
            assert_eq!(crop, row.map(|&(_, sides)| sides), "{}", expected.file);
        },
    );
}

/// The level that every place of `levels` has.
fn one_level(levels: &BlackLevels, label: &str) -> f32 {
    let level = levels.level_at(0, 0);
    let same = levels.levels().iter().all(|&other| other == level);
    let deltas = levels.column_deltas().len() + levels.row_deltas().len();
    assert!(same && deltas == 0, "{label}: {levels:?}");
    level
}

/// Checks the levels of the linear raw of the file `label`, of `count` samples a
/// pixel: those to develop with, then those the file records.
fn check_linear_levels(
    expected: &SampleLinear,
    black: [Option<Vec<f32>>; 2],
    white: [Option<Vec<f32>>; 2],
    count: usize,
    label: &str,
) {
    let each = |(level, recorded): (f32, Option<f32>)| {
        [Some(level), recorded].map(|level| level.map(|level| vec![level; count]))
    };
    assert_eq!(black, each(expected.black_level), "{label}: black");
    assert_eq!(white, each(expected.white_level), "{label}: white");
}

/// Checks the levels and the gains of `mosaic`, the image of the file
/// `label`, which is of `format`.
fn check_levels(mosaic: &Mosaic, expected: &SampleMosaic, format: Format, label: &str) {
    let (levels, recorded) = expected.black_levels.unzip();
    // A DNG that records no black level has its specification's, which is zero.
    let levels = levels.or((format == Format::Dng).then_some([0.0; 4]));
    let (measured_black, measured_white) = match &expected.measured {
        Some(measured) => (measured.black_level, Some(measured.white_level)),
        None => (None, None),
    };
    // A measured level is never beside a recorded one.
    assert!(levels.is_none() || measured_black.is_none(), "{label}");
    assert!(expected.white_level.is_none() || measured_white.is_none());
    if let Some(level) = measured_black {
        let black = mosaic.black_levels().expect(label);
        for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let found = black.level_at(x, y);
            assert_eq!(found, level, "{label}: the measured black level");
        }
    }
    let read = mosaic.black_levels().filter(|_| measured_black.is_none());
    for (what, found, expected) in [
        ("black levels", read, levels),
        ("recorded ones", mosaic.recorded_black_levels(), recorded),
    ] {
        // A file records four levels, or one for the whole grid.
        let found = found.as_ref().map(|found| match found.levels() {
            &[level] => [level; 4],
            levels => <[f32; 4]>::try_from(levels).expect(label),
        });
        assert_eq!(found, expected, "{label}: the {what}");
    }
    let gains = mosaic.white_balance_gains().map(|gains| {
        [CfaColor::Red, CfaColor::Green, CfaColor::Blue].map(|color| gains.gain(color).unwrap())
    });
    assert_eq!(gains, expected.gains, "{label}: the gains");
    let white = (mosaic.white_level(), mosaic.recorded_white_level());
    let (level, recorded) = expected.white_level.unzip();
    let expected = (level.flatten().or(measured_white), recorded);
    assert_eq!(white, expected, "{label}: the white level");
}

/// The most files [`check_every`] checks at a time: each may hold a decoded
/// raw image, of up to 125 MiB in the files listed.
const MAX_THREADS: usize = 8;

/// Runs `check` on every item of a table of files, and fails once at the
/// end if any check failed, naming each failing item's file, as `file`
/// gives it, with its panic message, in the table's order.
///
/// A test that stopped at the first failing file would show only that
/// file, and the next would appear only once it was fixed. Checking every
/// file first lets one run show the whole effect of a change. The checks
/// keep their asserts: each runs under `catch_unwind`, which turns an
/// assert's panic back into a value.
///
/// The files are checked a few at a time, on threads of their own, since
/// decoding and hashing the raw data of one takes up to seconds without
/// optimization.
pub fn check_every<T: Sync>(
    items: &[T],
    file: impl Fn(&T) -> &str + Sync,
    check: impl Fn(&T) + Sync,
) {
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(BTreeMap::new());
    let threads = thread::available_parallelism().map_or(1, |n| n.get().min(MAX_THREADS));
    thread::scope(|scope| {
        for _ in 0..threads.min(items.len()) {
            scope.spawn(|| {
                while let Some((index, item)) = {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    items.get(index).map(|item| (index, item))
                } {
                    // The item and the check are only read, and nothing they
                    // hold is used again once a check has panicked, so no
                    // broken state can be seen after an unwind.
                    if let Err(payload) = panic::catch_unwind(AssertUnwindSafe(|| check(item))) {
                        let message = panic_message(payload.as_ref()).replace('\n', "\n    ");
                        let failure = format!("{}: {message}", file(item));
                        failures.lock().unwrap().insert(index, failure);
                    }
                }
            });
        }
    });
    let failures: Vec<String> = failures.into_inner().unwrap().into_values().collect();
    assert!(
        failures.is_empty(),
        "{} of {} files failed:\n{}",
        failures.len(),
        items.len(),
        failures.join("\n")
    );
}

/// The text a panic was raised with: `panic!` and `assert!` give a `&str`
/// or a `String`.
pub fn panic_message(payload: &(dyn Any + Send)) -> &str {
    if let Some(text) = payload.downcast_ref::<&str>() {
        text
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text
    } else {
        "a panic without a message"
    }
}

/// Checks that `sample` opens as `format` with exactly its expected
/// previews, smallest first, each with IFD0's orientation: each JPEG at its
/// offset and of its length, that reads whole as stored, its padding after
/// the end-of-image marker included; each preview of pixels at its offset,
/// of its size's length, that reads whole; and that the largest is the last
/// that is ready to show, or that there is none when no preview is. The file is
/// in `folder`; a sample not downloaded is skipped.
pub fn check(sample: &Sample, format: Format, folder: Folder) {
    let Some(path) = folder.path(sample.file) else {
        return;
    };
    let label = sample.file;
    let file =
        CameraFile::open(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(file.format(), format, "{label}");
    let expected_sizes: Vec<Size> = sample.previews.iter().map(Stored::size).collect();
    assert_eq!(sizes(file.previews()), expected_sizes, "{label}");

    let previews = file.previews();
    for (preview, stored) in previews.iter().zip(sample.previews) {
        let size = preview.size();
        assert_eq!(
            preview.orientation(),
            sample.orientation,
            "{label} {size:?}: orientation"
        );
        let (format, offset, len) = stored.place();
        assert_eq!(preview.format(), format, "{label} {size:?}: format");
        assert_eq!(
            preview.byte_range().start,
            offset,
            "{label} {size:?}: offset"
        );
        assert_eq!(preview.byte_len(), len, "{label} {size:?}: length");

        // The declared length is returned as stored, so a preview padded
        // after its end-of-image marker comes back with the padding.
        let bytes = file.read_preview(preview).unwrap();
        assert_eq!(
            u64::try_from(bytes.len()).unwrap(),
            preview.byte_len(),
            "{label} {size:?}"
        );
        if let Jpeg { len, after_eoi, .. } = *stored {
            assert_eq!(bytes[..3], [0xFF, 0xD8, 0xFF], "{label} {size:?}");
            let eoi = usize::try_from(len - after_eoi - 2).unwrap();
            assert_eq!(
                bytes[eoi..eoi + 2],
                [0xFF, 0xD9],
                "{label} {size:?}: the end-of-image marker, followed by {after_eoi} bytes"
            );
        }
    }

    let place = |preview: &Preview| (preview.size(), preview.byte_range());
    assert_eq!(
        file.largest_preview().as_ref().map(place),
        previews
            .iter()
            .rfind(|preview| preview.format().is_ready_to_show())
            .map(place),
        "{label}"
    );
}

/// What a sample file of `tests/samples.tsv`, or a committed fixture, must
/// give as its metadata:
/// every value of [`Metadata`](raw_files::Metadata), `None` where the file
/// must give none. The camera's maker is the [`Make`] the reader recognizes
/// from the recorded Make, and its model the name raw-files' table gives
/// for the maker and the recorded Model, `None` for every body the table
/// does not hold, as [`Camera::model`](raw_files::Camera::model) gives
/// them. Fractions are the numerator and denominator as stored,
/// so `(10, 3200)` is not `(1, 320)`. The software is its text, as the
/// reader cleans it, and the focal length in 35 mm terms its whole
/// millimeters. The capture time and the digitized time are each its
/// ISO 8601 form, as [`DateTime`](raw_files::DateTime) displays it. The focus point is the
/// one the reader gives ([`SampleFocus`]), and so are the camera settings
/// ([`SampleSettings`]). The lens is `None` where the file describes none,
/// which the reader gives as a lens with every value `None`. The layout of
/// the body's autofocus points is the Model text of the layout the reader
/// must give
/// ([`FocusLayout::recorded_model`](raw_files::FocusLayout::recorded_model)),
/// `None` when it must give none, as for every body that raw-files has no
/// table of. The layout placed on the picture is its frame and how many
/// points it holds ([`SamplePlacedLayout`]), `None` when the reader must
/// give none. The XMP packet the file embeds is its property count, its
/// namespaces, its rating and which IPTC Core values it gives
/// ([`SampleXmp`]), `None` when the reader must give none. The IPTC
/// block is its dataset count ([`Iim::len`](raw_files::Iim::len)), `None`
/// when the reader must give none, as for every sample file listed. The
/// shutter count and the mechanical shutter's count are whether the
/// reader must give each
/// ([`CameraState`](raw_files::CameraState)), not the count: the rows
/// record by presence what the files record. The rest of the camera's
/// state is each value the reader must give: the two temperatures in
/// degrees Celsius, the battery level, the camera's angles
/// ([`SampleAngles`]), the picture's place in its burst or bracket and
/// the shots since power-up.
///
/// The files are public, but the repository holds no camera's or lens's
/// serial number, so a serial number is recorded by its shape alone and a
/// lens's by whether there is one. Nor does it hold the name or the words
/// of whoever took a public file: the texts of who made a picture and the
/// camera's owner are recorded by which of them the file gives
/// ([`Text`]), never by what they say, and the location by whether the
/// file gives one and which of its optional parts ([`LocationPart`]),
/// never by where it lies.
pub struct SampleMetadata {
    pub file: &'static str,
    pub make: Option<Make>,
    pub model: Option<&'static str>,
    pub recorded_make: Option<&'static str>,
    pub recorded_model: Option<&'static str>,
    pub software: Option<&'static str>,
    pub serial_number: Option<SerialShape>,
    pub texts: &'static [Text],
    pub location: Option<&'static [LocationPart]>,
    pub xmp: Option<SampleXmp>,
    pub iim: Option<usize>,
    pub capture_time: Option<&'static str>,
    pub digitized_time: Option<&'static str>,
    pub orientation: Orientation,
    pub iso: Option<u32>,
    pub exposure_time: Option<(u32, u32)>,
    pub f_number: Option<(u32, u32)>,
    pub focal_length: Option<(u32, u32)>,
    pub focal_length_in_35mm_film: Option<u32>,
    pub exposure_bias: Option<(i32, i32)>,
    pub lens: Option<SampleLens>,
    pub raw_size: Option<(u32, u32)>,
    pub image_size: Option<(u32, u32)>,
    pub focus: Option<SampleFocus>,
    pub focus_layout: Option<&'static str>,
    pub placed_focus_layout: Option<SamplePlacedLayout>,
    pub shutter_count: bool,
    pub mechanical_shutter_count: bool,
    pub ambient_temperature: Option<i32>,
    pub camera_temperature: Option<i32>,
    pub battery_level: Option<u32>,
    pub angles: Option<SampleAngles>,
    pub sequence_number: Option<u32>,
    pub shots_since_power_up: Option<u32>,
    pub menu_settings: Option<SampleMenuSettings>,
    pub settings: SampleSettings,
}

/// The settings of the camera's menus that a sample file gives
/// ([`Metadata::menu_settings`]): how many, the place of the file every
/// one of them comes from, and three of them, each its item, the value the
/// file records and the value's name.
pub struct SampleMenuSettings {
    pub count: usize,
    pub origin: MenuSettingOrigin,
    pub settings: [(MenuItem, i64, Option<&'static str>); 3],
}

/// The camera's roll, pitch and yaw that a sample file gives
/// ([`CameraState::roll`](raw_files::CameraState::roll)), each as the
/// 32-bit number the file stores. The reader gives it over `denominator`, in
/// degrees: 65,536 for a Nikon file and 10 for a Canon one. A file that gives a pitch or a yaw gives a roll, so the roll
/// is not optional here.
pub struct SampleAngles {
    pub denominator: u32,
    pub roll: u32,
    pub pitch: Option<u32>,
    pub yaw: Option<u32>,
}

/// Whether the diffraction compensation that `metadata` gives agrees
/// with its list of menu settings, which it is read from: off where the
/// list's item holds 0, on where it holds 1, both read from a menu
/// block, and `None` where the list holds another code, no such item, or
/// the item from another place, which counts its codes apart.
pub fn diffraction_agrees(metadata: &Metadata) -> bool {
    let item = metadata
        .menu_settings()
        .setting(MenuItem::DiffractionCompensation)
        .filter(|setting| setting.origin() == MenuSettingOrigin::MenuBlock)
        .map(|setting| setting.value());
    let from_list = match item {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    };
    metadata.camera_settings().diffraction_compensation() == from_list
}

/// Whether `roll`, the camera's roll in degrees as a file records it,
/// says the turn that `orientation` says: whether it lies within 45
/// degrees of a full turn less the orientation's turn clockwise. So a
/// picture to turn 270 degrees clockwise holds a roll near 90.
///
/// `None` for an orientation that is not a quarter turn, or is
/// mirrored, which says nothing of the roll. A camera whose rotation
/// setting is off records an upright orientation whatever its roll, and
/// Nikon's bodies record one for a picture taken upside down, so no
/// measured file shows the roll of a half turn.
pub fn roll_agrees(orientation: Orientation, roll: Rational) -> Option<bool> {
    let turn = orientation.rotation_degrees();
    if !matches!(turn, 90 | 270) || orientation.is_mirrored() {
        return None;
    }
    let away = (roll.to_f64() - f64::from(360 - turn)).rem_euclid(360.0);
    Some(away.min(360.0 - away) <= 45.0)
}

/// The XMP packet a sample file embeds, as the reader must give it
/// ([`Metadata::xmp`](raw_files::Metadata::xmp)): how many properties it
/// holds, the namespace URIs they are in, each once, in the order of the
/// URIs, its rating ([`Xmp::rating`](raw_files::Xmp::rating)), and the
/// names of the IPTC Core values it gives
/// ([`Xmp::iptc_core`](raw_files::Xmp::iptc_core)), in the order of
/// [`IPTC_CORE_NAMES`]. No text is kept: a row records the packet's
/// shape, as the XMP notes count it, and the rating, which names no one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SampleXmp {
    pub properties: usize,
    pub namespaces: &'static [&'static str],
    pub rating: Option<Rating>,
    pub iptc_core: &'static [&'static str],
}

/// The shape of a packet, as [`SampleXmp::given`] and
/// [`SampleXmp::expected`] give it: the property count, the namespaces,
/// the rating and the names of the IPTC Core values given.
pub type XmpShape = (usize, Vec<String>, Option<Rating>, Vec<&'static str>);

impl SampleXmp {
    /// The shape of `xmp`.
    pub fn given(xmp: &raw_files::Xmp) -> XmpShape {
        let namespaces: BTreeSet<&str> =
            xmp.iter().map(raw_files::XmpProperty::namespace).collect();
        let namespaces = namespaces.into_iter().map(str::to_owned).collect();
        (
            xmp.len(),
            namespaces,
            xmp.rating(),
            iptc_core_given(xmp.iptc_core()),
        )
    }

    /// The shape a row records, as [`given`](Self::given) gives one.
    pub fn expected(self) -> XmpShape {
        let namespaces = self.namespaces.iter().copied().map(str::to_owned).collect();
        (
            self.properties,
            namespaces,
            self.rating,
            self.iptc_core.to_vec(),
        )
    }
}

/// A packet of `properties` properties in `namespaces`, with `rating`
/// and the IPTC Core values named in `iptc_core`, for a row.
pub const fn packet(
    properties: usize,
    namespaces: &'static [&'static str],
    rating: Option<Rating>,
    iptc_core: &'static [&'static str],
) -> Option<SampleXmp> {
    Some(SampleXmp {
        properties,
        namespaces,
        rating,
        iptc_core,
    })
}

/// The rating of 0 that cameras write: not rated.
pub const UNRATED: Option<Rating> = Some(Rating::Unrated);

/// The names of IPTC Core's 25 values, as [`IptcCore`]'s getters name
/// them, in their order.
pub const IPTC_CORE_NAMES: [&str; 25] = [
    "title",
    "description",
    "keywords",
    "creators",
    "copyright_notice",
    "creator_contact_info",
    "creator_job_title",
    "credit_line",
    "date_created",
    "description_writer",
    "headline",
    "instructions",
    "intellectual_genre",
    "job_id",
    "rights_usage_terms",
    "scene_codes",
    "source",
    "subject_codes",
    "sublocation",
    "city",
    "province_or_state",
    "country",
    "country_code",
    "alt_text",
    "extended_description",
];

/// Whether each of IPTC Core's values is given, in the order of
/// [`IPTC_CORE_NAMES`]: a text, a list that is not empty, a contact info
/// or a date. No value is read beyond whether it is there.
pub fn iptc_core_presence(iptc: &IptcCore) -> [bool; 25] {
    [
        iptc.title().is_some(),
        iptc.description().is_some(),
        !iptc.keywords().is_empty(),
        !iptc.creators().is_empty(),
        iptc.copyright_notice().is_some(),
        iptc.creator_contact_info().is_some(),
        iptc.creator_job_title().is_some(),
        iptc.credit_line().is_some(),
        iptc.date_created().is_some(),
        iptc.description_writer().is_some(),
        iptc.headline().is_some(),
        iptc.instructions().is_some(),
        iptc.intellectual_genre().is_some(),
        iptc.job_id().is_some(),
        iptc.rights_usage_terms().is_some(),
        !iptc.scene_codes().is_empty(),
        iptc.source().is_some(),
        !iptc.subject_codes().is_empty(),
        iptc.sublocation().is_some(),
        iptc.city().is_some(),
        iptc.province_or_state().is_some(),
        iptc.country().is_some(),
        iptc.country_code().is_some(),
        iptc.alt_text().is_some(),
        iptc.extended_description().is_some(),
    ]
}

/// The names of the IPTC Core values `iptc` gives, in the order of
/// [`IPTC_CORE_NAMES`].
pub fn iptc_core_given(iptc: &IptcCore) -> Vec<&'static str> {
    IPTC_CORE_NAMES
        .into_iter()
        .zip(iptc_core_presence(iptc))
        .filter_map(|(name, given)| given.then_some(name))
        .collect()
}

/// The namespace of the XMP basic properties, such as `xmp:Rating`
/// (XMP Part 1, §8.4).
pub const XMP: &str = raw_files::namespaces::XMP;

/// The namespace of Adobe Camera Raw's defaults, `crd:`, which Nikon's
/// newer bodies write.
pub const CRD: &str = "http://ns.adobe.com/camera-raw-defaults/1.0/";

/// The namespace of XMP's media management properties, `xmpMM:`, which
/// Sony's newer bodies write (XMP Part 2, §8.6).
pub const XMP_MM: &str = "http://ns.adobe.com/xap/1.0/mm/";

/// The layout of the body's autofocus points placed on a sample file's
/// picture, as the reader must give it
/// ([`PlacedFocusLayout`](raw_files::PlacedFocusLayout)): the frame of the
/// picture, its width and height in pixels, and how many points of the
/// body's table it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SamplePlacedLayout {
    pub frame: (u32, u32),
    pub points: usize,
}

/// How the camera of a sample file was set, as the reader must give it
/// ([`CameraSettings`](raw_files::CameraSettings)): every value, `None`
/// where the file must give none, each a variant of the library's own
/// enums, so that a row reads as what a caller gets. The white balance is
/// its five parts: its mode, its color temperature in kelvin, its
/// fine-tuning ([`SampleFineTune`]), its preset slot and its kind of
/// fluorescent lamp. Then the exposure program, the metering mode, the
/// flash ([`SampleFlash`]), the shutter used, whether Sony's electronic
/// front curtain setting was on, the image area, whether Sony's APS-C
/// capture setting was on, the raw image size, the color space; the AF-area
/// mode, `None` when the file names none in a code raw-files knows, whether
/// or not it gives focus points; the focus mode; AF fine-tune, whether it
/// was on and then its value, `None` when off; the stabilization, whether
/// it was on and then its mode, `None` when the file records none; whether
/// auto ISO was on; the exposure fine-tuning, its numerator and denominator
/// as stored; the release mode; the bracketing; whether daylight saving
/// time was on; whether Canon's multiple exposure and its Dual Pixel RAW were on;
/// the raw bit depth and compression; the JPEG quality and
/// compression; Exif's six values of how the camera processed the picture:
/// the directions of contrast, saturation and sharpness, the scene capture
/// type, whether the process was custom, and the gain control; the maker's
/// picture style ([`SamplePictureStyle`]); the dynamic range optimization;
/// Canon's Highlight tone priority; the high dynamic range setting
/// ([`SampleHighDynamicRange`]); whether Canon's HDR shooting was on; the high
/// ISO, long exposure and multi-frame noise reductions; the vignetting,
/// distortion and chromatic aberration corrections; Canon's Digital Lens
/// Optimizer; and the scene
/// ([`SampleScene`]).
///
/// Every row writes every field, `None` included, one to a line, so that
/// a value read later changes one line of a row.
pub struct SampleSettings {
    pub white_balance_mode: Option<WhiteBalanceMode>,
    pub color_temperature: Option<u32>,
    pub fine_tune: Option<SampleFineTune>,
    pub preset_slot: Option<u32>,
    pub fluorescent_lamp: Option<FluorescentLamp>,
    pub exposure_program: Option<ExposureProgram>,
    pub metering_mode: Option<MeteringMode>,
    pub flash: Option<SampleFlash>,
    pub shutter: Option<Shutter>,
    pub anti_flicker_shooting: Option<bool>,
    pub electronic_front_curtain_setting: Option<bool>,
    pub image_area: Option<ImageArea>,
    pub aps_c_capture_setting: Option<ApsCCapture>,
    pub raw_image_size: Option<RawImageSize>,
    pub color_space: Option<ColorSpace>,
    pub focus_area_mode: Option<FocusAreaMode>,
    pub focus_mode: Option<FocusMode>,
    pub af_fine_tune: Option<(bool, Option<i32>, Option<i32>)>,
    pub stabilization: Option<(bool, Option<StabilizationMode>)>,
    pub auto_iso: Option<bool>,
    pub exposure_fine_tune: Option<(i32, i32)>,
    pub release_mode: Option<ReleaseMode>,
    pub bracketing: Option<Bracketing>,
    pub multiple_exposure: Option<bool>,
    pub daylight_saving_time: Option<bool>,
    pub raw_bit_depth: Option<u32>,
    pub raw_compression: Option<RawCompression>,
    pub dual_pixel_raw: Option<bool>,
    pub jpeg_quality: Option<JpegQuality>,
    pub jpeg_compression: Option<JpegCompression>,
    pub contrast: Option<Contrast>,
    pub saturation: Option<Saturation>,
    pub sharpness: Option<Sharpness>,
    pub scene_capture_type: Option<SceneCaptureType>,
    pub custom_rendered: Option<bool>,
    pub gain_control: Option<GainControl>,
    pub picture_style: Option<SamplePictureStyle>,
    pub clarity: Option<i32>,
    pub dynamic_range_optimization: Option<DynamicRangeOptimization>,
    pub highlight_tone_priority: Option<HighlightTonePriority>,
    pub high_dynamic_range: Option<SampleHighDynamicRange>,
    pub hdr_pq: Option<bool>,
    pub high_iso_noise_reduction: Option<HighIsoNoiseReduction>,
    pub long_exposure_noise_reduction: Option<LongExposureNoiseReduction>,
    pub multi_frame_noise_reduction: Option<bool>,
    pub vignetting_correction: Option<VignettingCorrection>,
    pub distortion_correction: Option<DistortionCorrection>,
    pub chromatic_aberration_correction: Option<ChromaticAberrationCorrection>,
    pub digital_lens_optimizer: Option<DigitalLensOptimizer>,
    pub diffraction_compensation: Option<bool>,
    pub scene: Option<SampleScene>,
}

/// The high dynamic range setting of a sample file, as the reader must
/// give it ([`HighDynamicRange`]): which maker's setting it is, whether it
/// was on, and each part its getters give. A row cannot build the
/// library's own values, whose constructors are not `const`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleHighDynamicRange {
    Hdr {
        on: bool,
        strength: Option<HdrStrength>,
        exposure_differential: Option<HdrExposureDifferential>,
        smoothing: Option<HdrSmoothing>,
    },
    AutoHdr {
        on: bool,
        exposure_difference: Option<AutoHdrExposureDifference>,
    },
    CanonHdrMode {
        on: bool,
    },
}

/// Nikon's HDR off, with no parts, as every sample file and fixture that
/// records it holds it, for a row.
pub const HDR_OFF: Option<SampleHighDynamicRange> = Some(SampleHighDynamicRange::Hdr {
    on: false,
    strength: None,
    exposure_differential: None,
    smoothing: None,
});

/// Sony's Auto HDR off, with no exposure difference, as every sample file
/// that records it holds it, for a row.
pub const AUTO_HDR_OFF: Option<SampleHighDynamicRange> = Some(SampleHighDynamicRange::AutoHdr {
    on: false,
    exposure_difference: None,
});

/// Canon's HDR Mode off, as every sample file that records it holds it, for a
/// row.
pub const HDR_MODE_OFF: Option<SampleHighDynamicRange> =
    Some(SampleHighDynamicRange::CanonHdrMode { on: false });

/// Canon's Auto Lighting Optimizer step `step` as the dynamic range
/// optimization, for a row.
pub const fn auto_lighting_optimizer(
    step: AutoLightingOptimizer,
) -> Option<DynamicRangeOptimization> {
    Some(DynamicRangeOptimization::Canon(step))
}

/// Nikon's Active D-Lighting step `step` as the dynamic range
/// optimization, for a row.
pub const fn active_d_lighting(step: ActiveDLighting) -> Option<DynamicRangeOptimization> {
    Some(DynamicRangeOptimization::Nikon(step))
}

/// Sony's D-Range Optimizer step `step` as the dynamic range
/// optimization, for a row.
pub const fn d_range_optimizer(step: DRangeOptimizer) -> Option<DynamicRangeOptimization> {
    Some(DynamicRangeOptimization::Sony(step))
}

/// Nikon's vignette control step `step` as the vignetting correction, for
/// a row.
pub const fn vignette_control(step: VignetteControl) -> Option<VignettingCorrection> {
    Some(VignettingCorrection::Nikon(step))
}

/// Sony's shading compensation `compensation` as the vignetting
/// correction, for a row.
pub const fn shading_compensation(compensation: LensCompensation) -> Option<VignettingCorrection> {
    Some(VignettingCorrection::Sony(compensation))
}

/// Nikon's auto distortion control `control` as the distortion
/// correction, for a row.
pub const fn auto_distortion_control(
    control: AutoDistortionControl,
) -> Option<DistortionCorrection> {
    Some(DistortionCorrection::Nikon(control))
}

/// Sony's distortion compensation `compensation` as the distortion
/// correction, for a row.
pub const fn distortion_compensation(
    compensation: LensCompensation,
) -> Option<DistortionCorrection> {
    Some(DistortionCorrection::Sony(compensation))
}

/// Sony's chromatic aberration compensation `compensation` as the chromatic
/// aberration correction, for a row.
pub const fn chromatic_aberration_compensation(
    compensation: LensCompensation,
) -> Option<ChromaticAberrationCorrection> {
    Some(ChromaticAberrationCorrection::Sony(compensation))
}

/// Canon's peripheral illumination correction `correction` as the vignetting
/// correction, for a row.
pub const fn peripheral_illumination(
    correction: LensAberrationCorrection,
) -> Option<VignettingCorrection> {
    Some(VignettingCorrection::Canon(correction))
}

/// Canon's distortion correction `correction`, for a row.
pub const fn canon_distortion(
    correction: LensAberrationCorrection,
) -> Option<DistortionCorrection> {
    Some(DistortionCorrection::Canon(correction))
}

/// Canon's chromatic aberration correction `correction`, for a row.
pub const fn canon_chromatic_aberration(
    correction: LensAberrationCorrection,
) -> Option<ChromaticAberrationCorrection> {
    Some(ChromaticAberrationCorrection::Canon(correction))
}

/// The scene of a sample file, as the reader must give it ([`Scene`]):
/// Nikon's scene mode, its text, Sony's Scene Selection or Canon's special
/// scene mode. A row cannot
/// build the library's own value, whose Nikon variant holds a `String`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleScene {
    SceneMode(&'static str),
    SceneSelection(SceneSelection),
    SpecialSceneMode(SpecialSceneMode),
}

/// Nikon's scene mode `text` as the scene, for a row.
pub const fn scene_mode(text: &'static str) -> Option<SampleScene> {
    Some(SampleScene::SceneMode(text))
}

/// Sony's Scene Selection `selection` as the scene, for a row.
pub const fn scene_selection(selection: SceneSelection) -> Option<SampleScene> {
    Some(SampleScene::SceneSelection(selection))
}

/// Canon's special scene mode `mode` as the scene, for a row.
pub const fn special_scene_mode(mode: SpecialSceneMode) -> Option<SampleScene> {
    Some(SampleScene::SpecialSceneMode(mode))
}

/// The picture style of a sample file, as the reader must give it
/// ([`PictureStyle`]): which maker's setting it is, and of it the name and
/// three values. A Picture Control also carries the version of its record,
/// which the raw view gives, since the getters do not: its sharpening,
/// contrast and saturation, the three values its menu offers "auto" for.
/// A Creative Style and a Creative Look carry their contrast, saturation
/// and sharpness. A Canon Picture Style carries its kind, its base and all its
/// values, the sharpness as its strength, its fineness and its threshold. No
/// sample has a filter or a toning effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SamplePictureStyle {
    PictureControl {
        version: &'static str,
        name: Option<&'static str>,
        sharpening: Option<PictureControlValue>,
        contrast: Option<PictureControlValue>,
        saturation: Option<PictureControlValue>,
    },
    CreativeStyle {
        name: Option<&'static str>,
        contrast: Option<i32>,
        saturation: Option<i32>,
        sharpness: Option<i32>,
    },
    CreativeLook {
        name: Option<&'static str>,
        contrast: Option<i32>,
        saturation: Option<i32>,
        sharpness: Option<i32>,
    },
    CanonPictureStyle {
        kind: CanonPictureStyleKind,
        base: Option<CanonPictureStyleKind>,
        sharpness: [Option<i32>; 3],
        contrast: Option<i32>,
        saturation: Option<i32>,
        color_tone: Option<i32>,
    },
}

/// A Picture Control value of `numerator` over `denominator` steps, as
/// recorded, for a row.
pub const fn steps(numerator: i32, denominator: i32) -> Option<PictureControlValue> {
    Some(PictureControlValue::Steps(SignedRational {
        numerator,
        denominator,
    }))
}

/// A Picture Control value the camera chose, for a row.
pub const AUTO: Option<PictureControlValue> = Some(PictureControlValue::Auto);

/// The flash of a sample file, as the reader must give it
/// ([`Flash`](raw_files::Flash)): whether it fired; its mode, `None` when
/// the file records none; whether red-eye reduction was on; whether its
/// return light was detected, `None` when the file does not say; its
/// source, its control and its sync, each `None` when the file names none;
/// and its compensation, its numerator and denominator as stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SampleFlash {
    pub fired: bool,
    pub mode: Option<FlashMode>,
    pub red_eye_reduction: bool,
    pub return_light: Option<bool>,
    pub source: Option<FlashSource>,
    pub control: Option<FlashControl>,
    pub sync: Option<FlashSync>,
    pub compensation: Option<(i32, i32)>,
}

/// The white balance fine-tuning of a sample file, as the reader must give
/// it ([`WhiteBalanceFineTune`](raw_files::WhiteBalanceFineTune)): the shift
/// along the amber to blue axis, and the one along the green to magenta
/// axis, each fraction as the reader gives it, signed as its axis is named,
/// and not reduced, so `(-24, 4)` is not `(-6, 1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SampleFineTune {
    pub amber_blue: (i32, i32),
    pub green_magenta: (i32, i32),
}

/// Where the camera of a sample file focused, as the reader must give it
/// ([`Focus`](raw_files::Focus)): the frame the point is measured in, its
/// width and height in pixels; the center of the focus area in that frame,
/// x from its left and y from its top; the area's width and height, `None`
/// when the file records no area; and whether the camera confirmed focus,
/// `None` when the file does not say. The frame is the one the reader
/// gives, not always the one the file records: on a Nikon crop mode it is
/// the cropped picture, the size of the MakerNote's CropArea, and the
/// center and the area are placed in it.
///
/// Then what the reader gives of the autofocus points
/// ([`FocusPoints`](raw_files::FocusPoints)), whose primary the point above
/// is, by construction, so that the values above check it: where they
/// came from; how many there are, the length of the list; whether one is the
/// primary; and the primary's number, `None` when the file gives it none, as
/// for a recorded position.
///
/// A list may have no primary, where several areas of a Canon camera are in
/// focus. The file then gives no focus, and the values above are those of the
/// first point.
pub struct SampleFocus {
    pub frame: (u32, u32),
    pub center: (u32, u32),
    pub size: Option<(u32, u32)>,
    pub in_focus: Option<bool>,
    pub origin: FocusOrigin,
    pub points: usize,
    pub has_primary: bool,
    pub primary_number: Option<u16>,
}

/// The shape of a serial number, in place of its text: how many bytes
/// long it is, and whether every one of them is an ASCII digit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SerialShape {
    pub len: usize,
    pub digits: bool,
}

impl SerialShape {
    /// The shape of `serial_number`.
    pub fn of(serial_number: &str) -> Self {
        Self {
            len: serial_number.len(),
            digits: serial_number.bytes().all(|b| b.is_ascii_digit()),
        }
    }
}

/// A text of who made the picture, or the camera's owner, that a sample
/// file gives: the repository records which texts the reader gives for a
/// public file, never what they say. A row lists them in the order of
/// the variants, the order of the getters of
/// [`Authorship`](raw_files::Authorship), then
/// [`Camera::owner_name`](raw_files::Camera::owner_name).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Text {
    Artist,
    Copyright,
    Photographer,
    Editor,
    Title,
    Description,
    Comment,
    OwnerName,
}

impl Text {
    /// Which texts `metadata` gives, in the order of the variants.
    pub fn given(metadata: &raw_files::Metadata) -> Vec<Self> {
        let authorship = metadata.authorship();
        [
            (Self::Artist, authorship.artist()),
            (Self::Copyright, authorship.copyright()),
            (Self::Photographer, authorship.photographer()),
            (Self::Editor, authorship.editor()),
            (Self::Title, authorship.title()),
            (Self::Description, authorship.description()),
            (Self::Comment, authorship.comment()),
            (Self::OwnerName, metadata.camera().owner_name()),
        ]
        .into_iter()
        .filter_map(|(text, value)| value.map(|_| text))
        .collect()
    }
}

/// An optional part of the location a sample file gives: the repository
/// records whether a public file has a location and which of these parts
/// it gives, never a coordinate, an altitude, a time or a datum. A row
/// lists them in the order of the variants, the order of the getters of
/// [`Location`](raw_files::Location); an empty list is a position alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocationPart {
    Altitude,
    Time,
    ImageDirection,
    MapDatum,
}

impl LocationPart {
    /// Which parts `location` gives, in the order of the variants.
    pub fn given(location: &raw_files::Location) -> Vec<Self> {
        [
            (Self::Altitude, location.altitude().is_some()),
            (Self::Time, location.time().is_some()),
            (Self::ImageDirection, location.image_direction().is_some()),
            (Self::MapDatum, location.map_datum().is_some()),
        ]
        .into_iter()
        .filter_map(|(part, given)| given.then_some(part))
        .collect()
    }
}

/// Checks that the sample file `name` opens as `format`, records in IFD0's
/// ImageDescription the text `SONY DSC`, as older Sony bodies write it by
/// themselves whatever the picture, in 9 bytes or padded with spaces, and
/// gives no description for it. Does nothing when the file has not been
/// downloaded.
pub fn check_placeholder_description(name: &str, format: Format) {
    let Some(path) = path(name) else {
        return;
    };
    let file = CameraFile::open(&path).unwrap();
    assert_eq!(file.format(), format, "{name}");
    let entry = file
        .entries()
        .entry(Directory::Ifd(0), 0x010E)
        .expect("an ImageDescription");
    let recorded = file.read_value(&entry).unwrap();
    assert_eq!(recorded.to_text().as_deref(), Some("SONY DSC"), "{name}");
    assert_eq!(file.metadata().authorship().description(), None, "{name}");
}

/// What the lens of a sample file must be: its recorded make and model,
/// whether it has a serial number, its range, each fraction as stored, its
/// identifier, its firmware's version, the major number first, the maker
/// and name raw-files' table of lenses gives for the identifier, and its
/// text to show.
pub struct SampleLens {
    pub recorded_make: Option<&'static str>,
    pub recorded_model: Option<&'static str>,
    pub serial_number: bool,
    pub min_focal_length: Option<(u32, u32)>,
    pub max_focal_length: Option<(u32, u32)>,
    pub f_number_at_min_focal_length: Option<(u32, u32)>,
    pub f_number_at_max_focal_length: Option<(u32, u32)>,
    pub identifier: Option<LensIdentifier>,
    pub firmware: Option<(u8, u8)>,
    pub make: Option<Make>,
    pub model: Option<&'static str>,
    pub display_name: Option<&'static str>,
}

/// The numerator and denominator of `fraction`, as stored.
fn stored(fraction: Rational) -> (u32, u32) {
    (fraction.numerator, fraction.denominator)
}

/// The numerator and denominator of the signed `fraction`, as stored.
fn stored_signed(fraction: SignedRational) -> (i32, i32) {
    (fraction.numerator, fraction.denominator)
}

/// Checks the rules of `camera`'s text to show: it is there exactly when
/// a Model is recorded; it is the maker's name and the body's, joined by
/// a space, where raw-files has both; and it is the recorded Model
/// wherever raw-files has no name for the body.
pub fn check_display_name(camera: &Camera, label: &str) {
    let shown = camera.display_name();
    assert_eq!(
        shown.is_some(),
        camera.recorded_model().is_some(),
        "{label}: a text to show without a recorded model, or the reverse"
    );
    match (camera.make(), camera.model()) {
        (Some(make), Some(model)) => assert_eq!(
            shown,
            Some(format!("{make} {model}")),
            "{label}: the text to show of a body with a name"
        ),
        _ => assert_eq!(
            shown.as_deref(),
            camera.recorded_model(),
            "{label}: the text to show of a body with no name"
        ),
    }
}

/// Checks that `metadata`, the file `label`'s, gives the layout of its
/// body's points placed in a window of `window` pixels of the table's
/// frame, which starts at `origin`, and returns how many points it holds.
///
/// Each point of the layout in the table's frame
/// ([`Metadata::focus_layout`]) is moved back by `origin`, with its number
/// and box, and kept exactly when its center and its box lie inside the
/// window, edges included. That rule is written out here, as the corpus
/// test writes it, rather than asked of the library. Where the file gives
/// points placed from the table, their frame is the window, and each lies
/// at the placed layout's point of its number, with its box.
///
/// [`Metadata::focus_layout`]: raw_files::Metadata::focus_layout
pub fn check_placed_layout(label: &str, metadata: &Metadata, window: Size, origin: Point) -> usize {
    let layout = metadata
        .focus_layout()
        .unwrap_or_else(|| panic!("{label}: no layout"));
    let placed = metadata
        .placed_focus_layout()
        .unwrap_or_else(|| panic!("{label}: no placed layout"));
    assert_eq!(placed.frame(), window, "{label}: placed layout's frame");
    let fits = |center: u32, side: u32, frame: u32| {
        let half = side.div_ceil(2);
        half <= center && u64::from(center) + u64::from(half) <= u64::from(frame)
    };
    let expected: Vec<FocusLayoutPoint> = layout
        .points()
        .iter()
        .filter_map(|point| {
            let (center, size) = (point.center(), point.size());
            let center = Point {
                x: center.x.checked_sub(origin.x)?,
                y: center.y.checked_sub(origin.y)?,
            };
            let inside = fits(center.x, size.width, window.width)
                && fits(center.y, size.height, window.height);
            inside.then(|| FocusLayoutPoint::new(point.number(), center, size))
        })
        .collect();
    assert_eq!(placed.points(), expected, "{label}: placed layout's points");
    if let Some(list) = metadata
        .focus_points()
        .filter(|list| list.origin() == FocusOrigin::Table)
    {
        assert_eq!(list.frame(), placed.frame(), "{label}: the two frames");
        for point in list.points() {
            let number = point
                .number()
                .unwrap_or_else(|| panic!("{label}: a placed point without a number"));
            let at = placed
                .point(number)
                .unwrap_or_else(|| panic!("{label}: point {number} not in the placed layout"));
            assert_eq!(
                (point.center(), point.size()),
                (at.center(), Some(at.size())),
                "{label}: point {number}"
            );
        }
    }
    placed.points().len()
}

/// Checks that the sample file `expected` names opens as `format` and
/// gives exactly the metadata `expected` records: every value compared, the
/// focus point's and the camera settings' among them, so that a value the
/// file must not give fails as surely as a wrong or a missing one. The
/// file is in `folder`; a sample not downloaded is skipped.
pub fn check_metadata(expected: &SampleMetadata, format: Format, folder: Folder) {
    let Some(path) = folder.path(expected.file) else {
        return;
    };
    let label = expected.file;
    let file =
        CameraFile::open(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    assert_eq!(file.format(), format, "{label}");
    let metadata = file.metadata();
    assert_eq!(metadata.camera().make(), expected.make, "{label}: make");
    assert_eq!(metadata.camera().model(), expected.model, "{label}: model");
    assert_eq!(
        metadata.camera().recorded_make(),
        expected.recorded_make,
        "{label}: recorded make"
    );
    assert_eq!(
        metadata.camera().recorded_model(),
        expected.recorded_model,
        "{label}: recorded model"
    );
    check_display_name(metadata.camera(), label);
    assert_eq!(metadata.software(), expected.software, "{label}: software");
    assert_eq!(
        metadata.camera().serial_number().map(SerialShape::of),
        expected.serial_number,
        "{label}: serial number"
    );
    assert_eq!(Text::given(metadata), expected.texts, "{label}: texts");
    assert_eq!(
        metadata.location().map(LocationPart::given),
        expected.location.map(<[LocationPart]>::to_vec),
        "{label}: location"
    );
    assert_eq!(
        metadata.xmp().map(SampleXmp::given),
        expected.xmp.map(SampleXmp::expected),
        "{label}: XMP packet"
    );
    assert_eq!(
        metadata.iim().map(raw_files::Iim::len),
        expected.iim,
        "{label}: IPTC block"
    );
    assert_eq!(
        metadata
            .capture_time()
            .map(|time| time.to_string())
            .as_deref(),
        expected.capture_time,
        "{label}: capture time"
    );
    assert_eq!(
        metadata
            .digitized_time()
            .map(|time| time.to_string())
            .as_deref(),
        expected.digitized_time,
        "{label}: digitized time"
    );
    assert_eq!(
        metadata.orientation(),
        expected.orientation,
        "{label}: orientation"
    );

    let exposure = metadata.exposure();
    assert_eq!(exposure.iso(), expected.iso, "{label}: ISO");
    assert_eq!(
        exposure.exposure_time().map(stored),
        expected.exposure_time,
        "{label}: exposure time"
    );
    assert_eq!(
        exposure.f_number().map(stored),
        expected.f_number,
        "{label}: f-number"
    );
    assert_eq!(
        exposure.focal_length().map(stored),
        expected.focal_length,
        "{label}: focal length"
    );
    assert_eq!(
        exposure.focal_length_in_35mm_film(),
        expected.focal_length_in_35mm_film,
        "{label}: focal length in 35 mm terms"
    );
    assert_eq!(
        exposure
            .exposure_bias()
            .map(|bias| (bias.numerator, bias.denominator)),
        expected.exposure_bias,
        "{label}: exposure bias"
    );

    let state = metadata.camera_state();
    assert_eq!(
        state.shutter_count().is_some(),
        expected.shutter_count,
        "{label}: shutter count"
    );
    assert_eq!(
        state.mechanical_shutter_count().is_some(),
        expected.mechanical_shutter_count,
        "{label}: mechanical shutter count"
    );
    assert_eq!(
        state.ambient_temperature(),
        expected.ambient_temperature,
        "{label}: ambient temperature"
    );
    assert_eq!(
        state.camera_temperature(),
        expected.camera_temperature,
        "{label}: camera temperature"
    );
    assert_eq!(
        state.battery_level(),
        expected.battery_level,
        "{label}: battery level"
    );
    let numerator = |angle: Option<Rational>| {
        angle.map(|angle| {
            let stored_over = expected.angles.as_ref().map(|angles| angles.denominator);
            assert_eq!(
                Some(angle.denominator),
                stored_over,
                "{label}: an angle's denominator"
            );
            angle.numerator
        })
    };
    let angles = [state.roll(), state.pitch(), state.yaw()].map(numerator);
    let expected_angles = expected.angles.as_ref().map_or([None; 3], |angles| {
        [Some(angles.roll), angles.pitch, angles.yaw]
    });
    assert_eq!(angles, expected_angles, "{label}: roll, pitch and yaw");
    assert_eq!(
        state.sequence_number(),
        expected.sequence_number,
        "{label}: place in a burst"
    );
    assert_eq!(
        state.shots_since_power_up(),
        expected.shots_since_power_up,
        "{label}: shots since power-up"
    );
    let menu_settings = metadata.menu_settings();
    match &expected.menu_settings {
        None => assert!(menu_settings.is_empty(), "{label}: menu settings"),
        Some(expected) => {
            assert_eq!(
                menu_settings.len(),
                expected.count,
                "{label}: menu settings"
            );
            for setting in menu_settings {
                assert_eq!(
                    setting.origin(),
                    expected.origin,
                    "{label}: {:?}'s origin",
                    setting.item()
                );
            }
            for &(item, value, name) in &expected.settings {
                let setting = menu_settings.setting(item);
                let read = setting.map(|setting| (setting.value(), setting.value_name()));
                assert_eq!(read, Some((value, name)), "{label}: {item:?}");
            }
        }
    }
    assert!(
        diffraction_agrees(metadata),
        "{label}: diffraction compensation against the menu settings"
    );
    // A turned picture's roll says the turn its orientation says.
    if let Some(roll) = state.roll() {
        assert_ne!(
            roll_agrees(metadata.orientation(), roll),
            Some(false),
            "{label}: the roll against the orientation"
        );
    }
    let lens = metadata.lens();
    let lens = (
        lens.recorded_make(),
        lens.recorded_model(),
        lens.serial_number().is_some(),
        [
            lens.min_focal_length(),
            lens.max_focal_length(),
            lens.f_number_at_min_focal_length(),
            lens.f_number_at_max_focal_length(),
        ]
        .map(|value| value.map(stored)),
        lens.identifier(),
        lens.firmware()
            .map(|FirmwareVersion { major, minor }| (major, minor)),
        lens.make(),
        lens.model(),
        lens.display_name(),
    );
    let expected_lens = match &expected.lens {
        Some(lens) => (
            lens.recorded_make,
            lens.recorded_model,
            lens.serial_number,
            [
                lens.min_focal_length,
                lens.max_focal_length,
                lens.f_number_at_min_focal_length,
                lens.f_number_at_max_focal_length,
            ],
            lens.identifier,
            lens.firmware,
            lens.make,
            lens.model,
            lens.display_name.map(str::to_owned),
        ),
        None => (None, None, false, [None; 4], None, None, None, None, None),
    };
    assert_eq!(lens, expected_lens, "{label}: lens");

    let size = |size: Size| (size.width, size.height);
    assert_eq!(
        metadata.raw_size().map(size),
        expected.raw_size,
        "{label}: raw size"
    );
    assert_eq!(
        metadata.image_size().map(size),
        expected.image_size,
        "{label}: image size"
    );
    // The tables of these two have their crops beside them (`check_aspect_crops`).
    if !matches!(file.format(), Format::Cr2 | Format::Cr3) {
        assert_eq!(metadata.aspect_crop(), None, "{label}: aspect crop");
    }

    // The focus is the primary of the list, in its frame and with its origin, and there is
    // none where the list has none. So the row gives the list, and the point it shows is the
    // primary, or else the first.
    let points = metadata.focus_points();
    let given = points.map(|list| {
        let shown = list.primary().unwrap_or_else(|| list.points()[0]);
        let center = shown.center();
        (
            (size(list.frame()), (center.x, center.y)),
            (shown.size().map(size), shown.in_focus()),
            (list.origin(), list.points().len()),
            (list.primary().is_some(), shown.number()),
        )
    });
    let expected_points = expected.focus.as_ref().map(|focus| {
        (
            (focus.frame, focus.center),
            (focus.size, focus.in_focus),
            (focus.origin, focus.points),
            (focus.has_primary, focus.primary_number),
        )
    });
    assert_eq!(given, expected_points, "{label}: focus points");
    let of_focus = metadata
        .focus_points()
        .and_then(FocusPoints::primary_focus)
        .map(|focus| {
            let area = (focus.center(), focus.size(), focus.in_focus());
            (focus.frame(), focus.origin(), area)
        });
    let of_primary = points.and_then(|list| {
        let primary = list.primary()?;
        let area = (primary.center(), primary.size(), primary.in_focus());
        Some((list.frame(), list.origin(), area))
    });
    assert_eq!(
        of_focus, of_primary,
        "{label}: the focus is the primary point"
    );
    assert_eq!(
        metadata
            .focus_layout()
            .map(|layout| layout.recorded_model()),
        expected.focus_layout,
        "{label}: focus layout"
    );
    assert_eq!(
        metadata
            .placed_focus_layout()
            .map(|layout| SamplePlacedLayout {
                frame: size(layout.frame()),
                points: layout.points().len(),
            }),
        expected.placed_focus_layout,
        "{label}: placed focus layout"
    );

    let settings = metadata.camera_settings();
    let expected = &expected.settings;
    let white_balance = settings.white_balance();
    assert_eq!(
        white_balance.mode(),
        expected.white_balance_mode,
        "{label}: white balance mode"
    );
    assert_eq!(
        white_balance.color_temperature(),
        expected.color_temperature,
        "{label}: white balance color temperature"
    );
    assert_eq!(
        white_balance.fine_tune().map(|fine_tune| SampleFineTune {
            amber_blue: stored_signed(fine_tune.amber_blue()),
            green_magenta: stored_signed(fine_tune.green_magenta()),
        }),
        expected.fine_tune,
        "{label}: white balance fine-tuning"
    );
    assert_eq!(
        white_balance.preset_slot(),
        expected.preset_slot,
        "{label}: white balance preset slot"
    );
    assert_eq!(
        white_balance.fluorescent_lamp(),
        expected.fluorescent_lamp,
        "{label}: white balance fluorescent lamp"
    );
    assert_eq!(
        settings.exposure_program(),
        expected.exposure_program,
        "{label}: exposure program"
    );
    assert_eq!(
        settings.metering_mode(),
        expected.metering_mode,
        "{label}: metering mode"
    );
    assert_eq!(
        settings.flash().map(|flash| SampleFlash {
            fired: flash.has_fired(),
            mode: flash.mode(),
            red_eye_reduction: flash.red_eye_reduction(),
            return_light: flash.return_light(),
            source: flash.source(),
            control: flash.control(),
            sync: flash.sync(),
            compensation: flash
                .compensation()
                .map(|compensation| (compensation.numerator, compensation.denominator)),
        }),
        expected.flash,
        "{label}: flash"
    );
    assert_eq!(settings.shutter(), expected.shutter, "{label}: shutter");
    assert_eq!(
        settings.anti_flicker_shooting(),
        expected.anti_flicker_shooting,
        "{label}: anti flicker shooting"
    );
    assert_eq!(
        settings.electronic_front_curtain_setting(),
        expected.electronic_front_curtain_setting,
        "{label}: electronic front curtain setting"
    );
    assert_eq!(
        settings.image_area(),
        expected.image_area,
        "{label}: image area"
    );
    assert_eq!(
        settings.aps_c_capture_setting(),
        expected.aps_c_capture_setting,
        "{label}: APS-C capture setting"
    );
    assert_eq!(
        settings.raw_image_size(),
        expected.raw_image_size,
        "{label}: raw image size"
    );
    assert_eq!(
        settings.color_space(),
        expected.color_space,
        "{label}: color space"
    );
    assert_eq!(
        settings.focus_area_mode(),
        expected.focus_area_mode,
        "{label}: AF-area mode"
    );
    assert_eq!(
        settings.focus_mode(),
        expected.focus_mode,
        "{label}: focus mode"
    );
    assert_eq!(
        settings.af_fine_tune().map(|fine_tune| (
            fine_tune.is_on(),
            fine_tune.value(),
            fine_tune.tele_value()
        )),
        expected.af_fine_tune,
        "{label}: AF fine-tune"
    );
    assert_eq!(
        settings
            .stabilization()
            .map(|stabilization| (stabilization.is_on(), stabilization.mode())),
        expected.stabilization,
        "{label}: stabilization"
    );
    assert_eq!(settings.auto_iso(), expected.auto_iso, "{label}: auto ISO");
    assert_eq!(
        settings
            .exposure_fine_tune()
            .map(|fine_tune| (fine_tune.numerator, fine_tune.denominator)),
        expected.exposure_fine_tune,
        "{label}: exposure fine-tuning"
    );
    assert_eq!(
        settings.release_mode(),
        expected.release_mode,
        "{label}: release mode"
    );
    assert_eq!(
        settings.bracketing(),
        expected.bracketing,
        "{label}: bracketing"
    );
    assert_eq!(
        settings.multiple_exposure().map(|merged| merged.is_on()),
        expected.multiple_exposure,
        "{label}: multiple exposure"
    );
    assert_eq!(
        settings.daylight_saving_time(),
        expected.daylight_saving_time,
        "{label}: daylight saving time"
    );
    assert_eq!(
        settings.raw_bit_depth(),
        expected.raw_bit_depth,
        "{label}: raw bit depth"
    );
    assert_eq!(
        settings.raw_compression(),
        expected.raw_compression,
        "{label}: raw compression"
    );
    assert_eq!(
        settings.dual_pixel_raw(),
        expected.dual_pixel_raw,
        "{label}: dual pixel raw"
    );
    assert_eq!(
        settings.jpeg_quality(),
        expected.jpeg_quality,
        "{label}: JPEG quality"
    );
    assert_eq!(
        settings.jpeg_compression(),
        expected.jpeg_compression,
        "{label}: JPEG compression"
    );
    assert_eq!(settings.contrast(), expected.contrast, "{label}: contrast");
    assert_eq!(
        settings.saturation(),
        expected.saturation,
        "{label}: saturation"
    );
    assert_eq!(
        settings.sharpness(),
        expected.sharpness,
        "{label}: sharpness"
    );
    assert_eq!(
        settings.scene_capture_type(),
        expected.scene_capture_type,
        "{label}: scene capture type"
    );
    assert_eq!(
        settings.custom_rendered(),
        expected.custom_rendered,
        "{label}: custom rendering"
    );
    assert_eq!(
        settings.gain_control(),
        expected.gain_control,
        "{label}: gain control"
    );
    // The getters do not give the record's version; the raw view does.
    let version = [0x0023, 0x00BD]
        .iter()
        .find_map(|&tag| file.entries().entry(Directory::MakerNote, tag))
        .and_then(|entry| file.read_value(&entry).ok())
        .and_then(|value| Some(String::from_utf8_lossy(value.as_bytes()?.get(..4)?).into_owned()));
    check_picture_style(
        settings.picture_style(),
        expected.picture_style,
        version.as_deref(),
        label,
    );
    assert_eq!(settings.clarity(), expected.clarity, "{label}: clarity");
    assert_eq!(
        settings.dynamic_range_optimization(),
        expected.dynamic_range_optimization,
        "{label}: dynamic range optimization"
    );
    assert_eq!(
        settings.highlight_tone_priority(),
        expected.highlight_tone_priority,
        "{label}: highlight tone priority"
    );
    check_high_dynamic_range(
        settings.high_dynamic_range(),
        expected.high_dynamic_range,
        label,
    );
    assert_eq!(settings.hdr_pq(), expected.hdr_pq, "{label}: hdr pq");
    assert_eq!(
        settings.high_iso_noise_reduction(),
        expected.high_iso_noise_reduction,
        "{label}: high ISO noise reduction"
    );
    assert_eq!(
        settings.long_exposure_noise_reduction(),
        expected.long_exposure_noise_reduction,
        "{label}: long exposure noise reduction"
    );
    assert_eq!(
        settings.multi_frame_noise_reduction(),
        expected.multi_frame_noise_reduction,
        "{label}: multi-frame noise reduction"
    );
    assert_eq!(
        settings.vignetting_correction(),
        expected.vignetting_correction,
        "{label}: vignetting correction"
    );
    assert_eq!(
        settings.distortion_correction(),
        expected.distortion_correction,
        "{label}: distortion correction"
    );
    assert_eq!(
        settings.chromatic_aberration_correction(),
        expected.chromatic_aberration_correction,
        "{label}: chromatic aberration correction"
    );
    assert_eq!(
        settings.digital_lens_optimizer(),
        expected.digital_lens_optimizer,
        "{label}: digital lens optimizer"
    );
    assert_eq!(
        settings.diffraction_compensation(),
        expected.diffraction_compensation,
        "{label}: diffraction compensation"
    );
    check_scene(settings.scene(), expected.scene, label);
}

/// Checks the scene a sample file gives, `scene`, against its row's,
/// `expected`.
fn check_scene(scene: Option<&Scene>, expected: Option<SampleScene>, label: &str) {
    match (scene, expected) {
        (None, None) => {}
        (Some(Scene::Nikon(text)), Some(SampleScene::SceneMode(expected))) => {
            assert_eq!(text, expected, "{label}: scene mode");
        }
        (Some(Scene::Sony(selection)), Some(SampleScene::SceneSelection(expected))) => {
            assert_eq!(*selection, expected, "{label}: Scene Selection");
        }
        (Some(Scene::Canon(mode)), Some(SampleScene::SpecialSceneMode(expected))) => {
            assert_eq!(*mode, expected, "{label}: special scene mode");
        }
        (scene, expected) => panic!("{label}: scene {scene:?}, expected {expected:?}"),
    }
}

/// Checks the high dynamic range setting a sample file gives, `setting`,
/// against its row's, `expected`, through each getter of the maker's own
/// type.
fn check_high_dynamic_range(
    setting: Option<HighDynamicRange>,
    expected: Option<SampleHighDynamicRange>,
    label: &str,
) {
    use SampleHighDynamicRange as Row;
    match (setting, expected) {
        (None, None) => {}
        (
            Some(HighDynamicRange::Nikon(hdr)),
            Some(Row::Hdr {
                on,
                strength,
                exposure_differential,
                smoothing,
            }),
        ) => assert_eq!(
            (
                hdr.is_on(),
                hdr.strength(),
                hdr.exposure_differential(),
                hdr.smoothing()
            ),
            (on, strength, exposure_differential, smoothing),
            "{label}: HDR"
        ),
        (
            Some(HighDynamicRange::Sony(auto_hdr)),
            Some(Row::AutoHdr {
                on,
                exposure_difference,
            }),
        ) => assert_eq!(
            (auto_hdr.is_on(), auto_hdr.exposure_difference()),
            (on, exposure_difference),
            "{label}: Auto HDR"
        ),
        (Some(HighDynamicRange::Canon(hdr_mode)), Some(Row::CanonHdrMode { on })) => {
            assert_eq!(hdr_mode.is_on(), on, "{label}: HDR Mode");
        }
        (setting, expected) => {
            panic!("{label}: high dynamic range {setting:?}, expected {expected:?}")
        }
    }
}

/// Checks the picture style a sample file gives, `style`, against its
/// row's, `expected`; `version` is the Picture Control record's version,
/// as the raw view reads it.
fn check_picture_style(
    style: Option<&PictureStyle>,
    expected: Option<SamplePictureStyle>,
    version: Option<&str>,
    label: &str,
) {
    use SamplePictureStyle as Row;
    match (style, expected) {
        (None, None) => {}
        (
            Some(PictureStyle::Nikon(control)),
            Some(Row::PictureControl {
                version: recorded,
                name,
                sharpening,
                contrast,
                saturation,
            }),
        ) => {
            assert_eq!(
                version,
                Some(recorded),
                "{label}: Picture Control's version"
            );
            assert_eq!(
                (
                    control.name(),
                    control.sharpening(),
                    control.contrast(),
                    control.saturation()
                ),
                (name, sharpening, contrast, saturation),
                "{label}: Picture Control"
            );
        }
        (
            Some(PictureStyle::Sony(SonyPictureStyle::CreativeStyle(style))),
            Some(Row::CreativeStyle {
                name,
                contrast,
                saturation,
                sharpness,
            }),
        ) => assert_eq!(
            (
                style.name(),
                style.contrast(),
                style.saturation(),
                style.sharpness()
            ),
            (name, contrast, saturation, sharpness),
            "{label}: Creative Style"
        ),
        (
            Some(PictureStyle::Sony(SonyPictureStyle::CreativeLook(look))),
            Some(Row::CreativeLook {
                name,
                contrast,
                saturation,
                sharpness,
            }),
        ) => assert_eq!(
            (
                look.name(),
                look.contrast(),
                look.saturation(),
                look.sharpness()
            ),
            (name, contrast, saturation, sharpness),
            "{label}: Creative Look"
        ),
        (
            Some(PictureStyle::Canon(style)),
            Some(Row::CanonPictureStyle {
                kind,
                base,
                sharpness,
                contrast,
                saturation,
                color_tone,
            }),
        ) => {
            let recorded = [
                style.sharpness(),
                style.sharpness_fineness(),
                style.sharpness_threshold(),
            ];
            assert_eq!(
                (
                    style.kind(),
                    style.base(),
                    recorded,
                    style.contrast(),
                    style.saturation(),
                    style.color_tone()
                ),
                (kind, base, sharpness, contrast, saturation, color_tone),
                "{label}: Picture Style"
            );
            let effects = (style.filter_effect(), style.toning_effect());
            assert_eq!(effects, (None, None), "{label}: the effects");
        }
        (style, expected) => panic!("{label}: picture style {style:?}, expected {expected:?}"),
    }
}

/// What a sample file of `tests/samples.tsv` must give as its entries:
/// each directory, in the order the reader found it, by the name the
/// library gives it, with the number of its entries listed and the number
/// left out; and of the MakerNote records its maker hides, how many the
/// second read gives deciphered and how many it cannot decipher
/// ([`CameraFile::read_deciphered_value`]).
pub struct SampleEntries {
    pub file: &'static str,
    pub directories: &'static [(&'static str, usize, u32)],
    pub deciphered: (usize, usize),
}

/// A directory left out, as a sample's expectation gives it: the directory
/// that holds the link, by the name the library gives it, the link's tag
/// and the cause.
type SkippedLink = (&'static str, Option<u16>, ErrorKind);

/// The directories a sample leaves out, by its file: the directory that
/// holds the link, the link's tag and the cause. Every other sample leaves
/// none out.
///
/// The DSLR-A100 writes the position of its raw data where IFD0's SubIFDs
/// tag and its pointer to Sony's private directory lead, and the bytes
/// there count 19,712 entries, over the default cap
/// (`docs/formats/arw/container-and-previews.md`, sections 1.3 and 1.4).
/// The first directory of a Xiaomi HM NOTE 1LTE's DNG leads to a next one
/// that reads as 65,535 entries
/// (`docs/formats/dng/container-and-metadata.md`, section 2).
const SKIPPED_DIRECTORIES: &[(&str, &[SkippedLink])] = &[
    (
        "sony-dslr-a100.arw",
        &[
            ("IFD0", Some(0x014A), ErrorKind::LimitExceeded),
            ("IFD0", Some(0xC634), ErrorKind::LimitExceeded),
        ],
    ),
    (
        "xiaomi-hm-note-1lte.dng",
        &[("IFD0", None, ErrorKind::LimitExceeded)],
    ),
];

/// Checks that `expected`'s file lists exactly its directories, in order,
/// with their counts, and leaves out only those [`SKIPPED_DIRECTORIES`]
/// names for it; that every entry's value reads under the default
/// cap, the whole MakerNote's included; and that the entries agree with the
/// typed values read from them: IFD0's Make and Model are the recorded make
/// and model, the Exif IFD's DateTimeOriginal, or IFD0's in a DNG, names the
/// capture time's year, and ExifVersion is four bytes of digits. The serial number is
/// checked by presence, type and count only, never by its value. Does
/// nothing when the file has not been downloaded.
pub fn check_entries(expected: &SampleEntries) {
    let Some(path) = path(expected.file) else {
        return;
    };
    let label = expected.file;
    let file = CameraFile::open(&path).unwrap();
    let entries = file.entries();
    let found: Vec<(String, usize, u32)> = entries
        .directories()
        .iter()
        .map(|&d| {
            (
                d.to_string(),
                entries.in_directory(d).len(),
                entries.skipped_entries(d),
            )
        })
        .collect();
    let want: Vec<(String, usize, u32)> = expected
        .directories
        .iter()
        .map(|&(name, listed, skipped)| (name.to_string(), listed, skipped))
        .collect();
    assert_eq!(found, want, "{label}");

    let skipped: Vec<(String, Option<u16>, ErrorKind)> = entries
        .skipped_directories()
        .iter()
        .map(|skipped| (skipped.parent().to_string(), skipped.tag(), skipped.kind()))
        .collect();
    let want: Vec<(String, Option<u16>, ErrorKind)> = SKIPPED_DIRECTORIES
        .iter()
        .filter(|(file, _)| *file == label)
        .flat_map(|(_, skipped)| skipped.iter())
        .map(|&(parent, tag, kind)| (parent.to_owned(), tag, kind))
        .collect();
    assert_eq!(skipped, want, "{label}: the directories left out");

    for entry in entries {
        let value = file.read_value(entry);
        assert!(value.is_ok(), "{label}: {entry:?}: {:?}", value.err());
    }

    let text = |directory, tag| -> Option<String> {
        let entry = entries.entry(directory, tag)?;
        let value = file.read_value(&entry).unwrap();
        value.to_text().map(Cow::into_owned)
    };
    let camera = file.metadata().camera().clone();
    assert_eq!(
        text(Directory::Ifd(0), 0x010F).as_deref(),
        camera.recorded_make(),
        "{label}: Make"
    );
    assert_eq!(
        text(Directory::Ifd(0), 0x0110).as_deref(),
        camera.recorded_model(),
        "{label}: Model"
    );
    if let Some(time) = file.metadata().capture_time() {
        let in_ifd0 = || {
            (file.format() == Format::Dng)
                .then(|| text(Directory::Ifd(0), 0x9003))
                .flatten()
        };
        let original = text(Directory::Exif, 0x9003)
            .or_else(in_ifd0)
            .expect("DateTimeOriginal");
        assert_eq!(
            original.get(..4),
            Some(&*time.year().to_string()),
            "{label}"
        );
    }
    if let Some(version) = entries.entry(Directory::Exif, 0x9000) {
        assert_eq!(version.name(), Some("ExifVersion"), "{label}");
        let value = file.read_value(&version).unwrap();
        assert_eq!(value.field_type(), FieldType::Undefined, "{label}");
        let bytes = value.as_bytes().unwrap();
        assert!(
            bytes.len() == 4 && bytes.iter().all(u8::is_ascii_digit),
            "{label}"
        );
    }
    if let Some(sub_ifds) = entries.entry(Directory::Ifd(0), 0x014A) {
        assert_eq!(sub_ifds.name(), Some("SubIFDs"), "{label}");
    }
    if let Some(serial) = entries.entry(Directory::Exif, 0xA431) {
        assert_eq!(serial.field_type(), FieldType::Ascii, "{label}: serial");
        assert!(serial.count() > 0, "{label}: serial");
    }

    let (mut deciphered, mut unsupported) = (0, 0);
    for entry in entries {
        match file.read_deciphered_value(entry) {
            Ok(Some(value)) => {
                deciphered += 1;
                check_deciphered(&file, entry, &value, label);
            }
            Ok(None) => {}
            Err(err) if err.kind() == ErrorKind::Unsupported => unsupported += 1,
            Err(err) => panic!("{label}: {entry:?}: {err}"),
        }
    }
    assert_eq!(
        (deciphered, unsupported),
        expected.deciphered,
        "{label}: records deciphered, and not"
    );
}

/// Checks a record of `file` that the second read gave deciphered,
/// `value`, against a plain value of the same file where one repeats a
/// field of it:
///
/// - Nikon's LensData at a version that holds a lens's identity, as the
///   NEF notes place it (section 7): its four range bytes are within one
///   step of the range 0x0084 gives, a focal length f stored as
///   24 · log2(f / 5) and an f-number A as 24 · log2(A). A Z lens's record
///   holds zeros there, and is not checked.
/// - Sony's 0x9400: its orientation equals IFD0's, at the place the ARW
///   notes give for the layout its first byte as stored names
///   (section 4).
/// - Nikon's ColorBalance on the Z bodies, decrypted from byte 4 as the
///   NEF notes measured it (section 4): the head every public file
///   holds, then the red and blue levels 0x000C gives, as 16-bit
///   little-endian numbers in 1/512 steps at bytes 532 and 550 (0800 to
///   0802), or in 1/2048 steps in one of the pairs at bytes 40, 44, 48
///   and 52 (0803). The levels hold on every sample; the notes count the
///   files on which they do not.
/// - Nikon's ColorBalance on the COOLPIX A, decrypted from byte 284: see
///   [`check_color_balance_0601`].
/// - Nikon's ColorBalance at 0225 to 0228, decrypted from byte 4: see
///   [`check_color_balance_levels`].
///
/// It also checks that the record keeps its length and its stored head.
fn check_deciphered<R: std::io::Read + std::io::Seek>(
    file: &CameraFile<R>,
    entry: &raw_files::Entry,
    value: &raw_files::Value,
    label: &str,
) {
    let stored = file.read_value(entry).unwrap();
    let (Some(stored), Some(plain)) = (stored.as_bytes(), value.as_bytes()) else {
        panic!("{label}: {entry:?}: a record of bytes");
    };
    assert_eq!(plain.len(), stored.len(), "{label}: {entry:?}");
    let entries = file.entries();
    match entry.tag() {
        0x0098 => {
            assert_eq!(plain.get(..4), stored.get(..4), "{label}: the version");
            let identity = match &plain[..4] {
                b"0201" | b"0202" | b"0203" => 11,
                b"0204" => 12,
                b"0800" | b"0801" | b"0802" => 13,
                _ => return,
            };
            let range = &plain[identity + 2..identity + 6];
            let Some(lens) = entries.entry(Directory::MakerNote, 0x0084) else {
                return;
            };
            let raw_files::Value::Rational(values) = file.read_value(&lens).unwrap() else {
                panic!("{label}: 0x0084 of another type");
            };
            if range.iter().all(|&b| b == 0) || values.iter().any(|v| v.numerator == 0) {
                return;
            }
            for (i, (value, &byte)) in values.iter().zip(range).enumerate() {
                let value = f64::from(value.numerator) / f64::from(value.denominator);
                let expected = if i < 2 {
                    24.0 * (value / 5.0).log2()
                } else {
                    24.0 * value.log2()
                };
                assert!(
                    (f64::from(byte) - expected).abs() <= 1.0,
                    "{label}: LensData's range byte {i}, {byte}, against {expected:.2}"
                );
            }
        }
        0x0097 => {
            assert_eq!(plain.get(..4), stored.get(..4), "{label}: the version");
            if plain.get(..4) == Some(b"0601") {
                check_color_balance_0601(file, plain, label);
                return;
            }
            // The record's length, then where red, green, green and blue
            // stand, each a number of `width` bytes, and their scale.
            let layout = match plain.get(..4) {
                Some(b"0225") => Some((2456, [180, 184, 188, 192], 4, 2048)),
                Some(b"0226") => Some((2468, [192, 196, 200, 204], 4, 2048)),
                Some(b"0227") => Some((2480, [204, 208, 212, 216], 4, 2048)),
                Some(b"0228") => Some((3316, [532, 538, 544, 550], 2, 512)),
                _ => None,
            };
            if let Some((length, places, width, scale)) = layout {
                assert_eq!(plain.len(), length, "{label}: ColorBalance's length");
                check_color_balance_levels(file, plain, label, places, width, scale);
                return;
            }
            let length = match plain.get(..4) {
                Some(b"0800" | b"0801" | b"0802") => 3316,
                Some(b"0803") => 166,
                _ => return,
            };
            assert_eq!(plain.len(), length, "{label}: ColorBalance's length");
            let word = |at: usize| u64::from(u16::from_le_bytes([plain[at], plain[at + 1]]));
            // The places of the levels, and their scale.
            let (places, scale): (&[(usize, usize)], u64) = match &plain[..4] {
                b"0800" | b"0801" | b"0802" => {
                    assert_eq!(plain[7], 0x40, "{label}: ColorBalance's byte 7");
                    for at in (10..40).step_by(4) {
                        assert_eq!(word(at), 2048, "{label}: ColorBalance's byte {at}");
                    }
                    (&[(532, 550)], 512)
                }
                b"0803" => {
                    let head: Vec<u8> = [0_u32, 7, 40, 60, 63, 73, 93, 121, 122]
                        .iter()
                        .flat_map(|number| number.to_le_bytes())
                        .collect();
                    assert_eq!(plain[4..40], head, "{label}: ColorBalance's head");
                    (&[(40, 42), (44, 46), (48, 50), (52, 54)], 2048)
                }
                _ => return,
            };
            let Some(levels) = entries.entry(Directory::MakerNote, 0x000C) else {
                return;
            };
            let raw_files::Value::Rational(levels) = file.read_value(&levels).unwrap() else {
                panic!("{label}: 0x000C of another type");
            };
            assert!(levels.len() >= 2, "{label}: 0x000C's count");
            // Red at `red` and blue at `blue`, each 0x000C's level times the scale.
            let hold = |&(red, blue): &(usize, usize)| {
                [(red, levels[0]), (blue, levels[1])]
                    .iter()
                    .all(|&(at, level)| {
                        word(at) * u64::from(level.denominator)
                            == u64::from(level.numerator) * scale
                    })
            };
            assert!(places.iter().any(hold), "{label}: ColorBalance's levels");
        }
        0x9400 => {
            let model = file.metadata().camera().recorded_model();
            let at = match stored[0] {
                0x07 | 0x09 | 0x0A => 40,
                0x0C => 36,
                // The ILCE-7M5's places after byte 30 lie one byte earlier.
                0x23 | 0x24 | 0x26 | 0x28 | 0x31 | 0x32 | 0x33 | 0x41 | 0x43
                    if model == Some("ILCE-7M5") =>
                {
                    40
                }
                0x23 | 0x24 | 0x26 | 0x28 | 0x31 | 0x32 | 0x33 | 0x41 | 0x43 => 41,
                _ => return,
            };
            let orientation = entries
                .entry(Directory::Ifd(0), 0x0112)
                .and_then(|entry| match file.read_value(&entry).ok()? {
                    raw_files::Value::Short(values) => values.first().copied(),
                    _ => None,
                })
                .expect("IFD0's orientation");
            assert_eq!(
                plain.get(at).map(|&b| u16::from(b)),
                Some(orientation),
                "{label}: 0x9400's orientation"
            );
        }
        _ => {}
    }
}

/// Checks Nikon's ColorBalance at 0225 to 0228, decrypted from byte 4 as
/// the NEF notes measured it (section 4): 0x000C's four levels, red,
/// green, green and blue, stand at `places` as little-endian numbers of
/// `width` bytes, each the level times `scale`, which is 0x000C's own
/// step on these files.
fn check_color_balance_levels<R: std::io::Read + std::io::Seek>(
    file: &CameraFile<R>,
    plain: &[u8],
    label: &str,
    places: [usize; 4],
    width: usize,
    scale: u64,
) {
    let entries = file.entries();
    let levels = entries
        .entry(Directory::MakerNote, 0x000C)
        .expect("0x000C beside ColorBalance 0225 to 0228");
    let raw_files::Value::Rational(levels) = file.read_value(&levels).unwrap() else {
        panic!("{label}: 0x000C of another type");
    };
    assert!(levels.len() >= 4, "{label}: 0x000C's count");
    // 0x000C gives red, blue, then the two greens.
    let wanted = [levels[0], levels[2], levels[3], levels[1]];
    for (at, level) in places.into_iter().zip(wanted) {
        let number = plain[at..at + width]
            .iter()
            .rev()
            .fold(0_u64, |number, &byte| number << 8 | u64::from(byte));
        assert_eq!(
            number * u64::from(level.denominator),
            u64::from(level.numerator) * scale,
            "{label}: ColorBalance's level at byte {at}"
        );
    }
}

/// Checks the COOLPIX A's ColorBalance 0601, decrypted from byte 284: red
/// and blue at bytes 290 and 292, big-endian, each 0x000C's level in
/// 1/256 steps (NEF notes, section 4).
fn check_color_balance_0601<R: std::io::Read + std::io::Seek>(
    file: &CameraFile<R>,
    plain: &[u8],
    label: &str,
) {
    assert!(plain.len() >= 294, "{label}: ColorBalance 0601's length");
    let entries = file.entries();
    let levels = entries
        .entry(Directory::MakerNote, 0x000C)
        .expect("0x000C beside ColorBalance 0601");
    let raw_files::Value::Rational(levels) = file.read_value(&levels).unwrap() else {
        panic!("{label}: 0x000C of another type");
    };
    assert!(levels.len() >= 2, "{label}: 0x000C's count");
    for (at, level) in [(290, levels[0]), (292, levels[1])] {
        let word = u64::from(u16::from_be_bytes([plain[at], plain[at + 1]]));
        assert_eq!(
            word * u64::from(level.denominator),
            u64::from(level.numerator) * 256,
            "{label}: ColorBalance 0601's level at byte {at}"
        );
    }
}

/// Checks that the entry of `tag` in the MakerNote of the sample `name`,
/// a record its maker enciphers, is a plain UNDEFINED entry, lying inside
/// the MakerNote's bytes, whose value the raw view gives byte for byte as
/// the file stores it, neither marked nor deciphered (ADR023); returns
/// those bytes, or `None` when the sample has not been downloaded. That
/// the offset counts from the right base the unit tests check, and the
/// sample metadata tests, which read the same MakerNote IFD.
pub fn check_enciphered(name: &str, tag: u16) -> Option<Vec<u8>> {
    let path = path(name)?;
    let stored = std::fs::read(&path).unwrap();
    let file = CameraFile::open(&path).unwrap();
    let entry = file
        .entries()
        .entry(Directory::MakerNote, tag)
        .unwrap_or_else(|| panic!("{name}: no MakerNote entry {tag:#06X}"));
    assert_eq!(entry.field_type(), FieldType::Undefined, "{name}");
    let range = entry.byte_range().expect("stored out of line");
    // Inside the MakerNote's own bytes, the Exif IFD's 0x927C entry's
    // value, which the standard walk located apart from the MakerNote's
    // reader: a base counted wrongly would most likely leave them.
    let makernote = file
        .entries()
        .entry(Directory::Exif, 0x927C)
        .and_then(|entry| entry.byte_range())
        .expect("the MakerNote's bytes");
    assert!(
        makernote.start <= range.start && range.end <= makernote.end,
        "{name}: {range:?} outside the MakerNote, {makernote:?}"
    );
    let range = usize::try_from(range.start).unwrap()..usize::try_from(range.end).unwrap();
    let value = file.read_value(&entry).unwrap();
    assert_eq!(value.as_bytes(), stored.get(range), "{name}");
    assert_eq!(
        value.len(),
        usize::try_from(entry.count()).unwrap(),
        "{name}"
    );
    value.as_bytes().map(<[u8]>::to_vec)
}
