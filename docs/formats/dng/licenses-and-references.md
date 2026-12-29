# DNG: licenses and references

What the DNG notes rest on, and how each source was used. Back to
[the DNG overview](README.md).

## The specification

Adobe publishes the Digital Negative (DNG) Specification and the TIFF
documents it builds on. The notes state its facts in their own words and
quote a few words of it. It is under Adobe's copyright, so no copy is in
the repository.

Adobe also publishes a DNG software development kit, which is source code.
It was not read, and nothing here comes from it
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)).

## How other programs were used

- **ExifTool 13.68** was run on files, to compare what it reports with
  their bytes. Its documentation of the DNG and EXIF tags was read [4] [5].
  Its source was not.
- **LibRaw 0.22.3** was run on the public files, to see which layouts it
  reads and at which size. Its sample programs `unprocessed_raw` and
  `dcraw_emu` were used, and its documentation was read. Its source was
  not.

Neither is run by the tests or by CI.

## Sources

1. Adobe, *Digital Negative (DNG) Specification*, version 1.7.1.0,
   September 2023. Pages are the printed ones.
2. Adobe, *TIFF*, Revision 6.0, 3 June 1992.
3. ITU-T Recommendation T.81 (09/92), *Digital compression and coding of
   continuous-tone still images: requirements and guidelines*, the JPEG
   standard.
4. ExifTool, *DNG Tags*, <https://exiftool.org/TagNames/DNG.html>, revised
   11 December 2026.
5. ExifTool, *EXIF Tags*, <https://exiftool.org/TagNames/EXIF.html>,
   revised 12 December 2026.
6. LibRaw, *LibRaw: Samples*,
   <https://www.libraw.org/docs/Samples-LibRaw.html>, read 24 December
   2026.
7. Adobe, *TIFF Technical Note 3*, 8 April 2005, on floating-point TIFF
   files and their predictor.
8. LibTIFF, *BigTIFF Design*,
   <https://libtiff.gitlab.io/libtiff/specification/bigtiff.html>, read 28
   December 2026. It describes the 64-bit form of TIFF and names its types. Of
   LibTIFF, this page alone was read, and not its source.
9. GoPro, the README of its GPR project, <https://github.com/gopro/gpr>, read 29
   December 2026. It says what GPR and VC-5 are. Of the project, this page alone
   was read, and not its source.
