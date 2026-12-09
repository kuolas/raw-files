# TIFF pictures: licenses and references

A TIFF picture is described by two published standards, TIFF 6.0 and
Exif. This page records where each is published and on what terms,
which files these notes rest on, why no camera's file is a sample, and
how the notes keep to the clean-room rule. Back to
[the TIFF overview](README.md).

Claims carry the confidence tags of the TIFF notes
([README](README.md#confidence-tags)). Numbers in brackets point to the
[Sources](#sources) at the end.

**This is not legal advice.** It is a record of what we found.

## 1. The standards

| Standard | Edition read | Availability | Conf. |
|---|---|---|---|
| Exif: CIPA DC-008, technically equivalent to JEITA CP-3451H | Exif 3.1, CIPA DC-008-Translation-2026 (January 2026) | As on the [JPEG page](../jpeg/licenses-and-references.md#1-the-standards) [1] | P |
| TIFF | Revision 6.0, Final, June 3, 1992 | As on the [NEF page](../nef/licenses-and-references.md) [2] | S |

The two describe the container and the metadata. The pixels of a TIFF
picture are not compressed, so no coding process is involved. **[P]**

A maker's own documentation says which of its bodies write the file.
These notes read one, the manual of the Nikon D300S, which Nikon
publishes on its download center. [3] **[P]**

## 2. The files

- **The public raw files.** The measurement of how a picture is told
  from a raw file ran on my copy of raw.pixls.us, whose files are
  public
  ([container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement)).
  [4] The four points take none of them for a picture. Of its 20 files
  named `.tif`, 14 are refused by the third or the fourth point, and 6
  by the second. **[F]**
- **No camera's TIFF picture under an open license.** I searched
  Wikimedia Commons on 8 December 2026 for the TIFF files of 26 Nikon
  bodies, by the category that names each camera. None I found is as
  a camera wrote it: each one of a camera's own size that I opened was
  saved by an editor. **[F]** So no camera's TIFF is among the
  sample files, and the tests build a file as the Exif standard lays
  out its sample
  ([container-and-metadata.md, section 1.1](container-and-metadata.md#11-what-the-standard-defines)).
- **The D810 file.** One TIFF that a Nikon D810 wrote is published by
  its owner on his own site, under his copyright. I read its
  directories there, by requests for the parts of the file that hold
  them, and kept no copy. Nothing of it is in the repository but facts
  about its structure: how many entries an IFD has, and what a tag
  holds. Facts are not the work a copyright covers. **[I]** I may not
  pass the file on, so it is not named, and no test downloads it.

## 3. Other projects

No other project's source code was read for these pages. The facts come
from the two standards, Nikon's manual and the files of section 2,
read with scripts written for the purpose. **[I]** Under the
clean-room rule
([ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)),
no code, comment or table is taken from a TIFF or Exif library,
whatever its license.

## 4. Clean-room guidance for raw-files

The guidance of the JPEG notes holds here unchanged
([JPEG page, section 4](../jpeg/licenses-and-references.md#4-clean-room-guidance-for-raw-files)):
the standards' tag numbers and layouts are facts, stated in these
pages' own words with the section and the page; a file confirms a fact
where it can; and another reader's output is a comparison, not a
source.

## Sources

Documents 1 and 2 were downloaded and read on 9 November 2026, and
document 3 on 20 November 2026.

[1] CIPA DC-008-Translation-2026, "Exchangeable image file format for
    digital still cameras: Exif Version 3.1" (January 2026),
    https://www.cipa.jp/std/documents/download_e.html?CIPA_DC-008-2026-E.
    **[P]**
[2] Adobe Systems, "TIFF, Revision 6.0", Final, June 3, 1992; the
    copy Adobe published. **[P]**
[3] Nikon, *D300S User's Manual*, 6MB05611-06, from the D300S page of
    Nikon's download center,
    https://downloadcenter.nikonimglib.com/en/products/12/D300S.html.
    **[P]**
[4] raw.pixls.us, https://raw.pixls.us/: the sample files cited by
    body and number on these pages. **[P]**
