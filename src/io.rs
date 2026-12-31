// SPDX-License-Identifier: GPL-3.0-or-later

//! The bounds-checked reader: the one place raw-files reads bytes from a
//! file.
//!
//! Every byte the crate reads passes through [`Source`], which checks each
//! read against the file's length before it touches the reader (ADR008).
//! [`within`] is the same check against the end of a range other than the
//! file, for the readers that hold a range of their own.
//!
//! Small reads go through a block cache. Walking a file's TIFF directories
//! reads a few bytes here and a few there, often close together. The cache
//! keeps the last few 64 KiB blocks, so these reads cost one underlying
//! read per block instead of one per value. Wrapping the reader in a
//! `BufReader` would not do this: it discards its buffer on every seek
//! (ADR009). Payload reads, such as a preview's bytes, bypass the cache
//! ([`Source::read_into`]).
//!
//! A source that several threads share sits behind a lock. [`lock`] takes it
//! for one read, and [`SharedReader`] makes a source of it that takes it for
//! each read alone, for the work of many reads that decoding raw data is.

use std::io::{self, Read, Seek, SeekFrom};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::error::{Error, Result};

/// The size of one cached block, and the alignment of every block's start.
pub(crate) const BLOCK_SIZE: u64 = 64 * 1024;

/// How many blocks the cache holds.
const BLOCKS: usize = 4;

/// The longest read that [`Source::bytes`] serves from the block cache.
///
/// Tag values and headers are a few bytes to a few KiB, read many times from
/// the same neighborhood, so they are worth caching. A longer read is a
/// payload, read once: caching it would only evict the directories around
/// it. Being far below `BLOCK_SIZE`, a cached read spans at most two blocks.
const SMALL_READ: u64 = 4096;

/// The order of the bytes in a file's multi-byte values, set by its header.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ByteOrder {
    /// Least significant byte first (TIFF `II`).
    Little,
    /// Most significant byte first (TIFF `MM`).
    Big,
}

impl ByteOrder {
    /// The value of these two bytes in this order.
    pub(crate) fn u16(self, bytes: [u8; 2]) -> u16 {
        match self {
            ByteOrder::Little => u16::from_le_bytes(bytes),
            ByteOrder::Big => u16::from_be_bytes(bytes),
        }
    }

    /// The value of these four bytes in this order.
    pub(crate) fn u32(self, bytes: [u8; 4]) -> u32 {
        match self {
            ByteOrder::Little => u32::from_le_bytes(bytes),
            ByteOrder::Big => u32::from_be_bytes(bytes),
        }
    }

    /// The value of these eight bytes in this order.
    pub(crate) fn u64(self, bytes: [u8; 8]) -> u64 {
        match self {
            ByteOrder::Little => u64::from_le_bytes(bytes),
            ByteOrder::Big => u64::from_be_bytes(bytes),
        }
    }
}

/// A `Read + Seek` source whose every read is checked against its length.
///
/// The length is taken once, when the source is created. Every read
/// computes `offset + len` with `checked_add` and compares it with the
/// length. A read that overflows or runs past the end is a `Malformed`
/// error at its offset, found before the reader is touched: never a panic
/// or a short read (ADR008). A file that has shrunk since it was opened is
/// an `Io` error at the offset of the read.
///
/// An empty read is allowed at any offset up to and including the length,
/// and returns no bytes. A zero-length value that ends at the end of the
/// file is not damage.
///
/// Every call seeks before it reads, so the reader's position after any call
/// is unspecified.
pub(crate) struct Source<R> {
    inner: Positioned<R>,
    len: u64,
    cache: BlockCache,
}

impl<R: Read + Seek> Source<R> {
    /// Wraps `inner`, taking the file's length from the end of the reader.
    ///
    /// # Errors
    ///
    /// `Io` if the reader cannot seek to its end.
    pub(crate) fn new(mut inner: R) -> Result<Self> {
        let len = inner.seek(SeekFrom::End(0))?;
        Ok(Self {
            inner: Positioned::new(inner),
            len,
            cache: BlockCache::new(),
        })
    }

