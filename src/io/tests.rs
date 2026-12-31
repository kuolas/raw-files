// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::ErrorKind;
use std::cell::Cell;
use std::error::Error as _;
use std::io::Cursor;
use std::rc::Rc;

/// Longer than the four cached blocks, with a short fifth block.
const FILE_LEN: usize = 300_000;
const FILE_LEN_U64: u64 = 300_000;
const LAST_BLOCK: u64 = 4 * BLOCK_SIZE;

fn data() -> Vec<u8> {
    (0..FILE_LEN)
        .map(|i| u8::try_from(i % 251).unwrap())
        .collect()
}

fn at(data: &[u8], offset: u64, len: usize) -> &[u8] {
    let start = usize::try_from(offset).unwrap();
    &data[start..start + len]
}

fn open(data: &[u8]) -> Source<Cursor<&[u8]>> {
    Source::new(Cursor::new(data)).unwrap()
}

/// A reader that counts its `read` calls and the bytes they return.
struct Counting {
    inner: Cursor<Vec<u8>>,
    reads: Rc<Cell<usize>>,
    bytes: Rc<Cell<usize>>,
}

impl Read for Counting {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.reads.set(self.reads.get() + 1);
        self.bytes.set(self.bytes.get() + n);
        Ok(n)
    }
}

impl Seek for Counting {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

struct Counters {
    reads: Rc<Cell<usize>>,
    bytes: Rc<Cell<usize>>,
}

impl Counters {
    fn reads(&self) -> usize {
        self.reads.get()
    }

    fn bytes(&self) -> usize {
        self.bytes.get()
    }
}

fn counting() -> (Source<Counting>, Counters) {
    let reads = Rc::new(Cell::new(0));
    let bytes = Rc::new(Cell::new(0));
    let reader = Counting {
        inner: Cursor::new(data()),
        reads: Rc::clone(&reads),
        bytes: Rc::clone(&bytes),
    };
    (Source::new(reader).unwrap(), Counters { reads, bytes })
}

/// A file that shrank after it was opened: seeking to its end gives its
/// full length, but only the first `present` bytes can be read.
struct Shrunk {
    inner: Cursor<Vec<u8>>,
    present: Rc<Cell<u64>>,
}

impl Read for Shrunk {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.present.get().saturating_sub(self.inner.position());
        let n = buf.len().min(usize::try_from(left).unwrap());
        self.inner.read(&mut buf[..n])
    }
}

impl Seek for Shrunk {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.inner.seek(pos)
    }
}

/// A reader whose every call fails with `kind`, except the seeks
/// `Source::new` needs when `seeks` is true.
struct Failing {
    kind: io::ErrorKind,
    seeks: bool,
}

impl Read for Failing {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::from(self.kind))
    }
}

impl Seek for Failing {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        if self.seeks {
            Ok(100)
        } else {
            Err(io::Error::from(self.kind))
        }
    }
}

/// A reader that claims to be `u64::MAX` bytes long and holds nothing.
struct Endless;

impl Read for Endless {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Ok(0)
    }
}

impl Seek for Endless {
    fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
        Ok(u64::MAX)
    }
}

fn assert_malformed_at(result: Result<impl std::fmt::Debug>, offset: u64) {
    let err = result.expect_err("the read is out of bounds");
    assert_eq!(err.kind(), ErrorKind::Malformed, "{err:?}");
    assert_eq!(err.offset(), Some(offset), "{err:?}");
}

fn assert_shrank_at(result: Result<impl std::fmt::Debug>, offset: u64) {
    let err = result.expect_err("the file is shorter than it claims");
    assert_eq!(err.kind(), ErrorKind::Io, "{err:?}");
    assert_eq!(err.offset(), Some(offset), "{err:?}");
    let source = err
        .source()
        .and_then(|source| source.downcast_ref::<io::Error>())
        .expect("the source is the io::Error");
    assert_eq!(source.kind(), io::ErrorKind::UnexpectedEof);
}

#[test]
fn within_gives_the_end_of_a_range_that_fits() {
    assert_eq!(within(10, 5, 20), Some(15));
    assert_eq!(within(10, 10, 20), Some(20), "ending at the end");
    assert_eq!(within(20, 0, 20), Some(20), "empty, at the end");
    assert_eq!(within(u64::MAX, 0, u64::MAX), Some(u64::MAX));
}

