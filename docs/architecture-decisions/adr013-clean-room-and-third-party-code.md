# ADR013: Clean-room implementation and third-party code

- Status: Accepted
- Builds on: [ADR002](adr002-license-mit-or-apache-2.md), the license;
  [ADR006](adr006-ai-assisted-contributions.md), who is accountable for
  a contribution; [ADR007](adr007-pure-rust-cross-platform.md), pure Rust
- Date: 2026-10-20
- Revision: 6, 2027-01-01
- Issue: the lists of NEF's compression #364; the published description of
  CR3, and the standard of its container #420; measuring with a program, and the
  expected samples of a raw image #461; what a script's agreement shows, and the
  published description of CR2 #472

This record states how the project reads the licenses it meets. It is not
legal advice.

## Context

Most camera RAW formats are not published by their makers. What is known of
them lives in two kinds of place: documentation written by people who
studied the files, such as ExifTool's tag tables, exiv2's MakerNote pages,
the community notes on NEF and Laurent Clévy's descriptions of CR2 and CR3; and the
source code of the programs that
read them, such as dcraw, LibRaw, rawspeed, rawler, ExifTool and exiv2.
Most of that source code is under a copyleft license, the GPL or the LGPL,
some under two licenses at the reader's choice, some under terms of its
own, and some under none. The format notes in [docs/formats](../formats/)
record what raw-files has learned from these sources, each fact with its
source and how well it is confirmed, and their license pages
([NEF](../formats/nef/licenses-and-references.md),
[ARW](../formats/arw/licenses-and-references.md)) set out how each source
may be used, with the caution that they are a project's reading of the
licenses, not legal advice.

raw-files is licensed GPL-3.0-or-later
([ADR002](adr002-license-mit-or-apache-2.md)). As the format notes read
the licenses, copying another project's code, and also translating it
into another language, makes a derivative work. A GPL-3.0 program may
take such a work from most of these projects, with their notices: GPL
code under "or later" terms, LGPL code by that license's conversion to
the GPL. Code under a permissive license can be taken too, with the
notice and attribution that most such licenses require. What the
license allows is not what raw-files takes: its code is its own,
written from facts, so that every offset in it traces to a record and a
file, and so that its license stays the project's to change, with no one
else's code inside.

As the notes also read it, copyright protects expression, not facts. The
number of a tag, the offset of a field, the meaning of a flag value and
the order of fields in a structure are facts about a format, which anyone
may state. Source code, its comments and structure, the prose of
documentation and the selection and arrangement of a large table are
expression. A project can therefore learn the facts of a format from any
source it is free to read and write its own code from them, as long as it
writes the code itself. A source that binds its reader, such as a maker's
SDK under a non-disclosure agreement, is not free to read for this
purpose, and the notes say so where they meet one.

A clean-room implementation is one built that way: from facts recorded in
the project's own words, by people who write the code from that record
rather than from another project's code.

Programs such as ExifTool and exiv2 can also be run on the same files to
show what they read, and sample archives publish such output for the
files they host. That output states, in the program's own words, what the
program found in a file. Running a program, or reading what it printed,
is not copying it. A program that decodes a format can show more when its input
is made for the purpose, such as a copy of a file with one bit changed. What
changes in its output tells of that bit. A camera's firmware and a
maker's own software hold the formats too, but only as compiled code, and some
makers' terms forbid taking them apart.

The data tables a decoder needs, such as the Huffman symbol lists of NEF's
compression and the substitution tables of its encrypted blocks, are
published only in those decoders' source and are neither plainly facts nor
plainly expression. The format notes call for a decision of their own
before any such table is committed. For the ciphers' tables,
[ADR025](adr025-enciphered-and-encrypted-blocks.md) is that decision:
raw-files measures its own. For the symbol lists of NEF's compression it
is [ADR027](adr027-nef-huffman-lists-as-format-facts.md): they are facts
of the format, taken from one published source and checked on files.

## Decision