    /// The file's length in bytes, as it was when the source was created.
    pub(crate) fn len(&self) -> u64 {
        self.len
    }

    /// Returns the reader.
    pub(crate) fn into_inner(self) -> R {
        self.inner.reader
    }

    /// Reads the `len` bytes at `offset` into `buf`, straight from the reader.
    ///
    /// This is the read for payloads. It bypasses the block cache and leaves
    /// it as it was. `buf` is cleared, then grows to exactly `len` bytes, so
    /// the most this allocates is `len` bytes, and only once `len` has been
    /// checked against the file's length. Capping `len` by `Limits` is the
    /// caller's job. On error `buf` is left empty.
    ///
    /// # Errors
    ///
    /// - `Malformed` if the range runs past the end of the file;
    /// - `LimitExceeded` if `len` bytes cannot be held in memory on this
    ///   platform;
    /// - `Io` if the reader fails, with `offset` when the file is shorter
    ///   than its length.
    pub(crate) fn read_into(&mut self, offset: u64, len: u64, buf: &mut Vec<u8>) -> Result<()> {
        buf.clear();
        self.check(offset, len)?;
        let n = to_usize(len, offset)?;
        // `len` is bounded only by the file's length, which comes from the
        // reader: `reserve_exact` would panic past `isize::MAX` bytes and
        // abort when the allocation fails.
        buf.try_reserve_exact(n).map_err(|_| too_large(offset))?;
        buf.resize(n, 0);
        let result = self.inner.read_exact_at(offset, buf, offset);
        if result.is_err() {
            buf.clear();
        }
        result
    }

    /// Returns the `len` bytes at `offset`.
    ///
    /// This is the read for tag values and headers. Up to [`SMALL_READ`]
    /// bytes are served from the block cache; a longer read goes straight to
    /// the reader, as [`read_into`](Self::read_into) does.
    ///
    /// # Errors
    ///
    /// As for [`read_into`](Self::read_into).
    pub(crate) fn bytes(&mut self, offset: u64, len: u64) -> Result<Vec<u8>> {
        let mut buf = Vec::new();
        if len > SMALL_READ {
            self.read_into(offset, len, &mut buf)?;
        } else {
            // At most `SMALL_READ` bytes, a bound set here and not by the file,
            // so this allocation need not be fallible as `read_into` is.
            buf.resize(to_usize(len, offset)?, 0);
            self.read_cached(offset, &mut buf)?;
        }
        Ok(buf)
    }

    /// Returns the `len` bytes at `offset`, read at most once: from the
    /// block cache when every block they span is there already, else
    /// straight from the reader, as [`read_into`](Self::read_into) does.
    ///
    /// This is the read for a value that may be long and may lie among
    /// the directories the reader walked, such as an XMP packet. When the
    /// walk already loaded its blocks, it costs no read. Otherwise it costs
    /// one, and leaves the cache as it was. Capping `len` by `Limits` is
    /// the caller's job.
    ///
    /// # Errors
    ///
    /// As for [`read_into`](Self::read_into).
    pub(crate) fn bytes_once(&mut self, offset: u64, len: u64) -> Result<Vec<u8>> {
        self.check(offset, len)?;
        let mut buf = Vec::new();
        let end = offset.saturating_add(len);
        let mut start = offset - offset % BLOCK_SIZE;
        let mut cached = true;
        while start < end {
            if !self.cache.holds(start) {
                cached = false;
                break;
            }
            start = start.saturating_add(BLOCK_SIZE);
        }
        if cached {
            // Every block is cached, so the read loads none. They hold at
            // most `BLOCKS` times `BLOCK_SIZE` bytes, a bound set here and
            // not by the file.
            buf.resize(to_usize(len, offset)?, 0);
            self.read_cached(offset, &mut buf)?;
        } else {
            self.read_into(offset, len, &mut buf)?;
        }
        Ok(buf)
    }

