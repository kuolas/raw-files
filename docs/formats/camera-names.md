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
maker that gives its name. For most Canon bodies it also gives the
sensor's format (§5). For five Nikon bodies it gives that, and whether the
body offers raw sizes (§6), from the maker's documents too. The code is written from this page.

Where this page says *I* or *my own* files, it is me, Alvaro Kuolas,
who maintains raw-files, writing about my own cameras and shots: they
stay private, and are cited by counts or by frame numbers.

The page serves every format raw-files reads: a body writes the same
Make and Model texts in its raw files and its JPEGs.

## 1. How the facts were gathered

**The texts.** Every Make and Model text below is one that raw-files
reads from the files named, but for Canon's CR2 files, which it does not
open. A text is cleaned as every text value is: cut at the first NUL and
trimmed of spaces at both ends. The tests check each text of Nikon's and
Sony's bodies but four, Nikon DSLRs whose public files are not among the
tests' samples. The tables of the public samples ([NEF](nef/test-data.md),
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

The texts of Canon's bodies were read from 29 to 31 December 2026: those of the
CR3, CR2 and DNG files and of 5,984 JPEGs of mine. A script of my own read the
public files, and ExifTool, run as a reader, gives the same text on all 307 of them. It
alone read my JPEGs. raw-files read the texts of the samples, which the tests
check. The tests also check that each text of the public CR3 files has its name.

The texts that only DNG files write were read on 29 December 2026 by
raw-files, from every public file that is a DNG. The tests check two of the
makers' texts on a sample file: `SIGMA` and `Leica Camera AG`. The samples also
hold seven of the texts in §8. The other texts of DNG files are checked against
this page alone.

**The names.** Every name was read from the maker's own published
documents. A product page or manual page on the maker's website was
fetched and read as text, with the name checked in the page's title.
In a manual in PDF, the name was checked on the page given. The names
of the D300S, D3200, D3300 and D7100 were read on 20 November 2026, those
of the makers that only DNG files name on 29 December 2026, Canon's on 31
December 2026, and the others on 30 October 2026. A page that its maker no
longer serves was read from the Internet Archive, and its row gives the date
of the capture. Where a maker's documents spell a name differently, the name
its product pages give is the one taken, and the other spellings are recorded
beside it (ADR022). No name is taken from another reader's
table, a retailer, a review or an encyclopedia.

