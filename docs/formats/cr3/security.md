# CR3: security notes

What a damaged or hostile CR3 can claim, and what a reader has to check. Back to
[the CR3 overview](README.md), which says what the confidence tags mean.

The rule is [ADR008](../../architecture-decisions/adr008-lints-and-panics.md): a
malformed file gets a result, never a panic. A CR3 adds a layer of boxes around
structures that raw-files already reads. Their own lists apply unchanged:

- the TIFF blocks: [the NEF checklist](../nef/security.md#3-checklist-and-how-raw-files-applies-it);
- the JPEG pictures: [the JPEG notes](../jpeg/security.md).

This page is a list of checks to make, from the standard and the measured files. No
search for published vulnerabilities was made for it. All of it is a
recommendation. **[I]**

raw-files makes the checks of the first two tables. The robustness tests and the
fuzz target `open` run them on damaged files.

- **What a box can claim**: `src/formats/cr3.rs` takes the first of two boxes, and
  `src/containers/boxes.rs` makes the other checks. The caps are
  `Limits::max_boxes` and `Limits::max_box_depth`. The fuzz target `boxes` runs
  them too.
- **What the content of a box can claim**: `src/formats/cr3/pictures.rs` checks the
  boxes of the pictures, and `src/formats/cr3/tracks.rs` the tables of a track. A
  JPEG is read only up to its frame header when the file is opened.
  `Limits::max_preview_bytes` caps what is read of it later, and
  `Limits::max_box_bytes` what `CameraFile::read_box` reads of any box.
- **What the sizes can claim**: `src/formats/cr3/raw_track.rs` gives a raw size only
  where it holds the whole picture. No buffer is sized from it, since the raw data
  is not decoded.

The TIFF blocks are read as the MakerNote of a NEF is, each inside its box. A
directory past `Limits::max_ifds`, or with more entries than
`Limits::max_ifd_entries`, is not listed, and gives no metadata.

The XMP packet is read under `Limits::max_value_bytes`, and parsed as that of any
other file ([the XMP notes](../xmp-and-iptc.md)).

The timed metadata is walked by `src/formats/cr3/timed.rs`, which makes the checks of
the third table. It walks at most `Limits::max_value_bytes`, and gives at most six
directories, which count under `Limits::max_ifds` after those of the boxes.

The rectangles are not read yet.

## What a box can claim

| Claim | What a reader has to do |
|---|---|
| A size smaller than the box's header | Stop the walk of that parent. A size below 8 would otherwise never move forward |
| A 64-bit size smaller than its header of 16 bytes, or 32 in a `uuid` box | The same |
| A size past the end of the parent | Stop the walk of that parent. The boxes before it stay read |
| A size near the largest 64-bit number | Compare with the space that is left. Adding it to an offset would wrap |
| A size of 0 inside another box | Treat it as damage. The standard allows it for the last box of the file alone |
| A size of 0 on the file's last box | Read it to the end of the file |
| A header cut off by the end of its parent | Check that 8 bytes are left before reading them. Then check 8 more for a 64-bit size, 16 more for a `uuid` box, or 24 for both |
| A version of `stsd`, `dref`, `CDI1` or `HEVC` that [the notes do not have](container-and-previews.md#2-how-a-box-is-read) | List the box, and look for no boxes inside it. Another version may place them elsewhere |
| Boxes nested without end | Cap the depth. The files need nine levels |
| Millions of empty boxes, 8 bytes each | Cap the number of boxes. The files need 147 |
| A second box of a kind that a file has once | Take the first, and never let the second replace half of it |

## What the content of a box can claim

| Claim | What a reader has to do |
|---|---|
| A JPEG length past the end of `THMB` or `PRVW` | Check it against the box, not the file |
| An offset or a size of a track's data outside the file | Check both, and their sum, before use |
| A track's data outside `mdat` | Take it where it lies inside the file, as the standard allows. No file does it. Then check that a picture is there |
| A track whose data is in another file, by its entry in `dref` | Give none of it. Never open the other file |
| A sample description that names an entry `dref` does not have | The same |
| A count in `stsd` or `co64` larger than its box | Check the count against the bytes that are there, before allocating |
| A count in `stsz` larger than its box | The same, but only when a table follows. With one size for every sample [there is no table](container-and-previews.md#4-the-tracks) |
| Another version of `THMB` or `PRVW` than 0 or 1 | Give no preview. The two versions place their fields differently |
| Another number of samples than one | Read the first alone. No file shows what more would mean |
| A picture of no width or height | Give no preview |
| A preview box of many megabytes | Cap what is read. The largest of the files is 1,108,623 bytes |

## What the timed metadata can claim

| Claim | What a reader has to do |
|---|---|
| A record smaller than its header of 12 bytes | Stop. A size of 0 would never move forward |
| A record past the end of the sample | Stop, and keep the records before it |
| A TIFF block smaller than its 8 bytes, or past its record | The same, inside the record |
| A next directory | Never follow it. The [bytes there are not an offset](makernote-and-metadata.md#the-tiff-blocks-inside) |
| Many records of TIFF blocks | Take the first directory of each kind and type, and pass over the others. Count directories and entries under the same caps as every other |
| Millions of records that hold no directory | Cap how far the sample is walked. The files need 122,528 bytes |

## Rectangles and sizes

- **The aspect crop** is five numbers from the file. A crop past the picture, or of
  no area, is no crop.
- **Two rectangles of `IAD1`** can pass the raw image even in a sound file
  ([raw-data.md, section 3](raw-data.md#3-the-rectangles)).
- **A raw size can be smaller than the picture**, or zero. No sound file has one, so
  it is no raw size.
- **Two sizes can disagree** in a sound file too
  ([raw-data.md, section 2](raw-data.md#2-the-sizes)). No buffer may be sized from
  one and filled by the other.