    /// Returns the byte at `offset`, through the block cache.
    ///
    /// # Errors
    ///
    /// As for [`read_into`](Self::read_into).
    pub(crate) fn u8_at(&mut self, offset: u64) -> Result<u8> {
        let mut byte = [0];
        self.read_cached(offset, &mut byte)?;
        let [byte] = byte;
        Ok(byte)
    }

    /// Returns the 16-bit value at `offset` in byte order `order`, through
    /// the block cache.
    ///
    /// # Errors
    ///
    /// As for [`read_into`](Self::read_into).
    pub(crate) fn u16_at(&mut self, offset: u64, order: ByteOrder) -> Result<u16> {
        let mut bytes = [0; 2];
        self.read_cached(offset, &mut bytes)?;
        Ok(order.u16(bytes))
    }

    /// Returns the 32-bit value at `offset` in byte order `order`, through
    /// the block cache.
    ///
    /// # Errors
    ///
    /// As for [`read_into`](Self::read_into).
    pub(crate) fn u32_at(&mut self, offset: u64, order: ByteOrder) -> Result<u32> {
        let mut bytes = [0; 4];
        self.read_cached(offset, &mut bytes)?;
        Ok(order.u32(bytes))
    }

    /// Returns the 64-bit value at `offset` in byte order `order`, through
    /// the block cache.
    ///
    /// # Errors
    ///
    /// As for [`read_into`](Self::read_into).
    pub(crate) fn u64_at(&mut self, offset: u64, order: ByteOrder) -> Result<u64> {
        let mut bytes = [0; 8];
        self.read_cached(offset, &mut bytes)?;
        Ok(order.u64(bytes))
    }

    /// Checks that the `len` bytes at `offset` lie inside the file.
    fn check(&self, offset: u64, len: u64) -> Result<()> {
        match offset.checked_add(len) {
            Some(end) if end <= self.len => Ok(()),
            _ => Err(Error::malformed(
                "data runs past the end of the file",
                offset,
            )),
        }
    }

    /// Fills `out` with the bytes at `offset`, block by block, through the
    /// cache.
    ///
    /// A block that cannot be read whole makes the read fail, even when the
    /// bytes asked for were there. The file has changed since it was opened.
    fn read_cached(&mut self, offset: u64, out: &mut [u8]) -> Result<()> {
        let len = u64::try_from(out.len()).map_err(|_| too_large(offset))?;
        self.check(offset, len)?;
        let mut pos = offset;
        let mut rest = out;
        while !rest.is_empty() {
            let start = pos - pos % BLOCK_SIZE;
            let block = self.cache.get_or_load(start, || {
                load_block(&mut self.inner, self.len, start, offset)
            })?;
            let src = block
                .get(to_usize(pos - start, offset)?..)
                .unwrap_or_default();
            if src.is_empty() {
                // Cannot happen while the check above holds and blocks are
                // loaded whole; an error rather than an endless loop if it
                // ever does.
                return Err(Error::io_at(
                    io::Error::from(io::ErrorKind::UnexpectedEof),
                    offset,
                ));
            }
            let n = src.len().min(rest.len());
            let (head, tail) = rest.split_at_mut(n);
            head.copy_from_slice(&src[..n]);
            rest = tail;
            // Either `rest` is now empty, or this block is used up and the
            // read goes on at the start of the next one.
            pos = start.saturating_add(BLOCK_SIZE);
        }
        Ok(())
    }
}