**The sensor formats and raw sizes.** A Canon body's sensor format is the one its page
in the Camera Museum names, read with its name. Each fact in §6 was read on 20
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
Those of the DNG files are in [§8](#8-make-texts-that-name-no-maker).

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
| `Canon` | every CR3 file, 61 DNG files and the Canon camera JPEGs | Canon | [global.canon](https://global.canon/en/), title "Canon Global" |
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

## 5. Canon bodies

Canon's Camera Museum, on global.canon, has a page for nearly every camera
that Canon has sold. The page gives the name in Japan, in the Americas, and in Europe,
Asia and Oceania. Many EOS bodies have a name of their own in each: the EOS
800D is the EOS Rebel T7i in the Americas and the EOS Kiss X9i in Japan.

**Each name has a row of its own.** The body writes another Model text in each
region, such as `Canon EOS 800D` and `Canon EOS REBEL T7i`. The row gives the
name that the page has for that region.

**The name is spelled as the page spells it.** The text a body writes often
differs in more than the brand:

- in its capitals: `Canon EOS REBEL T2i` is the EOS Rebel T2i, and
  `Canon EOS KISS M` the EOS Kiss M. The other way round, `Canon EOS Rebel SL3` is
  the EOS REBEL SL3, since its page has the word in capitals, unlike the pages
  of the older Rebels;
- in a short form of the version: `Canon EOS R6m2` is the EOS R6 Mark II;
- in the word DIGITAL: `Canon EOS 350D DIGITAL` is the EOS 350D, and
  `Canon PowerShot SD950 IS` the PowerShot SD950 IS DIGITAL ELPH.

One name can have two texts: `Canon EOS Rebel T7i` and `Canon EOS REBEL T7i`
are both in files.

Three pages need a word more:

- the page of the EOS 5DS and 5DS R has "EOS 5Ds" for Japan. The spelling of
  the other two regions is taken, which the texts have too;
- the page of the EOS 250D has "EOS 250D / 200D II" for Europe, Asia and
  Oceania, so the second name is EOS 200D II;
- the museum has two cameras named S100, and two named S110. The older ones
  are the PowerShot S100 DIGITAL ELPH and S110 DIGITAL ELPH. No file of either
  was read, so what text they write is not known.

**The sensor** is full-frame, APS-C or APS-H, in the words of the page. The EOS R50's
is from the specifications in PDF that its page links. A dash is any other sensor, or
one the page gives no such word for. The pages of the PowerShot G1 X and G1 X Mark II
only compare their 1.5-inch sensors with APS-C. raw-files takes the image area of an
uncropped picture from this column
([the rules](cr3/makernote-and-metadata.md#what-raw-files-reads-of-the-settings)). It has
no word for APS-H.

Whether a body offers raw sizes was not read: a Canon raw file records its own size.

The last column links the page, by its number in the museum. The numbers after
CR3, CR2 and DNG are raw.pixls.us ids.

**A program wrote the text of a DNG.** On 41 of the DNG files it was CHDK, an add-on
that runs on the camera. The others were converted or merged on a computer. Ten
bodies have both a DNG and a file of the camera's own, and the two texts are the same
on each. 33 rows rest on a DNG alone.

| Model text | Files | Name | Sensor | Canon's page |
|---|---|---|---|---|
| `Canon EOS R` | CR3 4515, 4543, 4611, 4643, 4663, 4664, 4667 and 4668 | EOS R | full-frame | [dslr877](https://global.canon/en/c-museum/product/dslr877.html) |
| `Canon EOS RP` | CR3 4671 to 4674 | EOS RP | full-frame | [dslr880](https://global.canon/en/c-museum/product/dslr880.html) |
| `Canon EOS R5` | CR3 4691 to 4698 | EOS R5 | full-frame | [dslr894](https://global.canon/en/c-museum/product/dslr894.html) |
| `Canon EOS R6` | CR3 4659 to 4662; `canon-eos-r6.jpg` | EOS R6 | full-frame | [dslr895](https://global.canon/en/c-museum/product/dslr895.html) |
| `Canon EOS R3` | CR3 5051 | EOS R3 | full-frame | [dslr899](https://global.canon/en/c-museum/product/dslr899.html) |
| `Canon EOS R7` | CR3 5633 to 5636 | EOS R7 | APS-C | [dslr901](https://global.canon/en/c-museum/product/dslr901.html) |
| `Canon EOS R10` | CR3 5871, 5873, 5907 and 8185 | EOS R10 | APS-C | [dslr902](https://global.canon/en/c-museum/product/dslr902.html) |
| `Canon EOS R6m2` | CR3 6402 to 6409 | EOS R6 Mark II | full-frame | [dslr905](https://global.canon/en/c-museum/product/dslr905.html) |
| `Canon EOS R50` | CR3 6645 to 6648 | EOS R50 | APS-C | [dslr906](https://global.canon/en/c-museum/product/dslr906.html) |
| `Canon EOS R8` | CR3 6585 and 6587 to 6589 | EOS R8 | full-frame | [dslr907](https://global.canon/en/c-museum/product/dslr907.html) |
| `Canon EOS R100` | CR3 7896 and 7897 | EOS R100 | APS-C | [dslr908](https://global.canon/en/c-museum/product/dslr908.html) |
| `Canon EOS R5m2` | CR3 7881 to 7884 | EOS R5 Mark II | full-frame | [dslr910](https://global.canon/en/c-museum/product/dslr910.html) |
| `Canon EOS R50 V` | CR3 8403 | EOS R50 V | APS-C | [dslr915](https://global.canon/en/c-museum/product/dslr915.html) |
| `Canon EOS R6 Mark III` | CR3 8961 to 8964 | EOS R6 Mark III | full-frame | [ml917](https://global.canon/en/c-museum/product/ml917.html) |
| `Canon EOS M` | CR2 1224 | EOS M | APS-C | [dslr812](https://global.canon/en/c-museum/product/dslr812.html) |
| `Canon EOS M2` | CR2 5067 | EOS M2 | APS-C | [dslr817](https://global.canon/en/c-museum/product/dslr817.html) |
| `Canon EOS M3` | CR2 1002 | EOS M3 | APS-C | [dslr820](https://global.canon/en/c-museum/product/dslr820.html) |
| `Canon EOS M10` | CR2 1758; `canon-eos-m10.jpg` | EOS M10 | APS-C | [dslr835](https://global.canon/en/c-museum/product/dslr835.html) |
| `Canon EOS M5` | CR2 2935 | EOS M5 | APS-C | [dslr854](https://global.canon/en/c-museum/product/dslr854.html) |
| `Canon EOS M6` | CR2 1382 | EOS M6 | APS-C | [dslr855](https://global.canon/en/c-museum/product/dslr855.html) |
| `Canon EOS M100` | CR2 3531 | EOS M100 | APS-C | [dslr867](https://global.canon/en/c-museum/product/dslr867.html) |
| `Canon EOS KISS M` | CR3 3332 | EOS Kiss M | APS-C | [dslr874](https://global.canon/en/c-museum/product/dslr874.html) |
| `Canon EOS M50` | CR3 2663, 4656 and 4657 | EOS M50 | APS-C | [dslr874](https://global.canon/en/c-museum/product/dslr874.html) |
| `Canon EOS M6 Mark II` | CR3 3711 and 3713 to 3719 | EOS M6 Mark II | APS-C | [dslr886](https://global.canon/en/c-museum/product/dslr886.html) |
| `Canon EOS M200` | CR3 8469 and 8470 | EOS M200 | APS-C | [dslr888](https://global.canon/en/c-museum/product/dslr888.html) |
| `Canon EOS M50m2` | CR3 4430 | EOS M50 Mark II | APS-C | [dslr897](https://global.canon/en/c-museum/product/dslr897.html) |
| `Canon EOS 300D DIGITAL` | 1 JPEG of my own | EOS 300D | — | [dslr784](https://global.canon/en/c-museum/product/dslr784.html) |
| `Canon EOS-1D Mark II` | CR2 166 | EOS-1D Mark II | APS-H | [dslr785](https://global.canon/en/c-museum/product/dslr785.html) |
| `Canon EOS 20D` | CR2 1018 | EOS 20D | APS-C | [dslr786](https://global.canon/en/c-museum/product/dslr786.html) |
| `Canon EOS-1Ds Mark II` | CR2 135 | EOS-1Ds Mark II | full-frame | [dslr787](https://global.canon/en/c-museum/product/dslr787.html) |
| `Canon EOS Kiss Digital N` | CR2 1185 | EOS Kiss Digital N | APS-C | [dslr789](https://global.canon/en/c-museum/product/dslr789.html) |
| `Canon EOS DIGITAL REBEL XT` | CR2 1230 | EOS Digital Rebel XT | APS-C | [dslr789](https://global.canon/en/c-museum/product/dslr789.html) |
| `Canon EOS 350D DIGITAL` | CR2 758; `canon-eos-350d.jpg` | EOS 350D | APS-C | [dslr789](https://global.canon/en/c-museum/product/dslr789.html) |
| `Canon EOS-1D Mark II N` | CR2 1781 | EOS-1D Mark II N | APS-H | [dslr790](https://global.canon/en/c-museum/product/dslr790.html) |
| `Canon EOS 5D` | CR2 1346 | EOS 5D | full-frame | [dslr791](https://global.canon/en/c-museum/product/dslr791.html) |
| `Canon EOS 30D` | CR2 1791 | EOS 30D | APS-C | [dslr792](https://global.canon/en/c-museum/product/dslr792.html) |
| `Canon EOS DIGITAL REBEL XTi` | CR2 930 | EOS Digital Rebel XTi | APS-C | [dslr793](https://global.canon/en/c-museum/product/dslr793.html) |
| `Canon EOS 400D DIGITAL` | CR2 1764 | EOS 400D | APS-C | [dslr793](https://global.canon/en/c-museum/product/dslr793.html) |
| `Canon EOS-1D Mark III` | CR2 2037 | EOS-1D Mark III | APS-H | [dslr794](https://global.canon/en/c-museum/product/dslr794.html) |
| `Canon EOS 40D` | CR2 2101 and 2102 | EOS 40D | APS-C | [dslr795](https://global.canon/en/c-museum/product/dslr795.html) |
| `Canon EOS-1Ds Mark III` | CR2 165; 1 JPEG of my own | EOS-1Ds Mark III | full-frame | [dslr796](https://global.canon/en/c-museum/product/dslr796.html) |
| `Canon EOS DIGITAL REBEL XSi` | CR2 1202 | EOS Digital Rebel XSi | APS-C | [dslr797](https://global.canon/en/c-museum/product/dslr797.html) |
| `Canon EOS 450D` | CR2 1353 | EOS 450D | APS-C | [dslr797](https://global.canon/en/c-museum/product/dslr797.html) |
| `Canon EOS Kiss F` | CR2 6457 | EOS Kiss F | APS-C | [dslr798](https://global.canon/en/c-museum/product/dslr798.html) |
| `Canon EOS DIGITAL REBEL XS` | CR2 158 | EOS Digital Rebel XS | APS-C | [dslr798](https://global.canon/en/c-museum/product/dslr798.html) |
| `Canon EOS 1000D` | CR2 1616 | EOS 1000D | APS-C | [dslr798](https://global.canon/en/c-museum/product/dslr798.html) |
| `Canon EOS 50D` | CR2 1792 to 1794 | EOS 50D | APS-C | [dslr799](https://global.canon/en/c-museum/product/dslr799.html) |
| `Canon EOS 5D Mark II` | CR2 1182 and 1593 to 1595 | EOS 5D Mark II | full-frame | [dslr800](https://global.canon/en/c-museum/product/dslr800.html) |
| `Canon EOS Kiss X3` | CR2 1258 | EOS Kiss X3 | APS-C | [dslr801](https://global.canon/en/c-museum/product/dslr801.html) |
| `Canon EOS REBEL T1i` | CR2 1222 | EOS Rebel T1i | APS-C | [dslr801](https://global.canon/en/c-museum/product/dslr801.html) |
| `Canon EOS 500D` | CR2 911 | EOS 500D | APS-C | [dslr801](https://global.canon/en/c-museum/product/dslr801.html) |
| `Canon EOS 7D` | CR2 129 to 131 and 1183 | EOS 7D | APS-C | [dslr802](https://global.canon/en/c-museum/product/dslr802.html) |
| `Canon EOS-1D Mark IV` | CR2 4258 to 4260 | EOS-1D Mark IV | APS-H | [dslr803](https://global.canon/en/c-museum/product/dslr803.html) |
| `Canon EOS Kiss X4` | CR2 1210 | EOS Kiss X4 | APS-C | [dslr804](https://global.canon/en/c-museum/product/dslr804.html) |
| `Canon EOS REBEL T2i` | CR2 1227 | EOS Rebel T2i | APS-C | [dslr804](https://global.canon/en/c-museum/product/dslr804.html) |
| `Canon EOS 550D` | CR2 1035 | EOS 550D | APS-C | [dslr804](https://global.canon/en/c-museum/product/dslr804.html) |
| `Canon EOS 60D` | CR2 993 to 995; DNG 2671 | EOS 60D | APS-C | [dslr805](https://global.canon/en/c-museum/product/dslr805.html) |
| `Canon EOS REBEL T3i` | CR2 1280 | EOS Rebel T3i | APS-C | [dslr806](https://global.canon/en/c-museum/product/dslr806.html) |
| `Canon EOS 600D` | CR2 1586 | EOS 600D | APS-C | [dslr806](https://global.canon/en/c-museum/product/dslr806.html) |
| `Canon EOS REBEL T3` | CR2 3920 | EOS Rebel T3 | APS-C | [dslr807](https://global.canon/en/c-museum/product/dslr807.html) |
| `Canon EOS 1100D` | CR2 1744 | EOS 1100D | APS-C | [dslr807](https://global.canon/en/c-museum/product/dslr807.html) |
| `Canon EOS 5D Mark III` | CR2 771 to 773; DNG 883 to 885, 1022 to 1024, 1031 to 1033, 2204, 2649, 4178, 4181 and 4183 | EOS 5D Mark III | full-frame | [dslr808](https://global.canon/en/c-museum/product/dslr808.html) |
| `Canon EOS-1D X` | CR2 169; DNG 6584 | EOS-1D X | full-frame | [dslr809](https://global.canon/en/c-museum/product/dslr809.html) |
| `Canon EOS REBEL T4i` | CR2 2203 | EOS Rebel T4i | APS-C | [dslr811](https://global.canon/en/c-museum/product/dslr811.html) |
| `Canon EOS 650D` | CR2 862 | EOS 650D | APS-C | [dslr811](https://global.canon/en/c-museum/product/dslr811.html) |
| `Canon EOS 6D` | CR2 799 to 801 and 1427 | EOS 6D | full-frame | [dslr813](https://global.canon/en/c-museum/product/dslr813.html) |
| `Canon EOS REBEL T5i` | CR2 2651; 137 JPEGs of my own | EOS Rebel T5i | APS-C | [dslr814](https://global.canon/en/c-museum/product/dslr814.html) |
| `Canon EOS 700D` | CR2 1474 | EOS 700D | APS-C | [dslr814](https://global.canon/en/c-museum/product/dslr814.html) |
| `Canon EOS REBEL SL1` | CR2 1201 | EOS Rebel SL1 | APS-C | [dslr815](https://global.canon/en/c-museum/product/dslr815.html) |
| `Canon EOS 100D` | CR2 866 | EOS 100D | APS-C | [dslr815](https://global.canon/en/c-museum/product/dslr815.html) |
| `Canon EOS 70D` | CR2 784 to 786 | EOS 70D | APS-C | [dslr816](https://global.canon/en/c-museum/product/dslr816.html) |
| `Canon EOS REBEL T5` | CR2 1411 | EOS Rebel T5 | APS-C | [dslr818](https://global.canon/en/c-museum/product/dslr818.html) |
| `Canon EOS 1200D` | CR2 4391 | EOS 1200D | APS-C | [dslr818](https://global.canon/en/c-museum/product/dslr818.html) |
| `Canon EOS 7D Mark II` | CR2 1064 to 1066; DNG 7023 | EOS 7D Mark II | APS-C | [dslr819](https://global.canon/en/c-museum/product/dslr819.html) |
| `Canon EOS Rebel T6i` | CR2 2189 | EOS Rebel T6i | APS-C | [dslr826](https://global.canon/en/c-museum/product/dslr826.html) |
| `Canon EOS 750D` | CR2 1982 | EOS 750D | APS-C | [dslr826](https://global.canon/en/c-museum/product/dslr826.html) |
| `Canon EOS Rebel T6s` | CR2 2140 | EOS Rebel T6s | APS-C | [dslr827](https://global.canon/en/c-museum/product/dslr827.html) |
| `Canon EOS 760D` | CR2 2094 | EOS 760D | APS-C | [dslr827](https://global.canon/en/c-museum/product/dslr827.html) |
| `Canon EOS 5DS` | CR2 2083 to 2085 | EOS 5DS | full-frame | [dslr828](https://global.canon/en/c-museum/product/dslr828.html) |
| `Canon EOS 5DS R` | CR2 2974 to 2976 | EOS 5DS R | full-frame | [dslr828](https://global.canon/en/c-museum/product/dslr828.html) |
| `Canon EOS 80D` | CR2 1294 to 1296 | EOS 80D | APS-C | [dslr844](https://global.canon/en/c-museum/product/dslr844.html) |
| `Canon EOS-1D X Mark II` | CR2 1058 to 1060 | EOS-1D X Mark II | full-frame | [dslr846](https://global.canon/en/c-museum/product/dslr846.html) |
| `Canon EOS Kiss X80` | CR2 3099 | EOS Kiss X80 | APS-C | [dslr848](https://global.canon/en/c-museum/product/dslr848.html) |
| `Canon EOS Rebel T6` | CR2 1208 | EOS Rebel T6 | APS-C | [dslr848](https://global.canon/en/c-museum/product/dslr848.html) |
| `Canon EOS 1300D` | CR2 1555 | EOS 1300D | APS-C | [dslr848](https://global.canon/en/c-museum/product/dslr848.html) |
| `Canon EOS 5D Mark IV` | CR2 980 to 983 and 986 | EOS 5D Mark IV | full-frame | [dslr849](https://global.canon/en/c-museum/product/dslr849.html) |
| `Canon EOS 77D` | CR2 1332 | EOS 77D | APS-C | [dslr852](https://global.canon/en/c-museum/product/dslr852.html) |
| `Canon EOS Rebel T7i` | CR2 3437 | EOS Rebel T7i | APS-C | [dslr853](https://global.canon/en/c-museum/product/dslr853.html) |
| `Canon EOS REBEL T7i` | CR2 4067 | EOS Rebel T7i | APS-C | [dslr853](https://global.canon/en/c-museum/product/dslr853.html) |
| `Canon EOS 800D` | CR2 1599 | EOS 800D | APS-C | [dslr853](https://global.canon/en/c-museum/product/dslr853.html) |
| `Canon EOS Kiss X9` | CR2 2062 | EOS Kiss X9 | APS-C | [dslr865](https://global.canon/en/c-museum/product/dslr865.html) |
| `Canon EOS Rebel SL2` | CR2 3761 | EOS Rebel SL2 | APS-C | [dslr865](https://global.canon/en/c-museum/product/dslr865.html) |
| `Canon EOS 200D` | CR2 2428 | EOS 200D | APS-C | [dslr865](https://global.canon/en/c-museum/product/dslr865.html) |
| `Canon EOS 6D Mark II` | CR2 1623 to 1625 | EOS 6D Mark II | full-frame | [dslr866](https://global.canon/en/c-museum/product/dslr866.html) |
| `Canon EOS Rebel T7` | CR2 3329 | EOS Rebel T7 | APS-C | [dslr873](https://global.canon/en/c-museum/product/dslr873.html) |
| `Canon EOS 2000D` | CR2 2612 | EOS 2000D | APS-C | [dslr873](https://global.canon/en/c-museum/product/dslr873.html) |
| `Canon EOS Rebel SL3` | CR3 3738 | EOS REBEL SL3 | APS-C | [dslr883](https://global.canon/en/c-museum/product/dslr883.html) |
| `Canon EOS 250D` | CR3 3382 to 3389; `canon-eos-250d.jpg` | EOS 250D | APS-C | [dslr883](https://global.canon/en/c-museum/product/dslr883.html) |
| `Canon EOS 200D II` | CR3 5869 | EOS 200D II | APS-C | [dslr883](https://global.canon/en/c-museum/product/dslr883.html) |
| `Canon EOS 90D` | CR3 4649 and 4650 | EOS 90D | APS-C | [dslr887](https://global.canon/en/c-museum/product/dslr887.html) |
| `Canon EOS-1D X Mark III` | CR3 4654 and 4655 | EOS-1D X Mark III | full-frame | [dslr891](https://global.canon/en/c-museum/product/dslr891.html) |
| `Canon EOS 850D` | CR3 4867 and 4868 | EOS 850D | APS-C | [dslr892](https://global.canon/en/c-museum/product/dslr892.html) |
| `Canon PowerShot A400` | 1 JPEG of my own | PowerShot A400 | — | [dcc503](https://global.canon/en/c-museum/product/dcc503.html) |
| `Canon PowerShot S2 IS` | DNG 941 and 943 | PowerShot S2 IS | — | [dcc511](https://global.canon/en/c-museum/product/dcc511.html) |
| `Canon PowerShot SD450` | DNG 661 | PowerShot SD450 DIGITAL ELPH | — | [dcc513](https://global.canon/en/c-museum/product/dcc513.html) |
| `Canon PowerShot A410` | DNG 1327 | PowerShot A410 | — | [dcc514](https://global.canon/en/c-museum/product/dcc514.html) |
| `Canon PowerShot A620` | `canon-powershot-a620.jpg` | PowerShot A620 | — | [dcc517](https://global.canon/en/c-museum/product/dcc517.html) |
| `Canon DIGITAL IXUS 60` | DNG 2909 | DIGITAL IXUS 60 | — | [dcc521](https://global.canon/en/c-museum/product/dcc521.html) |
| `Canon PowerShot A540` | DNG 1272 | PowerShot A540 | — | [dcc524](https://global.canon/en/c-museum/product/dcc524.html) |
| `Canon PowerShot A640` | DNG 1980 | PowerShot A640 | — | [dcc530](https://global.canon/en/c-museum/product/dcc530.html) |
| `Canon PowerShot A460` | 1 JPEG of my own | PowerShot A460 | — | [dcc537](https://global.canon/en/c-museum/product/dcc537.html) |
| `Canon PowerShot A550` | DNG 2389 | PowerShot A550 | — | [dcc538](https://global.canon/en/c-museum/product/dcc538.html) |
| `Canon PowerShot A570 IS` | DNG 2011 | PowerShot A570 IS | — | [dcc542](https://global.canon/en/c-museum/product/dcc542.html) |
| `Canon PowerShot A560` | DNG 2918 | PowerShot A560 | — | [dcc545](https://global.canon/en/c-museum/product/dcc545.html) |
| `Canon PowerShot A720 IS` | DNG 2882 | PowerShot A720 IS | — | [dcc547](https://global.canon/en/c-museum/product/dcc547.html) |
| `Canon PowerShot G9` | CR2 760 | PowerShot G9 | — | [dcc548](https://global.canon/en/c-museum/product/dcc548.html) |
| `Canon PowerShot SD950 IS` | 332 JPEGs of my own | PowerShot SD950 IS DIGITAL ELPH | — | [dcc549](https://global.canon/en/c-museum/product/dcc549.html) |
| `Canon PowerShot SX100 IS` | DNG 3823 | PowerShot SX100 IS | — | [dcc551](https://global.canon/en/c-museum/product/dcc551.html) |
| `Canon PowerShot G10` | CR2 170 | PowerShot G10 | — | [dcc565](https://global.canon/en/c-museum/product/dcc565.html) |
| `Canon PowerShot SX10 IS` | DNG 905 | PowerShot SX10 IS | — | [dcc566](https://global.canon/en/c-museum/product/dcc566.html) |
| `Canon PowerShot SX1 IS` | CR2 163 | PowerShot SX1 IS | — | [dcc567](https://global.canon/en/c-museum/product/dcc567.html) |
| `Canon DIGITAL IXUS 95 IS` | DNG 3524 | Digital IXUS 95 IS | — | [dcc570](https://global.canon/en/c-museum/product/dcc570.html) |
| `Canon PowerShot A480` | DNG 2814 | PowerShot A480 | — | [dcc572](https://global.canon/en/c-museum/product/dcc572.html) |
| `Canon PowerShot D10` | DNG 1268 | PowerShot D10 | — | [dcc576](https://global.canon/en/c-museum/product/dcc576.html) |
| `Canon PowerShot SX20 IS` | DNG 3156 | PowerShot SX20 IS | — | [dcc578](https://global.canon/en/c-museum/product/dcc578.html) |
| `Canon PowerShot G11` | CR2 2755 | PowerShot G11 | — | [dcc581](https://global.canon/en/c-museum/product/dcc581.html) |
| `Canon PowerShot S90` | CR2 146 | PowerShot S90 | — | [dcc582](https://global.canon/en/c-museum/product/dcc582.html) |
| `Canon PowerShot A3100 IS` | DNG 2335 | PowerShot A3100 IS | — | [dcc584](https://global.canon/en/c-museum/product/dcc584.html) |
| `Canon PowerShot A490` | 333 JPEGs of my own | PowerShot A490 | — | [dcc585](https://global.canon/en/c-museum/product/dcc585.html) |
| `Canon PowerShot S95` | CR2 1742 | PowerShot S95 | — | [dcc592](https://global.canon/en/c-museum/product/dcc592.html) |
| `Canon PowerShot SX130 IS` | DNG 5126 | PowerShot SX130 IS | — | [dcc593](https://global.canon/en/c-museum/product/dcc593.html) |
| `Canon PowerShot SX30 IS` | DNG 2128 | PowerShot SX30 IS | — | [dcc594](https://global.canon/en/c-museum/product/dcc594.html) |
| `Canon PowerShot G12` | CR2 1767 | PowerShot G12 | — | [dcc596](https://global.canon/en/c-museum/product/dcc596.html) |
| `Canon PowerShot A3200 IS` | DNG 646 | PowerShot A3200 IS | — | [dcc597](https://global.canon/en/c-museum/product/dcc597.html) |
| `Canon PowerShot SX230 HS` | DNG 1683 | PowerShot SX230 HS | — | [dcc601](https://global.canon/en/c-museum/product/dcc601.html) |
| `Canon PowerShot A3300 IS` | DNG 4116 | PowerShot A3300 IS | — | [dcc604](https://global.canon/en/c-museum/product/dcc604.html) |
| `Canon PowerShot SX40 HS` | DNG 748 | PowerShot SX40 HS | — | [dcc606](https://global.canon/en/c-museum/product/dcc606.html) |
| `Canon PowerShot ELPH 310 HS` | DNG 2241 | PowerShot ELPH 310 HS | — | [dcc608](https://global.canon/en/c-museum/product/dcc608.html) |
| `Canon PowerShot S100` | CR2 1357; DNG 1358 | PowerShot S100 | — | [dcc611](https://global.canon/en/c-museum/product/dcc611.html) |
| `Canon PowerShot G1 X` | CR2 1588; DNG 1589 | PowerShot G1 X | — | [dcc612](https://global.canon/en/c-museum/product/dcc612.html) |
| `Canon PowerShot SX260 HS` | DNG 2025; `canon-powershot-sx260-hs-nine-areas.jpg`; `canon-powershot-sx260-hs-one-area.jpg` | PowerShot SX260 HS | — | [dcc613](https://global.canon/en/c-museum/product/dcc613.html) |
| `Canon IXY 220F` | DNG 6984 | IXY 220F | — | [dcc619](https://global.canon/en/c-museum/product/dcc619.html) |
| `Canon PowerShot ELPH 110 HS` | 5,178 JPEGs of my own | PowerShot ELPH 110 HS | — | [dcc619](https://global.canon/en/c-museum/product/dcc619.html) |
| `Canon PowerShot SX240 HS` | DNG 3522 | PowerShot SX240 HS | — | [dcc620](https://global.canon/en/c-museum/product/dcc620.html) |
| `Canon PowerShot SX50 HS` | CR2 3152; DNG 3155 | PowerShot SX50 HS | — | [dcc627](https://global.canon/en/c-museum/product/dcc627.html) |
| `Canon PowerShot SX160 IS` | DNG 1276 | PowerShot SX160 IS | — | [dcc629](https://global.canon/en/c-museum/product/dcc629.html) |
| `Canon PowerShot G15` | CR2 1986 | PowerShot G15 | — | [dcc630](https://global.canon/en/c-museum/product/dcc630.html) |
| `Canon PowerShot S110` | CR2 909 | PowerShot S110 | — | [dcc631](https://global.canon/en/c-museum/product/dcc631.html) |
| `Canon PowerShot ELPH 130 IS` | DNG 1270 | PowerShot ELPH 130 IS | — | [dcc633](https://global.canon/en/c-museum/product/dcc633.html) |
| `Canon PowerShot SX510 HS` | DNG 657 | PowerShot SX510 HS | — | [dcc639](https://global.canon/en/c-museum/product/dcc639.html) |
| `Canon PowerShot G16` | CR2 1114 | PowerShot G16 | — | [dcc644](https://global.canon/en/c-museum/product/dcc644.html) |
| `Canon PowerShot S120` | CR2 1694 | PowerShot S120 | — | [dcc645](https://global.canon/en/c-museum/product/dcc645.html) |
| `Canon PowerShot G1 X Mark II` | CR2 2186 | PowerShot G1 X Mark II | — | [dcc653](https://global.canon/en/c-museum/product/dcc653.html) |
| `Canon PowerShot G7 X` | CR2 1277; DNG 1275; `canon-powershot-g7x.jpg` | PowerShot G7 X | — | [dcc657](https://global.canon/en/c-museum/product/dcc657.html) |
| `Canon PowerShot SX60 HS` | CR2 4942; DNG 4943 | PowerShot SX60 HS | — | [dcc658](https://global.canon/en/c-museum/product/dcc658.html) |
| `Canon PowerShot ELPH 160` | DNG 1279 | PowerShot ELPH 160 | — | [dcc659](https://global.canon/en/c-museum/product/dcc659.html) |
| `Canon PowerShot SX710 HS` | DNG 2925 | PowerShot SX710 HS | — | [dcc661](https://global.canon/en/c-museum/product/dcc661.html) |
| `Canon PowerShot SX530 HS` | DNG 4751 | PowerShot SX530 HS | — | [dcc663](https://global.canon/en/c-museum/product/dcc663.html) |
| `Canon PowerShot G3 X` | CR2 1509 | PowerShot G3 X | — | [dcc831](https://global.canon/en/c-museum/product/dcc831.html) |
| `Canon PowerShot G5 X` | CR2 4257 | PowerShot G5 X | — | [dcc836](https://global.canon/en/c-museum/product/dcc836.html) |
| `Canon PowerShot G9 X` | CR2 2154 | PowerShot G9 X | — | [dcc837](https://global.canon/en/c-museum/product/dcc837.html) |
| `Canon PowerShot ELPH 180` | DNG 2923 and 5222 | PowerShot ELPH 180 | — | [dcc840](https://global.canon/en/c-museum/product/dcc840.html) |
| `Canon PowerShot G7 X Mark II` | CR2 1682 | PowerShot G7 X Mark II | — | [dcc847](https://global.canon/en/c-museum/product/dcc847.html) |
| `Canon PowerShot G9 X Mark II` | CR2 1575 | PowerShot G9 X Mark II | — | [dcc856](https://global.canon/en/c-museum/product/dcc856.html) |
| `Canon PowerShot G1 X Mark III` | CR2 2695 | PowerShot G1 X Mark III | APS-C | [dcc872](https://global.canon/en/c-museum/product/dcc872.html) |
| `Canon PowerShot SX70 HS` | CR3 3276 to 3282 and 3284 | PowerShot SX70 HS | — | [dcc879](https://global.canon/en/c-museum/product/dcc879.html) |
| `Canon PowerShot G7 X Mark III` | CR3 6053 and 6054 | PowerShot G7 X Mark III | — | [dcc884](https://global.canon/en/c-museum/product/dcc884.html) |
| `Canon PowerShot G5 X Mark II` | CR3 3505 to 3512 | PowerShot G5 X Mark II | — | [dcc885](https://global.canon/en/c-museum/product/dcc885.html) |
| `Canon PowerShot V1` | CR3 8500 | PowerShot V1 | — | [dcc914](https://global.canon/en/c-museum/product/dcc914.html) |

## 6. Sensor format and raw sizes

Some Nikon files record no image area or no raw size. raw-files then
takes each one it lacks from the body's row below
([ADR011](../architecture-decisions/adr011-metadata-from-standard-tags.md)):

- Where Nikon's crop code is "off" or missing, the image area is the
  body's sensor format.
- Where a raw file records no raw size and the body offers none, the
  raw size is large.

Each row joins a body to the manual that states its two facts.
The other bodies of §3 and §4 have no row yet, so this table gives them
neither fact. Canon's bodies have their sensor format in §5.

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

## 7. Bodies without a name

Every body not listed above has no name in raw-files: the program
reading its file gets the recorded text alone. The table holds:

- the Nikon Z bodies and Sony ILCE bodies the public samples and
  fixtures show;
- Nikon's D300S, D3200, D3300 and D7100, which public files and my own
  show;
- my own D600 and ILCE-7M2;
- the Canon bodies that the public CR3, CR2 and DNG files, the camera JPEGs and
  my own JPEGs show, but for four.

The other bodies the samples show wait for an entry of their own:

- Nikon's other DSLRs, Sony's DSLRs, and both makers' compacts;
- Sony's SLT-A55V and SLT-A99V;
- three more mirrorless bodies, Nikon's 1 J1, Sony's NEX-5 and
  Hasselblad's Lunar;
- the bodies of the makers that only DNG files show, such as Leica's and
  Pentax's.

Four Canon texts have no name, since I could read no page of Canon's that gives
it. The Camera Museum has no page for them, and Canon's sites for Europe and the
Americas turn automated readers away:

| Model text | File |
|---|---|
| `Canon EOS 4000D` | CR2 3241 |
| `Canon EOS Rebel T100` | CR2 4750 |
| `Canon PowerShot S100V` | CR2 2492 |
| `Canon PowerShot SX220 HS` | DNG 3296 |

A fifth text, `Canon PowerShotS3IS` of DNG 5098, has no row in either table. A
program wrote it: a PowerShot's own text has spaces.

Canon's raw formats before CR2 were not read for this page: 51 public CRW files,
and the TIFF files of the EOS-1D, 1Ds and D2000C.

## 8. Make texts that name no maker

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
