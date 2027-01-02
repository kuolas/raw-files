# CR2: licenses and references

What the CR2 notes rest on, and how each source was used. Back to
[the CR2 overview](README.md).

## The standards

TIFF 6.0 describes the header, the directories and the standard tags. ITU-T T.81 [6]
describes the JPEG pictures and the lossless process of the raw data. CIPA DC-007 describes the index that leads to a second one.
The notes state their facts in their own words.

None says anything of Canon's own tags. Canon has not published what they hold.

## How other work was used

- **Laurent Clévy's description of CR2** [1] was read as documentation. I read its
  sections 1, 2, 3 and 5, and the lists of links in 7 and 9. It is published under CC BY-NC-SA 4.0. No text
  or table of it is copied. What it says was confirmed on the files wherever a page has the
  tag [F].
- **The source code of dcraw that it quotes** in sections 3 and 5 was read with it, for facts
  alone.
- **The source of dnglab's decoder of CR2** [7] was read for facts too: the file `cr2.rs`, in
  parts, and its `colordata.rs`. It is under LGPL-2.1.
- **Both were read after my own decoder was written** and had decoded every file. No code,
  comment or table of them is copied or translated. What the pages take from them has the tag
  [S], and what the files then showed has [F]:
  - from dcraw, that ColorData has a set for the small raws, 15 numbers after the balance as
    shot. The files then led to the
    [set with greens of 1170](raw-data.md#the-balance-that-the-camera-applied);
  - from dnglab, where the [PowerShot G9](raw-data.md#the-powershot-g9) has its balance;
  - from dnglab, that the samples of every multiple exposure are balanced. I had measured it
    on one file before.
- **ExifTool's documentation** [3] [4] was read for the names of Canon's tags. Its source
  was not read.
- **ExifTool 13.68** was run on the files as a reader. It gave the white balances and the
  levels that the MakerNote records, and their places in it. What raw-files gives of the
  MakerNote was compared with it too.
- **LibRaw 0.22.3** was run on the files as a reader. Its program `unprocessed_raw` gave
  the raw samples that the small picture was compared with. My decoder's were compared with
  them too. Its source was not read.
- **The catalog of RawDB** [5] was read for which files it has, and two files were
  downloaded from it.

The measurement was made with scripts of my own, kept outside the repository. No program
is run by the tests or by CI.

## Sources

1. Laurent Clévy, *Inside the Canon RAW format version 2, understanding .CR2 file format
   and files produced by Canon EOS Digital Camera*, version 0.8 of 9 January 2019,
   <http://lclevy.free.fr/cr2/>, read 1 January 2027. Numbers in parentheses are its
   sections.
2. Adobe, *TIFF*, Revision 6.0, 3 June 1992.
3. ExifTool, *EXIF Tags*, <https://exiftool.org/TagNames/EXIF.html>, revised 12 December
   2026.
4. ExifTool, *Canon Tags*, <https://exiftool.org/TagNames/Canon.html>, revised 22
   December 2026.
5. RawDB, the sample site of the dnglab project, <https://rawdb.dnglab.org/>, read 1
   January 2027.
6. ITU-T Recommendation T.81, *Digital compression and coding of continuous-tone still
   images: requirements and guidelines*, September 1992.
7. dnglab, `rawler/src/decoders/cr2.rs` and `rawler/src/decoders/cr2/colordata.rs`,
   <https://github.com/dnglab/dnglab>, commit 1da3b50034e3, read 1 January 2027.
