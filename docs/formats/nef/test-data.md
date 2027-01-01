# NEF: test data

Real NEF files are large and their licenses vary, so the raw-files tests
combine small committed fixtures that we build ourselves with larger public
samples that CI downloads and checks against a hash. This page lists the
sources, the rules for what may be committed, a minimal set of camera bodies,
and how to build fixtures. Back to [the NEF overview](README.md).

Claims carry the confidence tags of the NEF notes
([README](README.md#confidence-tags)). Numbers in brackets point to the
[Sources](#sources) at the end, retrieved in October 2026.

## 1. Sources and their license status

| Source | License status | Commit to the repository? |
|---|---|---|
| raw.pixls.us | The upload form asks contributors to release files under CC0. The site also offers a view of "non-CC0 samples", so the archive is mixed, and files inherited from rawsamples.ch were originally largely CC BY-NC-SA. The file listing carries no per-file license. [1][2] **[P]** / **[S]** | Only a file whose license you confirmed as CC0 through the site's license view, and only if small. Normally download in CI instead (section 2). |
| rawsamples.ch (the earlier archive) | Mostly CC BY-NC-SA 2.5 CH per contributor; the site was damaged in 2016 and replaced by raw.pixls.us. [3] **[S]** | No. The non-commercial and share-alike terms do not fit `GPL-3.0-or-later`. |
| Camera-review galleries (Imaging Resource, DPReview) | Proprietary, all rights reserved; terms not read. [I] | No, and do not redistribute. Manual experiments only. |
| ExifTool sample images | No license stated. The site says they are JPEG-only, with the main image replaced "to avoid copyright problems". The repository's `t/images` likewise states none. [4] **[P]** | No. Treat as unlicensed; use locally if at all. |
| Fuzzing corpora from other projects | Seeds come from those projects' test data, so their licenses are unknown. [5] **[S]** | No. Generate our own corpus from our own fixtures. |
| Files you made yourself | Yours to license. | Yes, if small, with provenance recorded (section 5.1). |

## 2. What is committed and what is downloaded

**Committed** (small, a few KB each, license clear):

- hand-built fixtures: an IFD skeleton, a MakerNote and a tiny JPEG;
- fixtures stripped from a CC0 sample: pixel data removed, the structure
  kept;
- fixtures stripped from my own shots: pixel data and personal
  fields removed, the structure and values kept, with their
  provenance in
  [`tests/fixtures/README.md`](../../../tests/fixtures/README.md);
- corrupted variants of those (section 5);
- minimal reproducers for bugs, each added with its fix.

**Downloaded in CI** (large, 13 to 55 MB per file on the site [1]):

- real samples from raw.pixls.us, fetched by URL and **pinned by SHA-256**.
  The site publishes a `filelist.sha256`; CI records the hash of each file
  it uses in the repository and fails if the download differs. [1] **[P]**
- Before adding a file to the list, check its CC0 status in the site's
  license view and note that in the list entry.
- Tests that need these files are skipped, not failed, when they are absent,
  so contributors can run the suite offline.

The repository never holds a file whose license is unclear, however small.

### 2.1 The CI set

The files CI downloads are listed in
[`tests/samples.tsv`](../../../tests/samples.tsv), the source of truth for
their names, hashes, licenses and URLs; `scripts/fetch-samples.sh`
downloads them and checks each hash, and the tests in `tests/nef/` read
the NEF files among them, for their previews and their metadata
([section 2.2](#22-files-checked-for-metadata)). The Sony files of the
set are on the [ARW test-data page](../arw/test-data.md#21-the-ci-set),
and the camera JPEGs on the
[JPEG test-data page](../jpeg/test-data.md#2-the-sample-files);
the NEF files are the three Z 9 files of raw.pixls.us, one per
compression mode, and 47 files of 36 other bodies, listed after them:

| Id | Body | Compression | SHA-256 | License |
|---|---|---|---|---|
| 5146 | Z 9 | Lossless | `99d0fe24a38f0f7623aeab21440d266a5ac09f9665cf5283f590337e84323c38` | CC0 |
| 5147 | Z 9 | HE* | `e113deb305d84153b26251ce259d1f839be1f36b048cbe83a4548cbda806c0f5` | CC0 |
| 5148 | Z 9 | HE | `be91bac25573adf7ec6320a542105d87b4fb9c956d7b620ec90d57ac2ae6c3f0` | CC0 |

The site's repository data, 2026-10-13, gives each file the CC0 mark and
this SHA-256, and the Z 9 is not among its non-CC0 models; the compression
mode is in the name the file was uploaded under, which the directory
listing shows. [1] **[P]** The site's download link names all three
files alike, "Nikon - Z 9 - 8bit 8bit compressed (3:2).NEF", so the list
gives each its own name. The "8bit" is the site's label, not the files':
all three hold 14-bit raw data (BitsPerSample 14 in the raw IFD), as the
upload names say. Keep the URLs as they are.

The container and preview facts tagged **[F]** on the other NEF pages were
measured on these three files on 2026-10-13, so this section is where the
**[F]** tag points.

The other 47 files were downloaded from raw.pixls.us: 20 on
2026-10-15, the next seven on 2026-10-19, for the focus point
([section 2.3](#23-files-checked-for-the-focus-point)), the next three
of the table on 2026-10-20, for coverage cells of the focus point that no
file filled, and the two D1X files (1785 and 1786) on 2026-10-23, to
check the headerless MakerNote on a second body, one raw compressed
(lossy type 1) and one uncompressed. The next seven were taken on
2026-12-22 and the last eight on 2026-12-23. All fifteen come from my copy of
the collection of 2026-11-03, for the raw data:

- the D5100's and the D4S's (1598 and 2224), 16-bit words in many strips
  and in one;
- the Nikon 1 J5's (1342), 12-bit lossy with a split row;
- the D6's (4721), 14-bit lossy of version bytes 0x44 0x40;
- the D600's, the D7100's and the D3200's (916, 1855 and 743), of bodies
  whose files record no black level;
- another of the D4S (2222) and two of the D6 (4724 and 4717), uncompressed:
  12-bit samples in rows with no padding and with it, and 14-bit ones;
- the D2H's (5632), whose white balance gains are in ColorBalance 0102;
- the D4S's small raw (2227), the one public YCbCr file beside the D810's;
- the Coolpix P950's, A1000's and E8400's (3806, 4337 and 2082), three layouts
  that only compact cameras write.

A count of this set dated before 2026-12-22 is of the other 35 files.

The files of the set cover the generations from the
D1H (2001) to the Z5II (2025), both byte orders, the three versions of the
embedded MakerNote, four small raws (D4S, D810, D850, Z 6), two DSLRs in live view
(D5600, D5), the Z6III's three aspect ratios, two of them again in HE\*
(files 7812 and 7813), the 1:1 and 16:9 crops of the Z5II and the
Z50II, a rotated shot (Z 30), a Z body in manual focus (Z fc), and
six compacts, three of them NRW files (Coolpix P7800, P950 and A1000). Each is CC0 in
the site's catalog, and its SHA-256 matched the catalog's before it
was read. "Mode" is the catalog's label; on the D1X files the
"(3.0422960725076)" is the stored aspect ratio, 4028/1324. **[I]** On the
Z5II, Z50II and Z6III files its "8bit" is not the files': they hold
14-bit raw data, compressed as HE, or as HE\* on files 7812 and 7813, as
byte 10 of MakerNote tag 0x0051 says: 13 on files 7808 to 7810, 7735,
7736, 7767 and 7770, and 14 on 7812 and 7813
([makernote-and-metadata.md](makernote-and-metadata.md#2-key-tags)).
**[F]** "Previews" are the previews the tests expect the reader to give,
smallest first, and what the file shows about them, with the outer byte
order (`MM` big-endian, `II` little-endian). The JPEGs were read from a
walk of each file's IFDs and MakerNote, of the first 20 files on
2026-10-16, of the last ten on 2026-10-20 and of the D1X files on
2026-10-23, and the reader gives the same. Each JPEG is in one piece,
through 0x0201 and 0x0202, and ends with the end-of-image marker exactly
at its declared length. **[F]** The thumbnails of pixels, in IFD0 of 21
files, were read from IFD0's tags on 2026-12-09: each is uncompressed
8-bit RGB, NewSubfileType 1, in one strip of exactly 160 x 120 x 3 bytes,
and none is all zeros
([container-and-previews.md](container-and-previews.md#73-the-thumbnail-of-pixels)).
**[F]**

| Id | Body | Mode | Previews | SHA-256 | License |
|---|---|---|---|---|---|
| 5364 | D1H | 12bit 12bit uncompressed (3:2) | Two: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 28,256), and its only JPEG, a 570x375 preview (24,567 bytes at 3688) in the PreviewIFD of its headerless MakerNote, whose offsets count from the file's own TIFF header. The reader reads that layout, so the file gives that preview, and the ISO and the lens range the MakerNote records, which its Exif tags lack. `MM` | `d110b80a8b10a3a67b5cd1c15ef33f1a6397557b73d5d3f4e565739f0c072571` | CC0 |
| 1785 | D1X | 12bit 12bit compressed (3.0422960725076) | Two: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 32,418), and its only JPEG, a 570x375 preview (27,540 bytes at 4878) in the PreviewIFD of its headerless MakerNote, ending exactly at the MakerNote's declared end. The raw is lossy (Compression 34713, NEFCompression 1, type 1). `MM` | `ff80b83537a909e6adabeb091a12e4d5c83993e011672705366e7de39601695b` | CC0 |
| 1786 | D1X | 12bit 12bit uncompressed (3.0422960725076) | Two: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 30,672), and its only JPEG, a 570x375 preview (26,984 bytes at 3688) in the PreviewIFD of its headerless MakerNote, ending exactly at the MakerNote's declared end. `MM` | `9fabb93479b17c6de96ec5e5247de3b0a0a6e90101a8c8fc03356937af5d7014` | CC0 |
| 2996 | D100 | 12bit 12bit compressed (Uncompressed) (3:2) | Two: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 113,950), and the MakerNote's 570x375, its only JPEG. MakerNote `02 00`; `MM` | `1889abfd1ed64048c90b0c3384e1e0be9bbb021692249427e90848d5d1e9c8f0` | CC0 |
| 2060 | D70 | 12bit 12bit compressed (Lossy (type 1)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 34,730), the MakerNote's 564x372 and 3008x2000 in SubIFD0. MakerNote `02 10`; `MM` | `dd6405aeb33b0cd5bf66c98ba98ccbb478a765450cfd130810e470dab8d1f4b4` | CC0 |
| 8079 | D200 | 12bit compressed (Lossy (type 1)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 121,708), 570x375 and 3872x2592. `MM` | `b0800a1166b952430b255600373573e1d528adf8de98857781e06a98472b3c35` | CC0 |
| 928 | D300 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 98,692), 570x375 and 4288x2848. `MM` | `f1162624678ae9b0e0e835fcbe77d97584fc88ceefd996e38ee126942b54bc8c` | CC0 |
| 2255 | D700 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 117,638), 570x375 and 4256x2832. `MM` | `bfd5e164c3fa10ffdc38237000ccb63f52a53bcd080ceb48de1443534dd17036` | CC0 |
| 961 | D7000 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 123,516), 570x375 and 4928x3264. `MM` | `986db2bf9ed08cf095bb94cfbaf02f0e89d123edad28b63c05133e7815749486` | CC0 |
| 895 | D750 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 161,104), 640x424, 1620x1080 in SubIFD2 and 6016x4016. MakerNote `02 11`; `II`, as on every later body of the set | `e4a3f85e014275fc0a47600a373af95ec850872a5f6cf87649bcaa42b77ef2e4` | CC0 |
| 2036 | D810 | 12bit 12bit compressed ((8)), small raw (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 206,912), 640x424, 1620x1080 and 3680x2456, the size of its small raw. `II` | `0cb5b8193ddc1de57fcc5f2091d0f7e8476f3b3af4beeb1ccc73d45f1c7a6bed` | CC0 |
| 1835 | D850 | 12bit 12bit compressed (Lossless) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 203,304), 640x424, 1620x1080 and 4128x2752, smaller than its 6216x4136 raw. `II` | `31b7fe298a5c91694c6ca8b3284a0a016e572a02c3964b502d4732e8e9283da8` | CC0 |
| 3827 | D780 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 215,936), 640x424, 1620x1080 and 6048x4024. `II` | `986488947e552af25c6824667aed5a1622140a581dc57efd4b00f0b55b5e4ae0` | CC0 |
| 3587 | Z 6 | 12bit 12bit compressed (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 213,952), 640x424, 1620x1080 and 3024x2016, smaller than its 4548x3030 raw; a 12-bit 758x505 SubIFD and an empty one are not previews. `II` | `f0ab08da469ee205f2bc08efd9005778c64cdcb064893cee03768e32e5da1a36` | CC0 |
| 6887 | Z f | 8bit 8bit lossy compressed (3:2) | Four, as on the Z 9: 160x120 in IFD0, 640x424, 1620x1080 and 6048x4032; a 384x256 gray SubIFD and two empty ones are not previews. `II` | `98d6ca8e6c98048ca7ffed68ccaeda7b2b9f03807f0d320d97d5678db21748c2` | CC0 |
| 7810 | Z6III | 8bit compressed (3:2) | Four: 160x120, 640x424, 1620x1080 and 3984x2656, from a 4000x2672 raw. `II` | `a8fa2cacadcf9dc85475ebcf37fcc32614072bc155e39d01491cb9e293c1343d` | CC0 |
| 7809 | Z6III | 8bit compressed (16:9) | Four: 160x120, then 640x360, 1920x1080 and 6048x3400, 16:9 like its 6064x3416 raw. `II` | `890e6bf952bf87d37491f8a6bd7bbfae3c464e08063767d57bf0d97d588d30df` | CC0 |
| 7808 | Z6III | 8bit compressed (1:1) | Four: 160x120, then 480x480, 1080x1080 and 4032x4032, square, from a 4048x4040 raw. `II` | `da2fd1a263bb9985776d8c40aa2bdcb89dd7d8cc55bfa44dd851727c43709af8` | CC0 |
| 2238 | Coolpix A | 14bit 14bit compressed (Lossy (type 2)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 123,516), 570x375 and 4928x3264, as on the D7000. MakerNote `02 11`; `MM` | `c5ca0333a7cda8a2fc33fb2157d18dfa89f1844548dc49c2fd2e67f502f72e25` | CC0 |
| 1425 | Coolpix P7800 | 12bit 12bit compressed ((7)) (4:3) | Two of its three: 160x120 in IFD0 and 4000x3000. Its 640x480 MakerNote JPEG starts at byte 4546, where the MakerNote's declared 2,816 bytes end, so the reader does not read it; nine other public files keep their MakerNote preview outside the MakerNote too ([container-and-previews.md](container-and-previews.md#21-where-the-makernotes-preview-lies)). An NRW file; MakerNote `02 00`; `II` | `27ac09537dd0f75523864dcf221278e2db354d490534bc13b6eabdc031060e51` | CC0 |
| 4456 | E5700 | 12bit 12bit uncompressed (4:3) | Two: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 55,369), and the MakerNote's 640x480, its only JPEG; its two SubIFDs are raw data. MakerNote `02 00`; `II` | `6efeb5049cb4957f0586c47478caed2c5cfdce23eed6b65f5e65ab50ab7c1294` | CC0 |
| 2956 | Nikon 1 J1 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 812,136), the MakerNote's 1616x1080, the largest MakerNote JPEG of the set, and 3872x2592. `II` | `1d3b7c26b012cf585d46a28c9c83876d687a6e215b7d0bdf8d062c82ab626401` | CC0 |
| 1415 | D5600 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 167,788), 640x424, 1620x1080 in SubIFD2 and 6000x4000, inside its 6016x4016 raw. `II` | `82e15f02c4037820e80f14bacfacdc52ea29721b3c70d2cf08b237b50ce8db05` | CC0 |
| 7735 | Z5II | 8bit compressed (1:1) | Four: 160x120, then 480x480, 1080x1080 and 4032x4032, square, from a 4048x4040 raw. `II` | `465aba7a444c013063b3a85d7dca1595e4ce1c77fdd115b781b952d490af7258` | CC0 |
| 7736 | Z5II | 8bit compressed (16:9) | Four: 160x120, then 640x360, 1920x1080 and 6048x3400, 16:9 like its 6064x3416 raw. `II` | `6d087e8860491a9a871edbd145fa9a423ad41e06d787be4e0fec30b925c38218` | CC0 |
| 7767 | Z50II | 8bit compressed (1:1) | Four: 160x120, then 480x480, 1080x1080 and 3712x3712, square, from a 3728x3728 raw. `II` | `99b2a569356fb084d6946fa6e0b501b014e6e004be0a8e8d564a7b9dab91857e` | CC0 |
| 7770 | Z50II | 8bit compressed (16:9) | Four: 160x120, then 640x360, 1920x1080 and 5568x3128, 16:9 like its 5600x3144 raw. `II` | `663fd340edbf91cae2e754c2c5c0b2e49e3a25b7a471c1379ecffdb01cfe1599` | CC0 |
| 7812 | Z6III | 8bit compressed (1:1) | Four, of the sizes of file 7808's: 160x120, 480x480, 1080x1080 and 4032x4032. `II` | `b026ebf6a3ee851925a8a9a44134e39cf3cddd6b383d39aafff15df2b418c89e` | CC0 |
| 7813 | Z6III | 8bit compressed (16:9) | Four, of the sizes of file 7809's: 160x120, 640x360, 1920x1080 and 6048x3400. `II` | `b84499212126ef8bab31aa2b150f6dbf8cb6e0e2aab7ca669d85c3259784ecc5` | CC0 |
| 2218 | D5 | 14bit 14bit compressed (Lossy (type 2)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 216,932), 640x424, 1620x1080 in SubIFD2 and 5568x3712, inside its 5584x3728 raw. Each JPEG has only its quantization table before its frame header, and its Huffman table after it. `II` | `febde1abbb52dcd207f10d44412742af491d63ef96a9cbd8a491a33b98944eeb` | CC0 |
| 5812 | Z 30 | 12bit 12bit compressed (Lossless) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 198,312), 640x424, 1620x1080 in SubIFD2 and 5568x3712, inside its 5600x3728 raw. IFD0 asks for a rotation (Orientation 8), which every preview takes. `II` | `75249c11a3a845367c7a322a1c4e7076f33c785ec2518fc6594c34c185b41161` | CC0 |
| 8559 | Z fc | 12bit compressed (Lossless) (3:2) | Four, of the sizes of file 5812's: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 210,864), 640x424, 1620x1080 and 5568x3712. `II` | `a213f29e52f02c0155030d204bf885c7b85ae65a78057a751ccb3ade2d141798` | CC0 |
| 1598 | D5100 | 14bit 14bit uncompressed (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 110,800), 570x375 and 4928x3264, inside its 4992x3280 raw. The end of its raw data was never written ([raw-data.md](raw-data.md#14-bit-samples-in-16-bit-words)). `MM` | `2fb2f1b87a3b89de5ba9e56527f21a912ca624f2fa2a594cef108ee8d7180412` | CC0 |
| 2224 | D4S | 14bit 14bit uncompressed (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 171,820), 640x424, 1620x1080 in SubIFD2 and 4928x3280, inside its 4936x3288 raw. `II` | `d31b3213a1aa4dd1bbbd59015bcc5459b7b6e968a96a5eff55099ae914c2ee8e` | CC0 |
| 1342 | Nikon 1 J5 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 492,032), 1616x1080 in the MakerNote, and 5568x3712, inside its 5584x3726 raw. The raw's split row is 1555 ([raw-data.md](raw-data.md#split-files)). `II` | `56efc4f426fa489383a967102c6d30fa9d6b198ca0484c4725c91f0b0d47c063` | CC0 |
| 4721 | D6 | 14bit 14bit compressed (Lossy (type 2)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 146,928), 640x424, 1620x1080 in SubIFD2 and 5568x3712, inside its 5584x3728 raw. `II` | `081d5dbc1d6c97935020d33ffa486dcaa8d4564cbde280cfadcf26ff61da2838` | CC0 |
| 916 | D600 | 14bit 14bit compressed (Lossless) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 120,196), 570x375, 1632x1080 in SubIFD2 and 6016x4016, inside its 6080x4028 raw. `MM` | `a70c3e54501efa7e4391ec4cf5705912a10c356a029e984ee13be5f68bc7482d` | CC0 |
| 1855 | D7100 | 14bit 14bit compressed (Lossless) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 125,952), 570x375, 1620x1080 in SubIFD2 and 6000x4000, inside its 6036x4020 raw. `II` | `b241cb95b1008f25b8ed7d1443354e8cc7dee9c4d4e1edd0a5856d92063a48d0` | CC0 |
| 743 | D3200 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 114,332), 570x375, 1632x1080 in SubIFD2 and 6016x4000, inside its 6080x4012 raw. `MM` | `91657dd8e9c7a086826683f6d20799685657dd7ca2056702b145851465f57cd3` | CC0 |
| 2222 | D4S | 12bit 12bit uncompressed (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 172,280), 640x424, 1620x1080 in SubIFD2 and 4928x3280, inside its 4936x3288 raw. `II` | `1613a1622ac7fcc67ece0ef65b386d03a066ace2ab15933dea79efa3fa371ae9` | CC0 |
| 4724 | D6 | 12bit 12bit compressed ((6)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 146,100), 640x424, 1620x1080 in SubIFD2 and 5568x3712, inside its 5584x3728 raw. `II` | `7cd1caa3fbf7f19348ea3cc3dd31927a4bc1b105a4a90dab36a46e7693eacff1` | CC0 |
| 4717 | D6 | 14bit 14bit compressed ((10)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 147,228), 640x424, 1620x1080 in SubIFD2 and 5568x3712, inside its 5584x3728 raw. `II` | `8c8cf431f5807e2d216318f8a42e30a4d4f8561e325eb6495d9aa0e466ef53fe` | CC0 |
| 5632 | D2H | 12bit 12bit uncompressed (3:2) | Two: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 122,574), and the MakerNote's 570x375, its only JPEG. The MakerNote's version is `02 00`. `MM` | `27927b15a7145ceae6236b30472b533875d42e7bb2d8bf6f38e3a1babd80cd5b` | CC0 |
| 2227 | D4S | 12bit 12bit compressed ((8)) (3:2) | Four: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 184,268), 640x424, 1620x1080 in SubIFD2 and 2464x1640, the size of its small raw. `II` | `c8256566c01eed83b8f9c4eeec6276a94031d19f607afc511a90cb0c2fa76f9c` | CC0 |
| 3806 | Coolpix P950 | 12bit 12bit uncompressed (4:3) | Three: 160x120 in IFD0, 1440x1080 in SubIFD2, with 42,527 bytes after its end, and 4608x3456, inside its 4624x3470 raw. No PreviewIFD. `II` | `fc6136b9e5a7e133d7dc30fe65baa04c09ff8c18ca3c7ad82b4ffdbb71ce5bef` | CC0 |
| 4337 | Coolpix A1000 | 12bit 12bit uncompressed (4:3) | Four: 160x120 in IFD0, 640x480 in the MakerNote, 1440x1080 in SubIFD2 and 4608x3456, the size of its raw. `II` | `9b4edd03bbb17d66eacc2a72b30f044969e67666446f3f1ed25e88bb947d4f8a` | CC0 |
| 2082 | E8400 | 12bit 12bit uncompressed (4:3) | Three: IFD0's 160x120 thumbnail of pixels (57,600 bytes at 56,560), 640x480 in the MakerNote and 1600x1200 in SubIFD0, beside a 3280x2454 raw. `II` | `84ca3fd7f6e684f1469bd02f1d715b4ccb0716ce0bd42200aeda32ef5b9c8562` | CC0 |

