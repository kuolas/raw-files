# Architecture

How the code is structured: which file holds what, and what each file
may depend on. This page changes in the same change as the code it
describes. The [decision records](architecture-decisions/README.md) say
why the code has this shape, and
[when a change needs a record](architecture-decisions/README.md#when-to-write-one).

raw-files is one Rust crate (edition 2024): a library, with no binary.
Its fuzz targets are a second crate, in `fuzz/`, that is never
published.

Where the comments in the code and the tests say *I* or *my own*, it is
me, Alvaro Kuolas, who maintains raw-files. I write there about my own
cameras and shots. The shots stay private, and are cited by counts or
by frame numbers.

## The layers

The library has four parts. They are listed from what a caller opens
down to the values every part shares:

1. **The handle**: `CameraFile` and `Options`, in `src/camera_file.rs` and
   `src/options.rs`. A caller opens a file through them.
2. **The format readers**, in `src/formats/`. Each claims the files of
   its format, finds their previews and reads their metadata. All of them
   share the preview finder and the reader of the standard tags. NEF and
   ARW, the raw formats of a camera maker, share `parse_tiff`; JPEG and
   TIFF, the picture formats, share `picture.rs`. DNG, whose tags say what
   each directory holds, has steps of its own. So has CR2, whose header says which
   directory has the raw data. CR3, which is built from
   boxes and not on TIFF, finds its previews and its directories in them, and
   shares the check of each preview and the reader of the standard tags. The
   readers of the
   MakerNote, where each maker records data of its own, are in
   `makernote/`, one per maker, each with the same entry points. The
   ciphers of the records a maker hides are beside its reader, in
   `makernote/sony/cipher.rs` and `makernote/nikon/cipher.rs`.
3. **The containers**, in `src/containers/`. They read a file's
   structure: the header and the directories (IFDs) of a TIFF file, the
   marker segments of a JPEG file, the boxes of a file built from them, and
   Photoshop's image resources, which a JPEG file's APP13 segments and a
   TIFF file's tag 0x8649 hold. They know no camera maker and no format. A
   maker's boxes that hold boxes reach the box container as a list, which the
   handle passes from `src/formats.rs`. Every read goes
   through `Source`, the one checked reader, in `src/io.rs`.
4. **The values**: the other public types, such as `Metadata`,
   `Preview`, `Limits` and `Error`. A program can build a `Metadata`
   without a file.

   Who gives a file's types, through a getter, or uses them decides
   where the file goes. The file is the unit: `Point`, which only the
   focus records give, stays in `src/geometry.rs` because the file holds
   `Size`. A public module, such as `tags` or `box_types`, stays at
   the root, where its public path says it is. For any other file, asked
   in order:
   1. Does only the handle give it, as it gives `Preview`, `Format`
      and `Limits`? Then it stays at the root of `src/`, since the
      handle has no folder.
   2. Does one value alone give or use it, itself or through its own
      records, and nothing else, not even the handle? Then it goes in
      that value's folder, whichever format reader fills it in:
      - `src/metadata/` holds the records `Metadata` gives, such as
        `Camera`, `Lens` and `Exposure`, with their parts, such as
        `Make`;
      - `src/xmp/` holds the `Rating` and the readers of a packet. The
        XML reader among them reads the structure of a packet already
        in memory, and knows nothing of XMP;
      - `src/raw_image/` holds the parts of a raw image, such as
        `Samples` and `Plane`;
      - `src/iim/` and `src/entries/` hold what only `Iim` and
        `Entries` give or use.
   3. Otherwise it stays at the root of `src/`, as `Size` does, which a
      `Preview` gives too, or `DateTime`, which `IptcCore` gives too.
      So do `Xmp` and `Iim`, which the handle opens as well as
      `Metadata` gives, and `src/text.rs`, which holds no type: values
      in several folders use its rules of text.

   A file in a folder moves to the root once a value outside the folder
   gives or uses it. A folder that holds one file's children, as
   `camera_settings/` holds those of `camera_settings.rs`, counts as
   part of the folder it is in. So `image_area.rs` stays in
   `camera_settings/`, though `Camera`'s table of bodies uses
   `ImageArea`: `Camera` is in `src/metadata/` too.

A part depends only on the parts below it. So no format reader calls
the handle, and no container knows a format reader. There is one
exception, a value that reads itself: `src/entries.rs` reads an entry's
value through the container.

## The files

One row per file: what it holds, in one sentence, and what it may
depend on. A file's rules are in its module docs, not here. A new file
adds a row. A file named `tests.rs` is the exception: it holds the unit
tests of the file its folder is named for, and has no row.

A "May depend on" cell usually names a module by the path the code
gives. So `containers` covers `Block`, which `src/containers/tiff.rs`
re-exports from `block.rs`. Files side by side in one folder are the
exception: a cell names each one the code names, also one it reaches
through a re-export. A cell may leave out:

- the file a folder around its own file is named for: `src/formats.rs`,
  in the cell of `src/formats/jpeg.rs`;
- the files in the folder named for its own file: `src/formats/jpeg.rs`,
  in the cell of `src/formats.rs`.

### The crate root and the handle

| File | Holds | May depend on |
|---|---|---|
| `src/lib.rs` | The crate root: the crate documentation and the re-exports of the public types. | `box_types`, `datasets`, `datetime`, `entries`, `error`, `file_box`, `camera_file`, `format`, `geometry`, `iim`, `iptc_core`, `limits`, `metadata` and the files of `metadata/` and `metadata/camera_settings/`, `options`, `orientation`, `preview`, `rational`, `raw_frame`, `raw_image` and the files of `raw_image/`, `tags`, `value_error`, `namespaces`, `xmp`, `xmp/rating.rs` |
| `src/options.rs` | `Options`: how a file is opened, or an XMP sidecar or an IIM block read, and under which `Limits`. | `camera_file`, `limits`, `error`, `xmp`, `iim` |
| `src/camera_file.rs` | `CameraFile`: the file handle, giving the format, the previews, the metadata, the entries and the boxes, and reading a preview's bytes, a box or an entry's value, deciphered where its maker hides it through the cipher the MakerNote reader found, and the raw data, a raw frame at a time, through the `RawSource` kept from opening. | `raw_frame`, `raw_image`, `containers`, `formats`, `io`, `options`, `preview`, `metadata`, `entries`, `format`, `file_box`, `limits`, `error`, `geometry` |

### The format readers

| File | Holds | May depend on |
|---|---|---|
| `src/formats.rs` | The format table, one list per container; detection, where the first format that claims a file reads it into a `Parsed`; `is_picture`, which tells a TIFF picture from a raw file; `has_cr2_header`, which the claims of NEF, ARW, TIFF and CR2 ask; `parse_tiff`, the steps the raw formats of a camera maker take; and the reads of the XMP packet and the IIM block a file embeds, the latter through Photoshop's resources where a file keeps it there. | `containers`, `io`, `format`, `preview`, `metadata`, `entries`, `limits`, `error`, `xmp`, `iim`, `makernote.rs` (for `Reader`, `Picture` and `add_entries_of`), `makernote/points.rs`, `standard_tags`, `preview_finder`, `raw_decoder`, `raw_source.rs` |
| `src/formats/preview_finder.rs` | The preview finder the TIFF-based formats and the JPEG format share: which IFDs hold JPEG previews, each checked and measured from its own frame header; which hold previews of pixels, uncompressed 8-bit RGB with each pixel's samples together, in one run of strips, with a wrong BitsPerSample allowed in a DNG, and a wrong Compression in a CR2, whose pixels are the sensor's values; and whether an IFD describes a picture, as a camera or an editor stores one in the first IFD. | `containers`, `io`, `preview`, `orientation`, `error`, `geometry`, `limits` |
| `src/formats/raw_source.rs` | `RawSource`: what the handle of a raw file keeps to read its raw data, the directories of a file on TIFF or the raw track of a CR3, with the raw frames and the read of either. | `raw_decoder`, `cr3/raw_track.rs`, `raw_frame`, `raw_image`, `io`, `limits`, `error` |
| `src/formats/raw_decoder.rs` | The decoder of raw data: `RawDirectories`, what the handle keeps from opening to read it, the list of raw frames, the Nikon MakerNote and its key, Canon's MakerNote or the place of Sony's encrypted directory included; `Layout`, one variant for each row of the format notes' tables, one for all the packed data that is decoded, one for such data in two fields and one for a small raw of Nikon's that is decoded, and those of a DNG; `read`, which asks the maker's table for the layout, calls its decoder, puts right the pattern two bodies record wrong, adds the levels, recorded or measured, the gains, the opcode lists of a DNG and the picture's place, and refuses a layout the crate does not decode by its name; and the buffers held to the cap and the count of damage that the decoders share. | `nef/raw_layout.rs`, `nef/raw_pattern.rs`, `dng.rs` (for the version it refuses), `dng/opcode_lists.rs`, `dng/raw_layout.rs`, `dng/raw_levels.rs`, `arw/raw_layout.rs`, `arw/raw_levels.rs`, `arw/encrypted_ifd.rs`, `makernote/sony.rs`, the files of `raw_decoder/`, `metadata`, `makernote.rs` (for `Cipher`), `makernote/nikon/block.rs`, `makernote/nikon/cipher.rs` (for the key), `makernote/nikon/compression_block.rs` (for how the data is compressed) and `makernote/nikon/raw_levels.rs`, `makernote/canon/block.rs` and `makernote/canon/raw_levels.rs`, `standard_tags` (for the crop of a DNG's raw frames after the first), `entries` (for `Lookup` and the names of the directories), `raw_frame`, `raw_image` and the files of `raw_image/`, `containers`, `geometry`, `io`, `limits`, `value_error`, `error` |
| `src/formats/raw_decoder/strips.rs` | Where raw data stored in strips or in tiles lies: the place and length of each, checked against the file, and the checks that strips hold whole rows and that all together take no more bytes than the file. | `raw_decoder.rs` (for `RawDirectory`), `containers`, `io`, `error` |
| `src/formats/raw_decoder/pattern.rs` | The color filter array's pattern, from the raw directory's CFARepeatPatternDim and CFAPattern, or in a CR2 from Canon's number of it, with a DNG's moved from the corner of its active area; and what a DNG's other tags share with it, that move for any tile and the color each number names. | `raw_decoder.rs` (for `RawDirectory`), `standard_tags` (for the active area), `raw_image/cfa_pattern.rs`, `containers`, `geometry`, `io`, `error` |
| `src/formats/raw_decoder/bits.rs` | The bits of a strip, the most significant first, read in pieces, with its end never hidden. | `raw_decoder/strips.rs` (for `Strip`), `io`, `error` |
| `src/formats/raw_decoder/canon_slices.rs` | The vertical slices that the samples of a CR2 fill: their widths, checked to add up to the image's, and the place of each next sample of the stream. | `raw_decoder.rs`, `containers`, `io`, `error` |
| `src/formats/raw_decoder/canon_slices/mosaic.rs` | The decoder of a CR2's mosaic: one lossless JPEG, whose rows fill the slices whatever its own width says, with a sample out of range or missing counted. | `raw_decoder/canon_slices.rs`, `raw_decoder/lossless_jpeg.rs` and its `rows.rs`, `raw_decoder.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `cr2/raw_layout.rs` (for the error of headers), `raw_image/mosaic.rs`, `raw_image/samples.rs`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/dng_pieces.rs` | The decoder of a DNG's raw data: a mosaic, linear raw of three samples a pixel or an image of one with no color filter, from samples that one of the two decoders below gives. Its strips or tiles, checked against the size of the image, and the blocks of their pixels. | the files of `raw_decoder/dng_pieces/`, `raw_decoder.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `raw_decoder/lossless_jpeg.rs`, `raw_image` and the files of `raw_image/`, `containers`, `geometry`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/dng_pieces/curve.rs` | A DNG's LinearizationTable: the sample each stored number stands for, the depth of the samples, and the sample at or below a level. | `containers`, `io`, `error` |
| `src/formats/raw_decoder/dng_pieces/jpeg.rs` | The decoder of a DNG's strips or tiles of lossless JPEG, each a stream of its own whatever its shape, with a sample out of range or missing counted. | `raw_decoder/dng_pieces.rs`, `raw_decoder/dng_pieces/curve.rs`, `raw_decoder/dng_pieces/places.rs`, `raw_decoder/lossless_jpeg.rs` and its `rows.rs`, `raw_decoder.rs`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/dng_pieces/places.rs` | The place in the image of each sample of a DNG's strips or tiles, what a tile holds past the image left out: in rows as in every measured file, or in the other orders of the specification, interleaved fields, blocks and planes. | `geometry` |
| `src/formats/raw_decoder/dng_pieces/uncompressed.rs` | The decoder of a DNG's strips or tiles of uncompressed samples of 8 to 16 bits, words of 16 bits in the file's byte order and any other depth packed from the high bit down, each piece checked to hold its samples. | `raw_decoder/dng_pieces.rs`, `raw_decoder/dng_pieces/curve.rs`, `raw_decoder/dng_pieces/places.rs`, `raw_decoder.rs`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/gains.rs` | The white balance's gains from the levels a file records, one for each color, green's 1: one rule for every maker. A mosaic takes them when its pattern has no other color. | `raw_image/cfa_pattern.rs`, `raw_image/mosaic.rs`, `raw_image/white_balance_gains.rs` |
| `src/formats/raw_decoder/high_efficiency.rs` | With the Cargo feature `jpeg-xs` alone: the decoder of Nikon's High Efficiency raw data, a form of JPEG XS. It follows a stream from its header to its last precinct, decodes the coefficients of a slice at a time, and builds the mosaic, with the rows that a broken slice reaches zero and counted as missing. | the files of `raw_decoder/high_efficiency/`, `raw_decoder.rs`, `raw_decoder/pattern.rs`, `raw_decoder/strips.rs`, `raw_image/mosaic.rs`, `raw_image/raw_damage.rs`, `raw_image/samples.rs`, `geometry`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/high_efficiency/coefficients.rs` | The coefficient of the wavelet that a quantization index stands for. | nothing (`std` only) |
| `src/formats/raw_decoder/high_efficiency/components.rs` | The four steps from the components of a stream to the red, the two greens and the blue of the mosaic, a row of cells at a time. | nothing (`std` only) |
| `src/formats/raw_decoder/high_efficiency/header.rs` | The 149 bytes that start every measured stream, the check of a stream's own against them, with its length and its size, and the gain and the priority they give each band. | `raw_decoder.rs` (for the refusal), `raw_decoder/high_efficiency/layout.rs`, `raw_decoder/strips.rs` (for `Strip`), `geometry`, `io`, `error` |
| `src/formats/raw_decoder/high_efficiency/layout.rs` | What the size of the image decides: the width of each of the 25 bands, and how many precincts each slice has. | `raw_decoder.rs` (for the refusal), `geometry`, `error` |
| `src/formats/raw_decoder/high_efficiency/output.rs` | The last step: the sample of 14 bits that a value of the mosaic becomes. | nothing (`std` only) |
| `src/formats/raw_decoder/high_efficiency/packets.rs` | The header of a precinct, its numbers checked against their ranges, the truncation position of each band, and its eight packets and their parts, found by their lengths. | `raw_decoder/high_efficiency/header.rs`, `raw_decoder/high_efficiency/layout.rs`, `raw_decoder/high_efficiency/part.rs` |
| `src/formats/raw_decoder/high_efficiency/part.rs` | The bits of one part of a packet, in memory, with a fault where the part ends too early. | `raw_decoder/high_efficiency/packets.rs` (for the fault) |
| `src/formats/raw_decoder/high_efficiency/picture.rs` | The steps that reach from one precinct into the next, from the coefficients of the precincts to the samples of the image, with only the rows kept that the next precinct is needed for; and which rows a precinct reaches. | `raw_decoder/high_efficiency/components.rs`, `raw_decoder/high_efficiency/layout.rs`, `raw_decoder/high_efficiency/output.rs`, `raw_decoder/high_efficiency/packets.rs`, `raw_decoder/high_efficiency/wavelet.rs` |
| `src/formats/raw_decoder/high_efficiency/values.rs` | The entropy coding: the bitplane counts of a packet, predicted from the line above in the slice, and the magnitudes and signs, in every way of coding that the standard allows. | `raw_decoder/high_efficiency/coefficients.rs`, `raw_decoder/high_efficiency/layout.rs`, `raw_decoder/high_efficiency/packets.rs`, `raw_decoder/high_efficiency/part.rs` |
| `src/formats/raw_decoder/high_efficiency/wavelet.rs` | The wavelet: the bands of a line joined across, and the lines of a component joined down. | nothing (`std` only) |
| `src/formats/raw_decoder/lossless_jpeg.rs` | The reader of lossless JPEG (ITU-T T.81, Annex H), on the bytes of one stream: its headers, checked to hold together, its tables of Huffman codes, and the differences between the samples and their predictions, for a caller that predicts. | nothing (`std` only) |
| `src/formats/raw_decoder/lossless_jpeg/rows.rs` | The samples of a lossless JPEG of any shape, a row at a time, as T.81 predicts them, with its restarts, read from the file in pieces; and where in the file a sample's code is. | `raw_decoder/lossless_jpeg.rs`, `raw_decoder/strips.rs` (for `Strip`), `io`, `error` |
| `src/formats/raw_decoder/measured_levels.rs` | The levels raw-files measured on sample files, a row for each body, depth and compression, with the ISO settings it covers: which row a file has, told from its metadata when it is opened, and the levels it adds to a mosaic whose file records none. | `metadata`, `metadata/camera_settings/image_quality.rs` (for `RawCompression`), `raw_image/black_levels.rs`, `raw_image/mosaic.rs`, `geometry`, `value_error` |
| `src/formats/raw_decoder/nikon_huffman.rs` | The decoder of Nikon's compressed raw data, lossless and lossy: each sample told from an earlier one of its color, and a value out of range or a missing sample counted. | the files of `raw_decoder/nikon_huffman/`, `raw_decoder.rs`, `raw_decoder/bits.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `makernote/nikon/compression_block.rs`, `raw_image/mosaic.rs`, `raw_image/samples.rs`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/nikon_huffman/codes.rs` | The six tables of Nikon's codes, written from the format notes, with only the codes that files confirm. | nothing |
| `src/formats/raw_decoder/nikon_huffman/curve.rs` | The curve that gives a sample for each value: full, sparse or the identity. | nothing |
| `src/formats/raw_decoder/nikon_huffman/parameters.rs` | What the MakerNote's block says of the compressed data, checked whole: the version, the first values, the curve and the split row. | `raw_decoder/nikon_huffman/codes.rs`, `raw_decoder/nikon_huffman/curve.rs`, `raw_decoder.rs` (for the refusal), `makernote/nikon/compression_block.rs`, `error` |
| `src/formats/raw_decoder/packed.rs` | The decoder of packed samples of 12 and 14 bits, of either maker, and of Nikon's small raw, whose samples are luma and chroma: `Packing`, how a few samples fill a few bytes, and each row read in pieces of whole groups, its padding passed over. | `raw_decoder.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `raw_image/mosaic.rs`, `raw_image/plane.rs`, `raw_image/samples.rs`, `raw_image/ycbcr.rs`, `geometry`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/sony_arw1.rs` | The decoder of the raw data of the first ARW files, lossless: one run of coded differences, by columns from the right, with a sum out of range or a missing sample counted; and `Stream`, what it needs to know, which a DSLR-A100's file gives without a raw directory. | `raw_decoder.rs`, `raw_decoder/bits.rs`, `raw_decoder/gains.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `raw_image/cfa_pattern.rs`, `raw_image/mosaic.rs`, `raw_image/samples.rs`, `geometry`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/sony_blocks.rs` | The decoder of Sony's lossy compressed raw data: 16 samples of one color to a block of 16 bytes, each block on its own, with a block that contradicts itself and a code past the curve counted. | `raw_decoder/sony_blocks/curve.rs`, `raw_decoder.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `raw_image/mosaic.rs`, `raw_image/samples.rs`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/sony_blocks/curve.rs` | The curve that gives a sample for each of Sony's codes, from the four knots the raw directory holds, and where it puts a level the file records. | `raw_decoder.rs` (for `RawDirectory` and the refusal), `containers`, `io`, `error` |
| `src/formats/raw_decoder/sony_tiles.rs` | What the decoders of Sony's lossless raw data share: the list of the tiles, checked against the picture, and the headers of one, whose damage costs the tile's own samples. | the files of `raw_decoder/sony_tiles/`, `raw_decoder/lossless_jpeg.rs`, `raw_decoder.rs`, `raw_decoder/strips.rs`, `arw/raw_layout.rs` (for the size of a tile), `geometry`, `io`, `error` |
| `src/formats/raw_decoder/sony_tiles/mosaic.rs` | The decoder of Sony's lossless raw data at its full size: a lossless JPEG to each tile, whose four components are the places of the pattern, and what the tiles hold past the image left out. | `raw_decoder/sony_tiles.rs`, `raw_decoder/lossless_jpeg.rs`, `raw_decoder.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `arw/raw_layout.rs` (for the size of a tile), `raw_image/mosaic.rs`, `raw_image/samples.rs`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/sony_tiles/ycbcr.rs` | The decoder of Sony's lossless medium and small raws: a lossless JPEG to each tile, whose three components are the luma and the two chromas, in both subsamplings, with the one prediction that is Sony's own, and the chroma's zero from the raw directory. | `raw_decoder/sony_tiles.rs`, `raw_decoder/lossless_jpeg.rs`, `raw_decoder.rs`, `raw_decoder/strips.rs`, `arw/raw_layout.rs` (for the size of a tile), `raw_image/plane.rs`, `raw_image/samples.rs`, `raw_image/ycbcr.rs`, `rational`, `containers`, `geometry`, `io`, `limits`, `error` |
| `src/formats/raw_decoder/words.rs` | The decoder of samples in 16-bit words, in either byte order: `Words`, the order and the depth, each strip read in pieces, and a word out of range limited and counted. | `raw_decoder.rs`, `raw_decoder/strips.rs`, `raw_decoder/pattern.rs`, `raw_image/mosaic.rs`, `raw_image/samples.rs`, `io`, `limits`, `error` |
| `src/formats/standard_tags.rs` | The metadata reader that every format shares: `read`, which takes the tree of a TIFF structure, and `read_directories`, which takes the directories of a CR3; each gives what the standard TIFF, Exif and GPS tags record, the rules of those tags and the rule every text is read by; and the Exif IFD's two size tags, for the test of a TIFF picture and for the size of a CR3's. | the files of `standard_tags/`, `containers`, `io`, `metadata`, `metadata/exposure.rs`, `metadata/lens.rs`, `metadata/camera.rs`, `metadata/camera_settings.rs` (for `CameraSettings`), `metadata/camera_settings/image_quality.rs` (for `RawCompression`), `metadata/camera_state.rs`, `metadata/menu_settings.rs`, `orientation`, `geometry`, `rational`, `text` (for `clean_lossy`), `error`, `preview_finder` (for `orientation`), `raw_decoder` (for `RawDirectory`) |
| `src/formats/standard_tags/authorship.rs` | Who made the picture and what they wrote about it, from IFD0 and the Exif IFD: the artist, the copyright notice, the photographer, the editor, the title, the description, but for a text a camera writes by itself, and the comment under the ASCII code. | `standard_tags.rs` (for the rules and the text rule), `containers`, `error`, `io`, `metadata/authorship.rs`, `text` (for `clean_lossy`) |
| `src/formats/standard_tags/exposure.rs` | The exposure, from the Exif IFD: the ISO, the exposure time, the f-number, the focal length, also in 35 mm terms, the exposure bias and the subject distance. | `standard_tags.rs` (for the rules), `containers`, `error`, `io`, `metadata/exposure.rs`, `rational` |
| `src/formats/standard_tags/lens.rs` | The lens, from the Exif IFD: its make, its model, unless it is made of dashes alone, its serial number and its range. | `standard_tags.rs` (for the rules and the text rule), `containers`, `error`, `io`, `metadata/lens.rs`, `rational` |
| `src/formats/standard_tags/location.rs` | Where the picture was taken, from the GPS IFD: the position, the altitude, the GPS time, the image direction and the map datum. | `standard_tags.rs` (for the rules and the text rule), `containers`, `datetime`, `error`, `io`, `metadata/location.rs` |
| `src/formats/standard_tags/raw_data.rs` | Which IFD the raw data's is, unless the format chose it, and what it records: the raw size, the default crop, which a DNG counts from its active area, the bit depth and how the data is stored; `RawSize`, a format's own rule for the raw size; and `crop`, the one test for every crop a file records. | `standard_tags.rs` (for the rules and `RawStorage`), `containers`, `error`, `geometry`, `io`, `preview_finder` (for `is_raw` and `is_reduced_copy`), `raw_decoder` (for `RawDirectory` and the rule of SonyRawFileType), `rational` |
| `src/formats/standard_tags/settings.rs` | The camera settings Exif records, from the Exif IFD: the exposure program, the metering mode, the flash, the white balance mode and its fluorescent lamp, exposure bracketing, contrast, saturation, sharpness, the scene capture type, custom rendering and gain control; and the color space, with the Interoperability IFD's InteropIndex. | `standard_tags.rs` (for the rules and the text rule), `containers`, `error`, `io`, `metadata/camera_settings.rs` and the files of `metadata/camera_settings/` |
| `src/formats/standard_tags/testing.rs` | Tests only: the file of a Z 9 and what it gives, the values too long to read, and the readers of files built in code, that the unit tests of several files of the standard tags' reader share. | `standard_tags.rs` (for `read` and `Standard`), `containers`, `datetime`, `io`, `limits`, `metadata`, `metadata/camera.rs`, `metadata/camera_settings.rs` and the files of `metadata/camera_settings/`, `metadata/exposure.rs`, `metadata/lens.rs`, `orientation`, `rational`, `testing`, `tests/support` |
| `src/formats/standard_tags/times.rs` | The capture time and the digitized time, from the Exif IFD: each from its own date and time, fraction of a second and offset from UTC. | `standard_tags.rs` (for the rules), `containers`, `datetime`, `error`, `io` |
| `src/formats/makernote.rs` | The MakerNote readers, one per maker, shared by every format whose files carry a MakerNote: the trait each implements (`Reader`), `Picture`, the block and color temperature bound they share, how the offset from UTC of the camera's clock fills a time without one, the list of makers by which `lookup_by_make` finds the reader of a file whose format does not name its maker, and `Cipher`, which says how the records a file's MakerNote hides are deciphered, read when the file is opened and kept by the handle. | `makernote/canon.rs`, `makernote/nikon.rs`, `makernote/sony.rs`, `formats.rs` (for `make_starts_with`), `containers`, `io`, `limits`, `error`, `entries`, `geometry`, `metadata`, `standard_tags` (for `Standard`), `preview_finder` (for `Candidate`) |
| `src/formats/makernote/nikon.rs` | The Nikon MakerNote reader's `metadata`, which its side of the `Reader` trait calls, and the rules of the tags its parts read; a short-header MakerNote's tags have none. | the files of `makernote/nikon/`, `makernote.rs` (for `Picture`), `makernote/points.rs`, `metadata/camera.rs` (for the body's facts), `metadata/camera_settings/focusing.rs` (for `FocusMode`), `containers` (for the rules), `error`, `metadata/focus.rs`, `geometry`, `io`, `metadata`, `rational` (for the rules), `standard_tags` (for what it read) |
| `src/formats/makernote/nikon/block.rs` | The Nikon MakerNote's block, read once per file into a `MakerNote`, which implements the `Reader` trait: its layout, told by its first bytes, its MakerNote IFD, its PreviewIFD and the PreviewIFD's JPEG as a candidate preview. | `makernote/nikon.rs` (for `metadata` and the rules), `makernote/nikon/cipher.rs` (for the file's key), `makernote.rs`, `containers`, `entries`, `error`, `io`, `limits`, `metadata`, `standard_tags` (for `Standard`), `preview_finder` (for `Candidate`) |
| `src/formats/makernote/nikon/compression_block.rs` | The block of the Nikon MakerNote that says how the raw data is compressed, found and read when the raw data is. | `makernote/nikon.rs` (for the rules), `makernote/nikon/block.rs`, `containers`, `io`, `error` |
| `src/formats/makernote/nikon/compact_color.rs` | The record of a compact camera's raw data in its MakerNote, tag 0x0014: the levels of the white balance in three forms, and the black level. | `makernote/nikon.rs` (for the tag), `containers`, `io`, `error` |
| `src/formats/makernote/nikon/raw_levels.rs` | The black level and the white balance's gains the Nikon MakerNote records, read when the raw data is and set on its mosaic: the level on the scale of the samples and as recorded, and the gains from WB_RBLevels or, on the bodies that write none, from ColorBalance or a compact camera's record. | `makernote/nikon.rs` (for the rules), `makernote/nikon/compact_color.rs`, `makernote/nikon/block.rs`, `makernote/nikon/cipher.rs` (for the key and the version), `makernote.rs` (for `Cipher`), `raw_decoder/gains.rs`, `raw_image/black_levels.rs`, `raw_image/mosaic.rs`, `containers`, `geometry`, `io`, `error` |
| `src/formats/makernote/nikon/metadata.rs` | What the Nikon MakerNote records of the picture beside the standard tags: CropArea, the serial number, the ISO, the lens's range, WorldTime and the picture's place in its burst. | `makernote/nikon.rs` (for the rules), `makernote/nikon/block.rs`, `error`, `geometry`, `io`, `rational`, `standard_tags` (for its test of a crop and its text rule) |
| `src/formats/makernote/nikon/settings.rs` | The camera settings the Nikon MakerNote records: the white balance, the shutter used, the image area, the raw size and compression, the JPEG quality and compression, the color space, the focus mode, the AF-area mode, AF fine-tune, the stabilization, auto ISO, the exposure fine-tuning, the release mode and bracketing, daylight saving time, the flash's parts, the picture style, Active D-Lighting, HDR, the high ISO and long exposure noise reductions, vignette control, auto distortion control and the scene mode. | `makernote/nikon.rs` (for the rules), `makernote/nikon/block.rs`, `makernote/nikon/crop.rs` (for CropHiSpeed), `makernote/nikon/af_info2.rs` (for the AF-area mode), `makernote/nikon/picture_control.rs` (for the Picture Control), `makernote.rs` (for `Picture`), `metadata/camera.rs` (for `BodyFacts`), `metadata/camera_settings.rs` and the files of `metadata/camera_settings/`, `containers` (for `Ifd`), `error`, `io`, `rational`, `standard_tags` (for its text rule) |
| `src/formats/makernote/nikon/crop.rs` | The Nikon MakerNote's CropHiSpeed, and placing the focus point on a crop or, from the body's table, the points a record names and the table's whole layout. | `makernote/nikon.rs` (for the rules), `makernote/nikon/block.rs`, `makernote/nikon/metadata.rs` (for CropArea), `makernote/nikon/af_info2.rs` (for the record), `makernote/points.rs`, `error`, `metadata/focus.rs`, `geometry`, `io` |
| `src/formats/makernote/nikon/picture_control.rs` | The Nikon MakerNote's Picture Control record, read at the layout of each version measured files hold, each version at its one length: a record of another version or length gives no Picture Control. | `metadata/camera_settings/picture_style.rs` (for `PictureControl` and its parts), `text` (for `clean_lossy`), `rational` |
| `src/formats/makernote/nikon/af_info2.rs` | The Nikon MakerNote's AFInfo2, read at each version's offsets: the AF-area mode it records, the focus point and the points a DSLR's viewfinder shot names by number. | `makernote/points.rs`, `metadata/camera_settings/focusing.rs` (for `FocusAreaMode`), `metadata/focus.rs`, `geometry`, `io` |
| `src/formats/makernote/nikon/cipher.rs` | Nikon's stream cipher: where each version of ShotInfo, ColorBalance and LensData starts to be encrypted, the two key tables measured on files, the key found through them or from the file's own plain values, and a record, or a part of one, decrypted with it. | `makernote/nikon.rs` (for the tags and rules), `makernote/nikon/block.rs`, `makernote/nikon/metadata.rs` (for the serial number and the range), `makernote/nikon/lens_data.rs` (for the identity's place and the range's bytes), `makernote.rs` (for `Cipher`, in the fuzz entry), `error`, `io`, `metadata`, `rational` |
| `src/formats/makernote/nikon/lens_data.rs` | The Nikon MakerNote's LensData, read whole and decrypted with the file's key: the lens's identifier, an F-mount lens's identity checked against the plain range or a Z lens's number checked against Exif's focal length, and a Z lens's firmware. | `makernote/nikon.rs` (for the tag), `makernote/nikon/cipher.rs` (for the key and the version), `makernote.rs` (for `Cipher`), `metadata/lens.rs` (for `LensIdentifier` and `FirmwareVersion`), `rational` |
| `src/formats/makernote/nikon/menu_block.rs` | The menu block of a Z body's ShotInfo: the pairs of body and firmware whose block the notes measured, the gate (the firmware text, ShotInfo's version, the block's length) and the check (the block's copies of the image area, auto ISO and time zone against the plain tags), only the head and the block read and decrypted, each setting read into its `MenuItem` and named from tables written from the settings page and the roles page; the diffraction compensation as a camera setting, from the list's item; and the entry of its fuzz target. | `makernote/nikon.rs` (for the tag), `makernote/nikon/cipher.rs` (for the key and the version), `makernote/nikon/shot_info.rs` (for `le_u32`), `containers/tiff` (for `Ifd::head` and `Ifd::part`), `error`, `io`, `metadata/menu_settings.rs` |
| `src/formats/makernote/nikon/menu_settings.rs` | The Nikon MakerNote's plain record 0x004E, NikonSettings: its head and records checked against its length, each tag the notes on menu settings name read into its `MenuItem`, each code named for the body the Model names, from tables written from the settings page and the roles page; and the entry of its fuzz target. | `makernote/nikon.rs` (for the tag), `io` (for `ByteOrder`), `metadata/menu_settings.rs` |
| `src/formats/makernote/nikon/shot_info.rs` | The Nikon MakerNote's ShotInfo: the camera's roll, pitch and yaw, from the orientation record that an offset in the record's head points at, on the bodies whose files single out the offset's place, where ShotInfo carries the body's version. Only the head and the record are read, and decrypted with the file's key. | `makernote/nikon.rs` (for the tag), `makernote/nikon/cipher.rs` (for the key, the version and where the encryption starts), `containers`, `io`, `error`, `rational` |
| `src/formats/makernote/nikon/testing.rs` | Tests only: the MakerNote blocks, files and AFInfo2 records that the unit tests of several files of the Nikon MakerNote reader share. | `makernote/nikon.rs`, `makernote/nikon/block.rs`, `makernote/nikon/cipher.rs` (for the key), `containers`, `error`, `metadata/focus.rs`, `geometry`, `io`, `limits`, `metadata`, `standard_tags`, `preview_finder` (for `Candidate`), `testing`, `tests/support` |
| `src/formats/makernote/points.rs` | `PointTable` and its registry: the tables of a body's autofocus points, which no file records, found by Model through `find` and `layout`. | `metadata/focus.rs`, `geometry` |
| `src/formats/makernote/points/nikon_d600.rs` | The Nikon D600's table of autofocus points, with its layout code, bit order, and crop and JPEG windows. | `makernote/points.rs`, `metadata/focus.rs`, `geometry` |
| `src/formats/makernote/sony.rs` | The Sony MakerNote reader's `metadata`, which its side of the `Reader` trait calls, the numbers and the rules of the tags its parts read, and the picture's place in a burst or bracket. | the files of `makernote/sony/`, `makernote.rs` (for `Cipher` and `Picture`), `containers` (for the rules), `error`, `io`, `metadata`, `metadata/camera_settings/focusing.rs` (for `FocusMode`), `metadata/focus.rs`, `rational` (for the rules), `standard_tags` (for `Standard`) |
| `src/formats/makernote/sony/block.rs` | The Sony MakerNote's block, found and checked, and read once per file into a `MakerNote`, which implements the `Reader` trait: its layout, told by its first bytes, and its MakerNote IFD. | `makernote/sony.rs` (for `metadata`), `makernote.rs`, `containers`, `entries`, `error`, `io`, `limits`, `metadata`, `standard_tags` (for `Standard`) |
| `src/formats/makernote/sony/cipher.rs` | Sony's substitution cipher, its inverse built from the rule when the crate is compiled, and the list of MakerNote records Sony enciphers. | nothing |
| `src/formats/makernote/sony/focus.rs` | The focus point the Sony MakerNote records: the frame and the center from FocusLocation, or from FocusLocation2 where it gives none, and the area's size from FocusFrameSize. | `makernote/sony.rs` (for the rules), `makernote/sony/block.rs`, `containers` (for the rules), `error`, `geometry`, `io`, `metadata/focus.rs` |
| `src/formats/makernote/sony/lens.rs` | The lens's identifier and firmware from Sony's MakerNote: an E-mount lens's number and firmware from 0x940C, where 0x9050's or 0x9416's number agrees, else an A-mount lens's number from the plain 0xB027. | `makernote/sony.rs` (for the rules), `makernote.rs` (for `Cipher`), `containers`, `io`, `error`, `metadata/lens.rs` (for `LensIdentifier` and `FirmwareVersion`) |
| `src/formats/makernote/sony/record_9050.rs` | Sony's enciphered record 0x9050: each body's layout of it, by the Model, and the shutter count, whether the release was electronic, the APS-C capture setting and the E-mount lens's number, read at the layout's places where the record's own exposure time agrees with Exif's. | `makernote.rs` (for `Cipher`), `metadata/camera_settings/image_area.rs` (for `ApsCCapture`), `containers`, `io`, `error`, `rational` |
| `src/formats/makernote/sony/record_9401.rs` | Sony's enciphered record 0x9401: the place of its ISO setting at each version whose files check it, by the record's first byte, and the bodies that write each version, by the Model, and whether auto ISO was on, read where the setting agrees with Exif's ISO, or its bounds hold it, or, with no bounds, where the plain ExposureMode it is given names a mode in which the camera chooses the ISO. | `makernote.rs` (for `Cipher`), `containers`, `io`, `error` |
| `src/formats/makernote/sony/settings.rs` | The camera settings the Sony MakerNote records: the JPEG quality, the white balance, the electronic front curtain setting, the focus mode, the AF-area mode by the body's family, the stabilization, the exposure fine-tuning, the release mode and bracketing, the flash's source and compensation, the picture style, the D-Range Optimizer, Auto HDR, the high ISO, long exposure and multi-frame noise reductions, the three lens compensations and the scene; with the shutter used, from the electronic front curtain setting and what the record 0x9050 says of the release, and the raw compression Sony's own codes name. | `makernote/sony.rs` (for the rules), `makernote/sony/block.rs`, `makernote.rs` (for `Picture` and the color temperature bound), `metadata/camera_settings.rs` and the files of `metadata/camera_settings/`, `containers` (for `Ifd`), `error`, `geometry`, `io`, `raw_decoder` (for the SonyRawFileType of the first ARW files), `rational`, `standard_tags` (for `RawStorage` and its text rule) |
| `src/formats/makernote/sony/state.rs` | The camera's state from Sony's enciphered records: the temperature around the camera from 0x9402, on the bodies whose files check it, where the record's focus mode agrees with the plain one, and the camera's own from 0x9403, the battery level from 0x9406 and the shots since power-up from 0x9400, on the ILCE-7M2; each where the record starts with the byte its body's files write. | `makernote/sony.rs` (for the rules), `makernote.rs` (for `Cipher`), `containers`, `io`, `error` |
| `src/formats/makernote/sony/testing.rs` | Tests only: the Sony files, MakerNotes and settings, and the plain 0x9050 record, that the unit tests of several files of the Sony MakerNote reader share. | `makernote/sony.rs` (for the tags), `makernote/sony/block.rs` (for `MakerNote` and `read`), `containers`, `geometry`, `io`, `limits`, `metadata/camera_settings.rs` and the files of `metadata/camera_settings/`, `metadata/focus.rs`, `rational`, `testing`, `tests/support` |
| `src/formats/makernote/canon.rs` | The Canon MakerNote reader's `metadata`, which its side of the `Reader` trait and the CR3 reader call, the rules of the tags its parts read, and the serial number. | `makernote/canon/aspect.rs`, `makernote/canon/clock.rs`, `makernote/canon/focus.rs`, `makernote/canon/lens.rs`, `makernote/canon/processing.rs`, `makernote/canon/record.rs`, `makernote/canon/settings.rs`, `makernote/canon/state.rs`, `makernote.rs` (for `Picture`), `containers`, `error`, `io`, `metadata`, `metadata/camera.rs` (for the body's facts), `standard_tags` (for `Standard` and the text rules) |
| `src/formats/makernote/canon/aspect.rs` | The camera's aspect ratio from Canon's AspectInfo: the part of the picture that it keeps, and the image area, from the crop to APS-C or the format of the body's sensor. | `makernote.rs` (for `Picture`), `geometry`, `metadata/camera_settings/image_area.rs` |
| `src/formats/makernote/canon/block.rs` | The Canon MakerNote's IFD, read once per file into a `MakerNote`, which implements the `Reader` trait. A CR3's, which lies in a box, is not read into one. | `makernote.rs` (for the trait, the block and `Cipher`), `makernote/canon.rs` (for `metadata`), `containers`, `entries`, `error`, `io`, `limits`, `metadata`, `standard_tags` (for `Standard`) |
| `src/formats/makernote/canon/clock.rs` | How the camera's clock was set, from Canon's TimeInfo: its offset from UTC, which the times take where Exif has none, and daylight saving time. | `makernote/canon/record.rs` |
| `src/formats/makernote/canon/color_data.rs` | The levels and the white balance as shot of a CR2's raw data from Canon's ColorData, each number as recorded: the layouts of the public files, told by the version and the length. | `makernote/canon.rs` (for the rules), `containers`, `io`, `error` |
| `src/formats/makernote/canon/focus.rs` | The focus record of the Canon MakerNote, read once: the AF-area mode, and the areas in focus, placed in a frame of the picture's shape. | `makernote/canon.rs` (for the rules), `makernote/canon/record.rs`, `geometry`, `metadata/camera_settings/focusing.rs`, `metadata/focus.rs`, `containers`, `error`, `io` |
| `src/formats/makernote/canon/lens.rs` | The lens's identifier from Canon's MakerNote, an RF lens's from FileInfo and any other's from CameraSettings, and its focal lengths. | `makernote/canon/record.rs`, `metadata/lens.rs`, `rational` |
| `src/formats/makernote/canon/processing.rs` | How the camera processed the picture, from the Canon MakerNote, with the settings that Canon alone has: the Picture Style, the Auto Lighting Optimizer, Highlight tone priority, HDR Mode and HDR shooting, the noise reductions, the lens corrections with the Digital Lens Optimizer, Clarity, Dual Pixel RAW, anti-flicker shooting, the multiple exposure and the special scene mode. | `makernote/canon.rs` (for the rules), `makernote/canon/record.rs`, `metadata/camera_settings.rs` and the files of `metadata/camera_settings/`, `containers`, `error`, `io` |
| `src/formats/makernote/canon/raw_levels.rs` | The levels and the white balance's gains that the Canon MakerNote records, read when a CR2's raw data is and set on its mosaic: the black level of each color at its places and the one number to develop with, on the scale of the samples, the white level as recorded, and the gains from ColorData or the PowerShot G9's WBInfo, but for a multiple exposure. | `makernote/canon.rs` (for the rules), `makernote/canon/block.rs`, `makernote/canon/color_data.rs`, `makernote/canon/processing.rs` (for the multiple exposure), `makernote/canon/record.rs`, `makernote/canon/wb_info.rs`, `raw_decoder/gains.rs`, `raw_image/black_levels.rs`, `raw_image/cfa_pattern.rs`, `raw_image/mosaic.rs`, `containers`, `geometry`, `io`, `error` |
| `src/formats/makernote/canon/record.rs` | A record of the Canon MakerNote: a run of numbers read by their places, once its first number is its length. | `containers`, `error`, `io` |
| `src/formats/makernote/canon/sensor_info.rs` | The size of a CR2's raw data, and where the picture lies in it, from Canon's SensorInfo. | `makernote/canon.rs` (for the tag's rule), `makernote/canon/block.rs`, `makernote/canon/record.rs`, `standard_tags` (for the test of a crop), `containers`, `geometry`, `io`, `error` |
| `src/formats/makernote/canon/settings.rs` | The camera settings the Canon MakerNote records: the white balance, the shutter used, Adobe RGB where the standard tags leave the color space unnamed, the focus mode, AF fine-tune, the stabilization, auto ISO, the release mode, bracketing, the flash's source, control, sync and compensation, a raw file's size and a JPEG's quality. | `makernote/canon.rs` (for the rules), `makernote/canon/record.rs`, `makernote.rs` (for the color temperature bound and `Picture`), `metadata/camera_settings.rs` and the files of `metadata/camera_settings/`, `containers`, `error`, `io`, `rational` |
| `src/formats/makernote/canon/state.rs` | The camera's state from the Canon MakerNote: the camera's temperature, its roll and pitch, and the picture's place in a burst where the camera was in continuous drive. It has the shutter count too, which the CR3 reader asks for with a directory of the timed metadata: the place by the body's model, where the record's own temperature agrees. | `makernote/canon.rs` (for the rules), `makernote/canon/record.rs`, `metadata`, `metadata/camera_settings/shutter_release.rs`, `metadata/camera_state.rs`, `rational`, `containers`, `error`, `io` |
| `src/formats/makernote/canon/testing.rs` | Tests only: a MakerNote's directory and a record, read from memory, and the check of a list of codes, that the unit tests of several files of the Canon MakerNote reader share. | `makernote/canon.rs` (for the rules), `makernote/canon/record.rs`, `containers`, `formats/testing.rs`, `io`, `limits`, `tests/support` |
| `src/formats/makernote/canon/wb_info.rs` | The white balance as shot of the PowerShot G9, which writes no ColorData: the set of its WBInfo that ShotInfo's code of the white balance names. | `makernote/canon.rs` (for the rules), `makernote/canon/record.rs`, `makernote/canon/settings.rs` (for the code), `containers`, `io`, `error` |
| `src/formats/nef.rs` | The Nikon NEF reader: its claim of a file that is no picture, by Make, and its parse, the shared `parse_tiff` with the Nikon MakerNote reader; its previews are found by the shared finder over the whole tree, with the MakerNote's preview as its one extra candidate. | `formats.rs` (for `parse_tiff`), `makernote.rs` (for `Reader`), `makernote/nikon.rs`, `raw_decoder` (for `Maker`), `containers`, `io`, `format`, `limits`, `error` |
| `src/formats/nef/raw_layout.rs` | How a NEF lays its raw samples out: the size table of the NEF notes, as a function from the raw directory and the Model to a `Layout`; and `raw_size`, which keeps the E5700's small copy from standing in for its raw data. | `raw_decoder` (for `Layout`, `Packing`, `Words`, `RawDirectory` and the strips), `standard_tags` (for `Candidate` and the Model), `preview_finder` (for the PhotometricInterpretation codes), `containers`, `geometry`, `io`, `error` |
| `src/formats/nef/raw_pattern.rs` | The color filter array's pattern of the two Coolpix bodies whose CFAPattern tag is one row off, by the Model and the tag's value. | `raw_image/cfa_pattern.rs`, `geometry` |
| `src/formats/arw.rs` | The Sony ARW reader, for SRF, SR2 and ARQ files too: its claim of a file that is no picture, by Make, and its parse, the shared `parse_tiff` with the Sony MakerNote reader and SR2Private; its previews are found by the shared finder over the whole tree, with no candidate of its own. A DSLR-A100's raw data, which no directory describes, is found apart. | `arw/dslr_a100.rs`, `arw/raw_layout.rs`, `formats.rs` (for `parse_tiff`), `makernote.rs` (for `Reader`), `makernote/sony.rs`, `raw_source.rs`, `raw_decoder` (for `Maker`), `raw_decoder/sony_arw1.rs` (for the bit depth), `metadata/camera_settings/image_quality.rs` (for `RawCompression`), `containers`, `io`, `format`, `entries`, `limits`, `error` |
| `src/formats/arw/raw_layout.rs` | How an ARW, SRF, SR2 or ARQ file lays its raw samples out: the table of the ARW notes, as a function from the raw directory to a `Layout`; and `raw_size`, the size of the raw data where Sony records it apart from the directory: in lossless tiles, without their padding, and in the first ARW files, with every row. | `arw/minolta_block.rs`, `raw_decoder` (for `Layout`, `Packing`, `RawDirectory` and the strips), `preview_finder` (for the PhotometricInterpretation codes), `containers`, `io`, `error` |
| `src/formats/arw/minolta_block.rs` | The block in Minolta's form that Sony's first DSLRs write: the size of the sensor, the bits of a sample, the gains and the length of the raw data. | `containers`, `geometry`, `io`, `error` |
| `src/formats/arw/dslr_a100.rs` | What stands in for the raw directory a DSLR-A100's file lacks: the offset in IFD0 and the block in Minolta's form, checked against what the measured file says, as a `Stream`. | `arw.rs` (for the private pointer), `arw/minolta_block.rs`, `raw_decoder/sony_arw1.rs`, `raw_decoder/strips.rs`, `raw_image/cfa_pattern.rs`, `containers`, `geometry`, `io`, `error` |
| `src/formats/arw/encrypted_ifd.rs` | Sony's encrypted directory, the SR2SubIFD: where SR2Private says it is, its block read within the limits and decrypted, and its values by tag rule from the decrypted bytes alone. | `arw/keystream.rs`, `containers`, `io`, `limits`, `error` |
| `src/formats/arw/keystream.rs` | The keystream Sony encrypts that directory with, computed from its rule. | nothing |
| `src/formats/arw/raw_levels.rs` | The levels and the white balance's gains a Sony file records, read when the raw data is and set on its mosaic: the white level from the raw directory, the rest from the encrypted one, with the one rule that puts a level on the samples' scale. | `arw/encrypted_ifd.rs`, `raw_decoder/gains.rs`, `raw_decoder/sony_blocks/curve.rs`, `raw_image/black_levels.rs`, `raw_image/mosaic.rs`, `containers`, `geometry`, `io`, `limits`, `error` |
| `src/formats/jpeg.rs` | The JPEG reader: its claim by the first frame header, and its parse of the Exif segment, MakerNote, XMP packet, IIM block, previews and entries. | `picture` (for the metadata), `makernote.rs` (for the MakerNote and `Cipher`), `standard_tags`, `preview_finder`, `containers`, `io`, `format`, `preview`, `entries`, `geometry`, `orientation`, `limits`, `error` |
| `src/formats/dng.rs` | The DNG reader: its claim of a file that holds DNGVersion; the role of each directory, raw data or preview, by the specification's two tags; its parse of the previews, the standard tags, the MakerNote a converter kept, in the private data or under Exif's tag, and the entries, with a raw frame for each directory of raw data that gives its width and height, and the sizes of the first; and whether the raw data takes a reader of a newer version of the specification. | `formats.rs` (for `is_dng`), `preview_finder`, `standard_tags`, `raw_source.rs`, `raw_decoder` (for `Maker` and `RawDirectories`), `dng/private_data.rs`, `makernote.rs` (for the MakerNote, `Picture` and `Cipher`), `picture` (for the focus points that fit), `containers`, `io`, `format`, `entries`, `limits`, `error` |
| `src/formats/dng/private_data.rs` | Where the MakerNote that Adobe's converters keep in DNGPrivateData lies, with the byte order and the offset it had in the original raw file. | `makernote.rs` (for `MakerNoteBlock`), `containers`, `io`, `error` |
| `src/formats/dng/opcode_lists.rs` | The three opcode lists of a DNG, read when the raw data is and set on its image, of whichever kind: each opcode that is whole, and how many are missing. | `raw_image.rs`, `raw_image/opcode_list.rs`, `containers`, `io`, `error` |
| `src/formats/dng/raw_layout.rs` | How a DNG lays its raw samples out and in which order it stores them, told by the specification's tags alone, and whether the places of its pattern lie in a rectangular or a staggered grid. | `dng.rs` (for the codes of Compression), `raw_decoder.rs`, `raw_decoder/dng_pieces.rs` (for `DngLayout`) and its `places.rs` (for `Order`), `preview_finder.rs` (for the codes of PhotometricInterpretation), `raw_image/cfa_layout.rs`, `containers`, `geometry`, `io`, `error` |
| `src/formats/dng/raw_levels.rs` | What a DNG records that develops its raw data, read when the raw data is and set on its image, of whichever kind: the black and the white level of each sample of a pixel, or the specification's defaults, the active area, the layout of a mosaic's places and the gains, each counted from the corner of the grid. | `dng/raw_layout.rs` (for the layout), `raw_decoder.rs`, `raw_decoder/dng_pieces/curve.rs`, `raw_decoder/gains.rs`, `raw_decoder/pattern.rs`, `standard_tags` (for the active area), `raw_image.rs`, `raw_image/black_levels.rs`, `raw_image/cfa_pattern.rs`, `raw_image/white_balance_gains.rs`, `containers`, `geometry`, `io`, `rational`, `error` |
| `src/formats/cr2.rs` | The CR2 reader: its claim by Canon's header; the directory of the raw data, and the header of the JPEG in it; the directory of a second raw image, in a Dual Pixel RAW file; and its parse of the JPEG previews, with the large thumbnail that some files keep behind the picture, the small picture of the sensor's values, the standard tags, the values of Canon's MakerNote, the XMP packet, the IIM block, the entries and the two sizes. | `formats.rs` (for the header's test, `is_dng` and the reads of XMP and IIM), `preview_finder`, `standard_tags`, `raw_source.rs`, `raw_decoder` (for `Maker`, `RawDirectory` and `RawDirectories`), `makernote.rs` (for `Cipher`, `Picture` and `Reader`), `makernote/canon.rs`, `containers`, `io`, `format`, `preview`, `metadata/camera_settings/image_quality.rs` (for `RawCompression`), `entries`, `limits`, `error` |
| `src/formats/cr2/raw_layout.rs` | How a CR2 lays its raw samples out: a mosaic or a small raw, by the components, the sampling and the bits that the header of its lossless JPEG gives; and the errors of headers that give no samples. | `raw_decoder` (for `Layout` and `RawDirectory`), `raw_decoder/lossless_jpeg.rs` and its `rows.rs`, `raw_decoder/strips.rs`, `io`, `error` |
| `src/formats/cr3.rs` | The CR3 reader: its claim by the brand and the version text; Canon's boxes that hold boxes, for the box container; and its parse of the previews, the entries of the four directories that boxes hold and of those in the timed metadata, the standard tags of the four, what Canon's MakerNote adds, the shutter count that the timed metadata has, the XMP packet and the two sizes. | `cr3/pictures.rs`, `cr3/raw_track.rs`, `cr3/timed.rs`, `raw_source.rs`, `standard_tags`, `preview_finder`, `makernote.rs` (for `Cipher`), `makernote/canon.rs`, `formats.rs` (for the XMP read), `containers`, `box_types`, `file_box`, `io`, `format`, `entries`, `raw_frame`, `xmp`, `limits`, `error` |
| `src/formats/cr3/pictures.rs` | Where the JPEGs of a CR3 may lie: the thumbnail, the preview and the full-size picture, as candidates for the preview finder. | `cr3.rs` (for Canon's box), `cr3/tracks.rs`, `preview_finder` (for `Candidate`), `box_types`, `file_box`, `io`, `error` |
| `src/formats/cr3/raw_track.rs` | The full-size raw image of a CR3: its raw frame, where its size holds the whole picture, whether its compression loses anything, and the refusal that names it. | `cr3/tracks.rs`, `raw_decoder` (for the errors), `raw_frame`, `box_types`, `file_box`, `geometry`, `metadata/camera_settings/image_quality.rs` (for `RawCompression`), `io`, `error` |
| `src/formats/cr3/timed.rs` | The timed metadata of a CR3, a run of records in a track of its own: which TIFF structures its records hold, and the name of each one's directory. | `cr3/tracks.rs`, `containers`, `box_types`, `file_box`, `entries` (for `Directory`), `io`, `limits`, `error` |
| `src/formats/cr3/tracks.rs` | The tracks of a CR3: how the data of each is coded, and where its first sample lies, by either form of the standard's tables. | `cr3.rs` (for the `moov` box), `box_types`, `file_box`, `io`, `error` |
| `src/formats/tiff.rs` | The TIFF reader: its claim of a TIFF picture by `is_picture`, whatever its Make, and its parse of the MakerNote, standard tags, XMP packet, IIM block, previews and entries, the picture's size its first IFD's, and the picture and the thumbnail as previews of pixels when they are uncompressed 8-bit RGB. | `formats.rs` (for `is_picture` and the XMP and IIM reads), `picture` (for the metadata), `makernote.rs` (for the MakerNote and `Cipher`), `standard_tags`, `preview_finder`, `containers`, `io`, `format`, `entries`, `limits`, `error` |
| `src/formats/picture.rs` | What the picture formats, JPEG and TIFF, share: the metadata of a file whose pixels are the picture, with its own size, no raw values, and the focus points kept only when their frame has its shape. | `makernote.rs` (for `MakerNote`, `Picture` and `Cipher`), `standard_tags` (for `Standard`), `io`, `metadata`, `metadata/camera_settings.rs` (for `CameraSettings`, to clear the raw values), `geometry`, `error` |

### The containers

| File | Holds | May depend on |
|---|---|---|
| `src/io.rs` | `Source`, the one checked reader, with bounded reads, a block cache and a read served from it when it can be; `SharedReader`, which locks a shared source for each read alone, for the decoding of raw data; and `within`, the same check on a range of a reader's own. | `error` |
| `src/containers.rs` | The containers, file structures that several formats share, and `Structure`, a file's structure as the container its first bytes name reads it. | `io`, `error`, `limits`, `file_box`, `containers/boxes.rs`, `containers/jpeg`, `containers/tiff` |
| `src/containers/tiff.rs` | The TIFF container's face to the crate: the re-exports of what the format modules use. | — |
| `src/containers/tiff/block.rs` | `Block`: the base a TIFF structure's offsets count from and the bounds it may use, with the one conversion of an offset to a position. | `io` |
| `src/containers/tiff/header.rs` | The TIFF header: the byte order, the form, `Form`, which says how wide offsets and counts are, and the offset of IFD0, read at the base of a block. Only a file's own structure may have the 64-bit form. | `io`, `error`, `containers/tiff/block.rs` |
| `src/containers/tiff/ifd.rs` | TIFF IFDs: their entries, checked against the block they are read in, and the readers of their values by tag rule and by tag number. | `io`, `error`, `limits`, `containers/tiff/block.rs`, `containers/tiff/field_type.rs`, `containers/tiff/rule.rs` |
| `src/containers/tiff/rule.rs` | Tag rules: `Rule` and `Held`, a tag's number and the field types its value may have, in a shape that sets its count. | `rational`, `io`, `containers/tiff/field_type.rs` |
| `src/containers/tiff/tags.rs` | The TIFF and Exif tags the crate reads, each documented for what a reader does with it, its number taken from `tags`. | `tags` |
| `src/containers/tiff/field_type.rs` | `FieldType`: the one table of the TIFF field types, each with its code, size and name. | — |
| `src/containers/tiff/walk.rs` | The IFD walk inside a block: it follows the links from IFD0 and returns every IFD it finds as a `Tree`, with each link it did not follow, bounded on any input. | `io`, `error`, `limits`, `containers/tiff/block.rs`, `containers/tiff/field_type.rs`, `containers/tiff/header.rs`, `containers/tiff/ifd.rs`, `containers/tiff/rule.rs` (for `Held`), `containers/tiff/tags.rs` |
| `src/containers/jpeg.rs` | The JPEG container: one walk over a stream's marker segments, the probe that sizes a preview and the walk over a JPEG file, or over one inside another file, which keeps its first frame header, its first Exif, XMP and MPF segments, and every APP13 segment of Photoshop's image resources. | `io`, `error`, `limits`, `containers/tiff` (for `Block`) |
| `src/containers/jpeg/mpf.rs` | The MPF index of a JPEG file: where the large thumbnails the file holds after its first image lie, the first of each class. | `io`, `error`, `limits`, `containers/tiff` |
| `src/containers/photoshop.rs` | Photoshop's image resources, which a JPEG file's APP13 segments and a TIFF file's tag 0x8649 hold: the walk over the list that finds resource 1028, the IIM block, the first where two are found, and passes every other resource by. | `error` |
| `src/containers/boxes.rs` | The box container: the walk over the boxes of a file whose brand a format reads, in the three forms of a size, bounded on any input; the standard's boxes that hold boxes; and `Brand` and `Holder`, by which a format adds its maker's. | `box_types`, `file_box`, `io`, `error`, `limits` |

### The values

| File | Holds | May depend on |
|---|---|---|
| `src/error.rs` | `Error`, `ErrorKind` and `Result`: what can go wrong, by category and byte offset, and `skip_damage`, which turns damage in the file into `None`. | — |
| `src/value_error.rs` | `ValueError`: why a function refused its arguments, one variant per rule, each with a lowercase text that `Display` writes. | — |
| `src/limits.rs` | `Limits`: the caps on what a file can make the library walk or allocate. | — |
| `src/orientation.rs` | `Orientation`: what a viewer must do to the stored pixels to show the image upright, from the Exif tag's eight values. | — |
| `src/geometry.rs` | `Size`, `Point` and `Rectangle`, in pixels as stored: a width and height, a position from the left and top, a corner with a size, whether two sizes have one shape, and whether a rectangle lies in a grid. | — |
| `src/text.rs` | The rules of text that values in several folders share: a text cleaned, cut at its first NUL with the spaces at either end dropped, from a `str` or from bytes; and XML's white space. | — |
| `src/datetime.rs` | `DateTime`: the time a camera's clock showed, always a real date and time, with the fraction of a second and the UTC offset when recorded; read from Exif's texts, GPS's fields, an XMP date or IIM's date and time. | `value_error`, `text` (for `trim` and XML's white space) |
| `src/rational.rs` | `Rational` and `SignedRational`: a fraction exactly as the file stored it, with its reduction to lowest terms and its value as a decimal. | `value_error` |
| `src/rational/display.rs` | `ExposureTimeDisplay` and `EvDisplay`: an exposure time and a number of EV as a person reads them. `Rational::display_exposure_time` gives the first, and `Rational::display_ev` and `SignedRational::display_ev` the second. | `rational` |
| `src/metadata.rs` | `Metadata`: what the camera recorded about a picture, as records and an orientation that are always there, and values that are optional, each set without a file through a `with_…` method. | the files of `metadata/`, `datetime`, `geometry`, `iim`, `orientation`, `xmp` |
| `src/metadata/authorship.rs` | `Authorship`: who made a picture and what they wrote about it, seven texts as the file records them, each optional, built through `with_…` methods. | — |
| `src/metadata/camera.rs` | `Camera` and `Make`: the camera body a picture was taken with, as the file names it, every value optional, built through `with_…` methods; and raw-files' table of bodies, with each one's name and, for some, its sensor format and whether it offers raw sizes. | `metadata/camera_settings/image_area.rs` (for `ImageArea`) |
| `src/metadata/camera_settings.rs` | `CameraSettings`: how the camera was set for a picture, every value optional. | the files of `metadata/camera_settings/`, `rational` |
| `src/metadata/camera_settings/white_balance.rs` | `WhiteBalance`, `WhiteBalanceFineTune`, `WhiteBalanceMode` and `FluorescentLamp`: the white balance the camera was set to, with its mode, color temperature, fine-tuning, preset slot and kind of fluorescent lamp. | `rational` |
| `src/metadata/camera_settings/flash.rs` | `Flash`, `FlashMode`, `FlashSource`, `FlashControl` and `FlashSync`: the flash, whether it fired and how it was set. | `rational` |
| `src/metadata/camera_settings/focusing.rs` | `FocusMode`, `FocusAreaMode` and `AfFineTune`: how the camera focused, by hand or in which autofocus mode, how it chose its points, and the correction of where the autofocus lands. | — |
| `src/metadata/camera_settings/stabilization.rs` | `Stabilization` and `StabilizationMode`: the camera's image stabilization, whether it was on, and its mode. | — |
| `src/metadata/camera_settings/exposure_control.rs` | `ExposureProgram` and `MeteringMode`: how the camera chose the exposure and how it metered the light. | — |
| `src/metadata/camera_settings/shutter_release.rs` | `Shutter`, `ReleaseMode` and `Bracketing`: the shutter that took a picture, how it was released, and the bracketed series a picture is one of. | — |
| `src/metadata/camera_settings/image_area.rs` | `ImageArea` and `ApsCCapture`: the part of the sensor a picture uses, and Sony's APS-C capture setting. | — |
| `src/metadata/camera_settings/image_quality.rs` | `RawImageSize`, `RawCompression`, `JpegQuality`, `JpegCompression` and `ColorSpace`: the raw size and compression, the JPEG quality and compression, and the color space the camera was set to. | — |
| `src/metadata/camera_settings/exif_processing.rs` | `Contrast`, `Saturation`, `Sharpness`, `SceneCaptureType` and `GainControl`: how the camera processed a picture, as Exif's tags name it. | — |
| `src/metadata/camera_settings/picture_style.rs` | `PictureStyle`, `PictureControl` and its parts, `SonyPictureStyle`, `CreativeStyle` and `CreativeLook`, and `CanonPictureStyle` and its parts: the picture style, under its maker's own name. | `rational` |
| `src/metadata/camera_settings/dynamic_range_optimization.rs` | `DynamicRangeOptimization`, `ActiveDLighting`, `DRangeOptimizer` and `AutoLightingOptimizer`: how the camera optimized the picture's dynamic range, under its maker's own name; and Canon's `HighlightTonePriority`. | — |
| `src/metadata/camera_settings/high_dynamic_range.rs` | `HighDynamicRange`, `Hdr`, `AutoHdr` and `CanonHdrMode`, with their parts: whether the camera combined exposures into one picture, and how, under its maker's own name. | `rational` |
| `src/metadata/camera_settings/multiple_exposure.rs` | `MultipleExposure` and `MultipleExposureBlendMode`: a picture that the camera merged from several exposures, and how. | — |
| `src/metadata/camera_settings/noise_reduction.rs` | `HighIsoNoiseReduction` and `LongExposureNoiseReduction`: how strongly the camera reduced the noise of pictures taken at high sensitivities, and whether it reduced that of long exposures. | — |
| `src/metadata/camera_settings/lens_corrections.rs` | `VignettingCorrection`, `VignetteControl`, `DistortionCorrection`, `AutoDistortionControl`, `ChromaticAberrationCorrection`, `LensCompensation` and `LensAberrationCorrection`: the corrections the camera made for its lens, each under its maker's own name; and Canon's `DigitalLensOptimizer`. | — |
| `src/metadata/camera_settings/scene.rs` | `Scene`, `SceneSelection` and `SpecialSceneMode`: the scene the camera was set for, under its maker's own name. | — |
| `src/metadata/camera_settings/testing.rs` | Tests only: the white balance, the HDR and the Picture Control with every part set, and the Picture Control value in steps, that the unit tests of `metadata/camera_settings.rs` and of the files of its folder share. | `metadata/camera_settings/white_balance.rs`, `metadata/camera_settings/picture_style.rs`, `metadata/camera_settings/high_dynamic_range.rs`, `rational`, `testing` |
| `src/metadata/camera_state.rs` | `CameraState`: the state the camera was in when it took a picture, such as how many times it had released its shutter, every value optional, built through `with_…` methods. | `rational` |
| `src/metadata/exposure.rs` | `Exposure` and `SubjectDistance`: the picture's sensitivity, exposure time, f-number, focal length and exposure bias, and how far away its subject was, every value optional, built through `with_…` methods. | `rational` |
| `src/metadata/focus.rs` | `Focus`, `FocusPoints`, `FocusLayout` and `PlacedFocusLayout`, with their parts: where the camera's autofocus aimed, the points it used and the body's layout of points, in the table's frame and placed on the picture. | `geometry`, `orientation`, `value_error` |
| `src/metadata/lens.rs` | `Lens`, `LensIdentifier` and `FirmwareVersion`: the lens a picture was taken with, as the file describes it, every value optional, built through `with_…` methods; the identifier that says which lens it is, and its firmware's version; and raw-files' table of lenses, with each one's maker and name. | `metadata/camera.rs` (for `Make`), `rational` |
| `src/metadata/location.rs` | `Location`, `Latitude`, `Longitude`, `Altitude`, `Direction` and `North`: where a picture was taken, as the file records it, built through checked constructors. | `datetime`, `rational`, `value_error` |
| `src/metadata/menu_settings.rs` | `MenuSettings`, `MenuSetting`, `MenuSettingOrigin`, `MenuItem` and `Menu`: the settings of a camera's menus, one per item, each the number the file records, the place of the file it comes from and its name in the maker's words, in the order of the notes on menu settings; built through `with_setting`. | — |
| `src/preview.rs` | `Preview` and `PreviewFormat`: one preview in a file, with its byte range, size, format and orientation, which formats are ready to show, and the choice among those previews by size. | `geometry`, `orientation` |
| `src/raw_frame.rs` | `RawFrame`: one of the raw images a file holds of one scene, with its size and the directory that describes it. | `entries` (for `Directory`), `geometry` |
| `src/raw_image.rs` | `RawImage`: the samples a file stores as its raw data, with what the file says about them, as a mosaic, linear raw, monochrome or YCbCr; and the tests its kinds share, of a rectangle in it, a white level and the gains. | the files of `raw_image/`, `geometry`, `value_error` |
| `src/raw_image/samples.rs` | `Samples`: the samples of a raw image in a vector of their kind, and the check that they fill a grid. | `geometry`, `value_error` |
| `src/raw_image/plane.rs` | `Plane`: one grid of samples with its size. | `raw_image/samples.rs`, `geometry`, `value_error` |
| `src/raw_image/tile.rs` | `Tile`: the few values that repeat over a grid, for the types that hold one. | `geometry`, `value_error` |
| `src/raw_image/cfa_pattern.rs` | `CfaPattern` and `CfaColor`: the color filter array's tile, and the color of any place of the grid. | `raw_image/tile.rs`, `geometry`, `value_error` |
| `src/raw_image/cfa_layout.rs` | `CfaLayout`: whether the places of a mosaic lie in a rectangular grid or a staggered one. | — |
| `src/raw_image/black_levels.rs` | `BlackLevels`: the black level at each place of the grid, as a tile with a difference for each column and row, and the largest of an area. | `raw_image/tile.rs`, `geometry`, `value_error` |
| `src/raw_image/white_balance_gains.rs` | `WhiteBalanceGains`: the gain of each color, which balances the white. | `raw_image/cfa_pattern.rs`, `value_error` |
| `src/raw_image/opcode_list.rs` | `OpcodeList`, `Opcode`, `OpcodeKind` and `OpcodeStage`: the steps of processing a DNG asks a reader to do, by when to do them; and the three lists of an image. | `raw_image/opcode_parameters.rs` |
| `src/raw_image/opcode_parameters.rs` | `OpcodeParameters` and the type of each kind but `GainMap`, with `OpcodeArea`: the parameters of an opcode, read from its bytes. | `raw_image/opcode_list.rs`, `raw_image/gain_map.rs`, `geometry` |
| `src/raw_image/gain_map.rs` | `GainMap`: a small grid of gains against shading, and the gain it gives a sample. | `raw_image/opcode_parameters.rs`, `geometry` |
| `src/raw_image/raw_damage.rs` | `RawDamage`: how many samples the decoder knows to be lost, and where in the file the damage starts. | `value_error` |
| `src/raw_image/mosaic.rs` | `Mosaic`: the samples behind a color filter array, with the depth, pattern, layout, active area, crop, levels, gains, opcode lists and damage. | `raw_image.rs`, `raw_image/balanced_mosaic.rs`, `raw_image/samples.rs`, `raw_image/cfa_layout.rs`, `raw_image/cfa_pattern.rs`, `raw_image/black_levels.rs`, `raw_image/opcode_list.rs`, `raw_image/white_balance_gains.rs`, `raw_image/raw_damage.rs`, `geometry`, `limits`, `value_error` |
| `src/raw_image/linear_raw.rs` | `LinearRaw`: every color at each pixel, linear, with the depth, colors, active area, crop, levels, gains, opcode lists and damage. | `raw_image.rs`, `raw_image/samples.rs`, `raw_image/cfa_pattern.rs`, `raw_image/black_levels.rs`, `raw_image/opcode_list.rs`, `raw_image/white_balance_gains.rs`, `raw_image/raw_damage.rs`, `geometry`, `value_error` |
| `src/raw_image/monochrome.rs` | `Monochrome`: one sample a pixel with no color filter, with the depth, active area, crop, levels, opcode lists and damage. | `raw_image.rs`, `raw_image/samples.rs`, `raw_image/black_levels.rs`, `raw_image/opcode_list.rs`, `raw_image/raw_damage.rs`, `geometry`, `value_error` |
| `src/raw_image/balanced_mosaic.rs` | `BalancedMosaic`: a mosaic made ready for a demosaic algorithm, and the arithmetic that makes it: black removed, scaled to white, each color multiplied by its gain. | `raw_image/mosaic.rs`, `raw_image/samples.rs`, `raw_image/cfa_layout.rs`, `raw_image/cfa_pattern.rs`, `raw_image/white_balance_gains.rs`, `raw_image/raw_damage.rs`, `geometry`, `limits`, `value_error` |
| `src/raw_image/ycbcr.rs` | `YCbCr` and `ChromaSubsampling`: a raw image the camera already demosaiced, as a plane of luma and two smaller ones of chroma, with the number of no color. | `raw_image.rs`, `raw_image/plane.rs`, `raw_image/raw_damage.rs`, `geometry`, `value_error` |
| `src/entries.rs` | `Directory`, `Entry`, `Value` and `Entries`: the raw view, every entry of every TIFF directory a file holds, as recorded, with its value decoded on request, and each directory left out as a `SkippedDirectory`. | `containers`, `io`, `error`, `rational`, `text` (for `clean_lossy`) |
| `src/entries/display.rs` | `ValueDisplay`: the short form of a `Value` that `Value::display` gives, cut after a few values. | `entries`, `text` (for `trim`) |
| `src/entries/names.rs` | The name of an entry's tag, from the table of `tags` for its kind of directory. | `entries`, `tags` |
| `src/entries/skipped.rs` | `SkippedDirectory`: a directory a file links to that could not be read, with the link and the cause; and what a reader found where one of its own links leads. | `entries`, `error` |
| `src/tags.rs` | `tags`: a constant for each tag `Entry::name` has a name for, one module per kind of directory, each row giving the constant and its name at once. | — |
| `src/xmp.rs` | `Xmp`, `XmpProperty`, `XmpValue`, `XmpForm` and `XmpArrayKind`: every property of an XMP packet in XMP Part 1's data model, each named by namespace URI and local name, built through `with_…` methods or read from a packet's bytes; the rating and the label read from it, and its IPTC Core values kept beside its properties. | `namespaces`, `xmp/rating.rs`, `iptc_core`, `xmp/xml.rs`, `xmp/rdf.rs`, `xmp/iptc_core.rs`, `error`, `limits`, `text` (for `clean`) |
| `src/xmp/iptc_core.rs` | IPTC Core's values read from a packet's properties, each from its property alone: a text, a list, a language alternative, the contact info's structure or a date. | `xmp`, `iptc_core`, `datetime`, `namespaces`, `text` (for `clean`) |
| `src/xmp/rating.rs` | `Rating`: the rating XMP records, rejected, unrated or a number of stars kept as written, and its read from `xmp:Rating`'s text. | `rational`, `value_error`, `text` (for XML's white space) |
| `src/xmp/rdf.rs` | The RDF walk: the properties of a packet read from the XML reader's tree by XMP Part 1's rules, a property that breaks them left out, every value counted against the cap. | `xmp`, `xmp/xml.rs`, `namespaces`, `error`, `limits` |
| `src/xmp/xml.rs` | The XML reader: the part of XML that XMP packets use, read into a tree of elements, attributes and text with each name's namespace resolved, iterative and bounded in depth. | `error`, `limits`, `namespaces`, `text` (for XML's white space) |
| `src/iim.rs` | `Iim`, `IimDataset` and `IimKey`: every dataset of an IPTC block, each with its key, IIM 4.2's two numbers, and its bytes, in the block's order, read from the block's bytes or built through `with_dataset`; its IPTC Core values kept beside its datasets. | `datasets`, `error`, `limits`, `iptc_core`, `iim/iptc_core.rs` |
| `src/iim/iptc_core.rs` | IPTC Core's values read from a block's datasets, each from the dataset IPTC 2025.1 names: a text, a list, a language alternative of one text, the two references' fields, or the date and time. | `iim`, `datasets`, `iptc_core`, `datetime`, `text` (for `clean` and `clean_lossy`) |
| `src/datasets.rs` | `datasets`: the keys of the IIM datasets raw-files reads, the one that declares the character set and those of IPTC Core, one constant each, under the name IIM 4.2 gives it. | `iim` (for `IimKey`) |
| `src/iptc_core.rs` | `IptcCore`, `CreatorContactInfo`, `LanguageAlternative` and its iterator: the IPTC Photo Metadata Standard's Core properties under the IPTC's names, from one source, each built through `with_…` methods. | `datetime` |
| `src/namespaces.rs` | `namespaces`: the URIs of the XMP namespaces of the rating, the label, IPTC Core and the qualifiers `xml:lang` and `rdf:type`, one constant each, cited to its standard. | — |
| `src/box_types.rs` | `box_types`: a constant for each type of box raw-files looks for: the standard's, Canon's, and the extended types, of 16 bytes. | `file_box` |
| `src/format.rs` | `Format`: the camera file formats the library reads, NEF, ARW, JPEG, TIFF, DNG, CR3 and CR2, with their names, extensions and whether each holds raw data. | — |
| `src/file_box.rs` | `FileBox`, one box of a file built from boxes, with its place, its payload's and the boxes inside it; and `BoxType`, its type, of four characters or of 16 bytes. | — |

### The tests

| File | Holds | May depend on |
|---|---|---|
| `src/testing.rs` | Tests only: a reader that fails past the first cached block, the checks of an enum's names and order, values the tests build from, a fraction of each sign and a Z lens among them, and a page of the format notes, for the tests of a table of names. | `metadata/camera.rs` (for `Make`), `metadata/focus.rs`, `geometry`, `io`, `metadata/lens.rs`, `rational` |
| `tests/support/mod.rs` | For the integration tests: the module that gathers the helpers of `tests/support/`, with the size and fraction conversions that the tests of every format use. | the files of `tests/support/`, the library |
| `tests/support/tiff_builder.rs` | The fixture builder: small TIFF files described in code, with any rule broken on purpose, in either byte order or both, and in either form of TIFF, for unit and integration tests. | — (`std` only) |
| `tests/support/tiff_picture.rs` | A TIFF picture laid out as the Exif standard's sample uncompressed file, with its thumbnail, under any Make, for unit and integration tests. | `tests/support/tiff_builder.rs` (`std` only) |
| `tests/support/jpeg_stub.rs` | The stub JPEG: a small well-formed stream with a chosen frame header and no image, and the baseline stub that built files hold as previews, for unit and integration tests. | — (`std` only) |
| `tests/support/jpeg_builder.rs` | The JPEG file builder: segments, Exif, XMP and Photoshop's among them, the stub as main image, an MPF index and the images after it, with where each part landed. | `tests/support/jpeg_stub.rs`, `tests/support/tiff_builder.rs` (for `Order`) (`std` only) |
| `tests/support/jpeg_files.rs` | Whole JPEG files: plain, Exif, padded, and Nikon and Sony camera layouts with their MakerNotes, for the JPEG reader's, robustness and fuzz-seed tests. | `tests/support/jpeg_builder.rs`, `tests/support/jpeg_stub.rs`, `tests/support/tiff_builder.rs`, `tests/support/nef.rs`, `tests/support/arw.rs` |
| `tests/support/nef.rs` | For the integration tests: files laid out like the NEF files of a Z 9, D300, Z6III and D1H, and the Nikon MakerNote builder. | `tests/support/tiff_builder.rs`, `tests/support/jpeg_stub.rs` |
| `tests/support/nikon_tiff.rs` | For the integration tests: a Nikon camera's TIFF picture, the Exif standard's sample with a Nikon MakerNote that holds a small JPEG, an AFInfo2 and JPEG settings, for the TIFF reader's and fuzz-seed tests. | `tests/support/tiff_picture.rs`, `tests/support/nef.rs`, `tests/support/jpeg_stub.rs`, `tests/support/tiff_builder.rs` |
| `tests/support/dng.rs` | For the integration tests: a small DNG laid out as Adobe's converter lays one out, with a preview of pixels, a JPEG one, raw data and a larger enhanced image. | `tests/support/tiff_builder.rs`, `tests/support/jpeg_stub.rs` |
| `tests/support/far.rs` | For the integration tests: a reader of a built file in the 64-bit form of TIFF that makes up the bytes of a hole after its header, so that the rest lies past 4 GiB. | — (`std` only) |
| `tests/support/raw_dng.rs` | For the integration tests: tiny DNG files of a mosaic, as lossless JPEG in streams of any shape or uncompressed in samples of any depth, cut into strips or tiles, in every order the specification has, in either form of TIFF, with any tag changed. | `tests/support/lossless_jpeg.rs`, `tests/support/tiff_builder.rs` |
| `tests/support/arw.rs` | For the integration tests: files laid out like each generation of Sony's RAW family, ARW 4 to the A100's ARW 1.0, with stub JPEGs. | `tests/support/tiff_builder.rs`, `tests/support/jpeg_stub.rs` |
| `tests/support/nikon_codes.rs` | For the integration tests: an encoder of Nikon's compressed raw data, with a list of the codes of its own, and the MakerNote block that goes with the data. | `tests/support/tiff_builder.rs` |
| `tests/support/lossless_jpeg.rs` | A writer of lossless JPEG streams, a bit at a time, and the samples each of Sony's tiles codes of an image, with every predictor and restarts, for unit and integration tests. | — (`std` only) |
| `tests/support/high_efficiency.rs` | For the integration tests: a writer of small streams of Nikon's High Efficiency raw data from quantization indices, in any way of coding, with any length or number of a precinct or a packet wrong on purpose, and where each part starts. The fuzz seeds come from it too. | — (`std` only) |
| `tests/support/packed.rs` | For the integration tests: a packer of samples of 12 and 14 bits, a bit at a time, and the built file of each form. | `tests/support/built_raw.rs`, `tests/support/tiff_builder.rs` |
| `tests/support/sony_arw1.rs` | For the integration tests: an encoder of the raw data of the first ARW files, a bit at a time, the block in Minolta's form, and a DSLR-A100's file. | `tests/support/built_raw.rs`, `tests/support/sony_private.rs`, `tests/support/tiff_builder.rs` |
| `tests/support/sony_blocks.rs` | For the integration tests: an encoder of Sony's lossy compressed raw data, and the sample each code stands for, worked out apart from the decoder. | — |
| `tests/support/built_raw.rs` | For the integration tests: tiny Nikon and Sony files whose raw data is as small as a test needs, with any tag of the raw directory or the MakerNote changed, and Sony's private and encrypted directories. | `tests/support/tiff_builder.rs`, `tests/support/sony_arw1.rs`, `tests/support/sony_private.rs` |
| `tests/support/canon.rs` | Three Canon MakerNotes, of a body with an RF lens, of an early DSLR and of a compact, and the records they are made of. | `tests/support/tiff_builder.rs` |
| `tests/support/canon_files.rs` | For the integration tests: a whole file of each kind that holds a Canon MakerNote, built around one: a JPEG, a TIFF picture, two DNG files, a CR2 and a CR3. | `tests/support/canon.rs`, `tests/support/cr2.rs`, `tests/support/cr3.rs`, `tests/support/dng.rs`, `tests/support/jpeg_builder.rs`, `tests/support/tiff_builder.rs`, `tests/support/tiff_picture.rs` |
| `tests/support/cr2.rs` | A builder of small CR2 files, with every part open for a test to change: one with a large thumbnail behind its JPEG picture, and one without. | `tests/support/canon.rs`, `tests/support/jpeg_builder.rs`, `tests/support/jpeg_stub.rs`, `tests/support/lossless_jpeg.rs`, `tests/support/tiff_builder.rs` |
| `tests/support/cr3.rs` | A builder of files built from boxes, with any rule of a box broken, and two small CR3 files: one with JPEG pictures and one with HEVC. | `tests/support/jpeg_stub.rs`, `tests/support/tiff_builder.rs` |
| `tests/support/samples.rs` | For the integration tests: where the downloaded samples of `tests/samples.tsv` are found, the types of the tables of expected values, the checks against them for a sample or a committed fixture, and the check that a format's tables name the files the list names. | the library, `tests/support/fixtures.rs` |
| `tests/support/sony_private.rs` | For the integration tests: Sony's private directory and its encrypted one, with a keystream written from the notes apart from the reader's. | `tests/support/tiff_builder.rs` |
| `tests/support/iim_blocks.rs` | IIM blocks and lists of Photoshop's image resources built in code: one block in the shape editors write, one of every dataset IPTC Core reads, one with no character set declared, and resource lists holding them, for the fuzz seeds and the tests. | — (`std` only) |
| `tests/support/xmp_packets.rs` | XMP packets built in code: one of each form of value, one of the XML features the reader reads, and three in the shapes of a Z 9's packet, a darktable sidecar and a Lightroom packet, for the fuzz seeds and the tests. | — (`std` only) |
| `tests/support/fixtures.rs` | For the integration tests: where the committed files of `tests/fixtures/` are found and read, a missing one being a failure. | — (`std` only) |
| `tests/fixtures/` | Real camera files of my own, stripped of their pixels and personal fields, which `tests/fixtures/README.md` lists. | — |
| `tests/tiff_builder.rs` | Tests only: the TIFF fixture builder, checked from outside the crate; its only tests. | `tests/support` |
| `tests/samples.rs` | Tests only: the helpers of `tests/support/samples.rs` that need no sample file: the collector, the require switch and the tiers. | `tests/support` |
| `tests/jpeg_stub.rs` | Tests only: the stub JPEG, checked from outside the crate. | `tests/support` |
| `tests/jpeg_builder.rs` | Tests only: the JPEG file builder, checked from outside the crate: its layout, the positions it reports and the MPF index it writes. | `tests/support` |
| `tests/open.rs` | Tests only: opening files through the public API: detection, limits, errors, `Send`, and authorship, camera and location built by hand against what opening reads. | `tests/support` |
| `tests/embedded_iim.rs` | Tests only: the IIM block a NEF, ARW, DNG or JPEG file embeds, through the public API: the two tags of a TIFF file and their types, a JPEG's APP13 segments joined, the first block standing, and what gives none. | `tests/support` |
| `tests/deciphered.rs` | Tests only: the MakerNote records a maker hides, given deciphered by the raw view's second read through the public API: Sony's and Nikon's ciphers in a raw file and a JPEG, enciphered in the test by the notes' rules, Nikon's key through the tables, from the file or not at all, and the entries that are no such record. | `tests/support` |
| `tests/embedded_xmp.rs` | Tests only: the XMP packet a NEF, ARW, DNG or JPEG file embeds, through the public API: where each holds it, what gives none, and how many reads it costs. | `tests/support` |
| `tests/nef/main.rs` | Tests only: the NEF reader from outside the crate, on files built in code, the committed files of `tests/fixtures/` and the downloaded samples. | the other files of `tests/nef/`, `tests/support`, `tests/fixtures`, the downloaded samples |
| `tests/nef/fixtures.rs` | Tests only: the previews and the metadata that the committed NEF files must give. | the library, `tests/support` |
| `tests/nef/d600_session.rs` | Tests only: what the reader must give of each committed frame of the session on which my D600's autofocus points were measured. | the library |
| `tests/nef/samples.rs` | Tests only: the previews that each downloaded NEF sample must give. | the library, `tests/support` |
| `tests/nef/metadata.rs` | Tests only: the metadata that each downloaded NEF sample must give. | the library, `tests/support` |
| `tests/nef/entries.rs` | Tests only: the directories of each downloaded NEF sample, with how many of each one's entries are listed and left out. | `tests/support` |
| `tests/nef/raw.rs` | Tests only: what reading the raw data of each downloaded NEF sample must give: the image, with the hash of its samples, or the layout it is refused as. | `tests/support` |
| `tests/arw/main.rs` | Tests only: the ARW reader from outside the crate, on each Sony layout built in code and on the downloaded Sony samples. | the other files of `tests/arw/`, `tests/support`, the downloaded samples |
| `tests/arw/samples.rs` | Tests only: the previews that each downloaded Sony sample must give. | the library, `tests/support` |
| `tests/arw/metadata.rs` | Tests only: the metadata that each downloaded Sony sample must give. | the library, `tests/support` |
| `tests/arw/entries.rs` | Tests only: the directories of each downloaded Sony sample, with how many of each one's entries are listed and left out. | `tests/support` |
| `tests/arw/raw.rs` | Tests only: what reading the raw data of each downloaded Sony sample must give, as `tests/nef/raw.rs`. | `tests/support` |
| `tests/jpeg/main.rs` | Tests only: the JPEG reader from outside the crate, on files built in code, on the committed JPEGs of `tests/fixtures/` and on the downloaded samples. | the other files of `tests/jpeg/`, `tests/support`, `tests/fixtures`, the downloaded samples |
| `tests/jpeg/fixtures.rs` | Tests only: the previews and the metadata that the committed JPEGs must give. | the library, `tests/support` |
| `tests/jpeg/samples.rs` | Tests only: the previews that each downloaded JPEG sample must give. | the library, `tests/support` |
| `tests/jpeg/metadata.rs` | Tests only: the metadata that each downloaded JPEG sample must give. | the library, `tests/support` |
| `tests/jpeg/entries.rs` | Tests only: the directories of each downloaded JPEG sample, with how many of each one's entries are listed and left out. | `tests/support` |
| `tests/dng/main.rs` | Tests only: the DNG reader from outside the crate, on a file built in code and on the downloaded DNG samples. | the other files of `tests/dng/`, `tests/support`, the downloaded samples |
| `tests/dng/samples.rs` | Tests only: the previews that each downloaded DNG sample must give. | the library, `tests/support` |
| `tests/dng/metadata.rs` | Tests only: the metadata that each downloaded DNG sample must give. | the library, `tests/support` |
| `tests/dng/entries.rs` | Tests only: the directories of each downloaded DNG sample, with how many of each one's entries are listed and left out. | `tests/support` |
| `tests/dng/raw.rs` | Tests only: the image the raw data of each downloaded DNG sample decodes to, or the layout it is refused as. | `tests/support` |
| `tests/cr2/main.rs` | Tests only: the CR2 reader from outside the crate, on small files built in code and on the downloaded CR2 samples: how one is told, its previews, its entries, its metadata, its raw frames, and its raw data. | `tests/cr2/samples.rs`, `tests/cr2/entries.rs`, `tests/cr2/metadata.rs`, `tests/cr2/raw.rs`, `tests/support`, the downloaded samples |
| `tests/cr2/samples.rs` | Tests only: the previews that each downloaded CR2 sample must give. | the library, `tests/support` |
| `tests/cr2/entries.rs` | Tests only: the directories of each downloaded CR2 sample, with the count of their entries. | `tests/support` |
| `tests/cr2/metadata.rs` | Tests only: the metadata that each downloaded CR2 sample must give. | the library, `tests/support` |
| `tests/cr2/raw.rs` | Tests only: what reading the raw data of each downloaded CR2 sample must give. | `tests/support` |
| `tests/cr2_mosaics.rs` | Tests only: reading the raw data of CR2 files through the public API, on tiny files built in code: the mosaics, in slices and streams of every shape; a second raw frame; damage; and the data that is refused, and by which name. | the library, `tests/support` |
| `tests/cr3/main.rs` | Tests only: the CR3 reader from outside the crate, on small files built in code and on the downloaded CR3 samples: how one is told, its previews, its entries, its metadata, its raw frame, the boxes it lists, and reading one. | `tests/cr3/samples.rs`, `tests/cr3/metadata.rs`, `tests/support`, the downloaded samples |
| `tests/cr3/samples.rs` | Tests only: the boxes, the previews and the directories that each downloaded CR3 sample must give. | — |
| `tests/cr3/metadata.rs` | Tests only: the metadata that each downloaded CR3 sample must give. | the library, `tests/support` |
| `tests/tiff.rs` | Tests only: the TIFF reader from outside the crate, on TIFF pictures built in code: the format, the picture's size and no raw size under any Make, the standard tags, the XMP packet, and a Nikon MakerNote's JPEG, focus point and entries. | `tests/support` |
| `tests/nikon_huffman.rs` | Tests only: reading Nikon's compressed raw data through the public API, on tiny files built in code: every code, each form of the curve, the split row, data that ends anywhere, and a MakerNote block that is cut short, contradicts itself or is of a kind no file shows. | `tests/support` |
| `tests/packed.rs` | Tests only: reading packed samples of 12 and 14 bits through the public API, on tiny files built in code: every form, widths that do not fill its groups, long rows, strips and padding, and the files that are refused or malformed. | `tests/support` |
| `tests/sony_arw1.rs` | Tests only: reading the raw data of the first ARW files through the public API, on tiny files built in code: every category, both ends of the range, data cut at every byte, a file that does not give its rows, and a DSLR-A100's. | `tests/support` |
| `tests/sony_blocks.rs` | Tests only: reading Sony's lossy compressed raw data through the public API, on tiny files built in code: every step and pair of positions of a block, both curves, blocks that contradict themselves, codes past the curve, and what no file shows. | `tests/support` |
| `tests/dng_mosaics.rs` | Tests only: reading the mosaics of DNG files as lossless JPEG through the public API, on tiny files built in code: strips and tiles in streams of every shape, the table, the pattern's start, damage, and the files that are refused. | the library, `tests/support` |
| `tests/dng_uncompressed.rs` | Tests only: reading the uncompressed mosaics of DNG files through the public API, on tiny files built in code: every depth from 8 to 16 bits in strips and tiles, the byte order, long rows, the table, and pieces longer and shorter than their samples. | the library, `tests/support` |
| `tests/dng_levels.rs` | Tests only: what a DNG records that develops its raw data, through the public API, on tiny files built in code: the levels, the active area, the layout of the places and the gains, each tag missing, damaged and counted from an odd corner. | `tests/support` |
| `tests/dng_linear.rs` | Tests only: reading the linear raw of DNG files through the public API, on tiny files built in code: three samples a pixel and one, uncompressed and as lossless JPEG, the levels and the color of each sample, damage, and the files that are refused. | the library, `tests/support` |
| `tests/dng_orders.rs` | Tests only: reading DNG files that store their samples in another order than rows, through the public API, on tiny files built in code: interleaved fields, blocks and planes, alone and together, damage, and the blocks that are refused. | the library, `tests/support` |
| `tests/dng_64_bit.rs` | Tests only: reading DNG files in the 64-bit form of TIFF, through the public API, on small files built in code: each against the same file in the 32-bit form, once with everything but its header past 4 GiB, and files that are damaged or no DNG. | the library, `tests/support` |
| `tests/canon_levels.rs` | Tests only: the levels and the white balance's gains of a CR2's mosaic through the public API, on tiny files built in code: each way to record a black level, the white level given as recorded alone, the gains from either record and none for a multiple exposure, a record missing or of an unknown layout, and a mosaic balanced with a level that a program sets. | the library, `tests/support` |
| `tests/canon_makernote.rs` | Tests only: Canon's MakerNote through the public API, the same values and entries in each kind of file that holds one, on files built in code. | the library, `tests/support/` |
| `tests/dng_converted.rs` | Tests only: what a DNG made from a NEF or an ARW gives of the camera's MakerNote, through the public API, on files built around the MakerNote of a raw file, and on one of my own. | the library, `tests/support/` |
| `tests/dng_opcode_lists.rs` | Tests only: the opcode lists of DNG files, through the public API, on tiny files built in code: the list of each stage on each kind of image and of a later raw frame, and what one that is cut short or too long gives. | the library, `tests/support/` |
| `tests/sony_tiles.rs` | Tests only: reading Sony's lossless raw data through the public API, on tiny files built in code: images of one tile and of several, what lies past them, samples out of range, a tile cut at many places, broken headers, and the files that are refused or malformed. | `tests/support` |
| `tests/ycbcr.rs` | Tests only: reading Sony's lossless medium and small raws and Nikon's small raw through the public API, on tiny files built in code: the three planes at both subsamplings, the chroma's zero, damage to samples and tiles, and the files that are refused or malformed. | `tests/support` |
| `tests/nikon_levels.rs` | Tests only: the black level and the white balance's gains of a Nikon file's raw data through the public API, on tiny files built in code: the level at 12 and 14 bits, the gains from either record, each of them missing, damaged or out of range, and the measured levels of a file that records none. | `tests/support` |
| `tests/sony_levels.rs` | Tests only: the levels and the white balance's gains of a Sony file's raw data through the public API, on tiny files built in code: the DSC-R1's tags and every other body's, each value or the whole encrypted block missing, damaged or out of range, and the measured white level of a file that records none. | `tests/support` |
| `tests/high_efficiency.rs` | Tests only, with the Cargo feature `jpeg-xs` alone: High Efficiency raw data, decoded from small streams built in code: every way of coding, every quantization, each of their lengths, numbers and parts wrong in turn, and the rows that each fault costs. | `tests/support` |
| `tests/raw_image.rs` | Tests only: reading the raw data through the public API, on tiny files built in code: the samples in each byte order and form of strips, the pattern, the crop, the damage and the cap, a file with none, the raw frame a file lists and one of another file, each layout that is refused, raw data that contradicts its file, and a preview read while another thread decodes. | `tests/support` |
| `tests/fuzz_seeds.rs` | Tests only: writes the seeds of the `open`, `jpeg_segments`, `boxes`, `raw_image`, `lossless_jpeg`, `high_efficiency`, `opcode_list`, `xmp`, `iim` and `photoshop` fuzz targets from the fixtures, streams, lists, packets and blocks, checks the committed seed files against them, and checks that the packets and blocks read. | `tests/support`, `tests/fixtures` |
| `tests/robustness.rs` | Tests only: opening damaged RAW and JPEG files, cut at every length and overwritten byte by byte: each opens or fails, never panics. | `tests/support`, `tests/fixtures` |
| `tests/failing_reader.rs` | Tests only: a reader that fails once, at each call the library makes of it in turn, while a file is opened, a value, a preview or a box is read and raw data is decoded: each gives an I/O error, never damage. | `tests/support` |
| `tests/local_corpus/main.rs` | Tests only: the reader run over a folder of your own camera files, ignored by default, the total of its tallies, and unit tests of what it counts and prints. | the other files of `tests/local_corpus/`, the library, `tests/support` |
| `tests/local_corpus/metadata.rs` | Tests only: the local corpus test's tally of the metadata, with its unit tests: how many files have each field, and how many bodies give a lens identifier or the settings of the menus. | `tests/local_corpus/main.rs`, the library, `tests/support` |
| `tests/local_corpus/settings.rs` | Tests only: the local corpus test's tally of the camera settings, with its unit tests: how many files have each setting, and each kind of it. | `tests/local_corpus/main.rs`, the library, `tests/fixtures` |
| `tests/local_corpus/entries.rs` | Tests only: the local corpus test's tally of the entries: how many each directory lists and leaves out, and how many have each field type. | the library |
| `tests/local_corpus/xmp.rs` | Tests only: the local corpus test's tally of the XMP packets, with its unit tests: those given, those not given by why, and what they give by name. | `tests/local_corpus/main.rs`, the library, `tests/support` |
| `tests/local_corpus/iim.rs` | Tests only: the local corpus test's tally of the IIM blocks, with its unit tests: those given, those not given, and what they give by name. | `tests/local_corpus/main.rs`, the library, `tests/support` |
| `tests/local_corpus/deciphered.rs` | Tests only: the local corpus test's tally of the MakerNote records a maker hides, with its unit test: those deciphered, and those not by why. | the library, `tests/support` |
| `tests/local_corpus/raw.rs` | Tests only: the local corpus test's tally of the raw data, with its unit test: how many raw frames the files list, how many files decode, are damaged, are refused by their layout or fail, and how many give a black level, a white level and gains. | the library, `tests/support` |
| `tests/local_corpus/counts.rs` | Tests only: the local corpus test's tally of the counts in capture order, with its unit tests: how often each of the four counts rises, ties or falls. | the library |
| `tests/local_corpus/state.rs` | Tests only: the local corpus test's tally of the rest of the camera's state, with its unit tests: the temperatures, the battery level and the angles, and the roll against the orientation. | `tests/local_corpus/main.rs`, the library, `tests/support` |
| `tests/local_corpus/focus.rs` | Tests only: the local corpus test's tally of the focus, with its unit tests: the focus point, the points used and the layout, and whether they agree. | the library |
| `tests/local_corpus/wholeness.rs` | Tests only: the local corpus test's scan for a JPEG's end, with its unit tests: whether a largest preview is a whole JPEG. | `tests/local_corpus/main.rs`, the library, `tests/support` |
| `tests/source_layout.rs` | Tests only: where the unit tests of `src/` are: each in a `tests.rs`, and each `tests.rs` declared by the file its folder is named for. Also that each public function that returns a value is `#[must_use]`, unless it returns a `Result` or an iterator, which are marked themselves. | `src/`, read as text |
| `tests/samples.tsv` | The real sample files the tests read when present, each pinned by its SHA-256, with its source, tier, license, URL and mirror. | — |
| `scripts/fetch-samples.sh` | Downloads the files of `tests/samples.tsv` into `raw-samples/` and checks each SHA-256. | `tests/samples.tsv`, `curl`, `sha256sum` or `shasum` |
| `scripts/check-series.sh` | Builds and tests every commit of a branch in a throwaway worktree, so every commit that lands on `master` is known to pass. | `git`, `cargo` |
| `scripts/check-package.sh` | Runs the unit tests and doctests from the packaged crate, which fail when the `include` list of `Cargo.toml` leaves out a file they need. | `Cargo.toml`, `cargo`, `tar` |
| `scripts/install-hooks.sh` | Turns on the git hooks of `.githooks/` for a checkout, and sets `pull.ff=only`. | `git` |
| `scripts/test-hooks.sh` | Tests the `commit-msg` hook of `.githooks/` on message files and through a real `git commit`, and the `pre-push` hook through a real `git push`. | `.githooks/commit-msg`, `.githooks/pre-push`, `git`, `cargo` |

### The fuzz targets

| File | Holds | May depend on |
|---|---|---|
| `src/fuzzing.rs` | The entry points of the fuzz targets in `fuzz/`: each reads arbitrary bytes through a reader, as the boxes of a file, through the file handle as a caller would, its raw data too, as an XMP packet, an opcode list, an IIM block or a list of Photoshop's image resources, or as records a maker hides, or as Nikon's plain record of menu settings, a Z body's menu block or Canon's MakerNote; or builds the values of a raw image from them. | `io`, `containers`, `entries`, `file_box`, `formats` (for its brands, the ciphers', the menu settings', the menu block's and Canon's MakerNote's entries, the opcode lists, the rows of a lossless JPEG and the slices of High Efficiency), `geometry`, `metadata/focus.rs`, `limits`, `metadata/location.rs`, `datetime`, `metadata`, `metadata/exposure.rs`, `options`, `orientation`, `rational`, `metadata/camera_settings.rs` and the files of `metadata/camera_settings/`, `raw_image` and the files of `raw_image/`, `xmp/rating.rs`, `xmp`, `iim`, `iptc_core` |
| `fuzz/` | The fuzz targets and their committed seed inputs: a separate crate, never published, each target one call into `src/fuzzing.rs`. | the library, `libfuzzer-sys` |

## How a file is read

A change that moves data between modules updates this section.

A caller opens a file through `Options`, or through `CameraFile`'s
constructors, which use the default options
([ADR009](architecture-decisions/adr009-public-api-shape.md)). The file
can come from any `Read + Seek` source. Opening wraps it in an
`io::Source`, which takes the file's length.

The file's first bytes name its container: `FF D8 FF` a JPEG file,
`II` or `MM` a TIFF file, and a first box of the type `ftyp` a file built
from boxes. The container then reads the file's structure:

- of a JPEG file, its marker segments;
- of a TIFF file, its header, then its IFDs, which the walk finds under
  the `Limits` and returns as a tree;
- of a file built from boxes, the brand in its first box, and then its boxes as
  a tree, under the `Limits` too. The boxes of a brand that no format reads
  are not read.

Each format in that container's list in `formats` is asked in turn
whether it claims the structure. The first that does reads the
previews, the metadata and the entries from it. The handle keeps all
three, the previews sorted smallest first. Of a raw file it keeps the
raw data's IFD too, so that a later read of the raw data walks nothing
again. Of a file built from boxes it keeps the boxes, which it takes from the
container. A file of no container, or one that no format claims, is
`UnknownFormat`.

The TIFF container's list holds NEF, ARW, TIFF and DNG. DNG claims a
file whose first IFD holds DNGVersion. Every other claim asks
`is_picture`, which tells a TIFF picture from a raw file by what the
IFDs describe. TIFF claims a picture, whatever its Make. NEF and ARW
claim only a file that is neither a picture nor a DNG, and whose first
IFD is not in tiles, and tell it apart by its Make. So no file is
claimed by two formats, and the order does not decide. A NEF's Make
starts with `NIKON`. An ARW's starts with `SONY`, or with `HASSELBLAD`
beside IFD0's pointer to Sony's private directory, SR2Private. Each
reader finds the previews with `preview_finder`:

- the JPEGs the IFDs and the MakerNote declare;
- the pixels of every IFD that is not raw data, and of a TIFF
  picture's first IFD, when they are stored uncompressed as 8-bit RGB,
  each pixel's samples together, in one run of strips.

It reads the standard tags with `standard_tags`. It reads the MakerNote
with its maker's reader: Nikon's for a NEF, Sony's for an ARW, and for
a TIFF picture or a DNG the one IFD0's Make names. A DNG has the MakerNote of the
raw file it was made from, in its private data or under Exif's tag.

A DNG's two role tags, NewSubfileType and PhotometricInterpretation, say
which IFD holds a preview and which the raw data, so `dng.rs` goes by them
and not by the finder's other signs. It hands the finder the preview IFDs,
and the standard tags' reader the IFDs of raw data, in order, of which it takes
the first that gives a width and a height.

A CR2's directories do not say which of them has the raw data, and the finder's signs
would take a small picture for it. So `cr2.rs` goes by Canon's header and by the place of
each directory in the chain. It hands the finder the JPEG picture, with the large
thumbnail that the picture's own MPF index lists, and the thumbnail. It asks the finder
for the small picture too, as the sensor's own values, which is a rule for a CR2 alone.
The sizes come from
the SensorInfo of Canon's MakerNote, and the depth from the header of the raw data's
lossless JPEG. Once the sizes are known, what the standard tags gave goes to Canon's
MakerNote reader, since the focus points are placed in the picture.

The JPEG container's list holds one format, JPEG. Its reader walks the
TIFF structure of the file's Exif segment, inside that segment. It
reads the Nikon, the Sony or the Canon MakerNote, chosen by IFD0's Make, and the
file's MPF list. It lists the file itself among the previews.

The box container's list holds one format, CR3. It claims a file of the brand
`crx ` whose version text, in Canon's box inside `moov`, starts with
`CanonCR3`. Its reader finds the thumbnail and the preview in boxes of their own,
and the full-size picture where the first track says. The preview finder checks
the three. The reader lists the entries of the four TIFF structures in Canon's
box, and hands their directories to `standard_tags`. The one that stands for the
MakerNote goes to Canon's MakerNote reader, once the image size is known, since the
crop of an aspect ratio is a part of the picture. The XMP packet lies in a box
of its own. The image size is Exif's, and the raw size that of the third track. Last,
the reader lists the entries of the directories in the timed metadata, which lies far
from the boxes. One of them has the shutter count of some bodies. Canon's MakerNote
reader finds it there by the camera's model and its temperature, which are known by then.

`metadata()`, `entries()` and `boxes()` return what was read at opening and read
nothing more. `read_box()` reads a box's payload, under `max_box_bytes`.
`read_value()` reads an entry's value from the file,
unless the entry holds it. `read_preview()` and `read_preview_into()`
check a preview's length against `max_preview_bytes`. They then read its
bytes into a buffer with `Source::read_into`, bypassing the block cache.

A raw image is read only when a caller asks for it. The handle asks the
`RawSource` it kept. A CR3's refuses, since its compression is not decoded. Any
other passes the directories it holds to `raw_decoder`. For a DSLR-A100's file, which has no
raw directory, it kept what `arw/dslr_a100.rs` read in its place, and the data
is decoded from that. For any other, `raw_decoder` asks the maker's table
(`nef/raw_layout.rs`, `arw/raw_layout.rs` or `cr2/raw_layout.rs`), or for a DNG the
specification's (`dng/raw_layout.rs`), how the samples are laid
out. A layout the crate decodes has a decoder of its own in
`raw_decoder/`, which reads the data and builds a `RawImage`. Any other
is refused as `Unsupported`. The decoder of High Efficiency is compiled only with
the Cargo feature `jpeg-xs`. A build without it refuses that layout, and the error
names the feature
([ADR029](architecture-decisions/adr029-high-efficiency-by-our-own-decoder.md)).
The image then takes the levels and the gains
its file records. A Nikon file's are in the MakerNote
(`makernote/nikon/raw_levels.rs`). A Sony file's are in the raw directory
and in an encrypted one, which is read only here (`arw/raw_levels.rs`). A CR2's
are in Canon's MakerNote (`makernote/canon/raw_levels.rs`).
Where the file records no level, the mosaic takes the one measured on files
of its body, if there is one (`raw_decoder/measured_levels.rs`).

## Untrusted input

Everything the library parses comes from a file. So every offset and
length read from one is checked before it is used. A bad value never
causes a panic: the read gives an error, or a value that holds what is
sound
([ADR008](architecture-decisions/adr008-lints-and-panics.md)). Every
read goes through `io::Source`, which checks its offset and length
against the file's length.

## Test fixtures

The tests build in code every file they read but the real camera files
below, with the builders listed under [The tests](#the-tests).
`src/lib.rs` includes some files of `tests/support/` with `#[path]`
under `#[cfg(test)]`. So the unit tests and the integration tests share
one copy of each, and none becomes part of the library. The `include`
list of `Cargo.toml` names those files, and the published package
carries no other file of `tests/support/`. So its unit tests run from
the package. `scripts/check-package.sh` checks that they do.

The unit tests of any module may use `src/testing.rs`. Its failing
reader lets a reader's tests tell a failure of the reader from damage in
the file. Its checks test an enum's names and their order.

The real files of my own cameras in
[`tests/fixtures/`](../tests/fixtures/README.md) are committed, and an
integration test never skips them. The other real files are not committed:
`tests/samples.tsv` pins each by its SHA-256. A test whose file has not
been downloaded skips. The ignored test of `tests/local_corpus/main.rs` reads
a folder of your own files instead.