#[test]
fn within_refuses_a_range_past_the_end_or_one_that_overflows() {
    assert_eq!(within(10, 11, 20), None, "one byte past the end");
    assert_eq!(within(21, 0, 20), None, "empty, past the end");
    assert_eq!(within(u64::MAX, 1, u64::MAX), None, "the sum overflows");
    assert_eq!(within(2, u64::MAX - 1, u64::MAX), None, "the sum overflows");
}

#[test]
fn length_and_into_inner() {
    let data = data();
    let source = open(&data);
    assert_eq!(source.len(), FILE_LEN_U64);
    let reader = source.into_inner();
    assert_eq!(reader.get_ref().len(), FILE_LEN);

    let empty = Source::new(Cursor::new(Vec::new())).unwrap();
    assert_eq!(empty.len(), 0);
}

#[test]
fn reads_in_bounds() {
    let data = data();
    let mut source = open(&data);

    assert_eq!(source.bytes(1000, 16).unwrap(), at(&data, 1000, 16));
    let mut buf = Vec::new();
    source.read_into(70_000, 5000, &mut buf).unwrap();
    assert_eq!(buf, at(&data, 70_000, 5000));
    assert_eq!(source.u8_at(1234).unwrap(), data[1234]);
    assert_eq!(source.u8_at(0).unwrap(), data[0]);

    let two = [data[500], data[501]];
    assert_eq!(
        source.u16_at(500, ByteOrder::Little).unwrap(),
        u16::from_le_bytes(two)
    );
    assert_eq!(
        source.u16_at(500, ByteOrder::Big).unwrap(),
        u16::from_be_bytes(two)
    );
    let four = [data[900], data[901], data[902], data[903]];
    assert_eq!(
        source.u32_at(900, ByteOrder::Little).unwrap(),
        u32::from_le_bytes(four)
    );
    assert_eq!(
        source.u32_at(900, ByteOrder::Big).unwrap(),
        u32::from_be_bytes(four)
    );
    // The two orders differ on these bytes, so a swap would show.
    assert_ne!(u32::from_le_bytes(four), u32::from_be_bytes(four));
}

#[test]
fn reads_past_the_end_are_malformed() {
    let data = data();
    let mut source = open(&data);
    let len = FILE_LEN_U64;
    let mut buf = Vec::new();

    // Starting at the end.
    assert_malformed_at(source.bytes(len, 1), len);
    assert_malformed_at(source.read_into(len, 1, &mut buf), len);
    assert_malformed_at(source.u8_at(len), len);
    assert_malformed_at(source.u16_at(len, ByteOrder::Little), len);
    assert_malformed_at(source.u32_at(len, ByteOrder::Big), len);

    // Ending one past the end.
    assert_malformed_at(source.bytes(len - 9, 10), len - 9);
    assert_malformed_at(source.read_into(len - 9, 10, &mut buf), len - 9);
    assert_malformed_at(
        source.bytes(len - SMALL_READ, SMALL_READ + 1),
        len - SMALL_READ,
    );
    assert_malformed_at(source.u16_at(len - 1, ByteOrder::Little), len - 1);
    assert_malformed_at(source.u32_at(len - 3, ByteOrder::Big), len - 3);

    // Starting past the end, even with nothing to read.
    assert_malformed_at(source.bytes(len + 1, 0), len + 1);
    assert_malformed_at(source.read_into(len + 1, 0, &mut buf), len + 1);
    assert_malformed_at(source.u8_at(len + 100), len + 100);

    // Nothing to read in an empty file.
    let mut empty = Source::new(Cursor::new(Vec::new())).unwrap();
    assert_malformed_at(empty.u8_at(0), 0);
}

