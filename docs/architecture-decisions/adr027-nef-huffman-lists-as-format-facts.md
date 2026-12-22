# ADR027: The Huffman lists of NEF's compression as facts of the format

- Status: Accepted
- Builds on: [ADR013](adr013-clean-room-and-third-party-code.md), the
  clean room
- Date: 2026-12-22
- Revision: 2, 2026-12-22
- Issue: #364

This record states how the project reads the licenses it meets. It is
not legal advice.

## Context

Nikon's compressed raw data is a stream of Huffman codes. Each code
stands for a small number, its symbol, which says how the difference
from an earlier sample is stored. There are six tables: for 12 and 14
bits, each lossless, lossy, and lossy after a split row
([the NEF notes](../formats/nef/raw-data.md#the-huffman-scheme)).

No file stores the tables. Decoders carry them in their source. The
notes give how many codes each table has of each length. They do not
give the symbols, 86 codes in all, and no decoder works without them.

[ADR013](adr013-clean-room-and-third-party-code.md) copies no table
from another project, and leaves the fixed tables a decoder needs to a
decision of their own. For the ciphers' tables that decision was to
measure them ([ADR025](adr025-enciphered-and-encrypted-blocks.md)). A
Nikon file states its own key in the clear, so each file gives entries
of those tables, and nothing of another project's was needed. A
compressed file states no symbol. It holds only the bits.

We tried to find the symbols from the bits alone, on 2026-12-22. Three
public 12-bit lossless files of raw.pixls.us (4722, 4725 and 2794) gave
the same symbols for six of that table's thirteen codes. The other seven
stayed open: a wrong symbol leaves a wrong offset in the row, and the
stream itself does not show it.

The lists are published in the source code of programs that read NEF. We
read what these say of their lists on 2026-12-22, and compared them:

| Program | License | What it says of its lists | Against dcraw's |
|---|---|---|---|
| dcraw 9.28 | its own | nothing | |
| LibRaw 0.22.2 | LGPL-2.1 or CDDL-1.0 | it uses dcraw's code | the same |
| rawler, rawloader | LGPL-2.1 | extracted from dcraw | the same, stored in another form |
| nef-compactor | MIT | names rawspeed and rawloader | the same |
| Bio-Formats | BSD-2-Clause | adapted from jrawio | the same |
| rawspeed | LGPL-2.1 or later | nothing | the same |
| libopenraw | LGPL-3.0 or later | nothing | three of the six, one of them different |

dcraw gives one table a symbol fewer than it has codes. LibRaw, rawspeed
and Bio-Formats leave out the same one. So agreement among these programs
is no evidence that a list is right.

dcraw's header restricts its Foveon functions, and says that "All other
code remains free for all uses". The lists are outside those functions.
The notes read its terms for the whole file as unclear. This record takes
facts from it and no code, so it does not rest on those terms.

## Decision

We will treat **the six symbol lists as facts of the format**: what each
code of Nikon's compression means. We take them from one published
source, dcraw, and check them on files.

- **Transcribed into the notes, in the notes' own form.** The NEF notes
  give each code with its category and its shift. They name dcraw as
  the source, and say that its source code was read for these facts.
- **The code is written from the notes**, as ADR013 has it for every
  fact. No code or comment of dcraw's is copied or translated.
- **Files are the independent check.** Many bodies write both compressed
  and uncompressed files. Where two such files show one scene, the
  decoded samples of the first are compared with the plain samples of the
  second. A wrong symbol puts every sample after it in its row off. The
  notes name the files behind each table, and say how each was checked.
- **Only a code that a file confirms is coded**, as ADR013 has it for
  every fact learned from source code alone. The notes mark each code as
  confirmed or not. A code that no measured file uses waits, and so does
  the one dcraw gives no symbol.
- **An unconfirmed code ends the samples.** Nothing after it can be found,
  so the image reports that sample and the rest as missing, as it does
  where the data ends early
  ([ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)). Ten codes
  are unconfirmed. They stand for differences larger than any sound file
  measured holds, so bits that spell one are most likely damage.
- **A list that files contradict is corrected from the files.** The
  notes then say so.

This holds for these six lists. It is no rule for another table.

Rejected:

- **An error for a file that uses an unconfirmed code.** In the four
  lossy tables, damaged bits soon spell one. So most damaged files would
  lose the samples before the damage too.
- **The lists measured on files alone**, as the ciphers' tables were.
  The search in the bits settled six codes of one table. Working out the
  rest takes much longer than checking a list against the same files, and
  raw data of most Nikon bodies would wait for it.
- **A list coded whole once files confirm part of it.** A code no file
  uses would rest on dcraw's word alone, and a wrong one would give wrong
  samples with no sign of it.
- **The lists worked out from the samples another reader gives.** Those
  samples were decoded with the same lists, so this copies them the long
  way round, and checks nothing.
- **Two programs' source as two sources**, such as dcraw and rawspeed.
  Their lists are the same down to the missing symbol. A second copy
  guards against a slip in copying, and not against a mistake in the
  first.
- **libopenraw as the second source.** It has three of the six lists,
  and one of them differs from dcraw's. Files have to settle that
  difference in any case.
- **A clean room of two people**, one who reads the source and one who
  writes the code. The project is too small to keep the two apart.

## What this decision does not cover

- **Any other fixed table**, such as the curve of ARW 6.0. Each needs a
  decision of its own, as ADR013 says.
- **The curve and the first values of a compressed file.** The file
  stores both.
- **Whether dcraw's terms allow more than reading.** No code of dcraw's
  is taken, and ADR013 leaves that question open.
- **What a decoder does with damaged data**, which
  [ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md) decides.

## Consequences

- raw-files can decode Nikon's compressed raw data without another
  project's code in it.
- The lists rest on one published source, and every code in use on a file
  as well. A mistake in the source does not reach the decoder unseen.
- A sound file that uses an unconfirmed code is not read whole. Such a
  file is also what confirms the code.
- A reader of the notes sees which codes files confirm.
- The person or assistant who transcribes the lists has read dcraw's
  source, and writes the decoder from the notes like anyone else.
