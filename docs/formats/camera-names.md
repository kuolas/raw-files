# Camera names

A camera writes its maker and its model as text, such as `NIKON
CORPORATION` and `NIKON Z6_3`, and its maker sells it under another
name, Nikon's Z6III. raw-files gives both: the text as the file records
it, and the maker's and the model's names, which it reads from that
text through a table of its own
([ADR021](../architecture-decisions/adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
This page records every entry of that table and where each fact comes
from, as
[ADR022](../architecture-decisions/adr022-names-as-their-makers-write-them.md)
asks: for each body, a file that shows its text and a document of its
maker that gives its name. For five Nikon bodies, it also gives the
sensor's format and whether the body offers raw sizes, from the maker's
documents (§5). The code is written from this page.

Where this page says *I* or *my own* files, it is me, Alvaro Kuolas,
who maintains raw-files, writing about my own cameras and shots: they
stay private, and are cited by counts or by frame numbers.

The page serves every format raw-files reads: a body writes the same
Make and Model texts in its raw files and its JPEGs.

## 1. How the facts were gathered

**The texts.** Every Make and Model text below is one that raw-files
reads from the files named, cleaned as every text value is: cut at the
first NUL and trimmed of spaces at both ends. The tests check each of
them but four, Nikon DSLRs whose public files are not among the tests'
samples. The tables of the public samples ([NEF](nef/test-data.md),
[ARW](arw/test-data.md), [JPEG](jpeg/test-data.md#2-the-sample-files))
expect each file's Make and Model, and the fixtures' tests their Model.
ExifTool, run on the same files as a reader to compare with on 30
October 2026, reported the same texts. Numbers such as "file 5146" are
raw.pixls.us ids; the camera JPEGs are named as `tests/samples.tsv`
names them. My own files are cited by count. My own files of the
ILCE-7M2 were read on 2 November 2026 by raw-files and by ExifTool as a
reader; its public file 968 has been a sample since 8 December 2026. My
own files of the D300S, D3200, D3300 and D7100 were read on 20 November
2026 by raw-files alone, and the public files of the same bodies on 24
November 2026, by raw-files alone too.

The texts that only DNG files write were read on 29 December 2026 by
raw-files, from every public file that is a DNG. The tests check two of the
makers' texts on a sample file: `SIGMA` and `Leica Camera AG`. The samples also
hold seven of the texts in §7. The other texts of DNG files are checked against
this page alone.

**The names.** Every name was read from the maker's own published
documents. A product page or manual page on the maker's website was
fetched and read as text, with the name checked in the page's title.
In a manual in PDF, the name was checked on the page given. The names
of the D300S, D3200, D3300 and D7100 were read on 20 November 2026, those
of the makers that only DNG files name on 29 December 2026, and the others
on 30 October 2026. A page that its maker no longer serves was read from the
Internet Archive, and its row gives the date of the capture. Where a maker's documents spell a name
differently, the name its product pages give is the one taken, and the other spellings are
recorded beside it (ADR022). No name is taken from another reader's
table, a retailer, a review or an encyclopedia.

**The sensor formats and raw sizes.** Each fact in §5 was read on 20
November 2026 from the body's manual in PDF, as Nikon's download center
(downloadcenter.nikonimglib.com) gives it. The sensor format is the one
the manual's specifications name, Nikon's FX or DX. Whether the body
offers raw sizes was read from the manual's page on image size. That
page says whether the size chosen applies to NEF (RAW) images. No fact
is taken from a file, another reader's table or any other source.

**The characters.** Every space in a name is an ordinary space, U+0020,
as on the pages read. Sony's α is the Greek small letter alpha, U+03B1.

## 2. Makers

A maker is recognized from its whole Make text, case included; any
other text, such as `Sony` or `NIKON` followed by more words, names no
maker.

A text enters the table once a still camera writes it. Every file with that
text then has the maker, whatever device wrote it. A text that only phones,
drones, action, 360 or video cameras, scanners or boards write names no maker.
Those of the DNG files are in [§7](#7-make-texts-that-name-no-maker).

Which maker's reader opens a file is decided by a looser test: a Make
that starts with `NIKON` or `SONY`, in any case, once trimmed, or, in a
raw file that holds Sony's private pointer, `HASSELBLAD`. A file whose
Make is `Nikon` is read as a Nikon file and has no maker here. Nikon's film
scanners write it, in two public NEF files (4269 and 4282) and a DNG (3721).
The local corpus test counts, in each format's section, the files whose
recorded Make names no maker, so a new text shows there.

| Make text | Files | Name | Maker's document |
|---|---|---|---|
| `NIKON CORPORATION` | every Nikon raw sample but the three below, the D5300 and D70 camera JPEGs, the fixtures of my own D600 and Z 9, my own D300S, D3200, D3300 and D7100 files | Nikon | [nikon.com](https://www.nikon.com/), title "Nikon" |
| `NIKON` | files 4456 (Coolpix E5700), 2082 (Coolpix E8400) and 1425 (Coolpix P7800) | Nikon | as above |
| `SONY` | the Sony raw samples from the DSC-F828 to the ILCE-7M5, the five Sony camera JPEGs | Sony | [sony.net](https://www.sony.net/), title "Sony Corporation - Home" |
| `HASSELBLAD` | file 4051 (Lunar) | Hasselblad | [hasselblad.com](https://www.hasselblad.com/), title "Hasselblad" |
| `Hasselblad` | DNG files 3009 (L1D-20c) and 5140 (L2D-20c), of the cameras on two DJI drones; the still cameras' files are below | Hasselblad | as above |
| `Canon` | `canon-powershot-g7x.jpg`; 61 DNG files | Canon | [global.canon](https://global.canon/en/), title "Canon Global" |
| `SIGMA` | files 7273 and 7278 to 7283 (fp), 6949 (fp L) and 6757 (sd Quattro) | Sigma | [sigma-global.com](https://www.sigma-global.com/en/), title "Sigma" |
| `FUJIFILM` | file 2644 (X100S) | Fujifilm | [global.fujifilm.com](https://global.fujifilm.com/en), title "Fujifilm [Global]" |
| `Leica Camera AG` | files 2988 (M8), 752 and 753 (M9), 974 (M Monochrom), 1087 (M Monochrom Typ 246), 2317 and 2318 (M Typ 240), 1603 (M10) and 7853 (M10-R) | Leica | [leica-camera.com](https://leica-camera.com/en-int), title "Leica Camera – Official \| International" |
| `LEICA CAMERA AG` | files 882 (X2), 1797 (Q), 1951 (SL), 2489 (CL), 3204 (Q2) and 7872 (SL2) | Leica | as above |
| `Light` | file 2153 (L16) | Light | [light.co/camera](https://web.archive.org/web/20171227204240/https://light.co/camera), captured on 27 December 2017, title "Light \| Camera" |
| `Panasonic` | file 2640 (DMC-LX1) | Panasonic | [its support for digital cameras](https://av.jpn.support.panasonic.com/support/global/cs/dsc/), title "Digital Camera \| Digital AV \| Support \| Panasonic Global" |
| `PENTAX` | files 827 (K-7), 830 (K-x), 873 (K-5 II), 1008 (K-01), 1143 (K20D), 1184 (K-5 II s), 1458 (K-500), 1479 (K-5), 1610 (Q), 1760 (Q7), 2235 (K-50), 2401 (645D), 3094 (K-30), 5246 (K200D) and 8172 (K-r) | PENTAX | [pentax.jp](https://web.archive.org/web/20081108120242/http://www.pentax.jp/english/), captured on 8 November 2008, title "PENTAX : Home" |
| `PENTAX Corporation` | file 2768 (K10D) | PENTAX | as above |
| `RICOH` | files 667 (GR DIGITAL 2), 2589 (GX200) and 2756 (GXR) | Ricoh | [ricoh.com](https://www.ricoh.com/), title "Ricoh Global \| Fulfillment through Work" |
| `RICOH IMAGING COMPANY, LTD.` | 19 files of 11 Pentax bodies, such as 2470 (K-1), 1074 (K-3) and 2403 (645Z); files 996 (GR), 1955 (GR II), 3115 (GR III) and 5818 (GR IIIx) | RICOH IMAGING | [ricoh-imaging.co.jp](https://www.ricoh-imaging.co.jp/english/), title "HOME \| RICOH IMAGING" |
| `PENTAX RICOH IMAGING` | file 1731 (MX-1) | RICOH IMAGING | as above, and the [notice of its new name](https://www.ricoh-imaging.co.jp/english/news/2013/20130702.html), title "COMPANY NAME CHANGE" |
| `SAMSUNG TECHWIN Co.` | files 1165 (GX10) and 1537 (GX20) | Samsung | [samsungcamera.com](https://web.archive.org/web/20080528065829/http://www.samsungcamera.com/), captured on 28 May 2008, title "Samsung Digital Camera" |
| `YI TECHNOLOGY` | file 2055 (M1) | YI | [the M1's page](https://web.archive.org/web/20170627201728/https://www.yitechnology.com/yi-m1-mirrorless-camera), captured on 27 June 2017, title "YI M1 Mirrorless Camera \| YI Technology" |

**Ricoh Imaging.** One company makes the later bodies of two brands, so one
text is on both. Its product pages say so: "PENTAX K-1 | RICOH IMAGING" and
"RICOH GR III/GR IIIx | RICOH IMAGING" are the titles of two. The text names
the company, and the Model tells the brand. Its notice of 2 July 2013 says
that PENTAX RICOH IMAGING COMPANY, LTD., formed on 1 October 2011, is RICOH
IMAGING COMPANY, LTD. from 1 August 2013. So both texts name one maker.

**Hasselblad.** The two DNG files come from drones, but Hasselblad's still
cameras write the same text. ExifTool 13.68, run as a reader on 29 December
2026, shows it on the 22 public 3FR and FFF files, such as 2058 (X1D).
raw-files does not read those formats.

**Other spellings.** The makers also write these names otherwise:

- Fujifilm's page of its cameras has FUJIFILM, in capitals.
- Ricoh Imaging's pages describe their site as "Ricoh Imaging web site".
- YI's own pages name the company YI Technology.
- Samsung's page is by Samsung Techwin, the company that made the GX bodies.

## 3. Nikon bodies

Nikon writes its older Z bodies with a space between the Z and the
rest, Z 9, Z 6, Z 30, Z f and Z fc, in their manuals and on its product
pages alike, and its newer ones without, Z6III, Z50II and Z5II. The
names follow Nikon body by body. The one other spelling found is
"Z9", in the FCC notice of the Z 9 Reference Guide (section "Notices").

| Model text | Files | Name | Maker's documents |
|---|---|---|---|
| `NIKON D600` | the frames of my own D600 in `tests/fixtures/nikon-d600/` | D600 | *D600 User's Manual*, 6MB15311-01, page 326 (specifications): "Nikon D600 Digital Camera" |
| `NIKON D300S` | files 3049 and 3052 to 3056; 647 NEF files and 1,033 JPEGs of my own | D300S | *D300S User's Manual*, 6MB05611-06, page 385 (specifications): "Nikon D300S Digital Camera"; [download center](https://downloadcenter.nikonimglib.com/en/products/12/D300S.html), title "Nikon \| Download center \| D300S" |
| `NIKON D3200` | file 743; 3,568 NEF files and 6,829 JPEGs of my own | D3200 | *D3200 Reference Manual*, 6MB22611-03, page 196 (specifications): "Nikon D3200 Digital Camera"; [download center](https://downloadcenter.nikonimglib.com/en/products/20/D3200.html), title "Nikon \| Download center \| D3200" |
| `NIKON D3300` | file 1734; 659 JPEGs of my own | D3300 | *D3300 Reference Manual*, 6MB19911-03, page 342 (specifications): "Nikon D3300 Digital Camera"; [download center](https://downloadcenter.nikonimglib.com/en/products/21/D3300.html), title "Nikon \| Download center \| D3300" |
| `NIKON D7100` | files 1855 to 1858; 400 NEF files and 2,707 JPEGs of my own | D7100 | *D7100 User's Manual*, 6MB18111-04, page 336 (specifications): "Nikon D7100 Digital Camera"; [download center](https://downloadcenter.nikonimglib.com/en/products/27/D7100.html), title "Nikon \| Download center \| D7100" |
| `NIKON Z 9` | files 5146 to 5148; the fixtures of my own Z 9 | Z 9 | *Z 9 Reference Guide*, for firmware 5.20, page 951 (specifications): "Nikon Z 9 Digital Camera"; [online manual](https://onlinemanual.nikonimglib.com/z9/en/), title "Z 9 Reference Guide"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z_9/), title "Z 9 \| Mirrorless Cameras \| Nikon Consumer"; [Nikon USA](https://www.nikonusa.com/p/z-9/1669/overview), title "Nikon Z 9 Mirrorless Camera …" |
| `NIKON Z 6` | file 3587 | Z 6 | [online manual](https://onlinemanual.nikonimglib.com/z7_z6/en/), title "Z 7/Z 6 Online Manual"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z_6/), title "Z 6 \| Mirrorless Cameras …" |
| `NIKON Z 30` | file 5812 | Z 30 | [online manual](https://onlinemanual.nikonimglib.com/z30/en/), title "Z 30 Reference Guide"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z_30/), title "Z 30 \| Mirrorless Cameras …" |
| `NIKON Z f` | file 6887 | Z f | [online manual](https://onlinemanual.nikonimglib.com/zf/en/), title "Z f Reference Guide"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z_f/), title "Z f \| Mirrorless Cameras …"; [Nikon USA](https://www.nikonusa.com/p/z-f/1761/overview), title "Nikon Z f Mirrorless Camera …" |
| `NIKON Z fc` | file 8559 | Z fc | [online manual](https://onlinemanual.nikonimglib.com/zfc/en/), title "Z fc Reference Guide"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z_fc/), title "Z fc \| Mirrorless Cameras …" |
| `NIKON Z50_2` | files 7767 and 7770 | Z50II | [online manual](https://onlinemanual.nikonimglib.com/z50II/en/), title "Z50II Reference Guide"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z50_2/), title "Z50II \| Mirrorless Cameras …" |
| `NIKON Z5_2` | files 7735 and 7736 | Z5II | [online manual](https://onlinemanual.nikonimglib.com/z5II/en/), title "Z5II Reference Guide"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z5_2/), title "Z5II \| Mirrorless Cameras …" |
| `NIKON Z6_3` | files 7808 to 7810, 7812 and 7813 | Z6III | [online manual](https://onlinemanual.nikonimglib.com/z6III/en/), title "Z6III Reference Guide"; [product page](https://imaging.nikon.com/imaging/lineup/mirrorless/z6_3/), title "Z6III \| Mirrorless Cameras …" |

## 4. Sony bodies

Sony's photo gallery on sony.net, its marketing site for its cameras,
has a page for each body, whose title begins "Sony Corporation - Photo
Gallery |" and then the name, with a space before the numeral: α7 IV.
The Help Guide of each body, its manual on helpguide.sony.net, gives
the name on its first page without that space, α7IV, or, for the older
bodies, only as an α logo. The names follow the gallery; the Help
Guide's spelling is in the last column.

| Model text | Files | Name | Gallery page | Help Guide's first page |
|---|---|---|---|---|
| `ILCE-1` | file 4466 | α1 | [ILCE-1](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-1/) | [α1](https://helpguide.sony.net/ilc/2040/v1/en/index.html) |
| `ILCE-1M2` | file 7835 | α1 II | [ILCE-1M2](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-1M2/) | [α1II](https://helpguide.sony.net/ilc/2440/v1/en/index.html) |
| `ILCE-6000` | `sony-ilce-6000.jpg` | α6000 | [ILCE-6000](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-6000/) | [logo only](https://helpguide.sony.net/gbmig/45349331/v1/en/index.html) |
| `ILCE-6700` | file 6736 | α6700 | [ILCE-6700](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-6700/) | [α6700](https://helpguide.sony.net/ilc/2320/v1/en/index.html) |
| `ILCE-7M2` | file 968; 76 ARW files and 72 JPEGs of my own | α7 II | [ILCE-7M2](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7M2/) | [logo only](https://helpguide.sony.net/ilc/1450/v1/en/index.html) |
| `ILCE-7M3` | `sony-ilce-7m3.jpg` | α7 III | [ILCE-7M3](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7M3/) | [α7III](https://helpguide.sony.net/ilc/1720/v1/en/index.html) |
| `ILCE-7M4` | files 6929 to 6931, 6933 and 6936 | α7 IV | [ILCE-7M4](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7M4/) | [α7IV](https://helpguide.sony.net/ilc/2110/v1/en/index.html) |
| `ILCE-7M5` | files 8846 to 8850 | α7 V | [ILCE-7M5](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7M5/) | [α7V](https://helpguide.sony.net/ilc/2540/v1/en/index.html) |
| `ILCE-7RM2` | files 1310 and 1311, `sony-ilce-7rm2.jpg` | α7R II | [ILCE-7RM2](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7RM2/) | [logo only](https://helpguide.sony.net/ilc/1520/v1/en/index.html) |
| `ILCE-7RM3` | files 3251 and 3255 | α7R III | [ILCE-7RM3](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7RM3/) | [α7RIII](https://helpguide.sony.net/ilc/1710/v1/en/index.html) |
| `ILCE-7S` | file 1582 | α7S | [ILCE-7S](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7S/) | [logo only](https://helpguide.sony.net/ilc/1420/v1/en/index.html) |
| `ILCE-7SM3` | file 5418 | α7S III | [ILCE-7SM3](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-7SM3/) | [α7SIII](https://helpguide.sony.net/ilc/2010/v1/en/index.html) |
| `ILCE-9` | files 1541 and 1542 | α9 | [ILCE-9](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-9/) | [α9](https://helpguide.sony.net/ilc/1650/v1/en/index.html) |
| `ILCE-9M3` | files 7361 and 7364 | α9 III | [ILCE-9M3](https://www.sony.net/Products/di_photo-gallery/camera/ILCE-9M3/) | [α9III](https://helpguide.sony.net/ilc/2380/v1/en/index.html) |

## 5. Sensor format and raw sizes

Some Nikon files record no image area or no raw size. raw-files then
takes each one it lacks from the body's row below
([ADR011](../architecture-decisions/adr011-metadata-from-standard-tags.md)):

- Where Nikon's crop code is "off" or missing, the image area is the
  body's sensor format.
- Where a raw file records no raw size and the body offers none, the
  raw size is large.

Each row joins a body to the manual that states its two facts.
The other bodies of §3 and §4 have no row yet, so this table gives them
neither fact.

| Model text | Sensor format | Raw sizes | Maker's document |
|---|---|---|---|
| `NIKON D600` | FX | none | *D600 User's Manual*, 6MB15211-06, pages 326 (specifications) and 94 (image size) |
| `NIKON D300S` | DX | none | *D300S User's Manual*, 6MB05611-06, pages 385 (specifications) and 69 (image size) |
| `NIKON D3200` | DX | none | *D3200 Reference Manual*, 6MB22611-03, pages 196 (specifications) and 45 (image size) |
| `NIKON D3300` | DX | none | *D3300 Reference Manual*, 6MB19911-03, pages 342 (specifications) and 86 (image size) |
| `NIKON D7100` | DX | none | *D7100 User's Manual*, 6MB18111-04, pages 336 (specifications) and 67 (image size) |

The D600's specifications name its format beside the image sensor. The
others name it beside the angle of view. "None" means the image size
chosen applies to JPEG images alone, or also to TIFF on the D300S. Each
manual says so: a NEF (RAW) image keeps one size, whatever the setting.
The D600's facts come from the edition Nikon's download center gives,
6MB15211-06; §3 cites the edition 6MB15311-01 for its name.

## 6. Bodies without a name

Every body not listed above has no name in raw-files: the program
reading its file gets the recorded text alone. The table holds:

- the Nikon Z bodies and Sony ILCE bodies the public samples and
  fixtures show;
- Nikon's D300S, D3200, D3300 and D7100, which public files and my own
  show;
- my own D600 and ILCE-7M2.

The other bodies the samples show wait for an entry of their own:

- Nikon's other DSLRs, Sony's DSLRs, and both makers' compacts;
- Sony's SLT-A55V and SLT-A99V;
- three more mirrorless bodies, Nikon's 1 J1, Sony's NEX-5 and
  Hasselblad's Lunar;
- Canon's PowerShot G7 X;
- the bodies of the makers that only DNG files show, such as Leica's and
  Pentax's.

## 7. Make texts that name no maker

The public DNG files hold 50 Make texts, and another 12 files record none. §2
has 16 of the texts. The 34 below name no maker. No still camera writes them in
a file read for this page, but for `Eyedeas`, which lacks a document of its
maker (ADR022). The last column says what wrote the files, as their Model text tells it. No maker's document was read for
it, except where a row links one.

| Make text | Files | Written by |
|---|---|---|
| `Apple` | 915, 939, 1207, 2835, 3372 and 4264 | iPhones |
| `Arashi Vision` | 4177 | a 360 camera, the Insta360 One2 |
| `asus` | 2915 and 3418 | phones |
| `Autel` | 1529 | a drone |
| `Autel Robotics` | 3876 | a drone |
| `bq` | 3489 | a phone |
| `DJI` | 1052, 2155, 4741, 4785, 4898, 7823 and 8041; 3214 | drones; an action camera |
| `Eyedeas` | 2824 | the E1, which [Z CAM's page](https://www.z-cam.com/support/about/) calls its own; no document of a maker named Eyedeas was found |
| `FIMI` | 2989 | a drone |
| `Google` | 2206, 3496, 3502, 4176, 5961, 6168 and 7751 | Pixel phones |
| `google` | 3662 | a phone of another maker, Xiaomi's MI 8 |
| `GoPro` | 17 files, such as 936 and 4883 | action cameras, and a 360 camera (7370 and 7371) |
| `HMD Global` | 3232 | a Nokia phone |
| `HTC` | 1265 | a phone |
| `HUAWEI` | 18 files, such as 1093 and 4099 | phones |
| `KanDao` | 3023 to 3025 | a 360 camera |
| `Kandao` | 4709 | a 360 camera |
| `LG Mobile` | 1043, 1193, 1950 and 2685 | phones |
| `LGE` | 1110, 1607, 1677, 3600 and 3864 | phones |
| `MADV` | 3045 | a 360 camera |
| `Make` | 2916 | a phone, the Lumia 930; the text is the tag's name |
| `Microsoft` | 1564 | a phone |
| `motorola` | 1103, 2456 and 3554 | phones |
| `Nikon` | 3721 | a film scanner, the LS-5000 |
| `Nokia` | 612 | a phone |
| `OnePlus` | 1328, 1372, 2130 and 4128 | phones |
| `PARROT` | 1027 and 1287 | drones |
| `Plustek` | 3215 and 4272 | film scanners |
| `RaspberryPi` | 4169, 4171 and 4172 | a camera module for a board |
| `Realme` | 3466 | a phone |
| `samsung` | 21 files, such as 1188 and 6734 | phones |
| `Xiaomi` | 3228, 3816, 3973, 3974, 4003 and 4233 | phones |
| `XIAOYI` | 2061, 2599 and 3229 | action cameras |
| `Yuneec` | 1383 and 1421 | cameras of drones |
