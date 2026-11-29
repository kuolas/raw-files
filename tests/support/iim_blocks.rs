// SPDX-License-Identifier: MIT OR Apache-2.0

//! IIM blocks and lists of Photoshop's image resources, built in code:
//!
//! - a block in the shape editors write, with the datasets measured
//!   blocks hold most (the XMP and IPTC notes, section 8);
//! - a block of every dataset IPTC Core reads;
//! - a block that declares no character set, with a Latin-1 byte and NUL
//!   padding;
//! - resource lists holding a block among other resources, and two blocks.
//!
//! Every value is written here by hand. No text names a person but a
//! painter of the 19th century, as the examples of the API docs do.

/// The bytes of the dataset numbered `number` in record `record`, holding
/// `data`.
pub fn dataset(record: u8, number: u8, data: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0x1C, record, number];
    bytes.extend_from_slice(&u16::try_from(data.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(data);
    bytes
}

/// 1:90 declaring UTF-8: the escape sequence `1B 25 47`.
fn utf8() -> Vec<u8> {
    dataset(1, 90, b"\x1B\x25\x47")
}

/// A block in the shape an editor writes beside XMP: 1:90 declaring
/// UTF-8, the record version 4, the date and time created and the digital
/// creation date and time (no offset, as most measured blocks write
/// them), special instructions, a job ID, a caption, a creator, a
/// copyright notice and two keywords.
pub fn editor() -> Vec<u8> {
    [
        utf8(),
        dataset(2, 0, &[0, 4]),
        dataset(2, 55, b"18720513"),
        dataset(2, 60, b"073000"),
        dataset(2, 62, b"18720513"),
        dataset(2, 63, b"073000"),
        dataset(2, 40, b"Not for publication"),
        dataset(2, 103, b"LH-1872-05"),
        dataset(2, 120, b"The harbor of Le Havre at sunrise"),
        dataset(2, 80, b"Claude Monet"),
        dataset(2, 116, b"Public domain"),
        dataset(2, 25, b"harbor"),
        dataset(2, 25, b"sunrise"),
    ]
    .concat()
}

/// A block of every dataset IPTC Core reads, each once but the lists, the
/// time with an offset, the genre and the subject code in IIM's forms.
pub fn every_core_dataset() -> Vec<u8> {
    [
        utf8(),
        dataset(2, 4, b"000:Actuality"),
        dataset(2, 5, "Impression, soleil levant".as_bytes()),
        dataset(2, 12, b"IPTC:01000000:arts, culture and entertainment"),
        dataset(2, 12, b"IPTC:01002000"),
        dataset(2, 25, b"harbor"),
        dataset(2, 25, b"sunrise"),
        dataset(2, 40, b"Not for publication"),
        dataset(2, 55, b"18720513"),
        dataset(2, 60, b"073000+0000"),
        dataset(2, 80, b"Claude Monet"),
        dataset(2, 80, b"Camille Pissarro"),
        dataset(2, 85, b"Painter"),
        dataset(2, 90, b"Le Havre"),
        dataset(2, 92, b"Port"),
        dataset(2, 95, b"Normandie"),
        dataset(2, 100, b"FRA"),
        dataset(2, 101, b"France"),
        dataset(2, 103, b"LH-1872-05"),
        dataset(2, 105, b"Sunrise over the harbor"),
        dataset(2, 110, b"Musee Marmottan Monet"),
        dataset(2, 115, b"Musee Marmottan Monet"),
        dataset(2, 116, b"Public domain"),
        dataset(2, 120, b"The harbor of Le Havre at sunrise"),
        dataset(2, 122, b"Camille Pissarro"),
    ]
    .concat()
}

/// A block that declares no character set, as an older editor writes:
/// a city with a Latin-1 byte, `C9` for `É`, then NUL padding to a
/// multiple of four.
pub fn latin1_padded() -> Vec<u8> {
    let mut bytes = [
        dataset(2, 0, &[0, 2]),
        dataset(2, 90, b"Saint-\xC9tienne"),
        dataset(2, 5, b"La Loire"),
    ]
    .concat();
    bytes.resize(bytes.len().next_multiple_of(4) + 4, 0);
    bytes
}

/// A Photoshop image resource of type `8BIM`, numbered `number`, named
/// `name`, holding `data`, the name and the data each padded to an even
/// length.
pub fn resource(number: u16, name: &[u8], data: &[u8]) -> Vec<u8> {
    let mut bytes = b"8BIM".to_vec();
    bytes.extend_from_slice(&number.to_be_bytes());
    bytes.push(u8::try_from(name.len()).unwrap());
    bytes.extend_from_slice(name);
    if bytes.len() % 2 == 1 {
        bytes.push(0);
    }
    bytes.extend_from_slice(&u32::try_from(data.len()).unwrap().to_be_bytes());
    bytes.extend_from_slice(data);
    if data.len() % 2 == 1 {
        bytes.push(0);
    }
    bytes
}

/// A resource list as an editor writes it: a resource before the block,
/// with a name of odd length, the block [`editor`] as resource 1028, then
/// an MD5 digest of it as resource 1061.
pub fn resources_with_others() -> Vec<u8> {
    [
        resource(1005, b"res", &[0; 16]),
        resource(1028, b"", &editor()),
        resource(1061, b"", &[0xAB; 16]),
    ]
    .concat()
}

/// Two resource lists, one after the other, each with a block, as a JPEG
/// whose program appended a segment of its own holds them once its
/// segments are joined: the first block is [`latin1_padded`], the second
/// [`every_core_dataset`].
pub fn two_blocks() -> Vec<u8> {
    [
        resource(1028, b"", &latin1_padded()),
        resource(1005, b"", &[0; 16]),
        resource(1028, b"", &every_core_dataset()),
    ]
    .concat()
}
