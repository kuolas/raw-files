# ADR022: Names and published facts as their makers write them

- Status: Accepted
- Builds on: [ADR013](adr013-clean-room-and-third-party-code.md), the
  clean room; [ADR017](adr017-per-body-tables-measured-by-the-project.md),
  per-body tables measured by the project;
  [ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md),
  what the file records and what raw-files reads into it
- Date: 2026-11-02
- Revision: 9, 2026-12-31
- Issue: #49; a body's published facts #214; the lens by name #263;
  Nikon's menu settings #247; whose words name a menu setting #271; a
  sign printed for an icon, an icon with no one word #270; the makers of
  still cameras alone #395; a body with one fact, Canon's bodies #420

## Context

raw-files gives a camera's maker and the name it is sold under beside
the text the file records, reading the one from the other through
tables of its own
([ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
No file holds the name: a Sony α7 II records `ILCE-7M2`, and a Nikon
Z6III records `NIKON Z6_3`. Each entry of such a table joins two facts:
the text a body writes, and the name its maker sells it under.

The text is in the files, and the project reads it from the public
samples, the fixtures and my own files, as it reads every other value.
The name has to come from outside the files. It can be had from the
maker's own documents, its manuals and its product pages; from the
tables other readers keep, such as ExifTool's list of Sony's model
numbers; or from retailers, reviews and encyclopedias.

The makers' own documents do not always agree with each other. Sony's
photo gallery writes α7 IV and α9 III, and the Help Guide of the same
bodies α7IV and α9III; the Help Guides of some older bodies give the
name only as a logo. Nikon writes its older Z bodies with a space,
Z 9, Z 6, Z f, in their manuals and on its product pages alike, and
its newer ones without, Z6III, Z50II; a regulatory notice in the Z 9's
manual has Z9. A rule that wrote every Nikon name alike would give
names Nikon does not use for some of its bodies.

Some files record neither a body's image area nor its raw size. Two
more facts give them: the format of its sensor, and whether it offers
raw sizes at all
([ADR011](adr011-metadata-from-standard-tags.md)). Of the 289 public
Nikon files, 138 give no image area, with a crop code of "off" or
none, and 136 record no raw size. Like a name, each fact is published by
the maker, in a specification or a manual. Only the text that
identifies the body is in its files.

A lens is another such case. Most Nikon DSLRs record no lens model: of
the 294 public Nikon files measured, 182 hold none. 147 of those hold an
identifier, which the lens reports to the camera to say which lens it
is. Measured on the public files and on mine:

- The first byte of an F-mount identifier is the lens number. The 49
  F-mount identifiers hold 40 lens numbers, and eight of those numbers
  sit on two or three identifiers.
- Three pairs of identifiers differ in one byte alone.
- An identifier reads the same on several bodies. One public identifier
  is on the D2Hs, D300, D5100 and Z fc. My own 70-300 mm lens reads the
  same on a D600, a D7200 and a Z 9.
- 50 public identifiers sit beside a recorded model. None sits beside
  two, and no model beside two identifiers.

No list of identifiers that a maker publishes was found. Other readers
join an identifier to a lens with tables of their own. ADR017 names a
lens recorded only as an identifier among the facts that can only come
from outside the file. ExifTool's tag documentation also says that a
Sony A-mount lens and its later version may share one number.

A setting of a camera's menus is a third case. Nikon's files record
many of a body's menu settings as bare numbers. Some bodies write them
in a plain record of tagged values, and the Z bodies in a block of the
encrypted ShotInfo
([ADR025](adr025-enciphered-and-encrypted-blocks.md)). Nothing in the
file names a setting or its value. ExifTool's tag documentation says
which tag or byte holds which setting. It names each by an identifier
of its own, such as `FlickerReductionShooting`. The camera's manual
names the same item in the words of its menu, and names its values.

[ADR017](adr017-per-body-tables-measured-by-the-project.md) builds every
per-body table from the project's own measurements, and takes none from
another project. A table of names is a per-body table, but nothing in it
is measured: its entries are read from files and from documents. ADR017
already lets a name that published documentation gives be read as
documentation, and this record builds on it for tables whose values are
names, without changing what it decides for tables whose values are
measured.

## Decision

We will take each **name as its maker writes it in its own published
documents**. Each **published fact about a body**, its sensor's format
and whether it offers raw sizes, comes from the same documents. A body
enters the table only with **a file that shows its text and a document
of its maker that gives its name**. A fact enters only with a document
of its maker that states it. Both are recorded in the format notes
before the code, on a page of their own
([camera-names.md](../formats/camera-names.md)). That page gives each
listed body's name, and its sensor format and offer of raw sizes where a document
states them. A body may have one of the two facts, or neither.

A lens enters the table of lenses with **a file, a statement and a
document**. The file shows its identifier. The statement says which lens
that is. The document, its maker's own, gives its name. The notes record
all three, on a page of their own too
([lens-names.md](../formats/lens-names.md)).

- **The file.** The Make and Model texts an entry is looked up by come
  from a file the project has read: a public sample, a fixture, or my
  own files, cited by count. The notes name the file.
- **The document.** The name and the facts come from the maker's own
  published documents: a product page, a manual or a guide. The notes give its
  title, its edition or address, the page or place where the name
  stands, and the date it was read. Where the maker's documents differ
  on a body's or a lens's name, its product pages' name is taken. The
  notes record the other spellings beside it.
- **The spelling as written.** The name keeps the maker's case, spaces
  and letters: NIKKOR in capitals, Z 9 with its space and Z6III without
  one, α7 II with the Greek letter α. Nothing is recased or made
  uniform across a maker's line. The brand is not part of the name: the
  camera's text to show joins the two
  ([ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
- **The maker by its whole text.** A maker is recognized from a Make
  text a file has shown, matched whole and with its case, as the white
  balance texts are
  ([ADR011](adr011-metadata-from-standard-tags.md)); its name, such as
  Nikon or Sony, comes from the maker's own documents, as a body's
  does.
- **The makers of still cameras.** A Make text enters the table once a
  still camera writes it. A text that only phones, drones, action, 360 or
  video cameras, scanners or boards write names no maker. The rule is on
  texts: a file of any device with a text of the table has its maker.
  Another reader may show that a still camera writes the text, in a format
  raw-files does not read. The notes list the texts left out, with what
  writes them.
- **The company, not the brand.** A text names the company in it. Where one
  company sells two brands under one text, such as Ricoh Imaging's Pentax
  and Ricoh bodies, both have that one maker. A company that changed its
  name is one maker, where a document of its own says so.
- **The body by its maker and its text.** A name is looked up by the
  maker and the recorded Model text together, exactly, so that a Model
  text two makers might both write cannot give the other's name.
- **The lens by its whole identifier.** A row is found by the identifier
  exactly as recorded, on any body. That is all the bytes of an F-mount
  one, or a Z-mount or an E-mount lens's number. No byte is left out, so
  several rows may give one name.
- **Who may say which lens it is.** A person may: I, of a lens of my own,
  or a contributor, whom the row credits
  ([ADR017](adr017-per-body-tables-measured-by-the-project.md)). The lens
  itself may too. A Z-mount or an E-mount lens reports its name, and the
  file records it beside the identifier. The text a Nikon body builds
  for an F-mount lens, such as `VR 24-120mm f/4G`, is no statement: it
  does not single out one lens.
- **One name per identifier.** A file and a statement may show a second
  lens under an identifier the table holds. The row is then removed, and
  the notes list both lenses. Until then, a lens that reports the same
  identifier gets the first one's name.
- **The lens's name as its maker's page writes it.** A brand the maker
  writes inside the name stays: `AF-S DX NIKKOR 35mm f/1.8G`. The company
  is not part of it, and the row gives it as the lens's maker.
- **A name that differs by language.** Where a maker's product pages in
  two languages write a name differently, the English page's is taken.
  The notes record the other.
- **A maker of lenses alone** has its name from its own documents, as any
  maker has. It has no Make text until a camera's file shows one. A lens's
  recorded LensMake names no maker in the table.
- **No row for a Sony A-mount number.** Two versions of one lens may
  share one, and the number may be an adapter's, so it names no lens. The
  notes count the files.
- **No other project's table.** No name is taken from another reader's
  table, whatever its license, nor from a retailer, a review or an
  encyclopedia. Other readers may be run on a file to see its Model
  text, as [ADR013](adr013-clean-room-and-third-party-code.md) allows,
  never to take a name. For lenses, no list of lenses in another
  reader's documentation is read either, to add a row or to remove one.
- **A menu setting's name.** A setting of a camera's menus enters the
  list only where the manual of a body that records it has its item. Its
  name is the words of one manual, as it quotes the camera's menu. That
  manual is the Z 9's online guide where it has the item: the guide of a
  reference camera, kept current, with the most items. Else it is the
  next guide in a fixed order the notes give, so that a name does not
  change as bodies are added. Other manuals' words are recorded beside
  it. Each value is named the same way, value by value. An icon inside a
  name is written as the word it stands for, such as "flash". That holds
  where the maker's menus always spell that thing the same way. Where
  another manual prints a sign in its place, such as ">" for an arrow,
  the sign is written as printed. The notes say where. An icon with no
  such word or sign leaves the setting out, and the notes count it. A
  value that is a number has no name.
- **A body or a lens not listed has no name.** One whose maker's
  document cannot be found stays out of the table; the notes name it and
  why. A
  fact no document of the maker states is left out, and the setting it
  would fill stays as the file records it.

Rejected:

- **Names from other readers' tables**, such as ExifTool's list of
  Sony's model numbers. Their selection and arrangement are another
  project's work, and a name taken from them could not be checked
  against the maker by a reader of the notes.
- **Names from retailers, reviews or encyclopedias.** They are not the
  maker's, and differ from one another.
- **Every Make text a file shows.** Phones do not always name their own
  maker: a Xiaomi phone writes `google`, and a Lumia the word `Make`.
- **Every text of a maker that also makes still cameras.** A phone would
  then have the maker Samsung, whose cameras write another text.
- **The maker read from the Model text**, to tell a Pentax from a Ricoh
  body. The Make names the company that makes both, and the Model already
  tells the brand.
- **One spelling for a maker's whole line**, such as every Nikon Z name
  without a space. The line would read evenly, but some of its names
  would be ones the maker does not use.
- **The maker's manual over its product pages** where they differ on a
  body's or a lens's name. A
  manual's cover may give the name only as a logo, and Sony's product
  pages write the names as its marketing does.
- **Another reader's output or list for the lens.** A reader run on each
  file would say which lens an identifier belongs to. Its answer is its
  own table's. A list in its documentation is no better: no reader of
  the notes could check a row against the lens.
- **An F-mount key without a byte**, such as the MCU version. It would
  name an identifier that no stated file shows.
- **The lens number with the range as the key.** Identifiers that share
  both may differ in another byte. Two public 18-200 f/3.5-5.6 ones
  differ in the MCU version. A row would name a lens no statement covers.
- **A row from a body's built text.** It is the body's description of
  the range and the lens type. Lenses with the same two get the same
  text.
- **Rows for Sony's A-mount numbers**, from the numbers that newer bodies
  pair with a text. Two of the three such texts are bare ranges, and a
  later version of a lens may share its number.
- **The first lens stated keeping the row** when a second lens shows the
  same identifier. The name would be wrong for the second.
- **The company inside the lens's name.** Nikon's page writes its brand
  inside the name and the company outside it, and Sigma's leaves the
  company out.
- **The lens's maker from the recorded LensMake.** Only 78 public
  files record one, all `NIKON` on Z-mount lenses, and none of mine does.
  Every other lens would still need the row.
- **A record of its own for the table of lenses.** Its rule would repeat
  this one, with a statement added.
- **The facts' evidence rule in the record of the settings alone.** A
  table's evidence would then be decided in two records, away from the
  record that decides the table of names it extends.
- **A record of its own for the table of facts.** Its rule would repeat
  this one: a file that identifies the body, and the maker's document.
- **The newest manual's words for a setting.** The newest moves with
  each body, and the newest guide lacks many of an older body's items.
- **The wording most manuals use for a setting.** It needs a rule for a
  tie, and gives the list no single order.
- **A Unicode symbol for an icon in a name**, such as U+26A1 for the
  flash. Many fonts draw it as an emoji, and the maker does not write
  it either.
- **A word for an icon that a manual prints as a sign**, such as "then"
  for an arrow. No manual writes the word, and the sign is the maker's.
- **A word of raw-files' own for an icon the maker spells in several
  ways**, such as "light" for the power switch's backlight position.
  Nikon's menus call it LCD illumination and LCD backlight. The name
  would be raw-files', not the maker's.
- **The documentation's identifiers as a setting's name**, such as
  `FlickerReductionShooting`. They are another program's words, and a
  list of settings would show them as if they were Nikon's.

## What this decision does not cover

- How a lens's identifier is read, and when it passes its checks
  ([ADR025](adr025-enciphered-and-encrypted-blocks.md)), and the text to
  show for a lens
  ([ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
- Who built a body sold under another maker's name, such as
  Hasselblad's Lunar: a fact for full metadata, from the files.
- Names that differ by region for one Model text; a body that writes a
  different Model text in each region gets an entry for each text.
- The tables of measured values that
  [ADR017](adr017-per-body-tables-measured-by-the-project.md) decides.
- Which menu settings are read, and where the files check them
  ([ADR025](adr025-enciphered-and-encrypted-blocks.md)), and the list
  that holds them ([ADR011](adr011-metadata-from-standard-tags.md)).
- Which maker's reader opens a file, or reads a camera JPEG's
  MakerNote. The formats decide it by a looser test of the Make, one
  that starts with a maker's name in any case, so a file whose Make is
  `Nikon` is read as a Nikon file and has no maker here; such a text
  becomes a maker's only when a still camera writes it, under the rule
  above.

## Consequences

- The table grows one body at a time, each with a file and a maker's
  document; the notes are the audit trail, and a reader can open the
  document an entry cites. The table of lenses grows one lens at a time,
  each with a file, a statement and a maker's document.
- A lens's name may be another lens's that reports the same identifier,
  until a file and a statement show it. A caller reads `identifier()` to
  tell lenses apart by what the file records.
- A lens with no statement has no name, however common it is. Its text
  to show is then the recorded model, where its file records one, or a
  text built from its range.
- A body with no file among the samples, the fixtures and my own files
  has no name, however well known it is. The table gives it no sensor
  format or raw size either.
- Some names are not ASCII, such as Sony's α; a program that needs
  ASCII uses the recorded text.
- A menu setting that no manual of a body recording it names stays out
  of the list of settings, however many files record it.
- A maker that renames a body, or writes its name differently later,
  makes an entry out of date; the date each document was read shows
  when, and a correction changes the entry and its notes.
