# CR2: open questions

Facts still to establish. Back to [the CR2 overview](README.md).

- **Whether the second JPEG of 19 files becomes a preview of its own**
  ([container-and-previews.md, section 6](container-and-previews.md#6-the-second-jpeg-of-some-files)).
  That is a choice for raw-files, and not a fact to measure.
- **Whether a multiple exposure always has a small picture without gains**
  ([container-and-previews.md, section 7](container-and-previews.md#what-its-numbers-are)).
  Two files say so, and no tag names the kind.
- **Where the samples of each body clip.** The white levels that a CR2 records are not
  where its samples clip ([raw-data.md, section 6](raw-data.md#the-white-level)). Most bodies
  have one to three public files, which is few to measure a level on.
- **Whether the samples of every multiple exposure are balanced**
  ([raw-data.md, section 7](raw-data.md#multiple-exposures)). One file shows it.
- **Why the EOS 40D has a black level in the luma of its small raw**, as no other body does
  ([raw-data.md, section 8](raw-data.md#what-the-numbers-are)).
- **Which part of the sensor saw light.** No number of a file gives it
  ([raw-data.md, section 4](raw-data.md#4-the-sensors-borders)).
- **Why a row of the EOS-1D Mark III starts with two samples of the row above**
  ([raw-data.md, section 3](raw-data.md#3-mosaics)).
- **How a small raw of the EOS-1D Mark III and the 1Ds Mark III is stored.** The published
  description says that they have them. [1] (3.2) **[S]** No public file shows one.
- **What 0xC6DC is exactly**, since it is off by up to 6 pixels
  ([container-and-previews.md, section 7](container-and-previews.md#which-part-holds-the-photo)).
- **What 0xC5D8 and 0xC5D9 mean.** The first is 1 on all files but three, and the
  second is 2 on all.
- **What 0xC6DD is for.** It is 256 zeros on the one file that has it.
- **What the 160 bytes are** after the raw data of an EOS 20D and an EOS 5D
  ([container-and-previews.md, section 8](container-and-previews.md#8-where-everything-lies-in-the-file)).
- **Where a camera writes the rating.** The XMP packet says 0 on every file that has one.
- **What else an editor changes in a CR2.** One file that a program rewrote keeps the
  directories and changes the XMP packet and the MakerNote's end
  ([test-data.md](test-data.md#two-files-of-rawdb)). The 138 show no sign of an editor.