#[test]
fn empty_reads_are_allowed_up_to_the_end() {
    let data = data();
    let mut source = open(&data);
    assert_eq!(source.bytes(FILE_LEN_U64, 0).unwrap(), b"");
    assert_eq!(source.bytes(0, 0).unwrap(), b"");
    let mut buf = vec![1, 2, 3];
    source.read_into(FILE_LEN_U64, 0, &mut buf).unwrap();
    assert!(buf.is_empty());

    let mut empty = Source::new(Cursor::new(Vec::new())).unwrap();
    assert_eq!(empty.bytes(0, 0).unwrap(), b"");
}

#[test]
fn offsets_near_the_top_of_u64_do_not_overflow() {
    let data = data();
    let mut source = open(&data);
    let mut buf = Vec::new();
    for (offset, len) in [
        (u64::MAX, 1),
        (u64::MAX - 1, 2),
        (1, u64::MAX),
        (u64::MAX, u64::MAX),
    ] {
        assert_malformed_at(source.bytes(offset, len), offset);
        assert_malformed_at(source.read_into(offset, len, &mut buf), offset);
    }
    assert_malformed_at(source.u8_at(u64::MAX), u64::MAX);
    assert_malformed_at(source.u16_at(u64::MAX, ByteOrder::Little), u64::MAX);
    assert_malformed_at(source.u32_at(u64::MAX - 2, ByteOrder::Big), u64::MAX - 2);
}

#[test]
fn reads_across_block_boundaries() {
    let data = data();
    let mut source = open(&data);

    let offset = BLOCK_SIZE - 2;
    let four = at(&data, offset, 4).try_into().unwrap();
    assert_eq!(
        source.u32_at(offset, ByteOrder::Little).unwrap(),
        u32::from_le_bytes(four)
    );
    assert_eq!(
        source.u32_at(offset, ByteOrder::Big).unwrap(),
        u32::from_be_bytes(four)
    );
    let two = at(&data, 2 * BLOCK_SIZE - 1, 2).try_into().unwrap();
    assert_eq!(
        source.u16_at(2 * BLOCK_SIZE - 1, ByteOrder::Big).unwrap(),
        u16::from_be_bytes(two)
    );

    // A cached read across two blocks.
    let offset = 3 * BLOCK_SIZE - 100;
    assert_eq!(
        source.bytes(offset, SMALL_READ).unwrap(),
        at(&data, offset, 4096)
    );

    // A payload read across several blocks.
    let mut buf = Vec::new();
    source.read_into(1000, 200_000, &mut buf).unwrap();
    assert_eq!(buf, at(&data, 1000, 200_000));
}

#[test]
fn reads_in_the_short_last_block() {
    let data = data();
    let mut source = open(&data);
    let len = FILE_LEN_U64;

    // Across into the last block, then within it, then ending at the end.
    let offset = LAST_BLOCK - 10;
    assert_eq!(source.bytes(offset, 20).unwrap(), at(&data, offset, 20));
    assert_eq!(source.u8_at(LAST_BLOCK + 5).unwrap(), data[262_149]);
    let four = at(&data, len - 4, 4).try_into().unwrap();
    assert_eq!(
        source.u32_at(len - 4, ByteOrder::Little).unwrap(),
        u32::from_le_bytes(four)
    );
    assert_eq!(source.u8_at(len - 1).unwrap(), data[FILE_LEN - 1]);
    assert_eq!(
        source.bytes(len - SMALL_READ, SMALL_READ).unwrap(),
        at(&data, len - SMALL_READ, 4096)
    );
    let mut buf = Vec::new();
    source.read_into(len - 50_000, 50_000, &mut buf).unwrap();
    assert_eq!(buf, at(&data, len - 50_000, 50_000));

    // A file shorter than one block.
    let short = &data[..1000];
    let mut source = open(short);
    assert_eq!(source.bytes(990, 10).unwrap(), &short[990..]);
    assert_malformed_at(source.bytes(990, 11), 990);
}

#[test]
fn small_reads_in_one_block_cost_one_read() {
    let (mut source, counters) = counting();
    for offset in (0..60_000).step_by(997) {
        source.u8_at(offset).unwrap();
        source.u16_at(offset + 1, ByteOrder::Little).unwrap();
        source.u32_at(offset + 3, ByteOrder::Big).unwrap();
        source.bytes(offset + 7, 100).unwrap();
    }
    assert_eq!(counters.reads(), 1);
    assert_eq!(counters.bytes(), 65_536);
}

