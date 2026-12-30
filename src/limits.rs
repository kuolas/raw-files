// SPDX-License-Identifier: GPL-3.0-or-later

//! Resource limits: caps on what a file can make raw-files walk or allocate.

/// Caps on what a file can make raw-files allocate or walk, so that an
/// untrusted file cannot exhaust memory or time.
///
/// The defaults are safe for untrusted input and sit above what the camera
/// files measured need. A minor release may raise a default, so that what
/// it learns to read can be read; any file may then take more memory or
/// time. A lowered default is a breaking change, since what was read may
/// then fail, and only a release that may break the API makes one. So a
/// program that needs a bound on what raw-files allocates or walks sets
/// that cap itself. Apart from the caps, one bound follows from the file:
/// the lists of strips read for previews of pixels while one file opens
/// add up to at most its length. A sound file does not reach it. A
/// preview longer than the cap on preview bytes is still listed, and
/// reading it fails until the cap is raised
/// ([`max_preview_bytes`](Self::max_preview_bytes)). A cap the reader
/// cannot go on without fails with
/// [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded); past the
/// first directory, a directory that crosses a cap is left out as a damaged
/// one is. In a JPEG file, a cap crossed inside its Exif or MPF segment
/// costs at most what that segment holds, not the file, which still opens.
/// In a CR3, a directory that crosses a cap is left out, the first included.
/// A walk over a JPEG stream stops at its cap as at a damaged segment
/// ([`max_jpeg_markers`](Self::max_jpeg_markers)), and so does the walk over
/// the boxes of a file ([`max_boxes`](Self::max_boxes),
/// [`max_box_depth`](Self::max_box_depth)). An XMP packet that
/// crosses a cap is not read ([`max_xml_depth`](Self::max_xml_depth),
/// [`max_xmp_values`](Self::max_xmp_values)), and nor is an IIM block
/// that crosses one ([`max_iim_datasets`](Self::max_iim_datasets)).
/// [`Mosaic::balanced`](crate::Mosaic::balanced) reads no file, so the limits
/// it is given refuse with a [`ValueError`](crate::ValueError).
///
/// Build it from [`Limits::default()`], or [`Limits::unlimited()`], and
/// change a cap with its `with_…` method, such as
/// [`with_max_preview_bytes`](Self::with_max_preview_bytes); the method
/// named after the cap, such as
/// [`max_preview_bytes`](Self::max_preview_bytes), reads it back.
///
/// # Examples
///
/// ```
/// use raw_files::Limits;
///
/// let limits = Limits::default().with_max_preview_bytes(32 * 1024 * 1024);
/// assert_eq!(limits.max_preview_bytes(), 32 * 1024 * 1024);
/// assert_eq!(limits.max_ifds(), Limits::default().max_ifds());
///
/// // A program on a small device refuses a raw image over 64 MiB.
/// let limits = Limits::default().with_max_raw_image_bytes(64 * 1024 * 1024);
/// assert_eq!(limits.max_raw_image_bytes(), 64 * 1024 * 1024);
///
/// // A JPEG stream may hold any number of fill bytes before a marker.
/// let limits = Limits::default().with_max_jpeg_markers(65_536);
/// assert_eq!(limits.max_jpeg_markers(), 65_536);
/// assert_eq!(Limits::unlimited().max_jpeg_markers(), u32::MAX);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Limits {
    max_ifds: u32,
    max_ifd_entries: u32,
    max_ifd_depth: u32,
    max_preview_bytes: u64,
    max_raw_image_bytes: u64,
    max_value_bytes: u64,
    max_jpeg_markers: u32,
    max_xml_depth: u32,
    max_xmp_values: u32,
    max_iim_datasets: u32,
    max_boxes: u32,
    max_box_depth: u32,
    max_box_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_ifds: 256,
            max_ifd_entries: 1_000,
            max_ifd_depth: 5,
            max_preview_bytes: 256 * 1024 * 1024,
            max_raw_image_bytes: 512 * 1024 * 1024,
            max_value_bytes: 1024 * 1024,
            max_jpeg_markers: 1_024,
            max_xml_depth: 64,
            max_xmp_values: 10_000,
            max_iim_datasets: 1_000,
            max_boxes: 1_024,
            max_box_depth: 16,
            max_box_bytes: 4 * 1024 * 1024,
        }
    }
}

