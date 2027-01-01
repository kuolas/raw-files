# Nikon NEF

What raw-files needs to know about Nikon's NEF raw format, collected from
public sources. Nikon publishes no specification, so everything here comes from
the TIFF and Exif standards, community documentation and the source code of
existing raw decoders, each cited where it is used.

Where these notes say *I* or *my own* files, it is me, Alvaro Kuolas, who
maintains raw-files, writing about my own cameras and shots: they stay
private, and are cited by counts or by frame numbers.

These pages support the [roadmap](../../ROADMAP.md)'s capabilities for NEF
files: previews, metadata, focus points and raw sensor data.

## Status

These pages began as desk research, as the
[research record](research-record.md) says. The table shows what has
since been checked against sample files, and where. What a file shows
is tagged **[F]**.

| Topic | Checked against sample files | Where |
|---|---|---|
| The container and the previews | The Z 9's three files, and a few more the page names; where the MakerNote's preview lies, on the 289 NEF and NRW files of raw.pixls.us; the tests also check the previews of the CI set's other files, whose containers the page does not describe | [container-and-previews.md](container-and-previews.md), and [its section 2.1](container-and-previews.md#21-where-the-makernotes-preview-lies) for the 289 files; the files: [test-data.md, section 2.1](test-data.md#21-the-ci-set) |
| The MakerNote's layouts | The CI set, with two bodies of the headerless layout; camera JPEGs of early Coolpix bodies, checked by hand, three of them downloaded samples of the short-header layout | [makernote-and-metadata.md, section 1](makernote-and-metadata.md#1-finding-the-makernote); the Coolpix files: [JPEG test data, section 6](../jpeg/test-data.md#6-early-coolpix-files-checked-by-hand) |
| The MakerNote in a camera JPEG | A D5300's and a D70's JPEG | [makernote-and-metadata.md, "In a JPEG file"](makernote-and-metadata.md#in-a-jpeg-file); the files: [JPEG test data, section 2](../jpeg/test-data.md#2-the-sample-files) |
| The orientation, capture time, camera, sizes, serial number, ISO and lens | The CI set | [makernote-and-metadata.md, sections 8.1 to 8.5](makernote-and-metadata.md#8-viewer-metadata); the files: [test-data.md, section 2.2](test-data.md#22-files-checked-for-metadata) |
| The focus point | The CI set, and shots of my own Z 9 and D600 | [makernote-and-metadata.md, section 8.6](makernote-and-metadata.md#86-focus-point); the files: [test-data.md, section 2.3](test-data.md#23-files-checked-for-the-focus-point) |
| A body's autofocus points | The D600's, on frames I shot with my own D600 | [autofocus-points.md, section 2](autofocus-points.md#2-nikon-d600) |
| The camera settings | The CI set, two Nikon camera JPEGs and files of my own | [makernote-and-metadata.md, section 8.7](makernote-and-metadata.md#87-camera-settings); the files: [test-data.md, section 2.4](test-data.md#24-files-checked-for-the-camera-settings) |
| More capture settings: focus, stabilization, flash, release and image quality | Counted on the NEF and NRW files of raw.pixls.us and on my own. Each code is marked as confirmed by a frame, observed on files or documented only. The tests check each value on the CI set | [makernote-and-metadata.md, section 8.10](makernote-and-metadata.md#810-more-capture-settings), and [section 8.6](makernote-and-metadata.md#86-focus-point) for the AF-area mode |
| Picture style and processing: the Picture Control, the dynamic range and noise settings, the lens corrections and the scene mode | Counted on the NEF and NRW files of raw.pixls.us and on my own. Each code is marked as observed on files or documented only. On one frame read in Nikon's NX Studio, the program shows four values of the Picture Control where the notes place them. The tests check each value on the CI set | [makernote-and-metadata.md, section 8.11](makernote-and-metadata.md#811-picture-style-and-processing); the frame: [test-data.md, section 2.4](test-data.md#24-files-checked-for-the-camera-settings) |
| Authorship and location | Counted on the NEF files of raw.pixls.us and on my own | [makernote-and-metadata.md, sections 8.8 and 8.9](makernote-and-metadata.md#88-authorship), which give the counts |
| The directories a file holds | Counted on the same kinds of file | [makernote-and-metadata.md, section 12](makernote-and-metadata.md#12-the-directories-a-file-holds) |
| The XMP packet and the IPTC block | Counted on the NEF and NRW files of raw.pixls.us and on my own. Each property and dataset of IPTC Core is marked as observed on files or documented only. The tests check each sample's packet: its property count, its namespaces, its rating and its IPTC Core values. No committed or downloaded sample holds an IPTC block or an IPTC Core value, so the tests check those on files built in the tests | [The XMP and IPTC notes](../xmp-and-iptc.md), which give the counts; where the packet lies: [makernote-and-metadata.md, section 12.5](makernote-and-metadata.md#125-what-the-view-leaves-out) |
| The raw data | Counted on the 289 NEF and NRW files of raw.pixls.us: the raw IFD's tags, the size and first bytes of the raw data, and the MakerNote's compression, size and black level tags. The 16 files of 14-bit samples in 16-bit words, the 33 of packed samples, the 192 of Huffman data and the 16 of compact cameras were decoded, and compared with LibRaw's output. The two small raws were decoded, and compared with a script's output | [raw-data.md](raw-data.md#how-to-read-this-page) |
| High Efficiency raw data | The header and the lengths on the 28 public files, and the header on 14,173 files of my own Z 9. The coded values of 27 public files and nine of my own were decoded. The steps after them were measured on streams I wrote, by running a raw converter as a program. All 28 public files, two of the ZR and 14,173 of my own were then decoded, and every sample was the one LibRaw gives | [high-efficiency.md](high-efficiency.md#1-how-to-read-this-page); the files: [test-data.md, section 2.5](test-data.md#25-the-high-efficiency-files) |
| The encrypted blocks and their decryption, LensData and ShotInfo: the lens's identifier and firmware, the roll, pitch and yaw, and a Z body's menu block with its diffraction compensation | Measured on the NEF and NRW files of raw.pixls.us and on my own, and Nikon's first key table also on the first bytes of Nikon JPEG files of Wikimedia Commons: each file's key, Nikon's two key tables, where each record starts to be encrypted, and each field's check; the menu block on the four pairs of body and firmware that files single out. The tests check each value on the CI set. The white balance levels are checked against 0x000C, and on the bodies without it against their files' own pictures. | [makernote-and-metadata.md, sections 4 to 7](makernote-and-metadata.md#4-encrypted-blocks), and [section 12.4](makernote-and-metadata.md#124-the-encrypted-records) for what the files give; the tables: [key-tables.md](key-tables.md) |
| The lens by name: the lens's maker and name, and its text to show | Each row of the table of lenses on files of my own, each lens stated by me, and its maker's page; the text built from the range compared with the model a Nikon body records, on the NEF and NRW files of raw.pixls.us and on my own. The tests check each sample's maker, name and text to show, and the table against the notes | [lens-names.md](../lens-names.md), which gives the rows, the identifiers with no name and the counts |
| Nikon's menu settings by name | Each setting matched to a Nikon guide's item; each value counted on the NEF and NRW files of raw.pixls.us and, as counts only, on my own, and marked observed or documented only. The tests check each sample's list, by its length and three of its settings, and the code's tables against the settings page and the roles page | [menu-settings.md](menu-settings.md), which gives the settings, the values and the counts |
| The roles of Nikon's buttons | Each code of the documented lists matched to a role in a Nikon guide; each code counted on the NEF and NRW files of raw.pixls.us and, as counts only, on my own: the files that hold it, or documented only | [button-roles.md](button-roles.md), which gives the roles, the lists and the counts |
| The shutter counts and the place in a burst, from plain tags | Counted on the NEF and NRW files of raw.pixls.us; the place in a burst on my own too. The tests check each place in a burst on the CI set, and each count by its presence alone | [makernote-and-metadata.md, section 2](makernote-and-metadata.md#2-key-tags) for the counts, and [section 8.10](makernote-and-metadata.md#810-more-capture-settings) for the place in a burst |

A topic the table does not list is checked only where its page tags a
fact **[F]**. Byte offsets and formulas taken from other projects'
source code should be checked against that source and against real
files before they are hard-coded.
[open-questions.md](open-questions.md) lists what is still unknown.
[research-record.md](research-record.md) describes how the research was
done and what it could not reach.

## Pages

| Page | Read it for |
|---|---|
| [container-and-previews.md](container-and-previews.md) | The TIFF structure of a NEF, where the embedded JPEGs are, and how to pick the largest (previews) |
| [makernote-and-metadata.md](makernote-and-metadata.md) | The Nikon MakerNote, its encrypted blocks, and orientation, date, camera and size (metadata) and the focus point (focus points) |
| [menu-settings.md](menu-settings.md) | Nikon's menu settings by name: each setting of the list in its order, the Nikon guide that names it, where 0x004E and each menu block hold it, and its values (full metadata) |
| [button-roles.md](button-roles.md) | The roles of Nikon's buttons: each code of the documented lists of 0x004E and the menu blocks, its role in the words of Nikon's guides, and the files that hold it (full metadata) |
| [key-tables.md](key-tables.md) | Nikon's two key tables for the encrypted records, the procedure that measured them, and every entry with its count of files (full metadata) |
| [autofocus-points.md](autofocus-points.md) | The procedure by which a body's autofocus points are measured, and the record of each body measured, the D600 first (focus points) |
| [raw-data.md](raw-data.md) | How the sensor data is stored: Huffman compression, packed layouts, small raws, and how HE/HE\* is told (raw sensor data) |
| [high-efficiency.md](high-efficiency.md) | How HE and HE\* files store their raw data, from the stream to the 14-bit samples (raw sensor data) |
| [security.md](security.md) | Past vulnerabilities in NEF parsers and the checklist that follows from them |
| [licenses-and-references.md](licenses-and-references.md) | Standards, existing implementations and their licenses, and what raw-files may reuse |
| [test-data.md](test-data.md) | Where sample files come from, which may be committed, and which bodies to cover |
| [open-questions.md](open-questions.md) | Decisions to take, facts still to establish, and what the samples, a decision or the code settled |
| [research-record.md](research-record.md) | How this documentation was researched, and its limits |

## Confidence tags

Claims carry a tag:

- **[P]**: stated in a primary source:
  - a specification, cited by section, table or figure and printed page;
  - a camera maker's own documentation;
  - a project's, publisher's or site's own pages, for what they say of
    it: its license, terms, releases, contents or security record; and
    the NVD.
- **[S]**: secondary:
  - another program's documentation, source code or output;
  - a person's write-up, or an archive's format registry;
  - a forum post, issue or review, or a page read only through a search
    extract.
- **[I]**: inferred, derived by arithmetic, recalled without a source,
  taken from a single unconfirmed report, or a recommendation. Treat it
  as a hypothesis to test on sample files.
- **[F]**: measured on a named sample file.

[high-efficiency.md](high-efficiency.md#1-how-to-read-this-page) adds a tag of
its own, **[M]**, for what was measured by running a program.

Where a sample contradicts a source, the pages follow the sample and
record the disagreement.

Files are cited by their raw.pixls.us id ("file 5146"), and
[test-data.md](test-data.md#2-what-is-committed-and-what-is-downloaded)
lists them with their SHA-256.

## NEF at a glance

- **A NEF is a TIFF file.** It has IFD0, SubIFDs (tag 0x014A) and an Exif IFD
  whose MakerNote (0x927C) holds Nikon's own tags. The outer byte order is
  big-endian (`MM`) on the DSLRs documented up to about 2009 [S], and on
  the checked DSLRs from the D1H to the D7000 and on the Coolpix A [F].
  The D750 and every later checked body, the Z 9 among them, are
  little-endian (`II`), in the file and in the MakerNote alike, and so are
  the Coolpix E5700 and P7800 and the Nikon 1 J1 [F]. A reader must
  accept both orders.
- **Previews are JPEGs in SubIFDs and in the MakerNote.**
  - Bodies from about 2012 carry a full-size JPEG plus a second JPEG of about
    1620×1080 [S].
  - The Z 9 holds four JPEGs: 160×120, 640×424, 1620×1080 and 8256×5504
    [F].
  - The MakerNote's PreviewIFD (0x0011) holds a small JPEG. Its offsets count
    from the MakerNote's embedded TIFF header, not from the start of the file
    [S].
  - IFD0 holds a 160×120 thumbnail: uncompressed on the DSLRs documented
    [S], a JPEG on the Z 9 [F].
  - SubIFD order is not fixed, so choose by measured JPEG size.
- **Viewer metadata is in standard tags.** Orientation, capture date, make and
  model come from IFD0 and the Exif IFD; the stored sensor size comes from the
  raw SubIFD, since IFD0's own size is the thumbnail's [S]. What the key
  tags of the MakerNote are used for is in
  [makernote-and-metadata.md, section 2](makernote-and-metadata.md#2-key-tags).
- **Compressed raw data uses six fixed Huffman tables.**
  - The tables are built into decoders; the file does not store them.
  - Each pixel is predicted from the pixel of the same color two columns to
    the left.
  - A linearization curve in MakerNote 0x0096 maps the decoded values [F].
    Nikon's "lossy" modes are that curve [S].
- **HE and HE\*** (Z 9 and later) are a JPEG XS-based codec. JPEG XS is
  covered by a patent pool; whether it applies to HE is a legal question.
  LibRaw decodes HE files since its 202611 snapshot, but in no numbered
  release [P/S]. raw-files decodes them with a decoder of its own, in a build
  with the Cargo feature `jpeg-xs`. Any other build refuses their raw data
  ([ADR029](../../architecture-decisions/adr029-high-efficiency-by-our-own-decoder.md)).
  How the data is stored is in [high-efficiency.md](high-efficiency.md).
- **No mature NEF implementation is copied into raw-files.** They are GPL,
  LGPL, CDDL or under dcraw's own terms, and the clean-room rule takes no
  code from any of them, whatever their license allows. Small permissively
  licensed crates exist but are immature. The mature ones are read for
  understanding only
  (see [licenses-and-references.md](licenses-and-references.md)).

## Where to start, by capability

- **NEF previews:**
  - [container-and-previews.md](container-and-previews.md), especially its
    recommended selection algorithm.
  - [security.md](security.md) checklist items on offsets, IFD loops and
    allocation.
- **Metadata:**
  - [makernote-and-metadata.md](makernote-and-metadata.md), the viewer
    metadata section.
- **Full metadata:**
  - [makernote-and-metadata.md](makernote-and-metadata.md), the key tags and
    what each records, the camera settings, and the encrypted blocks with
    what they hold.
  - [key-tables.md](key-tables.md) and
    [ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md),
    for how an encrypted block is read.
  - [menu-settings.md](menu-settings.md), for each of Nikon's menu
    settings by name, and [button-roles.md](button-roles.md), for the
    roles of its buttons.
- **Focus points:**
  - [makernote-and-metadata.md](makernote-and-metadata.md), the focus
    point section, with what the samples cover and what they do not.
- **Raw sensor data:**
  - [raw-data.md](raw-data.md), and [high-efficiency.md](high-efficiency.md)
    for HE and HE\*.
  - [makernote-and-metadata.md](makernote-and-metadata.md), for black level,
    white balance and decryption.
  - [open-questions.md](open-questions.md), for the decisions still open.

## License hygiene

raw-files is GPL-3.0-or-later ([ADR002](../../architecture-decisions/adr002-license-mit-or-apache-2.md)).
These pages restate algorithms in their own words, as prose, numbered
steps, tables and formulas, never as another program's code or
structure. They copy no code and no wholesale data tables. raw-files
measures its decryption tables on files instead. The symbol lists of the
six Huffman tables count as facts of the format, written here in the
notes' own form
([ADR027](../../architecture-decisions/adr027-nef-huffman-lists-as-format-facts.md)).
Individual facts such as tag IDs, value meanings and per-body values are
cited to their source. Keep it that way when extending them.
