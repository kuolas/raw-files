# CR2: licenses and references

What the CR2 notes rest on, and how each source was used. Back to
[the CR2 overview](README.md).

## The standards

TIFF 6.0 describes the header, the directories and the standard tags. ITU-T T.81
describes the JPEG pictures. CIPA DC-007 describes the index that leads to a second one.
The notes state their facts in their own words.

None says anything of Canon's own tags. Canon has not published what they hold.

## How other work was used

- **Laurent Clévy's description of CR2** [1] was read as documentation: its sections 1
  and 2, and the lists of links in 7 and 9. It is published under CC BY-NC-SA 4.0. No text
  or table of it is copied. What it says was confirmed on the files wherever a page has the
  tag [F].
- **Its later sections, on the raw data and the colors, were not read.** The page says
  that it quotes source code of dcraw.
- **ExifTool's documentation** [3] [4] was read for the names of Canon's tags. Its source
  was not read.
- **ExifTool 13.68** was run on the files as a reader, for the white balances that the
  MakerNote records.
- **LibRaw 0.22.3** was run on the files as a reader. Its program `unprocessed_raw` gave
  the raw samples that the small picture was compared with. Its source was not read.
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
