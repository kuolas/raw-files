# CR3: licenses and references

What the CR3 notes rest on, and how each source was used. Back to
[the CR3 overview](README.md).

## The standard

ISO/IEC 14496-12 describes the boxes that a CR3 is built from. ISO holds its
copyright. The notes state its facts in their own words and cite its clauses. They
quote nothing of it, and no copy is in the repository.

It says nothing of Canon's own boxes. Canon has not published what they hold.

## How other work was used

- **Laurent Clévy's description of CR3** [2] was read as documentation. It is
  published under GPL-3.0. Its sections on the compression were not read. No text
  or table of it is copied. What it says was confirmed on the files wherever a page
  has the tag [F].
- **The scripts beside that description** were not read, nor was the source code of
  any other reader.
- **ExifTool's documentation** [3] was read for the names and places of Canon's
  tags. ExifTool 13.68 and exiv2 0.28.9 were run on the files as readers, to compare
  with. ExifTool's source was not read.
- **ExifTool's lists of lenses and of model numbers** were not read.
- **Canon's manuals** [7] to [14] were read for what Canon says of its settings, and
  for what it calls them.

The measurement was made with scripts of my own, kept outside the repository. No
program is run by the tests or by CI.

## Sources

1. ISO/IEC 14496-12:2026, *Information technology: Coding of audio-visual objects,
   Part 12: ISO base media file format*, eighth edition. Numbers in parentheses are
   its clauses.
2. Laurent Clévy, *Describing the Canon Raw v3 (CR3) file format*,
   <https://github.com/lclevy/canon_cr3>, version of 16 September 2026.
3. ExifTool, *Canon Tags*, <https://exiftool.org/TagNames/Canon.html>, revised 22
   December 2026.
4. CIPA DC-008-2026, *Exchangeable image file format for digital still cameras:
   Exif*.
5. Adobe, *XMP Specification Part 3: Storage in Files*.
6. Adobe, *TIFF*, Revision 6.0, 3 June 1992. Pages are the printed ones.
7. Canon, *EOS R6 Mark II: Advanced User Guide*, the page of specifications,
   <https://cam.start.canon/en/C012/manual/html/UG-10_Reference_0100.html>, read 29
   December 2026.
8. The same, the page *Dual Pixel RAW*,
   <https://cam.start.canon/en/C012/manual/html/UG-04_Shooting-1_0040.html>, read 29
   December 2026.
9. Canon, *EOS-1D X Mark III: Advanced User Guide*,
   <https://cam.start.canon/en/C001/manual/html/index.html>, read 30 December 2026. The
   pages on the shooting settings, the AF settings and the drive mode.
10. Canon, *EOS R: Advanced User Guide*, for firmware 1.7.0 or later,
    <https://asia.canon/en/support/0303945201>, read 30 December 2026. Pages are the
    printed ones.
11. Canon, *PowerShot V1: Advanced User Guide*,
    <https://cam.start.canon/en/C016/manual/html/index.html>, read 30 December 2026. The
    pages on the shutter mode, Clarity and the AF area.
12. Canon, *PowerShot G5 X Mark II: Advanced User Guide*,
    <https://asia.canon/en/support/0303743601>, read 30 December 2026.
13. Canon, the contents pages of its online manuals, <https://cam.start.canon/en/>, read 30
    December 2026.
14. Canon, *EOS 650D: Instruction Manual*, page 155, on the AF method FlexiZone - Multi,
    <https://marine.manualsonline.com/manuals/mfg/canon/650d.html?p=155>, read 30
    December 2026.
