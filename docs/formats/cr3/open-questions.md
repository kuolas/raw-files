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
- **What three codes mean**: 3 of the shutter mode, on every PowerShot among the CR3
  files, and 15 and 18 of the AF area mode
  ([makernote-and-metadata.md, section 10](makernote-and-metadata.md#the-codes)).
- **Whether LightingOpt holds the settings and VignettingCorr2 what the camera did.** All
  files measured fit that. A pair of pictures shot with a correction on and off would
  settle it
  ([makernote-and-metadata.md, section 11](makernote-and-metadata.md#the-lens-corrections-are-recorded-twice)).
- **Where three more bodies keep the shutter count.** By the test of
  [section 12](makernote-and-metadata.md#12-the-cameras-state), one place in CameraInfo
  rises with time on the EOS R, byte 404, and no other does. On the EOS 250D it may be byte 2,497, and on
  the EOS M6 Mark II byte 2,376. No documentation names them.
- **Whether a CR3 that an editor has saved keeps this structure.** The
  public files show no sign of an editor.