impl Limits {
    /// Every limit at the largest value its type holds.
    ///
    /// For trusted input and tests, never for files from anyone else.
    ///
    /// Without the cap on depth, an XMP packet can nest its values as
    /// deep as it likes. Dropping, cloning, comparing or printing its
    /// [`Xmp`](crate::Xmp) goes as deep, and can overflow the stack. So can
    /// cloning, comparing, hashing or printing a [`FileBox`](crate::FileBox) of
    /// boxes nested as deep. Listing the boxes and dropping them cannot.
    #[must_use]
    pub fn unlimited() -> Self {
        Self {
            max_ifds: u32::MAX,
            max_ifd_entries: u32::MAX,
            max_ifd_depth: u32::MAX,
            max_preview_bytes: u64::MAX,
            max_raw_image_bytes: u64::MAX,
            max_value_bytes: u64::MAX,
            max_jpeg_markers: u32::MAX,
            max_xml_depth: u32::MAX,
            max_xmp_values: u32::MAX,
            max_iim_datasets: u32::MAX,
            max_boxes: u32::MAX,
            max_box_depth: u32::MAX,
            max_box_bytes: u64::MAX,
        }
    }

    /// Sets how many IFDs are visited per file, in place of the cap set
    /// before; [`max_ifds`](Self::max_ifds) reads it. Loops are also
    /// stopped by a visited set.
    #[must_use]
    pub fn with_max_ifds(mut self, n: u32) -> Self {
        self.max_ifds = n;
        self
    }

    /// Sets how many entries one IFD may hold, in place of the cap set
    /// before; [`max_ifd_entries`](Self::max_ifd_entries) reads it.
    #[must_use]
    pub fn with_max_ifd_entries(mut self, n: u32) -> Self {
        self.max_ifd_entries = n;
        self
    }

    /// Sets how deeply SubIFDs may nest, in place of the cap set before;
    /// [`max_ifd_depth`](Self::max_ifd_depth) reads it.
    #[must_use]
    pub fn with_max_ifd_depth(mut self, n: u32) -> Self {
        self.max_ifd_depth = n;
        self
    }

    /// Sets how many bytes one preview may take, which is the most that
    /// [`CameraFile::read_preview`](crate::CameraFile::read_preview) will
    /// allocate, in place of the cap set before;
    /// [`max_preview_bytes`](Self::max_preview_bytes) reads it.
    #[must_use]
    pub fn with_max_preview_bytes(mut self, n: u64) -> Self {
        self.max_preview_bytes = n;
        self
    }

    /// Sets how many bytes the samples of a decoded raw image, or of a
    /// balanced mosaic, may take, in place of the cap set before;
    /// [`max_raw_image_bytes`](Self::max_raw_image_bytes) reads it and says
    /// what counts.
    #[must_use]
    pub fn with_max_raw_image_bytes(mut self, n: u64) -> Self {
        self.max_raw_image_bytes = n;
        self
    }

    /// Sets how many bytes the value of one entry, or the XMP packet or the
    /// IPTC block a file embeds, may take, in place of the cap set before;
    /// [`max_value_bytes`](Self::max_value_bytes) reads it and says what a
    /// lowered cap costs.
    #[must_use]
    pub fn with_max_value_bytes(mut self, n: u64) -> Self {
        self.max_value_bytes = n;
        self
    }

    /// Sets how many markers one walk over a JPEG stream reads, in place of
    /// the cap set before; [`max_jpeg_markers`](Self::max_jpeg_markers)
    /// reads it and says what counts.
    #[must_use]
    pub fn with_max_jpeg_markers(mut self, n: u32) -> Self {
        self.max_jpeg_markers = n;
        self
    }

    /// Sets how deeply the elements of an XMP packet's XML may nest, in
    /// place of the cap set before; [`max_xml_depth`](Self::max_xml_depth)
    /// reads it.
    #[must_use]
    pub fn with_max_xml_depth(mut self, n: u32) -> Self {
        self.max_xml_depth = n;
        self
    }

    /// Sets how many values one XMP packet may give, in place of the cap
    /// set before; [`max_xmp_values`](Self::max_xmp_values) reads it and
    /// says what counts.
    #[must_use]
    pub fn with_max_xmp_values(mut self, n: u32) -> Self {
        self.max_xmp_values = n;
        self
    }

    /// Sets how many datasets one IIM block may hold, in place of the cap
    /// set before; [`max_iim_datasets`](Self::max_iim_datasets) reads it.
    #[must_use]
    pub fn with_max_iim_datasets(mut self, n: u32) -> Self {
        self.max_iim_datasets = n;
        self
    }