**Two files carry a notice of their own that is not CC0.** The list goes by
the mark that raw.pixls.us gives each file, which is CC0 for both. The site's
upload form asks whoever uploads a file to release it so. [1] **[P]**

| Id | Body | What the file's Copyright tag says |
|---|---|---|
| 961 | D7000 | "2016 All rights reserved." |
| 3587 | Z 6 | "(CC-BY-SA 4.0)", and a name |

- The notice may be a camera setting left on: a camera writes the same text
  into every file. All eight public Z 6 files carry the same one. That is
  likely, and not known. **[I]**
- On 23 December 2026 I read the Copyright and Artist tags of all 100 sample
  files, the ARW files and the JPEGs among them. 24 hold a text in one of them:
  most a name or an address, and two "CC0". No other file states terms that are
  not CC0. **[F]**
- The repository holds no byte of either file. The tests download both from
  raw.pixls.us.

### 2.2 Files checked for metadata

The MakerNote and metadata facts tagged **[F]** in
[makernote-and-metadata.md](makernote-and-metadata.md) were measured on the
23 NEF files of section 2.1 on 2026-10-15, and on the last three files
there on 2026-10-20.

The checks walked each file's IFDs, Exif IFD and MakerNote IFD with a
bounds-checked script of my own, written from these pages and kept
outside the repository, and read the tags' values; no other program's
output was used for them. The camera settings were checked later, with
ExifTool's output for comparison
([section 2.4](#24-files-checked-for-the-camera-settings)).

The tests in `tests/nef/` check every metadata value the reader gives,
the focus point among them, for each of the 50 files of section 2.1
against a table generated from such a walk, by the reader's rules, with
serial numbers recorded by their shape alone; that table, in
`tests/nef/metadata.rs`, is the record of the values, so this page does
not repeat it. How a sample comes in, how its rows are made and how to
check one is on the [sample files page](../sample-files.md).

### 2.3 Files checked for the focus point

The focus-point facts tagged **[F]** in
[makernote-and-metadata.md](makernote-and-metadata.md#86-focus-point)
were measured on 2026-10-19 and 2026-10-20 on the 33 NEF files of
section 2.1: on 2026-10-19 on the first 23 of them and seven more CC0
files from raw.pixls.us, downloaded that day for this check, and on
2026-10-20 on three more, downloaded that day for coverage cells that no
file filled; the ten are listed last there. They add a DSLR in live view
that is little-endian, aspect-ratio crops from three mirrorless bodies,
a DSLR in live view at version 0101, the first files at version 0301, a
Z body in manual focus and a rotated shot:

| Id | Body | Mode | SHA-256 | License |
|---|---|---|---|---|
| 1415 | D5600 | 12bit 12bit compressed (Lossy (type 2)) (3:2) | `82e15f02c4037820e80f14bacfacdc52ea29721b3c70d2cf08b237b50ce8db05` | CC0 |
| 7735 | Z5II | 8bit compressed (1:1) | `465aba7a444c013063b3a85d7dca1595e4ce1c77fdd115b781b952d490af7258` | CC0 |
| 7736 | Z5II | 8bit compressed (16:9) | `6d087e8860491a9a871edbd145fa9a423ad41e06d787be4e0fec30b925c38218` | CC0 |
| 7767 | Z50II | 8bit compressed (1:1) | `99b2a569356fb084d6946fa6e0b501b014e6e004be0a8e8d564a7b9dab91857e` | CC0 |
| 7770 | Z50II | 8bit compressed (16:9) | `663fd340edbf91cae2e754c2c5c0b2e49e3a25b7a471c1379ecffdb01cfe1599` | CC0 |
| 7812 | Z6III | 8bit compressed (1:1) | `b026ebf6a3ee851925a8a9a44134e39cf3cddd6b383d39aafff15df2b418c89e` | CC0 |
| 7813 | Z6III | 8bit compressed (16:9) | `b84499212126ef8bab31aa2b150f6dbf8cb6e0e2aab7ca669d85c3259784ecc5` | CC0 |
| 2218 | D5 | 14bit 14bit compressed (Lossy (type 2)) (3:2) | `febde1abbb52dcd207f10d44412742af491d63ef96a9cbd8a491a33b98944eeb` | CC0 |
| 5812 | Z 30 | 12bit 12bit compressed (Lossless) (3:2) | `75249c11a3a845367c7a322a1c4e7076f33c785ec2518fc6594c34c185b41161` | CC0 |
| 8559 | Z fc | 12bit compressed (Lossless) (3:2) | `a213f29e52f02c0155030d204bf885c7b85ae65a78057a751ccb3ade2d141798` | CC0 |

The check read each file's MakerNote AFInfo2 (or AFInfo), FocusMode,
CropHiSpeed and CropArea with a script of my own, kept outside the
repository like that of section 2.2, and so did a check of the two D1X
files, added on 2026-10-23. FocusMode is `MANUAL` on files 928, 1835
and 8559 and an AF mode on every other file. What each of the first 35 files
records, and the focus point that the rules of
[ADR012](../../architecture-decisions/adr012-focus-points-as-the-camera-records-them.md)
give from it:

| Id | Body | AFInfo2 | What the file records | Focus point by ADR012's rules |
|---|---|---|---|---|
| 5146 | Z 9 | `0400` | frame 8256x5504, center (4905, 2461), area 291x323, in focus: yes | as recorded |
| 5147 | Z 9 | `0400` | frame 8256x5504, center (4905, 2461), area 291x323, in focus: yes | as recorded |
| 5148 | Z 9 | `0400` | frame 8256x5504, center (4905, 2461), area 291x323, in focus: yes | as recorded |
| 6887 | Z f | `0401` | frame 6048x4032, center (3023, 2016), area 1859x1452, in focus: yes | as recorded |
| 7808 | Z6III | `0401` | frame 6048x4032, center (3023, 2016), area 163x174, in focus: no | frame 4032x4032, center (2015, 2016), area 163x174, moved into the window |
| 7812 | Z6III | `0401` | frame 6048x4032, center (3023, 2016), area 163x174, in focus: no | frame 4032x4032, center (2015, 2016), area 163x174, moved into the window |
| 7809 | Z6III | `0401` | frame 6048x4032, center (3023, 2016), area 163x174, in focus: no | frame 6048x3400, center (3023, 1700), area 163x174, moved into the window |
| 7813 | Z6III | `0401` | frame 6048x4032, center (3023, 2016), area 163x174, in focus: no | frame 6048x3400, center (3023, 1700), area 163x174, moved into the window |
| 7810 | Z6III | `0401` | frame 6048x4032, center (3023, 2016), area 222x245, in focus: no | frame 3984x2656, center (1991, 1328), area 146x161, scaled onto CropArea |
| 7767 | Z50II | `0402` | frame 5568x3712, center (2792, 1868), area 278x276, in focus: yes | frame 3712x3712, center (1864, 1868), area 278x276, moved into the window |
| 7770 | Z50II | `0402` | frame 5568x3712, center (2789, 1865), area 280x280, in focus: yes | frame 5568x3128, center (2789, 1573), area 280x280, moved into the window |
| 7735 | Z5II | `0402` | zero frame; a mask only (auto-area) | none |
| 7736 | Z5II | `0402` | zero frame; a mask only (auto-area) | none |
| 3587 | Z 6 | `0300` | frame 6048x4024, center (3024, 1160), area 285x308, in focus: not recorded | as recorded |
| 5812 | Z 30 | `0301` | frame 5568x3712, center (3776, 1741), area 552x552, in focus: not recorded; Orientation 8 | as recorded, in stored orientation |
| 8559 | Z fc | `0301` | frame 5568x3712, center (2520, 1856), area 288x319, in focus: not recorded; FocusMode `MANUAL` | none |
| 1415 | D5600 | `0100` | frame 6000x4000, center (3368, 2000), area 984x816, in focus: yes | as recorded |
| 961 | D7000 | `0100` | frame 4928x3264, center (2816, 2336), area 408x336, in focus: yes | as recorded |
| 2238 | Coolpix A | `0100` | frame 4928x3264, center (2464, 1632), area 408x336, in focus: yes | as recorded |
| 2218 | D5 | `0101` | frame 5568x3712, center (3077, 2427), area 588x500, in focus: yes | as recorded |
| 928 | D300 | `0100` | zero frame; primary point 0; FocusMode `MANUAL` | none |
| 2255 | D700 | `0100` | zero frame; primary point 1 | none |
| 895 | D750 | `0100` | zero frame; primary point 1 | none |
| 2036 | D810 | `0100` | zero frame; primary point 3 | none |
| 1835 | D850 | `0101` | zero frame; primary point 1; FocusMode `MANUAL` | none |
| 3827 | D780 | `0300` | zero frame; primary point 34 | none |
| 2956 | Nikon 1 J1 | `0200` | a point number and a mask | none: version not read |
| 5364 | D1H | none | AFInfo `01000100`: area mode, point number and mask; no position | none |
| 1785 | D1X | none | AFInfo `01000100`: area mode, point number and mask; no position | none |
| 1786 | D1X | none | AFInfo `00000000`: area mode, point number and mask; no position | none |
| 2060 | D70 | none | AFInfo `01000001`: area mode, point number and mask; no position | none |
| 2996 | D100 | none | AFInfo `00000001`: area mode, point number and mask; no position | none |
| 8079 | D200 | none | AFInfo `00000001`: area mode, point number and mask; no position | none |
| 4456 | E5700 | none | AFInfo `00000000`: area mode, point number and mask; no position | none |
| 1425 | Coolpix P7800 | none | AFInfo `00000100`: area mode, point number and mask; no position | none |

The last three files settle four cases no other file showed. The D5's
live-view shot is the first to fill the 0101 position, so ExifTool's
0101 offsets (70 to 82) are checked on a file. The Z 30 and the Z fc
are the first files at version 0301, read at the 03xx offsets. The Z
fc, shot in manual focus, shows what a Z body writes then: a position,
which the rules discard under FocusMode `MANUAL`. And the Z 30's shot,
rotated (Orientation 8), records its point in the landscape 5568x3712
frame, in stored orientation, as ADR012 says.

A point is "as recorded" when the file is no crop, or is one without a
CropArea. "Scaled onto CropArea", for a crop whose two sides are both
smaller than the original (DX), multiplies x and the width by CropArea's
width over the frame's, y and the height by the heights, rounded to the
nearest pixel. "Moved into the window", for a crop that keeps one side
(1:1, 16:9), takes half the difference between the frame and CropArea
off the coordinate of the cut axis and keeps the area; it applies only
when CropArea's kept side equals the frame's, which holds on every crop
file here with a position.

The shots that tell the two kinds of crop apart were made for this check
with my Z 9; raw.pixls.us holds one file per camera and mode and does
not tell its crop modes apart, so they are not hosted there. Each
records a single point placed in the top-left corner:

| Frames | Mode | Recorded in 8256x5504 | Focus point by ADR012's rules |
|---|---|---|---|
| 9907, 9911 | FX | center (502, 424), area 291x323 | as recorded |
| 9908, 9912 | DX | center (636, 572), area 420x468 | frame 5392x3592, center (415, 373), area 274x305, scaled onto CropArea |
| 9909, 9913 | 1:1 | center (1797, 424), area 291x323 | frame 5504x5504, center (421, 424), area 291x323, moved into the window |
| 9910, 9914 | 16:9 | center (502, 715), area 291x323 | frame 8256x4640, center (502, 283), area 291x323, moved into the window |

Five earlier frames of the same modes (9902 to 9906) record the same
values. All are in focus (FocusResult 1), and their CropHiSpeed and
CropArea values are in
[makernote-and-metadata.md](makernote-and-metadata.md#86-focus-point).
Frames 9908 (DX) and 9909 (1:1) are committed as
`tests/fixtures/nikon-z9-dx.nef` and `tests/fixtures/nikon-z9-1x1.nef`,
stripped as [their README](../../../tests/fixtures/README.md) says, so
that CI checks both rules, the scaling and the window, on real camera
bytes.

The area-mode code of pinpoint AF was measured on 2026-11-19 on frames
I shot with my Z 9 in each of its eleven photo AF-area modes, in two
sessions, the second in RAW + JPEG. The seven frames shot in pinpoint
AF, four in FX and three in DX, record area mode 192 under detection
method 1, contrast detection, in each NEF and in the JPEG of each of
the four shot in RAW + JPEG; the frames shot with a single point, in
3D-tracking and in auto-area record 193, 207 and 197, the codes already
named, as checks. Frame 2484, in FX, is committed as
`tests/fixtures/nikon-z9-pinpoint.nef` and
`tests/fixtures/nikon-z9-pinpoint.jpg`, stripped as
[their README](../../../tests/fixtures/README.md) says, so that CI
checks the name `Pinpoint` on real camera bytes. The frames of the
other modes name nothing yet.

The point fields of a DSLR shot through the viewfinder, and the table
of the D600's points, were measured on 2026-10-26 on frames shot with
my own D600, recorded in
[autofocus-points.md](autofocus-points.md#2-nikon-d600). Their NEF
files are committed in `tests/fixtures/nikon-d600/`, stripped of their
pixels and personal fields as
[the fixtures' README](../../../tests/fixtures/README.md#the-d600-session)
says, and [their manifest](../../../tests/fixtures/nikon-d600/README.md)
lists each frame with what it shows and its SHA-256; the JPEG of frame
4 is committed beside its NEF, stripped as the Z 9's JPEGs are. CI
checks the D600's table on them, on real
camera bytes: every frame's Model gives the layout of the D600's 39
points, and every frame shot through the viewfinder in autofocus the
points it names, placed from the table, in the crop's window on the DX
frames; on frame 4, whose AFInfo2 names point 38 in layout 3 with bit
37 of its mask set, the tests check that point's place in the layout
and as the focus point, (1812, 1705), on the NEF and on its JPEG. The exiv2 metadata listings of all 291
Nikon files of the raw.pixls.us catalog, read on 2026-10-26 for
presence only **[S]**, show which
bodies name a point through the viewfinder, with the number of such
files: the 51-point FX bodies D3 (6), D4 (6), D4S (7), D700 (6), D750
(4), D800E (2), D810 (5) and D3X (1); the 51-point DX bodies D300S
(5), D7100 (4), D7200 (4) and D7500 (4); the 39-point bodies D610 (4),
D5200 (2), D5300 (2), D5500 (1), D5600 (2) and D7000 (1); the 11-point
bodies D3100 (1), D3200 (1), D3400 (2), D3500 (1) and D5000 (2); the
153-point D5 (1); and 13 Nikon 1 files. Every file of the D300, D500,
D850, D6, D800, Df, D5100, D3300, D3000, D90 and D3S there is a
manual-focus or live-view shot, the four D600 files name no point, and
the Z bodies record positions but for the two Z5II auto-area masks. The
bodies without AFInfo2, from the D1 to the D2Xs, the D40 to the D80,
the D100, the D200, the D70 and the Coolpix bodies, name a point in
AFInfo on 24 files. A table for any of them is measured by the
procedure of [autofocus-points.md](autofocus-points.md#1-the-procedure);
the listings settle only which bodies would use one.

### 2.4 Files checked for the camera settings

The camera-settings facts tagged **[F]** in
[makernote-and-metadata.md](makernote-and-metadata.md#87-camera-settings)
were measured on 2026-10-23 on the first 35 NEF files of section 2.1 and on
the D70 and D5300 JPEGs of the
[JPEG test data](../jpeg/test-data.md#2-the-sample-files), with a
bounds-checked script written from these pages that read each tag's
type, count and value. ExifTool 13.55 was run on the same files as an
independent reader to compare with, and read the same values; nothing
of it is in the repository, the tests or CI.

Which files record each setting; the values are in
[makernote-and-metadata.md](makernote-and-metadata.md#87-camera-settings):

| Setting | Tag | Files that record it | Files without it |
|---|---|---|---|
| Exposure program | Exif 0x8822 | all 35 and both JPEGs; 0 ("not defined") on 7735, 7736, 7808 to 7810, 7812, 7813 and the D5300 JPEG | none |
| Metering mode | Exif 0x9207 | all 35 and both JPEGs | none |
| Flash | Exif 0x9209 | 32 and both JPEGs | 1785, 1786, 5364 |
| White balance | MakerNote 0x0005 | all 35 and both JPEGs | none |
| White balance | Exif 0xA403 and 0x9208 | 31 and both JPEGs | 1785, 1786, 4456, 5364 |
| Color temperature | MakerNote 0x004F | 1835, 2218, 3587, 3827, 5146 to 5148, 5812, 6887, 7735, 7736, 7767, 7770, 7808 to 7810, 7812, 7813, 8559; 0 on 1835 and 8559 | the 16 others and both JPEGs |
| Fine-tuning | MakerNote 0x003F | 895, 1415, 1835, 2036, 2218, 3587, 3827, 5146 to 5148, 5812, 6887, 7735, 7736, 7767, 7770, 7808 to 7810, 7812, 7813, 8559 | the 13 others and both JPEGs |
| Fine-tuning | MakerNote 0x000B | 21 and both JPEGs | 4456, 5146 to 5148, 6887, 7735, 7736, 7767, 7770, 7808 to 7810, 7812, 7813 |
| Shutter | MakerNote 0x0034 | 1835, 2956, 3587, 3827, 5146 to 5148, 5812, 6887, 7735, 7736, 7767, 7770, 7808 to 7810, 7812, 7813, 8559 | the 16 others and both JPEGs |
| Image area | MakerNote 0x001B | 28 and the D5300 JPEG; 0 ("off") on 928, 961, 2238, 2255, 2956, 8079 and the D5300 JPEG | 1425, 1785, 1786, 2060, 2996, 4456, 5364 and the D70 JPEG |
| Raw image size | MakerNote 0x003E | 895, 1415, 1835, 2036, 2218, 3587, 3827, 5146 to 5148, 5812, 6887, 7735, 7736, 7767, 7770, 7808 to 7810, 7812, 7813, 8559 | the 13 others and both JPEGs |
| Color space | Exif 0xA001 | both JPEGs | all 35 |
| Color space | MakerNote 0x001E | 28 and the D5300 JPEG | 1425, 1785, 1786, 2060, 2996, 4456, 5364 and the D70 JPEG |
| Focal length in 35 mm terms | Exif 0xA405 | 31 and both JPEGs | 1785, 1786, 4456, 5364 |
| Software | IFD0 0x0131 | all 35 and both JPEGs | none |

My own files, which stay private, were read on 2026-10-24 with the same
script, and only counts and the distributions of values were kept: no file
name, date or single file's values. They are the raw files and the camera
JPEGs of six Nikon DSLRs, and the JPEGs that a program later rewrote:

| Body | NEF | Camera JPEG | Rewritten JPEG |
|---|---|---|---|
| D300s | 647 | 1,033 | 0 |
| D3200 | 3,582 | 6,454 | 415 |
| D3300 | 0 | 659 | 0 |
| D600 | 1,374 | 0 | 0 |
| D7100 | 407 | 2,699 | 8 |
| D7200 | 6,277 | 4,816 | 2 |

A camera JPEG is one whose Software is the camera's firmware and that
holds a Nikon MakerNote. Not counted: four files that could not be read
over the network, and 679 D7100 JPEGs with no Exif segment. The script
found no Nikon MakerNote in 14 of the D3200's NEF files and seven of
the D7100's. What these files show is in
[makernote-and-metadata.md](makernote-and-metadata.md#87-camera-settings).

On 2026-10-25 I shot frames of one scene for these values, one or two per
white balance setting, fine-tuning, color space and image area: 19 NEF
files from a Z 9 on firmware `Ver.05.30`, and 19 NEF files from the D600,
14 of them with a JPEG. They stay private; what the notes give of them is
each setting and the values it was stored as. The same script read them. No
note of the setting was kept while shooting, so each frame was matched to
its setting by the order of the shots and by what its Exif and MakerNote
tags record. The direction of each fine-tuning value was read from the
camera's own picture of the frame: the D600's JPEG, and the full-size JPEG
preview inside each Z 9 NEF file, taken out with ExifTool. Each picture was
scaled down to 90 by 60 pixels with macOS's `sips`, and its average
red, green and blue compared with those of the frame shot just before
without a shift (Z 9), or of the frame shifted the other way (D600): a
shift towards amber raises red against blue, and one towards green
raises green against red and blue together. The differences are large:
red over blue went from 1.27 to 1.40 and to 1.17 on the Z 9's two
shifted frames. Nikon's NX Studio, run afterwards on the fine-tuning
frames as a reader to compare with, names the setting each holds, and
agrees with every direction read from the colors.

The further capture settings and the AF-area codes of
[makernote-and-metadata.md](makernote-and-metadata.md#810-more-capture-settings)
were counted on 2026-11-20. A counting program over raw-files' own view
of the entries read every NEF and NRW file of raw.pixls.us. As counts
only, it read 48,395 of my own files with a Nikon MakerNote, of seven
bodies. ExifTool and exiv2 were not run. A code is marked confirmed only
where a frame shot in a known setting shows it. These are the frames,
all my own:

| Frames | Body | Shot in | What they confirm |
|---|---|---|---|
| 1 to 41 and 47 to 50 (`tests/fixtures/nikon-d600/`) | D600 | single-point AF, through the viewfinder | AFInfo2 0100, detection 0, area code 0 |
| 42 to 44 (the same) | D600 | auto-area AF | area code 8 |
| 45 and 46 (the same) | D600 | manual focus | FocusMode `MANUAL`, with area code 0 |
| 51 and 52 (the same) | D600 | dynamic-area AF, 21 points | area code 5 |
| 53 to 56 (the same) | D600 | live view, in an AF-area mode not recorded | detection 1, area code 4, without its mode |
| 7852 to 7859, fixtures of 7856 and 7858 (`tests/fixtures/nikon-d600-jpeg-sizes/`) | D600 | 3D-tracking, AF-C | area code 9 under detection 0; FocusMode `AF-C` |
| 2484, 2485, 2509 and 2510 | Z 9 | pinpoint AF, the last two in DX | area code 192, under detection 1 |
| 2486 | Z 9 | single-point AF | area code 193 |
| 2487 to 2492 | Z 9 | dynamic-area AF S, M and L, two frames each | area codes 204, 205 and 206 |
| 2493 to 2496 | Z 9 | wide-area AF S and L, AF-C | area codes 195 and 196; FocusMode `AF-C` |
| 2497 to 2500 | Z 9 | wide-area AF S and L, AF-S | area codes 195 and 196; FocusMode `AF-S` |
| 2501 to 2504 and 2508 | Z 9 | wide-area AF C1 and C2 | area code 208, for both |
| 2505 | Z 9 | 3D-tracking, AF-C | area code 207 |
| 2506 | Z 9 | auto-area AF | area code 197 |
| 2507 | Z 9 | wide-area AF L, subject detection off | area code 196 |
| 9967 to 9978, of 2026-10-25 | Z 9 | the white balance series above | `PRESET1`, `PRESET2`, and `COOL WHT FL` with Exif LightSource 14 |
| the frames of 2026-10-25 above | D600 | the four preset slots | `PRESET1` to `PRESET4` |

The Z 9's frames 2484 to 2510 were shot on 2026-11-19, as RAW + JPEG,
and each JPEG holds its NEF's codes. Frames 2484 to 2486, 2497 to 2504
and 2506 to 2510 were shot under AF-S, the others under AF-C. The
D600's live-view frames confirm the method and the code, not the mode:
the mode was not written down while shooting.

The picture style and the processing settings of
[makernote-and-metadata.md](makernote-and-metadata.md#811-picture-style-and-processing)
were counted on 2026-11-24, by a counting program over
`CameraFile::entries`. It read every NEF and NRW file of raw.pixls.us.
As counts only, it read 48,632 files of my seven Nikon bodies, NEF
files and camera JPEGs. ExifTool and exiv2 were not run, and no frame
was shot in a known setting. One fixture was read in the maker's
program:

| File | Body | Read with | What the program shows |
|---|---|---|---|
| `tests/fixtures/nikon-z9-fx.jpg` | Z 9 | Nikon's NX Studio, run as a reader to compare with | Quick sharp +1, where byte 53 of the 108-byte Picture Control holds one step; sharpening +5, mid-range sharpening +3.5 and clarity +2, where their bytes hold 20, 14 and 8 quarter steps |

1,887 shots of mine have one NEF and one camera JPEG. They are 933 of
the D7200, 633 of the D3200, 315 of the Z 9 and 6 of the D600. That
section says where the two files of a shot differ.

### 2.5 The High Efficiency files

These are all the HE and HE\* files of raw.pixls.us, read for
[high-efficiency.md](high-efficiency.md). 14 are HE and 14 are HE\*. "Strip" is
the length of the raw data in bytes. **[F]** The hashes of their samples are in
the second table.

| File | Body | Mode | Raw size | Strip | SHA-256 of the file |
|---|---|---|---|---|---|
| 5147 | Z 9 | HE\* | 8280 × 5520 | 28,565,504 | `e113deb305d84153b26251ce259d1f839be1f36b048cbe83a4548cbda806c0f5` |
| 5148 | Z 9 | HE | 8280 × 5520 | 17,139,200 | `be91bac25573adf7ec6320a542105d87b4fb9c956d7b620ec90d57ac2ae6c3f0` |
| 6616 | Z 8 | HE | 8280 × 5520 | 17,139,200 | `82df041542b8d328738443bb5ff3373b396e406ecc8cbe7dc3b35252790c53e7` |
| 6618 | Z 8 | HE\* | 8280 × 5520 | 28,565,504 | `ea8b093cd11c946c5eeb501b775859e8e617ce1d79577abc41b233c339e4004c` |
| 6886 | Z f | HE\* | 6064 × 4040 | 15,311,360 | `c888f109dc420e359853a2ce768d8a6274b8ba0109b2f5cb6e0c982981d5a624` |
| 6887 | Z f | HE | 6064 × 4040 | 9,186,816 | `98d6ca8e6c98048ca7ffed68ccaeda7b2b9f03807f0d320d97d5678db21748c2` |
| 7735 | Z5II | HE | 4048 × 4040 | 6,132,224 | `465aba7a444c013063b3a85d7dca1595e4ce1c77fdd115b781b952d490af7258` |
| 7736 | Z5II | HE | 6064 × 3416 | 7,767,552 | `6d087e8860491a9a871edbd145fa9a423ad41e06d787be4e0fec30b925c38218` |
| 7737 | Z5II | HE | 4000 × 2672 | 4,007,936 | `196971ea960cfa6f5c0a19cebe515ac118e079c57ceeef850ab3a4995dc7d20f` |
| 7738 | Z5II | HE | 6064 × 4040 | 9,186,816 | `d8938c5df60f23ea848498752549bc053b2885af4a4ca11746a27c4c220b3457` |
| 7740 | Z5II | HE\* | 4048 × 4040 | 10,221,056 | `a605497e0581f4ff174bfd341b596df3253aa7755264cb706e4063d9a1470fc7` |
| 7741 | Z5II | HE\* | 6064 × 3416 | 12,946,432 | `06069e1c3fcd4f56e38cfa7508310c9cc0e21dc530cd9f332edea51372056ccc` |
| 7742 | Z5II | HE\* | 4000 × 2672 | 6,679,552 | `276ef4ad5f02e7917eb959c2f4fcfd19bf2fe9f6b9e3725a93877e43e6ec8eed` |
| 7743 | Z5II | HE\* | 6064 × 4040 | 15,311,360 | `b44bb31787098631a396b553454a8ebf960766d9b538521ce9852896bd6df3a8` |
| 7763 | Z50II | HE\* | 5600 × 3728 | 13,047,808 | `0add1dad5776669a4896640de31b128032f893e13418f6569da7a4744a05ed42` |
| 7764 | Z50II | HE | 5600 × 3728 | 7,828,480 | `71c12d398e6f5a01e0e32c2211c40cafdb29e85ba1e17c4f65e7a4e958754c54` |
| 7766 | Z50II | HE\* | 3728 × 3728 | 8,686,080 | `605f903e4c07a534c812288bfe3b0ce00716cfb0905c134f7e418e228f455040` |
| 7767 | Z50II | HE | 3728 × 3728 | 5,211,648 | `99b2a569356fb084d6946fa6e0b501b014e6e004be0a8e8d564a7b9dab91857e` |
| 7769 | Z50II | HE\* | 5600 × 3144 | 11,003,904 | `ea847c786c0f0524b8587769c5c29d15194b2bc01eef9cc9babf35d5b554f466` |
| 7770 | Z50II | HE | 5600 × 3144 | 6,602,240 | `663fd340edbf91cae2e754c2c5c0b2e49e3a25b7a471c1379ecffdb01cfe1599` |
| 7808 | Z6III | HE | 4048 × 4040 | 6,132,224 | `da2fd1a263bb9985776d8c40aa2bdcb89dd7d8cc55bfa44dd851727c43709af8` |
| 7809 | Z6III | HE | 6064 × 3416 | 7,767,552 | `890e6bf952bf87d37491f8a6bd7bbfae3c464e08063767d57bf0d97d588d30df` |
| 7810 | Z6III | HE | 4000 × 2672 | 4,007,936 | `a8fa2cacadcf9dc85475ebcf37fcc32614072bc155e39d01491cb9e293c1343d` |
| 7811 | Z6III | HE | 6064 × 4040 | 9,186,816 | `9ae7346adb3b16f011d1d3c11b4c7ae2ab0231c64111dff3fad8e28dd55353c8` |
| 7812 | Z6III | HE\* | 4048 × 4040 | 10,221,056 | `b026ebf6a3ee851925a8a9a44134e39cf3cddd6b383d39aafff15df2b418c89e` |
| 7813 | Z6III | HE\* | 6064 × 3416 | 12,946,432 | `b84499212126ef8bab31aa2b150f6dbf8cb6e0e2aab7ca669d85c3259784ecc5` |
| 7814 | Z6III | HE\* | 4000 × 2672 | 6,679,552 | `1c7be7b9081fcbd8bb75b28a8432531fae4dc56acda6b7f41a32625fb2555600` |
| 7815 | Z6III | HE\* | 6064 × 4040 | 15,311,360 | `10eea35531eb5427c171ab5158d064b79844a9fe039f8ca971b20c4f3be36cfd` |

The next table has the SHA-256 of each file's samples. They are 16-bit words, the
least significant byte first, over the whole raw size, in rows from the top.
LibRaw gives these samples, run as a program in its development version of 31
December 2026 (commit 237a617d). **[S]** raw-files gives the same. **[F]**

| File | SHA-256 of the samples |
|---|---|
| 5147 | `4fe6c59e56b3b9b148d6a06e3542b19be78b14e82e6df9ce7eef62ca4a97abfa` |
| 5148 | `d6540f56eed3c5ea46425be9823591289e6461aeb0f8824a2c9342182c768206` |
| 6616 | `a273a25f3b3f99be4c4ded39a8c8646464b92d29e98ceffcb47a4e0dd7b46ae1` |
| 6618 | `e4c31118fad3aa09ecf221fdaf1e9e3cb5c9a58e9a6859b902af8ac704bc8ab4` |
| 6886 | `27a14dec4a9003383e0fd54d3d782b56f64281b493632b199cf552cbc37b3316` |
| 6887 | `e42a53f4278285e97525d32f806cf2d273608c59fc0d5114b6bf5cf3e1b17764` |
| 7735 | `1d642854161456fe4c927328bfa60d378403b7ae97282d0a18538be37464c844` |
| 7736 | `703c7c15f366a52b419319cf7ee1744aacbc6484ba8a4ecaae041b748e333994` |
| 7737 | `090d6e66ca9b65997120b129492f07fd977b2948e6a8d501c79e89c1dd43c0a2` |
| 7738 | `cc8439d8ac026c9f4e085a40e1b364bb82690bd91ed4d4ec924bb3979073a6e5` |
| 7740 | `9014140fd54c00c7fa2a5ef8c6309d16694995849f1b11c298da2adb87d5a1ad` |
| 7741 | `a16e52433efac5c942a09e7d098c099f84a6087197448531d30aba28ea75dbdb` |
| 7742 | `d59e7ea4250ff32d1152265126e5ed22987d3e71e3b2d4f1ceca87dada5fee0b` |
| 7743 | `2e0248af6a801d2586d0089b69836dd00b8059dae01d75c41ae5e4e37f4a6804` |
| 7763 | `9c73b6e0be35e9d0951470e35ec3962f7ccd6627d3fba301ea32ca80ef5430f7` |
| 7764 | `046f78f95763f43cb9888a40cf2bb2d50c29b8268ca82f000a30516f5da6d846` |
| 7766 | `e055639a8e37af49ddf7b80cb8b390903857b43ced770d47ffa9853515c779c9` |
| 7767 | `da094caa3aca1da0920e4134a76f761445423090bcc9a965f8fb9032a077a56f` |
| 7769 | `486fb80e85b62b2efa274ca0cd871e66e9245015b53774515fd67810f7909ec3` |
| 7770 | `9f3552b1748d50ecef3b0b9c8add56aba8c9318734ac5ceccf1bbd069bd0a700` |
| 7808 | `0ad89618eb9d7de52383ce5d9be58cb7c10671cbea604343c662db5fc23a4cb4` |
| 7809 | `6c56878b48e6d0c481bd7fb9a4f14efc3a3bc65a1a0f0a14bf0292174450866c` |
| 7810 | `aed484eb6349cbfad85dfa842713bd7ea4ba5d7c31ce457ba115f0f92dc43a26` |
| 7811 | `86129de7c4038a647ea70ce75bceeda057a1bd979cbac204111a9a3c4b77a964` |
| 7812 | `36c769b2a70201ff51efdce3732a269e002b316f1d7187955c4b37437c79cd51` |
| 7813 | `d5a5380e2b22bf5f2765d7fa5c478342dd323dc0aeaedfca8ddb776d718649e3` |
| 7814 | `38b3eb13ff682d548e0b80fee9fc0cdfd637e6419120e21f0023137af8b309b9` |
| 7815 | `cb24120adb87e3361f374df47dacd95856e278a4146d92ed0cbf42964922d6f7` |

For the notes, the coded values were decoded on all of them but 6886, whose header
and lengths alone were read. Files 7737 and 7742 were copied to carry the streams I wrote,
and 7810 to carry one of them.

#### Two files of the ZR

raw.pixls.us had no High Efficiency file of the ZR when its files were read.
[RawDB](https://rawdb.dnglab.org/), the sample site of the dnglab project, has two
in its set "Nikon ZR". Both are HE\* and CC0, and their names end in `.NRW`. I read
them on 1 January 2027. Each is 6064 × 4040, with a strip of 15,311,360 bytes. Their
header is the one of the other files. **[F]** CI does not download them.

| File in `he_modes/` | SHA-256 of the file | SHA-256 of the samples |
|---|---|---|
| `NIKON ZR_ISO_800_14bits_High Efficiency*.NRW` | `cfb4e5daa71e4590dba01b3753c9043a864726b0994ab216c1401bf80ed85322` | `31cab346fc094045fdd97a977071c63afdfdd0cf7d01e2aa72fb87c701cfd929` |
| `NIKON ZR_Large_ISO_800_14bits_High Efficiency*.NRW` | `d438b7f6885e77054e8483ab1304266db9dcff99b8e16f13f7a6a38d66ef2df7` | `70b115ccd44090ff0075f3b38a0c9e834a460214dbfcef34111b79cc53978e7d` |

The samples are hashed as those above. LibRaw, in the same version, gives these
samples. **[S]** raw-files gives the same. **[F]**

#### My own files

Nine files of my own Z 9, all HE\*, were decoded too. They add three raw sizes:
8280 × 4656, 5520 × 5520 and 5408 × 3608. They stay private.

## 3. What raw.pixls.us holds for Nikon

Directory listings, 2026-10-10. **[P]** The data lives under
`data/Nikon/` and `data/NIKON CORPORATION/` (the latter lists D200, D2X,
D2Xs, D5300, Z5_2, Z6_3, Z50_2, Z fc and COOLPIX P1100). [1]

- **D-series:** D1, D1H, D1X, D2H, D2Hs, D2Xs, D3, D3S, D3X, D4, D4S, D5,
  D6, D40, D40X, D50, D60, D70, D70s, D80, D90, D100, D200, D300, D300S,
  D500, D600, D610, D700, D750, D780, D800, D800E, D810, D850, D3000 to
  D3500, D5000 to D5600, D7000 to D7500, Df.
- **Z-series:** Z 5, Z 6, Z 6_2, Z 7, Z 7_2, Z 8, Z 9, Z 30, Z 50, Z f,
  Z fc.
- **Compacts (NEF or NRW, not checked per file):** A, A1000, B700, E5400,
  E5700, E8400, E8800, P330, P340, P950, P1000, P6000, P7000, P7100, P7700,
  P7800.
- **Nikon 1:** J1 to J5, S1, S2, V1 to V3, AW1.
- **Scanners:** folders for Coolscan IV ED, Coolscan V ED and LS-5000 exist;
  their contents were not opened, so confirm they hold NEF or TIFF before
  relying on them.
- **Z 9 has three files** that cover its compression modes: "14bit
  compressed (Lossless)" (55 MB), "Lossy High Efficiency" (24 MB) and "Lossy
  High Efficiency Star" (34 MB). The Z f folder has three files (30, 19 and
  13 MB) whose compression modes were not verified.

## 4. Recommended minimal body set

Verify the license flag for every file before adding it. "Why" says what the
body exercises.

| Generation | Body | Why |
|---|---|---|
| Early | D1 or D1X, D100 | 12-bit uncompressed and odd layouts (D100 pad bytes); headerless MakerNote (D1/D1X); the D100 uses the embedded-TIFF MakerNote |
| Mid | D70, D200 | Embedded-TIFF MakerNote; lossy type 1 with curve; the D200 MakerNote has no next-IFD pointer |
| Pro CMOS | D300, D3 | 14-bit lossless; newer MakerNote versions |
| 2012 to 2016 | D800 or D810, D850 | Several SubIFDs and previews; D810 has the YCbCr small-raw variant; D850 has M and S sizes |
| Flagship | D5, D6 | Newer MakerNote revisions; D6 has the 14-bit uncompressed packed layout |
| Mirrorless | Z 6, Z 7 | Z-mount MakerNote; the lossy curve of version bytes 0x44 0x40; 12-bit uncompressed |
| High efficiency | Z 9 (all three files), optionally Z 8 | The only way to test that HE and HE\* are told and decoded |
| Recent | Z f | Newest body in the set |
| Compact | Coolpix A or P7000 (NRW), E5700 or E8800 (NEF) | The NRW variant, and 2003-era E-series layouts (even rows first, CMYG on some) |
| Scanner | Coolscan V ED | A TIFF-like "NEF" with no CFA; contents unverified |

The short-header MakerNote (`Nikon\0\1\0`) only occurs on Coolpix E700 to
E950, which have no NEF raw; their camera JPEGs on Wikimedia Commons have
it, and were checked by hand
([JPEG test data](../jpeg/test-data.md#6-early-coolpix-files-checked-by-hand)).
raw-files reads it only in a little-endian structure, the case of every
file checked and the one where the sources agree on its byte order
([MakerNote notes](makernote-and-metadata.md#in-a-jpeg-file)). It has
no NEF fixture: the tests build blocks of the layout in both byte
orders, and three of those JPEGs are downloaded samples
([JPEG test data](../jpeg/test-data.md#2-the-sample-files)).

Plus corrupted variants (section 5) of the smallest of these.

## 5. Building fixtures

### 5.1 Tiny valid fixtures

A fixture is a few hundred bytes to a few KB containing only what a test
needs:

1. **IFD skeleton.** A TIFF header (`II` or `MM`, magic 42), IFD0 with Make,
   Model and Orientation, a SubIFD pointer, an Exif IFD pointer, and a
   raw-role IFD with a CFA pattern. Strip offsets point at a few dummy bytes
   rather than real sensor data.
2. **MakerNote.** The `Nikon\0` header and an inner TIFF header for the
   embedded layout, then an IFD with the tags under test (PreviewIFD,
   serial number, shutter count, compression). Offsets inside it are
   relative to the MakerNote's inner header, which is the easiest thing to
   get wrong, so cover it explicitly.
3. **Preview JPEG.** A valid JPEG of a few dozen bytes to a few hundred
   (a small solid-color image). Make fixtures with several JPEGs of
   different sizes and put the largest in a different slot each time, so
   tests prove the choice is by measured size and not by position.
4. **Stripped real file.** From a CC0 sample, copy the headers and IFDs and
   replace the strip bytes with a short run. This keeps real-world
   structure that hand-building misses (padding, gaps, odd byte order).

Write the fixture generator as a test helper or small script in the
repository, so that anyone can regenerate the fixture. The one exception
is a fixture derived from a file that is not public, such as one of my
own shots: no script in the repository could regenerate it, since the
file it comes from is not there, so it may be committed as a binary
file when a text file next to it says how it was made and what was
removed. Where a binary fixture is committed, that text file records
the provenance:

- how it was made (generated, or derived from which sample);
- for a derived fixture, the sample's name, source URL, SHA-256 and license
  as checked, or, for a file that is not public, who made it and the
  license they give it;
- what was removed, and what was kept;
- the date, and what the fixture is meant to exercise.

### 5.2 Corrupted variants

Derive these from valid fixtures so each bites one rule:

- truncated at every structurally interesting point (inside the header,
  inside an entry, in the middle of a preview, in the middle of the
  MakerNote);
- an IFD whose next-IFD pointer points to itself or to an earlier IFD;
- a SubIFD list that points back at its parent;
- offsets and lengths past the end of the file, and sums that overflow
  `u32` or `usize`;
- an entry whose count times type size overflows, or is huge;
- a MakerNote offset that points outside the MakerNote;
- a JPEG preview with a length larger than the file, or without `FF D8`;
- width, height or bit depth that overflow when multiplied, and strip sizes
  that disagree with the dimensions;
- zero divisors: a rational with denominator 0, strip height 0, tile size 0;
- a strip beginning with the HE marker bytes;
- a damaged or short 0x0096 block.

As CONTRIBUTING.md asks of regression tests, see each corrupted-input test
fail before relying on it.

## 6. How samples answer the open questions

The list of unresolved facts is in [open-questions.md](open-questions.md).
The set above answers many of them, mostly with `exiftool -v3`, `exiftool
-b` on a tag, or a hex dump of the first bytes. **[I]**

| Open question | Sample files that answer it |
|---|---|
| Preview dimensions and count per body; unusual JPEG types | D3 or D300, D850, D5, D6, Z 6, Z 7, Z 8, Z 9, Z f: list each SubIFD and the PreviewIFD, read each JPEG's frame header. Partly answered by section 2.1, for the D300, D850, D5, Z 6 and Z f among 25 bodies: every JPEG there is baseline |
| Outer TIFF byte order per generation | The first eight bytes of one file per body; settles the Z bodies in particular. Answered for the bodies of section 2.1: `MM` up to the D7000 and on the Coolpix A, `II` from the D750 on and on the E5700, P7800 and J1 |
| Where previews live on the earliest bodies | D1, D1X, D1H and the E-series. Answered for the D1H, D1X, D100 and E5700: in the MakerNote's PreviewIFD alone (section 2.1, files 5364, 1785, 1786, 2996 and 4456) |
| Whether HE and HE* change IFD or preview layout | The three Z 9 files side by side. Answered: they do not (section 2.1, files 5146 to 5148) |
| Whether tag 0x000C white balance is present and correct on Z bodies | Z 6, Z 7, Z 8, Z 9, Z f |
| Whether CropArea (0x0045) is always present, and raw-to-output size mapping | One file per body, compared with the Exif image size. Partly answered by section 2.2: the D5, D850, D780 and Z bodies write it, older ones and the D5600 do not, and the visible size of the bodies without it is still unknown |
| Version bytes written by lossy type 1 bodies; what the 2110 bytes before the seeds hold | `exiftool -b -NEFLinearizationTable` on D1H, D1X, D100, D70, D200, D2X; read the first two bytes. The version bytes are answered but for the D1H's ([raw-data.md](raw-data.md#version-bytes-by-generation)); what the 2110 bytes hold is not |
| Order of the four 0x0096 predictor seeds (row-major or column-major) | Read the four seeds from 0x0096 on several bodies. Answered: always equal, so the order changes nothing |
| Which bodies write NEFCompression 5 and 6 | `exiftool -NEFCompression` across the whole Nikon set. Answered for 6: ten bodies ([raw-data.md](raw-data.md#nefcompression)). No public file holds 5 |
| Black-level channel order on non-RGGB bodies | A non-RGGB body that carries tag 0x003D. Answered: none does, and the four values are equal wherever the tag is |
| D850 M and S internals | D850 files at each size: CFA pattern, photometric interpretation, strip size. Answered: a smaller RGGB image, 12-bit lossless (files 1835 and 1836) |
| Whether any Z body writes M or S NEF | Z 7 and Z 6 samples at M and S size. Answered: both write them (files 3586, 3587, 2794 and 2795) |
| Make and Model padding (NUL versus spaces) | The raw entry bytes of a few files, recent bodies in particular (the D100 is known to space-pad Model). Answered: only the D100 pads (section 2.2) |

Findings from these checks should be written back into these NEF pages with
the file name, hash and the exact command used.

## Sources

[1] raw.pixls.us home page, upload terms and directory listings —
    https://raw.pixls.us/ , https://raw.pixls.us/data/Nikon/ ,
    https://raw.pixls.us/data/NIKON%20CORPORATION/ ,
    https://raw.pixls.us/data/Nikon/Z%209/ ,
    https://raw.pixls.us/data/Nikon/Z%20f/ **[P]**
[2] pixls.us, "New year, new raw samples website" (2017) —
    https://pixls.us/blog/2017/01/new-year-new-raw-samples-website **[S]**
[3] darktable, "rawsamples.ch replacement" (2017) —
    https://www.darktable.org/2017/01/rawsamples-ch-replacement/ **[S]**
[4] ExifTool, sample images — https://exiftool.org/sample_images.html **[P]**
[5] OSS-Fuzz, LibRaw project and enrollment overview —
    https://github.com/google/oss-fuzz/tree/master/projects/libraw ,
    https://github.blog/open-source/how-to-squash-bugs-by-enrolling-in-oss-fuzz/
    **[S]**