#[test]
fn the_cache_holds_four_blocks_and_evicts_the_least_recently_used() {
    let (mut source, counters) = counting();
    let block = |n: u64| n * BLOCK_SIZE + 10;

    for n in 0..4 {
        source.u8_at(block(n)).unwrap();
    }
    assert_eq!(counters.reads(), 4, "four blocks, four loads");
    for n in 0..4 {
        source.u8_at(block(n)).unwrap();
    }
    assert_eq!(counters.reads(), 4, "all four stay cached");

    // Block 0 was loaded first but is now the most recently used, so a
    // fifth block evicts block 1.
    source.u8_at(block(0)).unwrap();
    source.u8_at(block(4)).unwrap();
    assert_eq!(counters.reads(), 5, "a fifth block is loaded");
    source.u8_at(block(0)).unwrap();
    assert_eq!(counters.reads(), 5, "the recently used block stays");
    source.u8_at(block(1)).unwrap();
    assert_eq!(counters.reads(), 6, "the evicted block is loaded again");
}

/// What the handle's recovery of a poisoned lock rests on: a load that
/// fails or panics adds no block and evicts none.
#[test]
fn a_load_that_fails_or_panics_leaves_the_cache_as_it_was() {
    let mut cache = BlockCache::new();
    for n in 0..4 {
        let fill = u8::try_from(n).unwrap();
        cache
            .get_or_load(n * BLOCK_SIZE, || Ok(vec![fill; 8]))
            .unwrap();
    }
    let failed = cache.get_or_load(4 * BLOCK_SIZE, || Err(Error::malformed("failed", 0)));
    assert!(failed.is_err());
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = cache.get_or_load(5 * BLOCK_SIZE, || panic!("the reader panicked"));
    }));
    assert!(panicked.is_err());

    let starts: Vec<u64> = cache.blocks.iter().map(|block| block.start).collect();
    assert_eq!(starts, [0, BLOCK_SIZE, 2 * BLOCK_SIZE, 3 * BLOCK_SIZE]);
    for n in 0..4 {
        let block = cache
            .get_or_load(n * BLOCK_SIZE, || panic!("block {n} is cached"))
            .unwrap();
        assert_eq!(block, [u8::try_from(n).unwrap(); 8]);
    }
}

#[test]
fn payload_reads_bypass_the_cache() {
    let (mut source, counters) = counting();
    let data = data();
    for n in 0..4 {
        source.u8_at(n * BLOCK_SIZE).unwrap();
    }
    let (reads, bytes) = (counters.reads(), counters.bytes());

    let mut buf = Vec::new();
    source.read_into(1000, 100 * 1024, &mut buf).unwrap();
    assert_eq!(buf, at(&data, 1000, 100 * 1024));
    assert_eq!(
        counters.bytes() - bytes,
        100 * 1024,
        "only the payload is read"
    );
    assert_eq!(counters.reads(), reads + 1, "in one read");
    let reads = counters.reads();

    for n in 0..4 {
        source.u8_at(n * BLOCK_SIZE + 1).unwrap();
    }
    assert_eq!(counters.reads(), reads, "the cached blocks still serve");
}

#[test]
fn a_read_longer_than_small_read_bypasses_the_cache() {
    let (mut source, counters) = counting();
    let data = data();

    let bytes = source.bytes(10, SMALL_READ + 1).unwrap();
    assert_eq!(bytes, at(&data, 10, 4097));
    assert_eq!((counters.reads(), counters.bytes()), (1, 4097));
    source.u8_at(10).unwrap();
    assert_eq!(counters.reads(), 2, "the bytes were not cached");

    let (mut source, counters) = counting();
    let bytes = source.bytes(10, SMALL_READ).unwrap();
    assert_eq!(bytes, at(&data, 10, 4096));
    assert_eq!(counters.bytes(), 65_536, "a small read loads its block");
    source.u8_at(10).unwrap();
    assert_eq!(counters.reads(), 1, "and the block is cached");
}

