# Lens names

A lens reports to the camera which lens it is, and some files record
that identifier where they record no name. raw-files looks the
identifier up in a table of its own, for the lens's maker and the name
its maker sells it under
([ADR022](../architecture-decisions/adr022-names-as-their-makers-write-them.md)).
This page records every row of that table and where each fact comes
from:

- the files that show the lens's identifier;
- who says which lens it is;
- a document of the lens's maker that gives its name.

It also gives the text raw-files builds for a lens with no name (§7).
The code is written from this page.

Where this page says *I* or *my own*, it is me, Alvaro Kuolas, who
maintains raw-files, writing about my own lenses and shots: they stay
private, and are cited by counts.

The page serves every format raw-files reads: a body records the same
identifier in its raw files and its JPEGs.

## Contents

- [1. How the facts were gathered](#1-how-the-facts-were-gathered)
- [2. Makers](#2-makers)
- [3. F-mount lenses on Nikon bodies](#3-f-mount-lenses-on-nikon-bodies)
- [4. E-mount lenses on Sony bodies](#4-e-mount-lenses-on-sony-bodies)
- [5. Identifiers without a name](#5-identifiers-without-a-name)
- [6. Sony's A-mount numbers](#6-sonys-a-mount-numbers)
- [7. The text built from a lens's range](#7-the-text-built-from-a-lenss-range)
- [8. What each file's lens is shown as](#8-what-each-files-lens-is-shown-as)
- [9. How to send a lens](#9-how-to-send-a-lens)

## 1. How the facts were gathered

**The identifiers.** Each was read by raw-files alone, from the files
counted, on 2 December 2026. The public files are the files of
raw.pixls.us and the 11 sample JPEGs; raw-files opened 518 of them.
My own files are 163,768. How a file records an identifier, and when it
is trusted, is in the
[NEF notes](nef/makernote-and-metadata.md#7-lensdata-and-shotinfo) and
the [ARW notes](arw/makernote-and-metadata.md#what-the-deciphered-blocks-hold).
No identifier was taken from a table or a list, and no other reader was
run on any file.

**Who says which lens it is.** Each row says who:

- *mine*: I say so. It is a lens of my own, used on the bodies named.
- *the lens itself*: a Z-mount or an E-mount lens reports its name, and
  the file records it beside the identifier. The row quotes that text.

A row sent by someone else will carry their name ([§9](#9-how-to-send-a-lens)).

**The names.** Each name was read on 2 December 2026, in the title of a
page of its maker, which was fetched and read as text. The page is the
maker's product page where one was read, else its download page. For
Sony it is the photo gallery, as for a
[body](camera-names.md#4-sony-bodies). Sony's product pages refused the
fetch. One lens has none of these, and its name is in a heading of Nikon's
history pages.
Where a maker's pages write a name differently, the notes record the
others beside it (ADR022). No name is taken from another reader's
table, a retailer, a review or an encyclopedia.

**The characters.** Every space in a name is an ordinary space, U+0020.

## 2. Makers

A lens's maker is the company, and its name is its maker's. Nikon's and
Sony's are in the [camera names](camera-names.md#2-makers). Sigma makes
no camera in the files raw-files has read, so it has no Make text. Its
name is here:

| Name | Maker's document |
|---|---|
| Sigma | [sigma-global.com](https://www.sigma-global.com/en/), title "Sigma" |

## 3. F-mount lenses on Nikon bodies

The identifier is eight bytes, in hexadecimal: LensData's seven and the
lens type of tag 0x0083. Its range and its type are read from the file.
A row holds the identifier whole; no byte is left out. Two rows may give
one name.

| Identifier | Range, type | My files | Public files | Who says | Maker | Name |
|---|---|---|---|---|---|---|
| `68 42 3C 60 2A 3C 6E 06` | 28-80 f/3.3-5.6, 6 | D3200 1 | D70 1: `nikon-d70.jpg` | mine | Nikon | AF Zoom-Nikkor 28-80mm f/3.3-5.6G |
| `76 58 50 50 14 14 7A 02` | 50 f/1.8, 2 | D300S 1,306, D7200 304 | D70 1: file 2060 | mine | Nikon | AF Nikkor 50mm f/1.8D |
| `9A 40 2D 53 2C 3C 9C 0E` | 18-55 f/3.5-5.6, 14 | D3200 5,380 | D3000 1, D60 1: files 2161 and 3698 | mine | Nikon | AF-S DX NIKKOR 18-55mm f/3.5-5.6G VR |
| `9E 38 11 29 34 3C 4B 06` | 8-16 f/4.5-5.6, 6 | D3200 482, D7200 271, D3300 89 | none | mine | Sigma | 8-16mm F4.5-5.6 DC HSM |
| `9E 40 2D 6A 2C 3C A0 0E` | 18-105 f/3.5-5.6, 14 | D7100 3,108, D3200 5 | D7200 4: files 832 to 834 and 836 | mine | Nikon | AF-S DX NIKKOR 18-105mm f/3.5-5.6G ED VR |
| `9F 58 44 44 14 14 A1 06` | 35 f/1.8, 6 | D7200 898, D3200 540, D300S 270, D600 44 | D2Xs 2, D3100 1: files 2871, 9066 and 4229 | mine | Nikon | AF-S DX NIKKOR 35mm f/1.8G |
| `A0 40 2D 53 2C 3C CA 8E` | 18-55 f/3.5-5.6, 142 | D7200 3,366, D600 112 | D3400 1, D3500 1, D5300 1: files 1561 and 2902, `nikon-d5300.jpg` | mine | Nikon | AF-P DX NIKKOR 18-55mm f/3.5-5.6G VR |
| `A0 54 50 50 0C 0C A2 06` | 50 f/1.4, 6 | Z 9 522, D600 224 | D810 7, D600 4: files 2029, 2031 to 2036, and 916 to 919 | mine | Nikon | AF-S NIKKOR 50mm f/1.4G |
| `A1 40 2D 53 2C 3C CB 86` | 18-55 f/3.5-5.6, 134 | D3300 494 | none | mine | Nikon | AF-P DX NIKKOR 18-55mm f/3.5-5.6G |
| `AB 44 5C 8E 34 3C D6 CE` | 70-300 f/4.5-5.6, 206 | Z 9 14,107, D7200 4,090, D600 1,454 | none | mine | Nikon | AF-P NIKKOR 70-300mm f/4.5-5.6E ED VR |
| `AC 38 53 8E 34 3C AE 0E` | 55-300 f/4.5-5.6, 14 | D3200 3,989, D7200 2,706, D300S 99 | none | mine | Nikon | AF-S DX NIKKOR 55-300mm f/4.5-5.6G ED VR |
| `B1 48 48 48 24 24 B3 06` | 40 f/2.8, 6 | D3300 76 | none | mine | Nikon | AF-S DX Micro NIKKOR 40mm f/2.8G |

My Z 9's files of two of the lenses were shot through the FTZ adapter.
They record the body's built text as the model: `50mm f/1.4G` for the
`A0 54` row and `VR 70-300mm f/4.5-5.6E` for the `AB 44` row. None of my
other files of these rows records a model.

The documents of each name, in the order of the table:

| Name | Maker's document |
|---|---|
| AF Zoom-Nikkor 28-80mm f/3.3-5.6G | [Nikon's product history, the 2000s](https://imaging.nikon.com/imaging/information/products_history/2000/), the lens's heading; [story 63](https://imaging.nikon.com/imaging/information/story/0063/) of Nikon's "NIKKOR - The Thousand and One Nights", heading. No product or download page of the lens was found |
| AF Nikkor 50mm f/1.8D | [Nikon USA](https://www.nikonusa.com/p/af-nikkor-50mm-f18d/2137/overview), title "Nikon AF Nikkor 50mm f/1.8D …"; [download center](https://downloadcenter.nikonimglib.com/en/products/300/AF_Nikkor_50mm_f_18D.html). Nikon's page in Japanese writes "[AI AF Nikkor 50mm f/1.8D](https://nij.nikon.com/products/lineup/nikkor/fmount/ai_af_nikkor_50mm_f18d/)" |
| AF-S DX NIKKOR 18-55mm f/3.5-5.6G VR | [download center](https://downloadcenter.nikonimglib.com/en/products/273/AF-S_DX_NIKKOR_18-55mm_f_35-56G_VR.html), title "Nikon \| Download center \| AF-S DX NIKKOR 18-55mm f/3.5-5.6G VR"; Nikon USA's [press release](https://www.nikonusa.com/press-room/new-nikon-af-s-dx-nikkor-18-55) |
| 8-16mm F4.5-5.6 DC HSM | [Sigma](https://www.sigma-global.com/en/lenses/8_16_45_56/), title "8-16mm F4.5-5.6 DC HSM \| LENSES \| Sigma" |
| AF-S DX NIKKOR 18-105mm f/3.5-5.6G ED VR | [download center](https://downloadcenter.nikonimglib.com/en/products/275/AF-S_DX_NIKKOR_18-105mm_f_35-56G_ED_VR.html), title "Nikon \| Download center \| AF-S DX NIKKOR 18-105mm f/3.5-5.6G ED VR" |
| AF-S DX NIKKOR 35mm f/1.8G | [product page](https://imaging.nikon.com/imaging/lineup/lens/f-mount/singlefocal/normal/af-s_dx_35mmf_18g/), title "AF-S DX NIKKOR 35mm f/1.8G \| F mount Lenses \| Nikon Consumer" |
| AF-P DX NIKKOR 18-55mm f/3.5-5.6G VR | [Nikon USA](https://www.nikonusa.com/p/af-p-dx-nikkor-18-55mm-f35-56g-vr/20059/overview), title "AF-P DX NIKKOR 18-55mm f/3.5-5.6G VR \| Interchangeable Lens from Nikon" |
| AF-S NIKKOR 50mm f/1.4G | [product page](https://imaging.nikon.com/imaging/lineup/lens/f-mount/singlefocal/normal/af-s_50mmf_14g/), title "AF-S NIKKOR 50mm f/1.4G \| F mount Lenses \| Nikon Consumer" |
| AF-P DX NIKKOR 18-55mm f/3.5-5.6G | [Nikon USA](https://www.nikonusa.com/p/af-p-dx-nikkor-18-55mm-f35-56g/20060/overview), title "AF-P DX NIKKOR 18-55mm f/3.5-5.6G \| Interchangeable Lens from Nikon" |
| AF-P NIKKOR 70-300mm f/4.5-5.6E ED VR | [product page](https://imaging.nikon.com/imaging/lineup/lens/f-mount/zoom/telephotozoom/af-p_70-300mmf_45-56e_ed_vr/), title "AF-P NIKKOR 70-300mm f/4.5-5.6E ED VR \| F mount Lenses \| Nikon Consumer" |
| AF-S DX NIKKOR 55-300mm f/4.5-5.6G ED VR | [download center](https://downloadcenter.nikonimglib.com/en/products/284/AF-S_DX_NIKKOR_55-300mm_f_45-56G_ED_VR.html), title "Nikon \| Download center \| AF-S DX NIKKOR 55-300mm f/4.5-5.6G ED VR" |
| AF-S DX Micro NIKKOR 40mm f/2.8G | [product page](https://imaging.nikon.com/imaging/lineup/lens/f-mount/specialpurpose/micro/af-s_dx_micro40mmf_28g/), title "AF-S DX Micro NIKKOR 40mm f/2.8G \| F mount Lenses \| Nikon Consumer" |

The pages of the 28-80mm and the 50mm f/1.8D write Nikkor, and the other
pages NIKKOR. Each name keeps what its page has.

## 4. E-mount lenses on Sony bodies

The identifier is the lens's number. The lens reports its own name,
which the file records as its model.

| Number | Range | My files | Public files | Who says | Maker | Name | Maker's document |
|---|---|---|---|---|---|---|---|
| 32813 | 28-70 f/3.5-5.6 | ILCE-7M2 782 | ILCE-7 1, ILCE-7R 1: files 1536 and 846 | the lens itself, `FE 28-70mm F3.5-5.6 OSS`; it is mine | Sony | FE 28-70 mm F3.5-5.6 OSS | [photo gallery](https://www.sony.net/Products/di_photo-gallery/lens/SEL2870/), title "Sony Corporation - Photo Gallery \| FE 28-70 mm F3.5-5.6 OSS" |
| 32824 | 50 f/1.8 | ILCE-7M2 1,205 | none | the lens itself, `FE 50mm F1.8`; it is mine | Sony | FE 50mm F1.8 | [photo gallery](https://www.sony.net/Products/di_photo-gallery/lens/SEL50F18F/), title "Sony Corporation - Photo Gallery \| FE 50mm F1.8" |

The gallery page of the 28-70 writes `28-70 mm` with a space in its
title and heading. Its photo captions and the lens itself write no
space. The name keeps the title's.

## 5. Identifiers without a name

A lens not listed above has no name in raw-files. No F-mount lens
of them is stated by anyone. A Z-mount or an E-mount lens states itself,
and its maker's page has not been read for it yet. The identifiers seen
with no row, on the public files, by kind:

| Kind | Identifiers | Files | Bodies | Files with no recorded model |
|---|---|---|---|---|
| F-mount | 36 | 138 | 40 | 122 |
| Z-mount | 9 | 81 | 14 | 0 |
| E-mount | 24 | 86 | 36 | 0 |
| A-mount, Sony's (§6) | 21 | 31 | 30 | 17 |

One F-mount identifier on my files has no row either:
`A1 40 2D 53 2C 3C CB 06`, on 335 files of my D7200. I had an AF-S DX and
an AF-P DX 18-55mm, both sold since, and cannot say which one it was. The
D3300's identifier differs from it in the lens type byte alone, 134 for 6.
Bit 7 of that byte is set on the D3300's, and is named AF-P in ExifTool's
documentation ([its bits](nef/makernote-and-metadata.md#2-key-tags)). The
335 files are from firmware 1.01, and Nikon's
[D7200 firmware page](https://downloadcenter.nikonimglib.com/en/download/fw/287.html)
adds support for AF-P lenses at 1.03. In my D7200 folder, the camera
files of two other AF-P lenses, all at 1.03, set the bit. So the 335
files may be the AF-P lens too, but that is an inference and no
statement.

## 6. Sony's A-mount numbers

A Sony body records an A-mount lens's number in 0xB027, or an adapter's.
It is on 31 public files of 30 bodies, with 21 different numbers. One of
them, 61213 on file 1080, an ILCE-7SM2, is an EF lens's number behind an
adapter ([ARW notes](arw/makernote-and-metadata.md#95-lens)). 17 of the
files record no model: 16 raw files of the DSLR-A100 to A560 and one sample
JPEG. No row is keyed by such a number, and raw-files gives no name for
one.
Newer bodies pair three of the numbers, 24, 55 and 128, with a text,
but two of the texts are ranges alone. ExifTool's documentation of the
Sony tags says that a lens and its later version may share one number
([ARW notes](arw/makernote-and-metadata.md#95-lens)).
I have no A-mount lens. The DSLR-A500's and A550's range is in LensSpec
alone, which raw-files does not read (2 public files).

## 7. The text built from a lens's range

For a lens with no name and no recorded model, raw-files builds a text
from the range, the last text `Lens::display_name` tries:
`[VR ]<focal>mm f/<aperture>[E|G|D]`
([ADR011](../architecture-decisions/adr011-metadata-from-standard-tags.md),
[ADR021](../architecture-decisions/adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).

- The focal length is the shortest and the longest joined by `-`, or one
  number where both are written alike. The aperture is written likewise.
- A number is written by value, rounded to two decimals, with no
  trailing zeros: 450/100, 45/10 and 9/2 are all `4.5`.
- An F-mount identifier's eighth byte, the lens type, adds the rest
  ([its bits](nef/makernote-and-metadata.md#2-key-tags)).
  Bit 3 adds `VR ` in front. Bit 6 adds `E` after the aperture, else
  bit 2 adds `G`, else bit 1 adds `D`.
- A range that is not whole, or has a zero, gives no text. No measured
  file holds part of a range.

The text was compared with the model a Nikon body builds and records for
an F-mount lens. It is equal on every file that holds both:

| Lens type | Public files | My files | Bodies |
|---|---|---|---|
| 6 | 12 | 522 | D6, Z fc; Z 9 |
| 14 | 4 | 0 | D780 |
| 206 | 0 | 14,107 | Z 9 |

Types 2, 70, 78, 134 and 142 have no such file. They are 26 public files
and 5,582 of mine, whose texts are built by the same bits. No file shows
`D` with a recorded text. My own 50mm f/1.8D has lens type 2, which sets
bit 1 alone, and its name has the D. A text of a
Sony body writes `F1.8` in place of `f/1.8`; raw-files writes one form
for every maker.

## 8. What each file's lens is shown as

A lens with no name is shown by the model its file records, else by
the text built from its range (§7). On 4 December 2026, raw-files'
corpus test counted where each file's text to show comes from. It read
the 498 NEF, NRW and ARW files of raw.pixls.us and the 11 sample
JPEGs, by the camera's maker:

| Camera's maker | Files | Name | Recorded model | Built text | None |
|---|---|---|---|---|---|
| Nikon | 292 | 25 | 112 | 126 | 29 |
| Sony | 213 | 2 | 155 | 32 | 24 |
| Hasselblad | 1 | 0 | 1 | 0 | 0 |
| Canon | 1 | 0 | 0 | 0 | 1 |
| No maker raw-files recognizes | 2 | 0 | 0 | 0 | 2 |

The 56 files with none record no lens model, no identifier with a row
and no whole range:

- 23 of cameras with a fixed lens that record no range: 17 raw files
  and 3 sample JPEGs of Nikon's Coolpix bodies, the E5400 to E8800
  among them, 2 raw files of Sony's DSC-F828 and DSC-R1, and the Canon
  PowerShot G7 X's sample JPEG;
- 9 Nikon files whose lens reports nothing, with lens type 1 and no
  range, as a lens with no CPU: 2 of the D2H, 1 of the D3X and 6 of the
  Df;
- 17 Sony files of A-mount bodies that record the lens's number alone
  (§6);
- 5 Sony files whose lens reports nothing, as a manual lens does: 1 of
  the ILCE-3500, 2 of the ILCE-7M2 and 2 of the ILCE-7S;
- 2 scans of Nikon's film scanners, the Coolscan IV ED and V ED, whose
  Make text raw-files does not recognize.

## 9. How to send a lens

Anyone can, with no code, by an
[issue](https://github.com/kuolas/raw-files/issues/new/choose) that says:

- which lens it is, and that it is the sender's own;
- where a file that records its identifier is published. It has to be
  where the sample files come from, under a license they may enter by
  ([sample-files.md](sample-files.md#2-how-a-sample-comes-in));
- the maker's own page that gives the lens's name.

I read the identifier with raw-files, check the page, and write the row,
crediting the sender. The file has to be published, so that a reader of
this page can check the row.

A Z-mount or an E-mount lens reports its name, so its file states which
lens it is. Such a file and the maker's page are enough.