/// Locks `src` until the guard is dropped.
///
/// A lock left poisoned by a read that panicked, in the reader or in
/// raw-files, is taken all the same. Such a read leaves raw-files' own
/// state whole: the reader's position is taken as unknown, so the next read
/// seeks, and the block cache adds a block only once its load has returned it
/// whole. What a reader that panicked keeps of its own state is
/// the reader's, as it is after a read that returned an error.
pub(crate) fn lock<R>(src: &Mutex<Source<R>>) -> MutexGuard<'_, Source<R>> {
    src.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The reader of a [`Source`] behind a lock, which it holds for one read at a
/// time. Between two reads, another thread can take the lock.
///
/// It has a position of its own, since another thread may move the reader. It
/// seeks the reader there for the first read after a [`seek`](Seek::seek), as
/// [`Source`] does for each of its reads. A reader that gives a few bytes at a
/// time is read again for the rest, and then it seeks only if the reader was
/// moved in between: a seek may be costly, as over a network.
pub(crate) struct SharedReader<'a, R> {
    src: &'a Mutex<Source<R>>,
    position: u64,
    /// Whether the last call was a read, which the next one goes on from.
    goes_on: bool,
    len: u64,
}

impl<'a, R: Read + Seek> SharedReader<'a, R> {
    /// A source of the same file as `src`, whose every read locks `src`.
    ///
    /// Its block cache is its own and starts empty, so it holds up to
    /// [`BLOCKS`] blocks beside those of `src`, and evicts none of them. A
    /// read that its cache serves takes no lock.
    pub(crate) fn source(src: &'a Mutex<Source<R>>) -> Source<Self> {
        let len = lock(src).len;
        Source {
            inner: Positioned::new(Self {
                src,
                position: 0,
                goes_on: false,
                len,
            }),
            len,
            cache: BlockCache::new(),
        }
    }
}

impl<R: Read + Seek> Read for SharedReader<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut src = lock(self.src);
        let read = src.inner.read_at(self.position, buf, self.goes_on)?;
        self.position = self.position.saturating_add(read as u64);
        self.goes_on = true;
        Ok(read)
    }
}

impl<R> Seek for SharedReader<'_, R> {
    /// Moves the position alone: the reader is not touched, so no lock is
    /// taken.
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let position = match to {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::End(by) => self.len.checked_add_signed(by),
            SeekFrom::Current(by) => self.position.checked_add_signed(by),
        };
        self.position = position.ok_or(io::ErrorKind::InvalidInput)?;
        self.goes_on = false;
        Ok(self.position)
    }
}

/// `pos + n` if the sum does not overflow and is at most `end`. That is
/// the end of the `n` bytes at `pos` when they lie inside a range ending at
/// `end`.
///
/// The readers make this check on a range of their own, such as a JPEG
/// stream's or a preview candidate's, before they read in it. A sum that
/// would overflow lies inside no range, so it never wraps round to a small
/// offset.
pub(crate) fn within(pos: u64, n: u64, end: u64) -> Option<u64> {
    pos.checked_add(n).filter(|&next| next <= end)
}

/// The last few blocks read from a file.
///
/// Each block holds the `BLOCK_SIZE` bytes from a multiple of `BLOCK_SIZE`,
/// except the last block of a file, which holds what is there.
struct BlockCache {
    blocks: Vec<Block>,
    /// Counts lookups; a block's `last_used` is the count when it was last
    /// used.
    clock: u64,
}

struct Block {
    start: u64,
    data: Vec<u8>,
    last_used: u64,
}

impl BlockCache {
    fn new() -> Self {
        Self {
            blocks: Vec::with_capacity(BLOCKS),
            clock: 0,
        }
    }

    /// Whether the block that starts at `start` is cached. It does not count
    /// as a use of the block.
    fn holds(&self, start: u64) -> bool {
        self.blocks.iter().any(|block| block.start == start)
    }