#[test]
fn a_read_once_inside_cached_blocks_costs_no_read() {
    let (mut source, counters) = counting();
    let data = data();
    // Blocks 1 and 2 cached, then 40 KiB across their boundary, and
    // the whole of both.
    source.u8_at(BLOCK_SIZE).unwrap();
    source.u8_at(2 * BLOCK_SIZE).unwrap();
    let reads = counters.reads();
    let across = 2 * BLOCK_SIZE - 20 * 1024;
    let bytes = source.bytes_once(across, 40 * 1024).unwrap();
    assert_eq!(bytes, at(&data, across, 40 * 1024));
    let whole = source.bytes_once(BLOCK_SIZE, 2 * BLOCK_SIZE).unwrap();
    assert_eq!(whole, at(&data, BLOCK_SIZE, 128 * 1024));
    // Nothing, at the end of a cached block and at the end of the file.
    assert_eq!(source.bytes_once(3 * BLOCK_SIZE, 0).unwrap(), []);
    assert_eq!(source.bytes_once(FILE_LEN_U64, 0).unwrap(), []);
    assert_eq!(counters.reads(), reads, "served from the cache");
}

#[test]
fn a_read_once_outside_cached_blocks_costs_one_read() {
    let (mut source, counters) = counting();
    let data = data();
    // Block 1 cached, then 40 KiB across into block 2, which is not:
    // one read of exactly those bytes, which loads no block.
    source.u8_at(BLOCK_SIZE).unwrap();
    let (reads, bytes) = (counters.reads(), counters.bytes());
    let across = 2 * BLOCK_SIZE - 20 * 1024;
    let read = source.bytes_once(across, 40 * 1024).unwrap();
    assert_eq!(read, at(&data, across, 40 * 1024));
    assert_eq!(counters.reads(), reads + 1, "in one read");
    assert_eq!(counters.bytes() - bytes, 40 * 1024, "of the bytes alone");
    source.u8_at(2 * BLOCK_SIZE).unwrap();
    assert_eq!(counters.reads(), reads + 2, "block 2 was not loaded");
    // Past the end of the file, as any read.
    assert_malformed_at(source.bytes_once(FILE_LEN_U64 - 10, 11), FILE_LEN_U64 - 10);
    assert_malformed_at(source.bytes_once(u64::MAX, 2), u64::MAX);
}

#[test]
fn a_file_that_shrank_is_an_io_error() {
    let present = Rc::new(Cell::new(1000));
    let mut source = Source::new(Shrunk {
        inner: Cursor::new(vec![7; 10_000]),
        present: Rc::clone(&present),
    })
    .unwrap();
    assert_eq!(source.len(), 10_000);

    let mut buf = vec![1, 2, 3];
    assert_shrank_at(source.read_into(1500, 10, &mut buf), 1500);
    assert!(buf.is_empty(), "a failed read leaves the buffer empty");
    assert_shrank_at(source.read_into(990, 20, &mut buf), 990);
    assert!(buf.is_empty());
    assert_shrank_at(source.u16_at(1500, ByteOrder::Little), 1500);
    assert_shrank_at(source.bytes(1990, 10), 1990);
    assert_shrank_at(source.bytes(1990, SMALL_READ + 1), 1990);
    // The block that holds byte 10 cannot be read whole either.
    assert_shrank_at(source.u8_at(10), 10);

    // A failed load leaves nothing behind in the cache: once the bytes
    // are back, the same reads succeed.
    present.set(10_000);
    assert_eq!(source.u8_at(10).unwrap(), 7);
    assert_eq!(source.u16_at(1500, ByteOrder::Little).unwrap(), 0x0707);
}

#[test]
fn reader_errors_are_io_errors() {
    let err = Source::new(Failing {
        kind: io::ErrorKind::PermissionDenied,
        seeks: false,
    })
    .err()
    .expect("the seek fails");
    assert_eq!(err.kind(), ErrorKind::Io);
    assert_eq!(err.offset(), None);

    let mut source = Source::new(Failing {
        kind: io::ErrorKind::PermissionDenied,
        seeks: true,
    })
    .unwrap();
    let mut buf = Vec::new();
    for err in [
        source.read_into(10, 5, &mut buf).unwrap_err(),
        source.u8_at(10).unwrap_err(),
    ] {
        assert_eq!(err.kind(), ErrorKind::Io);
        // Only a file that ended early carries an offset; any other
        // reader error passes through as it is.
        assert_eq!(err.offset(), None);
        let source = err
            .source()
            .and_then(|source| source.downcast_ref::<io::Error>())
            .expect("the source is the io::Error");
        assert_eq!(source.kind(), io::ErrorKind::PermissionDenied);
    }
}