    /// Sets how many boxes of one file are listed, in place of the cap set
    /// before; [`max_boxes`](Self::max_boxes) reads it and says what a crossed
    /// cap costs.
    #[must_use]
    pub fn with_max_boxes(mut self, n: u32) -> Self {
        self.max_boxes = n;
        self
    }

    /// Sets how deeply the boxes of a file may nest, in place of the cap set
    /// before; [`max_box_depth`](Self::max_box_depth) reads it and says what a
    /// crossed cap costs.
    #[must_use]
    pub fn with_max_box_depth(mut self, n: u32) -> Self {
        self.max_box_depth = n;
        self
    }

    /// Sets how many bytes the payload of one box may take, which is the most
    /// that [`CameraFile::read_box`](crate::CameraFile::read_box) will allocate,
    /// in place of the cap set before; [`max_box_bytes`](Self::max_box_bytes)
    /// reads it.
    #[must_use]
    pub fn with_max_box_bytes(mut self, n: u64) -> Self {
        self.max_box_bytes = n;
        self
    }

    /// How many IFDs, the directories of a TIFF-based file, are visited
    /// per file at most.
    ///
    /// A CR3 with more directories still opens. Those of its boxes count first, and
    /// then those of its timed metadata. It lists the first ones, in the order of
    /// [`Entries::directories`](crate::Entries::directories).
    #[must_use]
    pub fn max_ifds(&self) -> u32 {
        self.max_ifds
    }

    /// How many entries one IFD may hold at most.
    #[must_use]
    pub fn max_ifd_entries(&self) -> u32 {
        self.max_ifd_entries
    }

    /// How deeply SubIFDs may nest at most.
    #[must_use]
    pub fn max_ifd_depth(&self) -> u32 {
        self.max_ifd_depth
    }

    /// How many bytes one preview may take at most, which is the most that
    /// [`CameraFile::read_preview`](crate::CameraFile::read_preview) will
    /// allocate.
    ///
    /// The default, 256 MiB, holds a preview of pixels of up to 89 million
    /// pixels, at 3 bytes each
    /// ([`PreviewFormat::Rgb8`](crate::PreviewFormat::Rgb8)), such as the
    /// picture of a TIFF picture. A 45.7 megapixel camera's, such as the
    /// Nikon D850's or Z 7's, is 8256 by 5504 pixels, 136,323,072 bytes,
    /// more than 128 MiB. A larger picture is read under a raised cap.
    #[must_use]
    pub fn max_preview_bytes(&self) -> u64 {
        self.max_preview_bytes
    }

    /// How many bytes the samples of a decoded [`RawImage`](crate::RawImage)
    /// may take at most, which is the most that
    /// [`CameraFile::read_raw_image`](crate::CameraFile::read_raw_image) or
    /// [`CameraFile::read_raw_frame`](crate::CameraFile::read_raw_frame)
    /// allocates for them. A larger image is not read: the call fails with
    /// [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded).
    ///
    /// Each sample takes 2 bytes in memory, however few bits the file
    /// stores it in. The samples of every plane count together.
    ///
    /// The cap also holds for the samples of a
    /// [`BalancedMosaic`](crate::BalancedMosaic), of 4 bytes each, counted
    /// apart from the mosaic's own. A larger one is refused by
    /// [`Mosaic::balanced`](crate::Mosaic::balanced), with
    /// [`ValueError::BalancedMosaicAboveLimit`](crate::ValueError::BalancedMosaicAboveLimit).
    ///
    /// The default, 512 MiB, holds an image of 268 million samples, or a
    /// balanced mosaic of 134 million. The largest color filter array
    /// measured, from an ILCE-7RM5, is 9600 by 6376 samples. It takes
    /// 116.7 MiB, and 233.5 MiB balanced.
    #[must_use]
    pub fn max_raw_image_bytes(&self) -> u64 {
        self.max_raw_image_bytes
    }

