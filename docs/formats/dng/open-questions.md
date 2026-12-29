# DNG: open questions

Facts still to establish. Back to [the DNG overview](README.md).

- **Why phones write samples above the precision of their own JPEG**, as files
  6697, 6734 and 7150 do
  ([raw-data.md, section 4](raw-data.md#4-lossless-jpeg)).
- **Where the places in OpcodeList1 count from**: the corner of the grid or that of
  the active area. A file with a border and a list of bad pixels would show it
  ([raw-data.md, section 10](raw-data.md#where-an-opcodes-places-count-from)).
- **Whether a block of odd length is padded** in the private data of Adobe's
  converters. No file has one
  ([container-and-metadata.md, section 6](container-and-metadata.md#what-adobes-converters-keep)).
- **What a converted Sony file of another body keeps.** Mine are all of the
  ILCE-7M2, and no public file was converted from a Sony raw file.
- **Whether the samples of a GPR file with Orientation 2 are a mirror image.**
  The tag says so on 13 files. raw-files does not decode their samples, and
  LibRaw 0.22.3, as packaged, gives none
  ([container-and-metadata.md, section 1](container-and-metadata.md#gopros-gpr-files)).
- **How long each field is** where the number of interleaved fields does not divide
  the rows or the columns
  ([raw-data.md, section 13](raw-data.md#the-order-of-the-samples)).
- **How a tile's blocks lie where the specification does not say**: past the edge
  of a tile, in a strip, and in packed samples whose rows do not fill whole bytes
  ([raw-data.md, section 13](raw-data.md#the-order-of-the-samples)).
- **Everything of [raw-data.md, section 13](raw-data.md#13-what-the-specification-has-and-no-file-shows).**
  A file that shows one of these would confirm how the specification is read.
