// SPDX-License-Identifier: GPL-3.0-or-later

//! Sony's encrypted directory, the SR2SubIFD, built in code for the tests of
//! the levels it holds: a directory whose value offsets count from the start
//! of the file, encrypted as one block.
//!
//! The keystream here is written from the ARW notes
//! (`docs/formats/arw/makernote-and-metadata.md`, section 6), as the growing
//! sequence they state, apart from the reader's own.

use super::tiff_builder::{BYTE, Built, IfdId, Order, RawValue, TiffBuilder};

/// The key of every ARW file measured.
pub const KEY: [u8; 4] = [0x11, 0x22, 0x33, 0x44];

/// The key of the DSC-R1's SR2 file.
pub const R1_KEY: [u8; 4] = [0x63, 0xBE, 0x01, 0x3E];

/// The tags of the encrypted directory, by their names in the notes.
pub const R1_BLACK_LEVEL: u16 = 0x7300;
pub const R1_WB_GRBG_LEVELS: u16 = 0x7303;
pub const BLACK_LEVEL: u16 = 0x7310;
pub const WB_RGGB_LEVELS: u16 = 0x7313;
pub const SONY_WHITE_LEVEL: u16 = 0x787F;

/// The tag of IFD0 that points at Sony's private directory.
const DNG_PRIVATE_DATA: u16 = 0xC634;

/// One entry of a directory: its tag, its type and its 16-bit values.
pub type Shorts<'a> = (u16, u16, &'a [i32]);

/// An encrypted directory in a file, and what the private directory says of
/// it.
#[derive(Clone, Debug)]
pub struct EncryptedBlock {
    /// Where the block is.
    pub at: u32,
    /// Its bytes, encrypted.
    pub bytes: Vec<u8>,
    /// What the file declares: the block's offset, its length and its key.
    pub offset: u32,
    pub len: u32,
    pub key: Vec<u8>,
}

impl EncryptedBlock {
    /// The block at `at` of a directory of `entries`, encrypted with `key`,
    /// that the file declares as it is.
    pub fn new(at: u32, key: [u8; 4], entries: &[Shorts]) -> Self {
        Self::of_plain(at, key, plain(at, entries))
    }

    /// The block at `at` of the bytes `plain`, encrypted with `key`.
    pub fn of_plain(at: u32, key: [u8; 4], plain: Vec<u8>) -> Self {
        let mut bytes = plain;
        apply(u32::from_le_bytes(key), &mut bytes);
        Self {
            at,
            offset: at,
            len: u32::try_from(bytes.len()).unwrap(),
            key: key.to_vec(),
            bytes,
        }
    }

    /// Adds to `builder` the block, and to `private` what locates it.
    fn add_to(&self, builder: &mut TiffBuilder, private: IfdId) {
        builder
            .long(private, 0x7200, &[self.offset])
            .long(private, 0x7201, &[self.len])
            .undefined(private, 0x7221, &self.key)
            .blob_at(u64::from(self.at), &self.bytes);
    }
}

/// Adds to `builder`, a little-endian file, a private directory with the block
/// `encrypted` and with `minolta`, the SHORTs of a block in Minolta's form, and
/// the pointer of `ifd0` to that directory.
pub fn add_private(
    builder: &mut TiffBuilder,
    ifd0: IfdId,
    encrypted: Option<&EncryptedBlock>,
    minolta: Option<&[u16]>,
) {
    let private = builder.ifd();
    if let Some(encrypted) = encrypted {
        encrypted.add_to(builder, private);
    }
    if let Some(minolta) = minolta {
        builder.short(private, 0x7250, minolta);
    }
    point_at(builder, ifd0, |built| built.ifd_offset(private));
}

/// Adds to `ifd0` the pointer to the place in the file that `place` finds.
pub fn point_at(builder: &mut TiffBuilder, ifd0: IfdId, place: impl FnOnce(&Built) -> u64) {
    // Four bytes in the entry move nothing, so a copy of the file with a
    // stand-in says where everything lies.
    let mut probe = builder.clone();
    probe.byte(ifd0, DNG_PRIVATE_DATA, &[0; 4]);
    let at = u32::try_from(place(&probe.build())).unwrap();
    builder.raw(
        ifd0,
        DNG_PRIVATE_DATA,
        BYTE,
        4,
        RawValue::Inline(Order::Little.u32(at)),
    );
}

/// The directory of `entries` as it lies at byte `at` of a file, not yet
/// encrypted. Where the offset of a next directory would be are bytes that
/// mean nothing, as in the files.
pub fn plain(at: u32, entries: &[Shorts]) -> Vec<u8> {
    let order = Order::Little;
    let count = u16::try_from(entries.len()).unwrap();
    let mut table = order.u16(count).to_vec();
    let mut values = Vec::new();
    let values_at = at + 2 + 12 * u32::from(count) + 4;
    for (tag, typ, shorts) in entries {
        let bytes: Vec<u8> = shorts
            .iter()
            .flat_map(|&short| (short as u16).to_le_bytes())
            .collect();
        table.extend(order.u16(*tag));
        table.extend(order.u16(*typ));
        table.extend(order.u32(u32::try_from(shorts.len()).unwrap()));
        if bytes.len() <= 4 {
            table.extend(&bytes);
            table.resize(table.len() + 4 - bytes.len(), 0);
        } else {
            let offset = values_at + u32::try_from(values.len()).unwrap();
            table.extend(order.u32(offset));
            values.extend(bytes);
        }
    }
    table.extend([0xFF; 4]);
    table.extend(values);
    table
}

/// Encrypts `data` with the keystream of `key`: the same step decrypts it.
pub fn apply(key: u32, data: &mut [u8]) {
    let mut seed = u64::from(key);
    let mut words: Vec<u32> = Vec::new();
    for _ in 0..4 {
        seed = (seed * 48_828_125 + 1) % (1 << 32);
        words.push(u32::try_from(seed).unwrap());
    }
    words[3] = (words[3] << 1) | ((words[0] ^ words[2]) >> 31);
    for i in 4..127 {
        let left = words[i - 4] ^ words[i - 2];
        let right = words[i - 3] ^ words[i - 1];
        words.push((left << 1) | (right >> 31));
    }
    let (whole, _) = data.as_chunks_mut::<4>();
    for (k, word) in whole.iter_mut().enumerate() {
        let next = words[k] ^ words[k + 64];
        words.push(next);
        for (byte, stream) in word.iter_mut().zip(next.to_be_bytes()) {
            *byte ^= stream;
        }
    }
}