    /// How many bytes the value of one entry may take at most, and the XMP
    /// packet or the IPTC block a file embeds, wherever it lies.
    ///
    /// The cap holds for every value read whole from the file: those
    /// raw-files reads for the metadata and the previews when it opens a
    /// file, and those a caller reads with
    /// [`CameraFile::read_value`](crate::CameraFile::read_value) or
    /// [`CameraFile::read_deciphered_value`](crate::CameraFile::read_deciphered_value).
    /// It is the most one read takes into memory; decoding a value of numbers
    /// holds up to twice as much again while it runs, or four times for a
    /// list of offsets in 16-bit numbers. A value of four bytes or fewer,
    /// which its entry holds itself, is read under any cap, and so is one of
    /// up to eight in the 64-bit form of TIFF. A MakerNote is not read whole:
    /// raw-files reads its directory in place, and each of that directory's
    /// values under the cap.
    ///
    /// A longer value costs what raw-files would have read from it:
    ///
    /// - [`CameraFile::read_value`](crate::CameraFile::read_value), or
    ///   [`CameraFile::read_deciphered_value`](crate::CameraFile::read_deciphered_value),
    ///   fails with
    ///   [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded).
    /// - A value of the metadata is `None`, as a damaged one is. So is
    ///   [`Metadata::xmp`](crate::Metadata::xmp) for a longer packet, a
    ///   JPEG file's XMP segment included. So is
    ///   [`Metadata::iim`](crate::Metadata::iim) for a longer block, or
    ///   for one in a longer list of Photoshop's resources.
    /// - A preview or a directory that the file locates by such a value is
    ///   left out, with all it holds, such as the SubIFDs of a list longer
    ///   than the cap.
    /// - A NEF or ARW file, or any TIFF file but a DNG, a TIFF picture or one
    ///   whose first directory is stored in tiles, whose Make is longer
    ///   fails to open with
    ///   [`LimitExceeded`](crate::ErrorKind::LimitExceeded): its format is
    ///   told by its Make. A DNG, a JPEG file or a TIFF picture still opens,
    ///   without what its MakerNote gives. A tiled file that is no picture
    ///   is refused with [`UnknownFormat`](crate::ErrorKind::UnknownFormat)
    ///   before its Make is read.
    ///
    /// An opcode list of a DNG is read up to the cap:
    /// [`OpcodeList::missing_opcodes`](crate::OpcodeList::missing_opcodes) says
    /// how many opcodes a longer one loses. Under a cap below four bytes no list is
    /// given. The opcodes of a list can take a few times the cap in memory.
    ///
    /// The timed metadata of a CR3 is walked up to the cap. The directories of a
    /// record that goes past it are not listed, nor are those of the records after
    /// it. The longest measured has 122,528 bytes.
    ///
    /// A tag that names one number or fraction, such as the ISO or the
    /// exposure time, is never refused for its length: raw-files reads its
    /// first value alone, or, where the tag's rule allows exactly one
    /// value, such as the offset of a directory or the orientation, gives
    /// none when the file gives it more.
    ///
    /// The default holds every value measured on camera files, the largest
    /// a whole MakerNote of under 1,000,000 bytes.
    #[must_use]
    pub fn max_value_bytes(&self) -> u64 {
        self.max_value_bytes
    }

    /// How many markers one walk over a JPEG stream reads at most.
    ///
    /// Each marker the walk reads counts as one, and so does each fill
    /// byte, an `FF` byte before a marker. The cap holds for each walk on
    /// its own, counted from zero:
    ///
    /// - the walk that finds a JPEG file's segments when it opens;
    /// - the walk that finds the frame header of a preview, in a JPEG file
    ///   or a RAW file, once for each preview the file declares. A place
    ///   declared twice is walked twice until it gives a preview;
    /// - the walk that finds the frame header of a DNG's raw data, where that
    ///   is stored as JPEG, once when the file opens.
    ///
    /// The cap bounds time, not memory. It keeps a stream of tiny segments
    /// or fill bytes from making raw-files read it one marker at a time.
    /// Since each walk counts on its own, opening a file takes at most the
    /// cap times the number of walks: a raised cap raises the whole
    /// product.
    ///
    /// A walk that reaches the cap stops, and what follows is lost; it is
    /// not an error:
    ///
    /// - A JPEG file whose frame header lies past the cap fails to open
    ///   with [`ErrorKind::UnknownFormat`](crate::ErrorKind::UnknownFormat).
    /// - A preview whose frame header lies past the cap is left out.
    /// - A DNG's raw data whose frame header lies past the cap gives no
    ///   [`raw_compression`](crate::CameraSettings::raw_compression).
    ///
    /// The JPEG standard allows any number of fill bytes before a marker.
    /// A stream with more of them than the default allows is read under a
    /// raised cap, of up to `u32::MAX` markers under
    /// [`Limits::unlimited()`]. Camera previews reach their frame header in
    /// a few dozen markers, and camera JPEG files their scan in fewer.
    #[must_use]
    pub fn max_jpeg_markers(&self) -> u32 {
        self.max_jpeg_markers
    }

