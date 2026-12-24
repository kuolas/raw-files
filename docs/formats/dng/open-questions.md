# DNG: open questions

Facts still to establish. Back to [the DNG overview](README.md).

- **Whether a sample of files 2599 and 3229 has a difference of -32768**,
  the only one the first version of DNG codes in its own way
  ([raw-data.md, section 4](raw-data.md#4-lossless-jpeg)).
- **Whether files 6697, 6734 and 7150 are sound.** They hold restart markers,
  and LibRaw calls them corrupted
  ([raw-data.md, section 14](raw-data.md#14-what-libraw-gives)).
- **Whether a block of odd length is padded** in the private data of Adobe's
  converters. No file has one
  ([container-and-metadata.md, section 6](container-and-metadata.md#what-adobes-converters-keep)).
- **What a converted Sony file of another body keeps.** Mine are all of the
  ILCE-7M2, and no public file was converted from a Sony raw file.
- **Everything of [raw-data.md, section 13](raw-data.md#13-what-the-specification-has-and-no-file-shows).**
  A file that shows one of these would confirm how the specification is read.