    /// Returns the data of the block that starts at `start`, loading it with
    /// `load` when it is not cached.
    ///
    /// A loaded block takes a free slot or, when there is none, the slot of
    /// the least recently used block. When `load` fails, the cache is left as
    /// it was.
    fn get_or_load(&mut self, start: u64, load: impl FnOnce() -> Result<Vec<u8>>) -> Result<&[u8]> {
        // Saturates rather than wraps: 2^64 lookups do not happen, and a
        // stuck clock would make eviction less apt, never a read wrong.
        self.clock = self.clock.saturating_add(1);
        let slot = match self.blocks.iter().position(|block| block.start == start) {
            Some(hit) => hit,
            None => {
                let block = Block {
                    start,
                    data: load()?,
                    last_used: 0,
                };
                if self.blocks.len() < BLOCKS {
                    self.blocks.push(block);
                    self.blocks.len() - 1
                } else {
                    let lru = self
                        .blocks
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, block)| block.last_used)
                        .map_or(0, |(slot, _)| slot);
                    self.blocks[lru] = block;
                    lru
                }
            }
        };
        let block = &mut self.blocks[slot];
        block.last_used = self.clock;
        Ok(&block.data)
    }
}

/// Reads the block that starts at `start`: `BLOCK_SIZE` bytes, or what is
/// left of a file of `file_len` bytes, never more. Errors carry `at`, the
/// offset of the read the block is for.
fn load_block<R: Read + Seek>(
    inner: &mut Positioned<R>,
    file_len: u64,
    start: u64,
    at: u64,
) -> Result<Vec<u8>> {
    let len = file_len.saturating_sub(start).min(BLOCK_SIZE);
    // At most `BLOCK_SIZE` bytes, a bound set here and not by the file, so
    // this allocation need not be fallible as `read_into` is.
    let mut data = vec![0; to_usize(len, at)?];
    inner.read_exact_at(start, &mut data, at)?;
    Ok(data)
}

/// The reader of a [`Source`], and where it is when that is known.
///
/// Every read of the reader goes through its two methods, so that none can move
/// it unnoticed.
struct Positioned<R> {
    reader: R,
    /// Where the last [`read_at`](Self::read_at) left the reader. `None` after
    /// anything else, a read that failed or panicked included.
    position: Option<u64>,
}

impl<R: Read + Seek> Positioned<R> {
    fn new(reader: R) -> Self {
        Self {
            reader,
            position: None,
        }
    }

    /// Seeks to `start` and fills `buf`.
    ///
    /// A reader that ends early means the file shrank after its length was
    /// taken. That is an `Io` error at `at`, the offset of the caller's read,
    /// with the reader's error as its source. Other reader errors become `Io`
    /// errors as they are.
    fn read_exact_at(&mut self, start: u64, buf: &mut [u8], at: u64) -> Result<()> {
        self.position = None;
        self.reader.seek(SeekFrom::Start(start))?;
        self.reader.read_exact(buf).map_err(|err| {
            if err.kind() == io::ErrorKind::UnexpectedEof {
                Error::io_at(err, at)
            } else {
                Error::from(err)
            }
        })
    }

    /// Reads into `buf` from `start` once, and returns how many bytes it got.
    ///
    /// It seeks there first, unless the read `goes_on` from one before it and
    /// nothing has moved the reader since.
    fn read_at(&mut self, start: u64, buf: &mut [u8], goes_on: bool) -> io::Result<usize> {
        let is_there = self.position.take() == Some(start);
        if !(goes_on && is_there) {
            self.reader.seek(SeekFrom::Start(start))?;
        }
        let read = self.reader.read(buf)?;
        self.position = start.checked_add(read as u64);
        Ok(read)
    }
}

/// Converts the length of a read at `offset` to `usize`.
fn to_usize(len: u64, offset: u64) -> Result<usize> {
    usize::try_from(len).map_err(|_| too_large(offset))
}

/// A read at `offset` too large to hold in memory on this platform.
fn too_large(offset: u64) -> Error {
    Error::limit("read is too large for this platform", offset)
}

#[cfg(test)]
mod tests;