    /// How deeply the elements of an XMP packet's XML may nest at most.
    ///
    /// The outermost element is at depth 1, and each element inside
    /// another is one deeper. A packet whose XML goes deeper is not read:
    /// reading it fails with
    /// [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded).
    ///
    /// The cap also bounds how deeply the values of an [`Xmp`](crate::Xmp)
    /// nest, and so the stack that dropping, cloning, comparing or
    /// printing one takes. The default is well above the 22 levels of the
    /// deepest packet measured, an editor's; a camera's go to 7.
    #[must_use]
    pub fn max_xml_depth(&self) -> u32 {
        self.max_xml_depth
    }

    /// How many values one XMP packet may give at most.
    ///
    /// Each value the reader builds counts as one: a property, a field of
    /// a structure, an item of an array, and a qualifier, such as a
    /// value's language. A packet that gives more is not read: reading it
    /// fails with
    /// [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded).
    ///
    /// The cap bounds the memory the values take. Without it, a packet of
    /// a megabyte could give a hundred thousand empty values. The default
    /// is well above the 357 values of the largest packet measured, an
    /// editor's; a camera's give 30 at most.
    #[must_use]
    pub fn max_xmp_values(&self) -> u32 {
        self.max_xmp_values
    }

    /// How many datasets one IIM block may hold at most.
    ///
    /// Each dataset counts as one, each repeated keyword or creator
    /// included. A block that holds more is not read:
    /// [`Iim::from_bytes`](crate::Iim::from_bytes) fails with
    /// [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded).
    ///
    /// The cap bounds the memory the datasets take beside their bytes.
    /// Without it, a block of a megabyte could give two hundred thousand
    /// empty datasets. The default is the cap on one IFD's entries, well
    /// above the 33 datasets of the largest block measured, an editor's.
    #[must_use]
    pub fn max_iim_datasets(&self) -> u32 {
        self.max_iim_datasets
    }

    /// How many boxes of one file are listed at most, in a file built from
    /// boxes, such as a CR3.
    ///
    /// Every box counts as one, at whatever depth. The list ends at the cap, and
    /// that is no error: the boxes listed before it stay
    /// ([`CameraFile::boxes`](crate::CameraFile::boxes)).
    ///
    /// The format of a CR3 is told by a text in one of its first boxes. Under a
    /// cap that leaves it out, the file fails to open with
    /// [`ErrorKind::UnknownFormat`](crate::ErrorKind::UnknownFormat).
    ///
    /// The cap bounds the memory the list takes, and the time to read it.
    /// Without it, a file could hold a box in every eight bytes. The default is
    /// well above the 147 boxes of the CR3 file measured with the most.
    #[must_use]
    pub fn max_boxes(&self) -> u32 {
        self.max_boxes
    }

    /// How deeply the boxes of a file may nest at most.
    ///
    /// The boxes of the file itself are at depth 1, and each box inside another
    /// is one deeper. A box at the cap is listed without the boxes inside it, and
    /// that is no error. Under a cap of 0 no box is listed.
    ///
    /// The text that tells the format of a CR3 lies at depth 3. Under a lower
    /// cap, the file fails to open with
    /// [`ErrorKind::UnknownFormat`](crate::ErrorKind::UnknownFormat).
    ///
    /// The cap also bounds the stack that cloning, comparing, hashing or
    /// printing a [`FileBox`](crate::FileBox) takes. The CR3 files measured nest
    /// nine deep.
    #[must_use]
    pub fn max_box_depth(&self) -> u32 {
        self.max_box_depth
    }

    /// How many bytes the payload of one box may take at most, which is the most
    /// that [`CameraFile::read_box`](crate::CameraFile::read_box) will allocate.
    ///
    /// The payload of a longer box is not read: the call fails with
    /// [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded). The box is
    /// listed all the same.
    ///
    /// The default, 4 MiB, holds every box of the CR3 files measured but `mdat`,
    /// where the data of the pictures lies. The largest other one, which holds a
    /// preview, takes 1,108,623 bytes.
    #[must_use]
    pub fn max_box_bytes(&self) -> u64 {
        self.max_box_bytes
    }
}

#[cfg(test)]
mod tests;
