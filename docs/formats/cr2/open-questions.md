# CR2: open questions

Facts still to establish. Back to [the CR2 overview](README.md).

- **Whether the second JPEG of 19 files becomes a preview of its own**
  ([container-and-previews.md, section 6](container-and-previews.md#6-the-second-jpeg-of-some-files)).
  That is a choice for raw-files, and not a fact to measure.
- **How the raw data is stored.** These notes say where it lies, and not how it is
  decoded.
- **Whether a multiple exposure always has a small picture without gains**
  ([container-and-previews.md, section 7](container-and-previews.md#what-its-numbers-are)).
  Two files say so, and no tag names the kind.
- **Where older bodies record the gains of the small picture**, if they do. On ColorData's
  versions 13 to 15, a set of levels without a name has them
  ([container-and-previews.md, section 7](container-and-previews.md#what-its-numbers-are)).
- **What the small picture of a small raw holds.** It can be compared with the raw samples
  once the small raws are decoded.
- **What 0xC6DC is exactly**, since it is off by up to 6 pixels
  ([container-and-previews.md, section 7](container-and-previews.md#which-part-holds-the-photo)).
- **What 0xC5D8 and 0xC5D9 mean.** The first is 1 on all files but three, and the
  second is 2 on all.
- **What 0xC6DD is for.** It is 256 zeros on the one file that has it.
- **What the 160 bytes are** after the raw data of an EOS 20D and an EOS 5D
  ([container-and-previews.md, section 8](container-and-previews.md#8-where-everything-lies-in-the-file)).
- **What the masked border of SensorInfo bounds** on the 19 files that have one
  ([makernote-and-metadata.md, section 5](makernote-and-metadata.md#5-the-sensors-size-and-the-pictures-place)).
- **Where a camera writes the rating.** The XMP packet says 0 on every file that has one.
- **What else an editor changes in a CR2.** One file that a program rewrote keeps the
  directories and changes the XMP packet and the MakerNote's end
  ([test-data.md](test-data.md#two-files-of-rawdb)). The 138 show no sign of an editor.