#[test]
fn a_read_too_large_to_allocate_exceeds_a_limit() {
    // The reader's length passes the bounds check, but no `Vec` can hold
    // more than `isize::MAX` bytes: an error, not a "capacity overflow"
    // panic or an aborted allocation.
    let mut source = Source::new(Endless).unwrap();
    let len = u64::try_from(isize::MAX).unwrap() + 1;
    let mut buf = vec![1, 2, 3];
    let err = source
        .read_into(0, len, &mut buf)
        .expect_err("the read cannot be allocated");
    assert_eq!(err.kind(), ErrorKind::LimitExceeded, "{err:?}");
    assert_eq!(err.offset(), Some(0), "{err:?}");
    assert!(buf.is_empty(), "a failed read leaves the buffer empty");
}

#[test]
fn read_into_replaces_the_buffer() {
    let data = data();
    let mut source = open(&data);

    // `read_into` reserves exactly `len` bytes, but std does not promise
    // that the capacity then equals `len`, so only a lower bound is
    // asserted.
    let mut buf = Vec::new();
    source.read_into(100, 10_000, &mut buf).unwrap();
    assert_eq!(buf.len(), 10_000);
    assert_eq!(buf, at(&data, 100, 10_000));
    assert!(buf.capacity() >= 10_000);

    let mut buf = vec![0xAA; 5];
    buf.shrink_to_fit();
    source.read_into(200, 10, &mut buf).unwrap();
    assert_eq!(buf, at(&data, 200, 10));
    assert!(buf.capacity() >= 10);

    let mut buf = vec![0xAA; 50];
    source.read_into(300, 10, &mut buf).unwrap();
    assert_eq!(buf, at(&data, 300, 10));

    let mut buf = vec![0xAA; 50];
    assert_malformed_at(source.read_into(FILE_LEN_U64, 1, &mut buf), FILE_LEN_U64);
    assert!(buf.is_empty(), "a failed read leaves the buffer empty");
}

#[test]
fn a_shared_source_reads_as_the_source_does() {
    let data = data();
    let shared = Mutex::new(open(&data));
    let mut source = SharedReader::source(&shared);
    assert_eq!(source.len(), FILE_LEN_U64);
    // Through its cache, past it, and across the short last block.
    assert_eq!(source.bytes(10, 20).unwrap(), at(&data, 10, 20));
    assert_eq!(source.bytes(100, 9_000).unwrap(), at(&data, 100, 9_000));
    let last = LAST_BLOCK - 5;
    assert_eq!(source.bytes(last, 10).unwrap(), at(&data, last, 10));
    assert_malformed_at(source.bytes(FILE_LEN_U64 - 1, 2), FILE_LEN_U64 - 1);
}

#[test]
fn a_shared_source_leaves_the_lock_free_between_its_reads() {
    let data = data();
    let shared = Mutex::new(open(&data));
    let mut source = SharedReader::source(&shared);
    for offset in [5_000, 100_000, 200_000] {
        assert_eq!(source.bytes(offset, 8).unwrap(), at(&data, offset, 8));
        assert_eq!(
            source.bytes(offset, 5_000).unwrap(),
            at(&data, offset, 5_000)
        );
        // Another read moves the reader, which the next one here must not
        // notice.
        let mut other = shared.try_lock().expect("no read is under way");
        assert_eq!(
            other.bytes(offset + 9, 8).unwrap(),
            at(&data, offset + 9, 8)
        );
    }
}

#[test]
fn a_shared_source_leaves_the_blocks_of_the_source_cached() {
    let (source, counters) = counting();
    let shared = Mutex::new(source);
    lock(&shared).u8_at(0).unwrap();
    let mut source = SharedReader::source(&shared);
    for block in 0..5 {
        source.u8_at(block * BLOCK_SIZE).unwrap();
    }
    let reads = counters.reads();
    lock(&shared).u8_at(1).unwrap();
    assert_eq!(counters.reads(), reads, "the first block is still cached");
}

