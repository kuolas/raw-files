# ADR025: Enciphered and encrypted blocks

- Status: Accepted
- Builds on: [ADR011](adr011-metadata-from-standard-tags.md), metadata
  from the standard tags;
  [ADR013](adr013-clean-room-and-third-party-code.md), the clean room;
  [ADR016](adr016-full-metadata-before-raw-data.md), full metadata
  before raw data;
  [ADR017](adr017-per-body-tables-measured-by-the-project.md),
  per-body tables measured by the project;
  [ADR023](adr023-every-entry-a-file-records.md), every entry a file
  records
- Date: 2026-11-29
- Revision: 8, 2026-12-30
- Issue: #247

## Context

Some MakerNote records hide their bytes. A TIFF reader sees each as a
plain UNDEFINED entry, and the raw view gives its bytes as recorded
([ADR023](adr023-every-entry-a-file-records.md)). The format notes use
two words for two kinds of scheme:

- **Enciphered**: Sony's MakerNote blocks 0x2010, 0x900B, 0x9050 and
  the 0x94xx tags. Each byte below 249 is replaced by its cube modulo
  249, and the bytes 249 to 255 stay as they are. There is no key
  ([ARW notes §4](../formats/arw/makernote-and-metadata.md#4-the-makernote-substitution-cipher)).
- **Encrypted**: Nikon's ShotInfo (0x0091), ColorBalance (0x0097) and
  LensData (0x0098), at most versions. A stream of bytes is XOR-ed
  with the record from a byte its version gives. Its key is two bytes,
  taken from the serial number and the shutter count through two
  tables of 256 entries each
  ([NEF notes §5](../formats/nef/makernote-and-metadata.md#5-the-decryption-algorithm)).
  Sony's SR2SubIFD is encrypted too, by a keystream whose key the file
  stores beside it.

Some values are recorded only there:

- Sony's shutter count, the shutter used and the APS-C setting;
- the identity of the lens on most Nikon DSLRs, which group 3 of
  [ADR016](adr016-full-metadata-before-raw-data.md) needs to name it;
- the camera's roll, pitch and yaw, its temperatures and battery
  level, and the shots since power-up;
- the lens's firmware, whether Sony's ISO was automatic, its AF micro
  adjustment, and
  most of Nikon's menu and custom settings.

[ADR016](adr016-full-metadata-before-raw-data.md) makes these blocks
part of full metadata, once a decision of their own allows it. That
decision settles where each table comes from, and how a value read
through a cipher is checked.
[ADR013](adr013-clean-room-and-third-party-code.md) and
[ADR017](adr017-per-body-tables-measured-by-the-project.md) call for
that decision too. Nikon's two tables are published only in other
readers' source.

We measured what the files show, on the public samples of
[raw.pixls.us](https://raw.pixls.us/), on the first bytes of Nikon JPEG
files of [Wikimedia Commons](https://commons.wikimedia.org/), and on my
own files
([NEF notes §5](../formats/nef/makernote-and-metadata.md#5-the-decryption-algorithm),
[ARW notes §4](../formats/arw/makernote-and-metadata.md#4-the-makernote-substitution-cipher)):

- Sony's rule deciphers every enciphered block. Fields of the
  deciphered blocks equal plain tags of the same file, such as the
  orientation, the exposure time and the lens. The SR2SubIFD's
  keystream gives a sound directory on every one of the 207 public
  files that hold one.
- A Nikon file states its own key in the clear. LensData holds the
  lens's range, which the plain tag 0x0084 repeats. From version 0210,
  ShotInfo holds the firmware's version, which IFD0's Software repeats.
  Of the 65,536 possible keys, exactly one fits on 259 of 263
  raw.pixls.us files with an encrypted record, on 686 of 692 Commons
  files, and on 30,939 of 30,941 of mine.
- Each such file gives one entry of each table: its serial number and
  shutter count name the entry, and its key gives the value. No entry
  ever shows two values. The second table is whole, and 234 entries of
  the first are seen on public files.
- An edited copy may carry a MakerNote that a program wrote again. A
  file whose Software names the camera's firmware was written by the
  camera, as far as the file can tell.
- A field's documented place can be wrong for a body. ExifTool's
  decoding of these blocks, run as a reader to compare with, is wrong
  on some files ([ADR011](adr011-metadata-from-standard-tags.md)). A
  wrong place gives a wrong value, never an error.
- Nikon's ShotInfo keeps its version across firmware. The Z 9's is
  0805 at firmware 1.00 and at 5.30, though it grew by 1,246 bytes
  between them. An offset in the record's head gives the place of the
  camera's angles, and follows them as the record grows
  ([NEF notes §7](../formats/nef/makernote-and-metadata.md#7-lensdata-and-shotinfo)).
- A Z body's ShotInfo holds a block of its menu settings, which also
  changes with the firmware inside one version. The Z 9's is 1,896
  bytes at firmware 1.00 and 2,572 at 5.30. At 5.30 its fields from
  byte 156 on lie 4 bytes after the places documented for firmware
  4.00 to 5.10. There the image area, auto ISO and time zone agree with
  the plain tags on every file, and at no other start. Had the bytes
  come after the time zone, the last field checked, the fields behind
  it would have moved unseen by every check.
- No field of a DSLR's custom settings repeats a plain value. The
  documented layouts give each setting as a few bits of a byte, and
  nothing in the file checks those bits. The shutter count, which
  ShotInfo repeats, checks only which layout belongs to the body.

Nikon stated in April 2005 that NEF is a proprietary format, and
offered its SDK to "bona fide" developers. Adobe then said it feared a
suit under the DMCA, and the two announced an agreement in September
of that year. We found no suit against any open reader, which have
decrypted these blocks for about twenty years. Three web searches found
no patent on either maker's cipher. This is what was checked, and it
is not legal advice. Whether decrypting circumvents a technological
measure is untested.

## Decision

We will read the enciphered and encrypted blocks, in the default build,
with no Cargo feature.

- **Sony's two ciphers are computed.** The code builds the inverse of
  the substitution from its rule, and computes the SR2SubIFD's keystream
  from its rule. No table of either enters the code.
- **Nikon's two tables are raw-files' own, measured on files.** Each
  file's key is solved from values it states in the clear. Its serial
  number and shutter count name the two entries the key fills.
  The code holds the second table whole, and every entry of the first
  that a public file shows. A public file counts for an entry when the
  camera wrote it: its Software names the camera's firmware, not a
  program. The
  [key tables](../formats/nef/key-tables.md) give each entry with its
  count of files, and the procedure that measured it.
- **An entry of the first table only my bodies show stays out**, of
  the code and of the notes. Its index is the low byte of a serial
  number, which stays private. The second table's index is the shutter
  count's four bytes XOR-ed together, which names no camera. My files are read by the next point's fallback.
- **A file whose entry is missing gives its own key**, solved from its
  own plain values as the tables were. Where the tables and the file
  both give a key, they must agree. Where neither gives one, the file's
  encrypted values are `None`, a named and counted gap.
- **A value is read only when files check it.** Published
  documentation gives its place, and the measured files check it:
  - a value that stands alone equals a plain value of the same file on
    every file holding both. Or it behaves as its meaning says, such as
    a count that rises in capture order;
  - a layout of many fields is accepted for a body and firmware when
    its checkable fields agree on every measured file of both. The documentation may give that layout for other bodies
    only. Its other
    documented fields are then read by the rule of
    [ADR011](adr011-metadata-from-standard-tags.md) for documented codes;
  - where each file checks its own record as it is read, that check
    stands in for the firmware: a firmware no measured file holds is
    read, file by file. Sony's 0x9050 checks its exposure time against
    Exif's, and Nikon's LensData its identity against the plain range.
    A firmware that moves the field read but not the field checked
    would still give a wrong value;
  - where nothing in the file can check the value read, the record's
    own version stands in for the firmware. The value is read where
    the record carries the version that the body's measured files
    write, on any firmware. Nikon's ShotInfo starts with its version,
    and each of Sony's records with a byte that the body's files all
    write. The camera's angles, its temperature and its battery level
    are read this way. A firmware that keeps the version and moves the
    field would give a wrong value;
  - a Z body's menu block is read only at a firmware the notes list as
    measured, only where the block has the length and its settings the
    start that its pair's files give them, and only where the file
    checks itself. The layout's checked
    fields, the image area, auto ISO and time zone where it has them,
    must agree with the file's plain tags. Neither the file's own check
    nor the record's version stands in for the firmware here. The block
    holds many fields after the last one a file can check, which bytes
    a later firmware adds would move unseen; the length is the one
    measure that sees such bytes, and it stands beside the firmware,
    not in its place. And the Z 9 keeps its version across firmware
    that moves the block's fields. A file whose block passes takes its
    list of menu settings from the block alone, since the block and the
    plain record 0x004E count their codes apart;
  - where a record states a setting and leaves out the bounds that
    would check it, a plain tag of the same file checks it, under four
    conditions. The maker's guide for a body of the version says the
    setting must be so under the tag's values; one list may join what
    the guides of several bodies name, since a body never writes a mode
    it does not have. On the measured files the unchecked state comes
    under those values alone. Under the tag's other values it gives
    `None`, so a wrong place fails there. And the notes say what stays
    unchecked: under those values a wrong place agrees too. There the
    value rests on the tag and the guide, and the place on the files
    that check it. Sony's auto ISO is read this way where 0x9401 holds a
    0 with no bounds and 0xB041 names an auto or scene mode;
  - a check counts only where a wrong place fails it on the same files.
    An upright file cannot tell one orientation record from another,
    and a byte that never changes "changes slowly";
  - a value or layout with no such check stays unread, a named and
    counted gap. So does a value whose key the file's own plain values
    contradict.
- **A scale may be measured.** Where the documentation names a field
  but not its scale, such as Sony's exposure time, a scale measured on
  files may serve as its check. It reads only the values measured files
  show, as the first key table holds only measured entries. The notes
  give the files behind each scale.
- **A copy is not read.** Where a plain tag gives a value, the plain tag
  stays its source. The notes name each block's copy and the tag it
  repeats.
- **A DSLR's custom settings and menu tables are not read.** No field
  of a custom settings layout repeats a plain value, so no file checks
  one. The menu tables of the D5, D500, D810 and D850 have one field
  that does. It holds one value on their files, so no start is singled
  out. Each body's layout is a named and counted gap.
- **The raw view gains a second read.** `CameraFile::read_value` stays
  as it is, the bytes as recorded.
  `CameraFile::read_deciphered_value` gives an enciphered or encrypted
  record deciphered or decrypted, its plain head included:
  - `Ok(None)` for an entry that is no such record, a Nikon record at a
    plain version included;
  - an error of kind `Unsupported` for a record raw-files cannot
    decipher: a Nikon version whose start is not known, or a file that
    gives no key.

  No entry is marked as enciphered, so
  [ADR023](adr023-every-entry-a-file-records.md)'s "not marked" stands.
  The name follows the family's word order, as `read_value` and
  `read_preview` do.

We rejected:

- **An opt-in Cargo feature**, as HE has. The lens's name on most Nikon
  DSLRs would need it, and HE's feature rests on a patent pool with
  published terms. No patent was found on either cipher.
- **Sony's blocks only.** It undoes
  [ADR016](adr016-full-metadata-before-raw-data.md)'s goal, and Nikon's
  lens identity is in its encrypted LensData.
- **Holding the blocks until legal advice.** Nothing found calls for it,
  and the record states what was checked.
- **No table, every key solved from its file.** It loses every file
  with no known plain value: 4 raw.pixls.us files, 5 Commons files and
  2 of mine. It also ignores a second table that the files give whole.
- **Both tables transcribed from other readers' source** as format
  facts. [ADR013](adr013-clean-room-and-third-party-code.md) and
  [ADR017](adr017-per-body-tables-measured-by-the-project.md) let no
  other project's table in on its license alone.
- **Filling the first table before reading.** Its 256 entries would
  need files of about 1,500 bodies.
- **An entry from a file another program wrote.** A program may write
  the MakerNote again. The files left out so agree with the tables, but
  a table should not rest on a file whose maker cannot be told.
- **The first table as the samples of raw.pixls.us left it**, 67
  entries. Public JPEG files of other cameras fill most of the rest,
  and every file whose own values give no key needs its entry.
- **The rule for documented codes alone**, a value read where the
  documentation places it and no file contradicts it. A wrong place
  gives a wrong value silently.
- **A gate of the measured firmware versions** for a record that
  checks itself in every file, or that carries its own version. The
  measured files hold one or two versions of most bodies, so most
  owners' current firmware would give no value. The Z 9's files hold
  two of its many versions. A Z body's menu block is gated all the
  same, since its fields reach far past the last one a file can check.
- **A Z body's menu block on the file's own check alone**, at any
  firmware. Bytes a firmware adds after the last field checked would
  move the settings behind it, and every check would still pass.
- **A Z body's menu block bounded by its fields alone**, with no
  length of its own: a block a later firmware or an edit resized would
  pass where its fields still fit, and give wrong values.
- **A DSLR's custom settings on the shutter count's agreement.** The
  count checks which layout belongs to the body, not the place of the
  settings' bits.
- **A Nikon file's roll checked against its own orientation**, to
  stand in for the firmware. An upright file passes at a wrong place.
  A file shot with the camera's rotation setting off records an
  upright orientation whatever its roll, and would give none.
- **The documented assignment of layouts to bodies alone.** Seven Sony
  bodies whose every file fails the layout the documentation leaves them
  pass another one on every file.
- **Every field of a layout checked on its own.** Most fields of a
  menu layout have no plain copy, so nearly all would stay gaps.
- **A setting with no bounds giving `None`**, as Sony's 0x9401 gave
  for a 0 with no bounds. 376 files of mine and 2 public files gave none
  for a setting the file states, in modes where the maker's guides say
  what it is.
- **Sony's auto ISO from 0xB041 alone.** In P, A, S or M the
  photographer may set the ISO, so the record is still needed there,
  and the guides were read for seven bodies.
- **0xB052, IntelligentAuto, as the check of a 0 with no bounds.** It is
  on in Intelligent Auto alone and off in the scenes, where the camera
  chooses the ISO too, and it says nothing of the record's place.
- **A set ISO in an auto or scene mode giving `None`**, as contradicting
  the guide. Its agreement with Exif's ISO checks the place in the file
  itself, a stronger check than a guide's sentence. No measured file
  holds one.
- **A mark on the entry**, such as `Entry::is_enciphered()`. Opening a
  file would then read each Nikon record's version.
- **`read_value` giving the deciphered bytes.** It would break "as the
  file records it".

## What this decision does not cover

- **Listing Sony's SR2SubIFD and the SRF files' MakerNote chain.** Their
  documented entries are all raw-development values, and listing the
  SR2SubIFD would read 12 to 62 KB more whenever an ARW is opened. Both are
  named gaps. The SR2SubIFD's levels are read with the raw data
  ([ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)).
- **The raw-development values of the blocks**, such as ColorBalance's
  levels and Sony's correction parameters. They belong to raw sensor data.
- **The names of Nikon's menu settings**, which
  [ADR022](adr022-names-as-their-makers-write-them.md) takes from its
  manuals, the list that holds them, and the plain record 0x004E, which
  [ADR011](adr011-metadata-from-standard-tags.md) reads.
- **A lens's name.** The blocks give the lens's identity; a name needs a
  table of lenses, which
  [ADR022](adr022-names-as-their-makers-write-them.md) decides.
- **The first table's entries that no measured public file shows**, 22
  of 256. A file whose serial number names one is read by its own key
  until a public file shows the entry.

## Consequences

- A Nikon file whose serial number names an empty entry, and whose own
  plain values give no key, gives `None` for every encrypted value. No
  measured file is such. A file whose own values give two keys gives
  `None` too: one Commons file.
- A Nikon record of a version no measured file holds gives none of its
  values, and the second read gives `Unsupported`.
- A body no measured file holds gives none of a checked layout's
  values, until a file of it is measured. A firmware no measured file
  holds gives them only where each file checks its own record, or
  where the record carries the version measured for the body. A body
  whose files are all upright gives no camera angles from such a block. Canon's
  LevelInfo is plain, and read by
  [ADR011](adr011-metadata-from-standard-tags.md).
- A Z body at a firmware no measured file holds gives no setting from
  its menu block, however the block is laid out. Each firmware needs
  files measured before it is read.
- A DSLR gives none of its custom settings, nor of its menu table.
- In an auto or scene mode, a wrong place of Sony's ISO setting that
  holds zeros is not caught file by file. The value there is the one the
  mode and the guide give.
- A wrong place still gives a wrong value on a firmware that no
  measured file shows, where it moves the field read and neither the
  file's own check nor the record's version shows it. The checks
  narrow this to the bodies they cover.
- Values that fail their check are named gaps in the notes, counted on
  the files that hold them
  ([NEF notes §12.5](../formats/nef/makernote-and-metadata.md#125-what-the-view-leaves-out),
  [ARW notes §14.5](../formats/arw/makernote-and-metadata.md#145-what-the-view-leaves-out)).
- An entry measured wrong would cost the files that name it: where a
  file's own key disagrees with the tables, it gives no value. Every
  measured file whose own key the tables can check agrees with them.
  Of the 167 entries Commons alone shows, 48 rest on files of one
  camera each.
- The first table grows only from public files. Each new entry needs
  the procedure run on a public file whose serial number names an empty
  entry.
- A caller who needs the raw bytes still has them, from
  `CameraFile::read_value`.
- If a maker's terms or a court later rule against decrypting, the
  readers of these blocks come out together, with the values they give.