We will build raw-files as a clean-room implementation.

- **Facts come from documentation, from sample files and from what other
  programs report, and are recorded before they are coded.** A fact about
  a format is learned from a published description, from reading files,
  from another program's output, or from reading another project's source
  code, and written into the format notes in our own words, with its
  source and a confidence tag. Where a fact can be checked on a sample
  file, it is, and the file is named. The code is written from the notes.
  A fact learned from documentation may be coded before a file confirms it,
  and the notes say so; a fact learned only from another project's source
  code is coded once a file confirms it.
- **A published description is documentation, whatever its license.** Clévy's
  description of CR3 is published under GPL-3.0, beside scripts that read the
  format. We read the description for its facts, and confirmed on files what the
  notes mark as measured. No text or table of it is copied. We read neither the
  scripts nor its sections on the compression
  ([CR3 notes](../formats/cr3/licenses-and-references.md#how-other-work-was-used)).
  His description of CR2 is published under CC BY-NC-SA 4.0. It was read for its
  facts too, its section on the raw data among them. It quotes source code of dcraw.
  That part is source code, and the rule for source code below holds for it
  ([CR2 notes](../formats/cr2/licenses-and-references.md#how-other-work-was-used)).
- **A standard is cited by the place in it**, a clause, a page or a table. The
  notes state its facts in our own words. No copy of a standard enters the
  repository, since most are under their publisher's copyright, as ISO/IEC
  14496-12 is.
- **No code, comment or table is copied or translated from another
  project's source code**, whatever its license: copyleft, dual, custom or
  none. Such source is read only to learn a fact or to settle a
  disagreement between sources, and the fact then goes through the notes
  and a sample file like any other. A decoder's fixed tables are decided
  apart ([ADR025](adr025-enciphered-and-encrypted-blocks.md),
  [ADR027](adr027-nef-huffman-lists-as-format-facts.md)). Where practical, the person who reads
  such source is not the person who writes the raw-files code for the same
  part; the project is small, so this separation is a practice, not a
  requirement. An assistant that has read such source in a session counts
  as a reader of it, and writes from the notes like anyone else. The
  contributor who submits the work is accountable for it, as
  [ADR006](adr006-ai-assisted-contributions.md) says.
- **No program is taken apart.** Camera firmware, a maker's software and
  any other program are never disassembled, decompiled or otherwise read
  as compiled code to learn a format. Nor do we use a fact that we know was first
  learned that way, whoever did it. We measure it ourselves, or go without.
- **A program may be observed from outside**, by giving it inputs and reading its
  outputs. The inputs may be ones we make: copies of a file with bytes changed,
  or data that we write. The notes say:
  - what kind of program it is;
  - what was done to its input;
  - what was read of its output;
  - which facts rest on such runs.

  A decoder written from those facts is also compared with another program, sample
  by sample.
- **Permissively licensed code enters only by a recorded decision, with
  attribution.** Code under the MIT, BSD, Apache-2.0 or a like license may
  be copied into the repository when a decision recorded in an ADR, or in
  an issue that the notices entry links, says so, with its license notice
  and author kept in a third-party notices file at the repository root
  and a comment at the code saying where it came from. Nothing is copied
  without that, however small. A Cargo dependency is not code copied in;
  it stays under its own license, and which licenses a dependency may
  have is [ADR002](adr002-license-mit-or-apache-2.md)'s decision.
- **Third-party programs are run, and their output read, only as a source**, to
  measure a format by or to compare with. ExifTool, exiv2 and like tools may be
  run on files, and their published output for a named file may be read, to see what
  another reader found in that file. What they report is a source like
  documentation, recorded under the notes' tags and confirmed on the
  file's bytes where the file is available; the words they print are not
  copied. Nothing of theirs ships with raw-files and nothing in the build,
  the tests or CI depends on them: the crate has no dependencies, and any
  it takes follow [ADR002](adr002-license-mit-or-apache-2.md) and
  [ADR007](adr007-pure-rust-cross-platform.md). A comparison is a step a
  person takes and records, not a check the suite runs.
- **The expected samples of a raw image rest on such a comparison.** The suite
  holds a hash of them for each file. We commit it once another program, run by
  hand, gives the same samples. Where no program gives them as stored, a script
  written apart from raw-files does. The tests name the program and its version,
  or the script, and the suite runs raw-files alone.
  - For a lossless file, the files are evidence too. An uncompressed shot of the
    same scene shows a wrong sample.
  - A script and the code are both written from the notes. So when the two agree,
    the code follows the notes, and the notes can still be wrong. The notes are
    therefore tested on the files first. Canon's small raws pass three checks, on all
    31 public files ([CR2 notes](../formats/cr2/raw-data.md#how-sure-this-is)). The
    stream ends where its samples do, every sample fits its bits, and the luma
    follows the JPEG picture. Whoever writes the code does not read the script.
  - For raw data stored with loss, the file shows much less. A small mistake in
    the arithmetic still gives a picture that looks right. So the comparison is
    what shows that every sample is.
- **Prose says how a source was used.** A commit message, a pull request,
  a doc page or a comment that names another project as a source says
  whether its documentation was read, its source code read to settle a
  fact, a file confirmed the fact, or a program was run, to measure with or to
  compare with.

Rejected:

- **Copying or translating GPL or LGPL code with its notices**, which
  GPL-3.0 would allow. The code would no longer be raw-files' own: a fact
  in it would rest on another project's code rather than on a file, and
  the license could not change again without that project's authors.
- **Copying another project's tables with their notices, while writing
  the code ourselves.** A table copied in is no more raw-files' own than
  code. The fixed tables a decoder needs are decided apart, as the next
  section says, and per-body tables are measured by the project
  ([ADR017](adr017-per-body-tables-measured-by-the-project.md)).
- **Copying permissive code into the repository without a record.** A
  reader could not tell our code from the author's, and the license's
  notice requirement would go unmet.
- **Running ExifTool or exiv2 in the test suite or CI as a cross-check.**
  Their licenses would allow it, but every contributor and every CI runner
  would need the tool installed, and the tables of expected values would
  rest on another program's output rather than on the files. The sample files
  are the evidence; a comparison with another reader is extra assurance,
  recorded where it was made. Decoded samples are the exception that the decision
  above states, since no byte of a file states them. Even there the suite runs
  no other program.
- **Silence about a program that we measured with.** The notes would seem to rest
  on the files alone, which is false.
- **A published fact that someone learned by taking a program apart**, used once
  a file confirms it. The file would show that it is right, and not where it came
  from.

## What this decision does not cover

Whether and how the fixed data tables a decoder needs may enter the crate,
where per-body tables such as autofocus-point layouts may come from, and
whether dcraw's own terms, which the notes read as freeing most of its
code, would allow more than reading, are decisions of their own. They
build on this one and do not change it.

## Consequences

- A fact takes longer to establish: a source, our own record of it, and a
  sample file where one exists. The format notes are the audit trail, and
  a reviewer can ask of any offset in the readers where it is recorded and
  which file confirmed it.
- raw-files may lag other readers on a body or a field for which no sample
  file is available, since a fact read in another project's source alone
  is not coded until a file confirms it.
- The repository holds no third-party code, so there is no notices file.
  The first permissively licensed code that enters creates it, together
  with a check that every such file has its entry, as the sample list has
  a test that keeps it and the tables in step.
- Running a third-party program against the samples, as was done when
  checking the focus points of the Nikon samples, stays a recorded step in
  a commit message or the notes; it adds assurance without adding a
  dependency.
- A fact that only such a run showed is ours to vouch for. The notes mark it, and
  a reader who doubts it has the files and other readers to go by.
- Every mention of another project as a source says how it was used, so
  that a reader of the public repository is not left to guess whether code
  was copied.
- The pull request template asks how any third-party source was used, so
  that the question is put to every contributor.
