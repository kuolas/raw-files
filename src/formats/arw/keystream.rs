// SPDX-License-Identifier: GPL-3.0-or-later

//! The keystream Sony encrypts the directory of its raw data's levels with.
//!
//! A 32-bit key from the file gives an endless sequence of 32-bit words.
//! Each whole four bytes of the data, read as a big-endian word, are XOR-ed
//! with the next word of the sequence. Bytes left over at the end are plain.
//! Applying the keystream twice gives the data back, so encrypting and
//! decrypting are the same.
//!
//! The ARW notes state the rule and the files that show it
//! (`docs/formats/arw/makernote-and-metadata.md`, section 6).

/// How many words the sequence is computed from: each word depends on the
/// ones 127 and 63 places before it.
const LAG: usize = 127;

/// The words of the keystream of one key, from the first.
struct Keystream {
    /// The last [`LAG`] words of the sequence, in a ring.
    words: [u32; LAG],
    /// Where the oldest of them is, below [`LAG`].
    oldest: usize,
}

impl Keystream {
    /// The keystream of `key`.
    fn new(key: u32) -> Self {
        let mut words = [0; LAG];
        // The step overflows for almost every key, and is meant to wrap.
        let mut seed = key;
        for word in &mut words[..4] {
            seed = seed.wrapping_mul(48_828_125).wrapping_add(1);
            *word = seed;
        }
        words[3] = words[3] << 1 | (words[0] ^ words[2]) >> 31;
        for i in 4..LAG {
            words[i] = (words[i - 4] ^ words[i - 2]) << 1 | (words[i - 3] ^ words[i - 1]) >> 31;
        }
        Self { words, oldest: 0 }
    }

    /// The next word.
    fn next(&mut self) -> u32 {
        // 63 places before the new word is 64 after the oldest.
        let word = self.words[self.oldest] ^ self.words[(self.oldest + LAG - 63) % LAG];
        self.words[self.oldest] = word;
        self.oldest = (self.oldest + 1) % LAG;
        word
    }
}

/// Decrypts `data` in place with the keystream of `key`, from its first
/// word.
pub(super) fn apply(key: u32, data: &mut [u8]) {
    let mut keystream = Keystream::new(key);
    let (words, _) = data.as_chunks_mut::<4>();
    for word in words {
        *word = (u32::from_be_bytes(*word) ^ keystream.next()).to_be_bytes();
    }
}

#[cfg(test)]
mod tests;
