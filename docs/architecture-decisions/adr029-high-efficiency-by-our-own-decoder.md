# ADR029: Nikon's High Efficiency raw data, by a decoder of our own

- Status: Accepted
- Builds on: [ADR009](adr009-public-api-shape.md), the shape of the public
  API; [ADR013](adr013-clean-room-and-third-party-code.md), the clean room;
  [ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md), raw sensor data
  as the file stores it; [ADR028](adr028-reading-a-published-format.md), how a
  published format is read
- Date: 2026-12-31
- Revision: 2, 2027-01-01
- Issue: #461

## Context

Nikon's newer bodies can store their raw data as High Efficiency or High
Efficiency\*. Both lose some detail to take less space. Of the 14,335 raw files
of my own Z 9 that I counted, 14,173 are High Efficiency\*. raw-files read the
previews and the metadata of such files, and refused their raw data.

The data is a form of JPEG XS, a published standard, ISO/IEC 21122-1. The files
leave that standard in the header, in the order of the data and in the last step
([the list](../formats/nef/high-efficiency.md#4-where-the-files-leave-the-standard)).
So a decoder of the standard cannot read them. Nikon publishes nothing about
where they differ.

Every file we read has one header. That holds for the 28 public files, of six
bodies, for two of a seventh, the ZR, and for the 14,173 of mine. Only the length
and the frame size change.

LibRaw has a decoder for these files since its 202611 snapshot. I ran its
development version on 2026-12-31, and it decoded all 28. A decoder is also proposed
to dnglab.

JPEG XS has a patent pool. [What is known of patents](../PATENTS.md) has a page
of its own.

## Decision

We will decode High Efficiency and High Efficiency\* with **a decoder of our
own, written from the format notes**. raw-files still depends on no other crate.

- **Each fact of the decoder has a source that the notes name**
  ([High Efficiency](../formats/nef/high-efficiency.md)):

  | Part | Where it comes from |
  |---|---|
  | The header's bytes, and the order of slices, precincts and packets | The files, and the standard where they follow it |
  | The entropy coding that the files use | The standard, and every packet checked on 27 public files |
  | The forms of it that no file uses | The standard. The measurements confirm two of them |
  | The step from an index to a coefficient | The standard, confirmed by measuring |
  | The gain and the priority of each band | The header, confirmed by the files and by measuring |
  | The wavelet, and the step from four components to a mosaic | The standard's arithmetic. Measuring showed which part of it the files use, and in what arrangement |
  | The last step, from a value to a sample of 14 bits | Measuring alone |

- **Measuring means a raw converter that decodes these files, run as a
  program.** We ran it on files, on copies whose data or header we had changed,
  and on streams we wrote. We read only its output. It was never taken apart
  ([ADR013](adr013-clean-room-and-third-party-code.md)).
- **Whoever writes the decoder reads no other one**, neither its source nor an
  account of it. No fact in it comes from one. Nor do we use a published fact that
  was first learned by taking a program apart.
- **No patent is read, and no check of patents is made first.** What is on record
  stands on [the page on patents](../PATENTS.md).
- **LibRaw is run to check the finished decoder.** Its decoder of these files is
  not read, and it had no part in the measuring. Ours is right when it gives every
  sample that LibRaw gives, with no tolerance.
- **The header is accepted as measured, and no other.** Its bytes have to be
  those of the files, but for the length and the size. Measuring showed what three
  numbers among Nikon's own bytes do. We do not know the meaning of most of the
  others, and no file has other values. So any other header is refused by name,
  with an error of kind `Unsupported`.
- **A size of a kind that no file shows is refused the same way.** That is a width
  or a height that is no multiple of 8, or a width under 40. The notes do not say
  how such a picture is stored.
- **Under that header, the standard's entropy coding is read whole.** That is
  its Annex C. A sound file may use a form of it that we have not seen, and would
  otherwise pass for a damaged one. Such a form is tested on streams built in the
  tests:
  - a packet whose bitplane counts are stored in raw mode;
  - a band that is not predicted from the line above;
  - a band without significance flags;
  - a quantization Q from 16 to 31;
  - filler bytes at the end of a packet's parts.

  The last three are read as the standard says, since the measurements do not show
  them. LibRaw, run to compare, reads them the same way, but refuses filler in every
  packet.
- **These values, which Annex C forbids, are damage:**
  - a Q over 31, or a refinement R over 24;
  - a bitplane count over 15;
  - a run of 32 bits in a code;
  - a precinct of 2^20 bytes or more;
  - two packets of one band in a precinct, of which one alone is in raw mode.

  Two rules are left out, because the files break them. The first line of a slice
  says that it is predicted from the line above, and is not. And every packet has
  the long form of its header, also where the standard asks for the short one.
- **A step that the header rules out is not written.** There are three: the
  standard's other quantizer, signs stored among the data, and the other meaning
  of a significance flag.
- **The decoder is behind a Cargo feature, `jpeg-xs`, which is off by default.**
  - It hides no public item, so the API and its documentation are the same in
    both builds ([ADR009](adr009-public-api-shape.md)).
  - Both builds tell these files, read their previews and metadata, and give
    `RawCompression::HighEfficiency`.
  - Without the feature, reading their raw data gives an error of kind
    `Unsupported`, whose text names the feature.
  - It is named for what the decoder needs. It is no decoder of JPEG XS at
    large.
- **Damage is reported as for any raw data**
  ([ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)):
  - a stream whose length or size is not what the file's directory says is
    `Malformed` and gives no image. So is one that ends inside its header, or is
    too short for any picture of its size;
  - after a fault inside a slice, the rest of that slice is not decoded. Most
    faults reach all of it, and we treat the others alike. The samples it reaches
    are zero and counted as missing;
  - the next slice is decoded where the lengths say that it starts. If its header
    is not there, the rest of the picture is missing;
  - each length is followed as long as it stays inside the strip, also one that is
    damage. The next slice's header, which has its number, shows whether that was
    right;
  - what follows the last precinct is not read, and is no damage. Every sample is
    there without it.
- **The decoder runs on one thread**, and works a slice at a time. The entropy
  coding of a slice needs no other slice. The steps after it need a few rows of
  the next one. So threads can be added without a new structure.

Rejected:

- **A crate that decodes JPEG XS, with Nikon's part written by us.** Such a
  decoder refuses these files, whose header is not the standard's. Most of the
  work would still be ours, through the inner parts of another crate.
- **A crate that decodes these files whole.** raw-files could not say where each
  fact in it comes from, as it can for everything else it reads.
- **The code of another reader**, copied or translated.
  [ADR013](adr013-clean-room-and-third-party-code.md) takes none.
- **Refusing these files for longer.** They are nearly every raw file I took with
  my Z 9. What is known of patents does not change by waiting, and each build
  chooses whether it has the decoder.
- **Only the forms that files show.** A later firmware's sound file could be
  reported as damaged.
- **The standard read whole, whatever the header.** It would be several times the
  code, checked almost only on streams we build. No camera file we know of needs
  it.
- **The values that the standard forbids, read as the converter reads some of
  them.** It takes an R over 24, for example. That is one program's habit, and no
  file has such a value.
- **An error when the end marker is missing.** Two bytes that no sample needs
  would cost the picture.
- **The last slice as missing in that case.** Every row of it was decoded with no
  fault.
- **Turning the feature on by default.** Every program would get the decoder
  without asking for it. Cargo joins the features that a build asks for, so one
  dependency that keeps the defaults would turn it on for all. A feature can
  join the defaults later without a break, and could not leave them so.
- **Another name for the feature, `nikon-high-efficiency` or `he`.** The first is
  long, and the second says little. Other crates name such a feature for the codec
  too.

## What this decision does not cover

- **Threads**: who starts them, and how a program limits them. That is one
  question for every decoder of raw-files (#416).
- **A body whose files we have not read.** A file of it with the measured header is
  read, and one with another is refused.
- **A white level for these files.** Where a file records none, one is given once
  it is measured, as [ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)
  has it.
- **A JPEG XS stream of any other origin.**
- **ARW 6.0 and CRX.** Each needs a decision of its own.

## Consequences

- A program that turns the feature on gets a `Mosaic` from a High Efficiency
  file, as from a lossless one.
- A program that does not turn it on gets `Unsupported` for the raw data of these
  files. The error names the feature to turn on.
- The checks run twice, with the feature and without it.
- The last step rests on measurements alone. Comparing the decoder's samples with
  LibRaw's is the check that anyone can repeat.
- A camera that writes another header is refused until its files are measured.
- Code is kept and tested for forms that no known file uses.
