# CR3: open questions

Facts still to establish. Back to [the CR3 overview](README.md).

- **What the number that is 1 or 2 means** in `THMB` and `PRVW`
  ([container-and-previews.md, section 5](container-and-previews.md#5-the-three-pictures)).
- **Whether `GRID`'s rows and columns are read right**, on a body with another grid than the two seen
  ([container-and-previews.md, section 6](container-and-previews.md#6-the-files-whose-pictures-are-hevc)).
- **How a burst is laid out**: how many samples each track has, and what the two
  more `uuid` boxes hold that the published description names. A public file would
  show it.
- **Whether another body writes a box of its own** that no file has yet. The 110
  files have one structure.
- **What type 3 of the timed metadata holds**, and the four bytes of a record's
  header that are not known
  ([makernote-and-metadata.md, section 4](makernote-and-metadata.md#the-records)).
- **Why the timed metadata has another quality and record mode** than `CMT3` on 32
  files
  ([makernote-and-metadata.md, section 4](makernote-and-metadata.md#the-tiff-blocks-inside)).
- **What the second image of Dual Pixel RAW is**: an image of its own, or a
  difference from the first
  ([raw-data.md, section 4](raw-data.md#4-dual-pixel-raw)).
- **Why the full-size raw track states the picture's size** on 47 files and the raw
  size on 63 ([raw-data.md, section 2](raw-data.md#2-the-sizes)).
- **Whether a CR3 that an editor has saved keeps this structure.** The
  public files show no sign of an editor.
