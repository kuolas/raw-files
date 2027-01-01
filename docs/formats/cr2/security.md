# CR2: security notes

What a damaged or hostile CR2 can claim, and what a reader has to check. Back to
[the CR2 overview](README.md), which says what the confidence tags mean.

The rule is [ADR008](../../architecture-decisions/adr008-lints-and-panics.md): a
malformed file gets a result, never a panic. A CR2 is built from structures that
raw-files already reads, and their own lists apply unchanged:

- the directories and the MakerNote:
  [the NEF checklist](../nef/security.md#3-checklist-and-how-raw-files-applies-it);
- the JPEG pictures, and the index of a second one: [the JPEG notes](../jpeg/security.md);
- the XMP packet: [the XMP notes](../xmp-and-iptc.md).

This page lists the checks that a CR2 adds, from the standard and the measured files. No
search for published vulnerabilities was made for it. All of it is a recommendation.
**[I]**

## What the header can claim

| Claim | What a reader has to do |
|---|---|
| An offset of the raw directory that is outside the file | Give the file without raw data. The chain has the pictures and the metadata |
| An offset that is no directory of the chain | The same. On every sound file it is the fourth of the chain |
| The offset of a directory without [the two tags of raw data](container-and-previews.md#which-directory-has-raw-data) | Take it for no raw directory. It may be that of a picture |
| A chain that leads back to an earlier directory | Stop there, as in every TIFF file. Cap the number of directories |
| `CR` with another version than 2.0, or after a big-endian header | Take the file for no CR2. No file shows what such a one holds |

## What the pictures can claim

| Claim | What a reader has to do |
|---|---|
| A strip outside the file, or one that runs past its end | Check the offset, the length and their sum before use |
| A JPEG range longer than its JPEG | Accept it. In sound files a thumbnail has up to 15 more bytes, and both JPEGs can have a second one after them |
| A second JPEG outside the strip, by the index in the first | Give no second preview. On every sound file it ends with the strip |
| A small picture whose strip is not the width times the height times its bytes | Give no picture. Multiply with a check at each step: two LONGs, three colors and two bytes can pass 64 bits |
| A small picture of another depth than 8 or 16 bits, or of three different depths | The same |
| A Compression of 6 on the small picture | Go by the strip's length. 21 sound files say 6 for uncompressed samples |
| A place for the photo, in 0xC6DC, that reaches past the small picture | Do not crop by it. It does so on 13 sound files |
| A small picture of many megabytes | Cap what is read. The largest of the files has 1,795,584 bytes |

## What the raw data can claim

| Claim | What a reader has to do |
|---|---|
| A stream of another shape than [the five](raw-data.md#1-the-stream) | Refuse it by name |
| A frame header whose count of samples is not the image's | Refuse it, before any buffer is made. On every sound file the two are equal |
| A frame header whose lines are not the image's rows, or hold another count of samples than a row | Accept it when the whole counts are equal. 15 sound files have one |
| Slices that do not add up to the image's width | Refuse them. Add with a check, and cap the count: each number can be up to 65,535 |
| A count of 0 slices, with another last width than the image's | Accept it, and take the image's width. Two sound files have it |
| A slice without width, or one that cuts a unit of a small raw | Refuse it. No sound file has one |
| A small raw of an odd width, or of an odd height with 2x2 sampling | Refuse it. No sound file has one |
| A stream that ends early, or a sample past the stream's precision | Give what was decoded, as of every lossless JPEG |
| A table of codes that the scan names and the stream does not hold | Refuse the stream |
| A ColorData shorter than its version's levels | Give no level. Check each place against the record's length |
| A white balance with a zero in it | Give no gains |

## What a second raw directory can claim

| Claim | What a reader has to do |
|---|---|
| The size, the slices or the pattern of another image than the first | Check its data against its own tags, as the first image's. Never against the first's |
| The strip of the first one | Harmless. Both decode to the same image |
| More raw directories after the second | Take the two alone. No camera's file has more |