#[test]
fn a_shared_source_gives_the_readers_errors() {
    // A file that has shrunk gives the offset of the read.
    let shared = Mutex::new(Source::new(Endless).unwrap());
    let mut source = SharedReader::source(&shared);
    assert_shrank_at(source.bytes(70, 8), 70);
    assert_shrank_at(source.bytes(80, 5_000), 80);

    // Any other error is given as it is.
    let shared = Mutex::new(
        Source::new(Failing {
            kind: io::ErrorKind::PermissionDenied,
            seeks: true,
        })
        .unwrap(),
    );
    let err = SharedReader::source(&shared).u8_at(10).unwrap_err();
    assert_eq!((err.kind(), err.offset()), (ErrorKind::Io, None));
    assert_eq!(io::Error::from(err).kind(), io::ErrorKind::PermissionDenied);
}

/// A reader that gives at most 1,000 bytes at a time, counts its seeks and
/// fails its reads from `FAILS_FROM` on.
struct Short<'a> {
    inner: Cursor<Vec<u8>>,
    seeks: &'a Cell<usize>,
}

const FAILS_FROM: u64 = 250_000;

impl Read for Short<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.inner.position() >= FAILS_FROM {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let len = buf.len().min(1_000);
        self.inner.read(&mut buf[..len])
    }
}

impl Seek for Short<'_> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.seeks.set(self.seeks.get() + 1);
        self.inner.seek(pos)
    }
}

#[test]
fn a_shared_source_seeks_once_for_a_read_given_in_parts() {
    let seeks = Cell::new(0);
    let reader = Short {
        inner: Cursor::new(data()),
        seeks: &seeks,
    };
    let shared = Mutex::new(Source::new(reader).unwrap());
    let mut source = SharedReader::source(&shared);
    seeks.set(0);
    // The second read starts where the first ended. It seeks all the same: what
    // the caller did with the reader in between is not known.
    for (count, offset) in [(1, 0), (2, 10_000)] {
        let expected = at(&data(), offset, 10_000).to_vec();
        assert_eq!(source.bytes(offset, 10_000).unwrap(), expected);
        assert_eq!(seeks.get(), count);
    }
}

#[test]
fn a_shared_read_given_in_parts_goes_on_after_another_moved_the_reader() {
    let seeks = Cell::new(0);
    let reader = Short {
        inner: Cursor::new(data()),
        seeks: &seeks,
    };
    let shared = Mutex::new(Source::new(reader).unwrap());
    let mut source = SharedReader::source(&shared);
    let part = &mut [0; 5_000];
    let reader = &mut source.inner.reader;
    reader.seek(SeekFrom::Start(70_000)).unwrap();
    assert_eq!(reader.read(part).unwrap(), 1_000);
    lock(&shared).bytes(200_000, 5_000).unwrap();
    seeks.set(0);
    for (seeks_so_far, offset) in [(1, 71_000), (1, 72_000)] {
        assert_eq!(reader.read(part).unwrap(), 1_000);
        assert_eq!(&part[..1_000], at(&data(), offset, 1_000));
        assert_eq!(seeks.get(), seeks_so_far, "{offset}");
    }
}

#[test]
fn a_shared_read_given_in_parts_goes_on_after_another_moved_the_reader_and_failed() {
    let seeks = Cell::new(0);
    let reader = Short {
        inner: Cursor::new(data()),
        seeks: &seeks,
    };
    let shared = Mutex::new(Source::new(reader).unwrap());
    let [mut one, mut other] = [(); 2].map(|()| SharedReader::source(&shared));
    let part = &mut [0; 5_000];
    let one = &mut one.inner.reader;
    one.seek(SeekFrom::Start(70_000)).unwrap();
    assert_eq!(one.read(part).unwrap(), 1_000);
    other.bytes(FAILS_FROM, 5_000).unwrap_err();
    assert_eq!(one.read(part).unwrap(), 1_000);
    assert_eq!(&part[..1_000], at(&data(), 71_000, 1_000));
}
