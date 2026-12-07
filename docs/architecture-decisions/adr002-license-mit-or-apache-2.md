# ADR002: License: GPL-3.0-or-later

- Status: Accepted
- Date: 2026-10-10
- Revision: 2, 2026-12-07

This record states how the project reads the licenses it meets. It is not
legal advice.

## Context

raw-files is an open-source library. The license decides which programs can
use it, which dependencies it can take, and how contributions come in.

raw-files is written in a clean room
([ADR013](adr013-clean-room-and-third-party-code.md)): its code comes from
the format notes, never from another project's code. The facts in those
notes were learned in part from the documentation and the source code of
other readers, and most of those readers are under a copyleft license:

- ExifTool under GPL-1.0-or-later or the Artistic License, at the user's
  choice;
- exiv2 under GPL-2.0-or-later;
- LibRaw under LGPL-2.1 or CDDL-1.0, at the user's choice;
- rawspeed, rawler and rawloader under LGPL-2.1;
- libopenraw under LGPL-3.0-or-later;
- dcraw under terms of its own.

Copyright protects expression, not facts, and no code, comment or table of
theirs is in raw-files. Yet a library published under a permissive license
after its authors read copyleft source invites the charge of license
washing: handing out, under terms that do not protect it, what a copyleft
license protects. Each time the charge was made, it would have to be
answered fact by fact.

The license raw-files first took was MIT OR Apache-2.0, at the user's
option, the convention of Rust itself and of most crates. The options
weighed for the change were keeping it and recording sources more
strictly, the GPL-3.0-or-later, and a weaker copyleft license (the LGPL or
the MPL-2.0).

## Decision

We will license raw-files under the GNU General Public License, version 3
or (at the user's option) any later version (`GPL-3.0-or-later`).
Contributions come in under the same terms, with no CLA and no
`Signed-off-by:` requirement. Code published under the earlier license,
MIT OR Apache-2.0, keeps those terms: a license once granted cannot be
taken back.

- **The license of the projects studied:** GPL-3.0 is a license every
  project raw-files has studied can meet. ExifTool and exiv2 meet it by
  their "or later" clauses, the LGPL-2.1 readers by that license's
  section 3, LibRaw by its LGPL side, libopenraw by LGPL-3.0, dcraw by its
  own terms, and the permissive projects as they are. Whatever was learned
  from any of them, raw-files is under terms each would accept for its own
  code.
- **Over MIT OR Apache-2.0:** it lets any program use raw-files, closed
  ones included. But it is the license the charge of washing is made
  against, and recording sources more strictly would not change what is
  published under it.
- **Over the LGPL or the MPL-2.0:** each is weaker than the GPL that most
  of the studied projects use, so the charge would be answered only in
  part. With Rust's static linking, the LGPL also asks a closed-source
  program to ship its object files so that users can relink it, which
  binds such a program almost as much as the GPL, while looking looser.
- **"Or later":** a program under a later version of the GPL can use
  raw-files too.

GPL-3.0, like Apache-2.0, gives an explicit patent license from every
contributor. The price is reach: a program that uses raw-files and is
distributed must be distributed under GPL-3.0 terms, so a closed-source
program cannot use it, and neither can one under GPL-2.0-only.

Every dependency must still be under a permissive license: MIT, BSD,
Apache-2.0, Zlib and similar. A copyleft dependency (GPL, LGPL, MPL) is not
accepted, although GPL-3.0 could take one. With no one else's code inside,
a later change of license needs the agreement of raw-files' own
contributors alone; the first copyleft dependency would rule out any
license but the GPL.

Rejected:

- **Any dependency under a license GPL-3.0 can take**, copyleft included:
  the widest choice of crates, but the first copyleft one would fix
  raw-files' license.
- **Permissive dependencies and weak copyleft ones (LGPL, MPL-2.0):** with
  Rust's static linking, an LGPL dependency fixes the license almost as
  firmly as a GPL one.

## What this decision does not cover

Which sources may be read and how, what may enter the repository from
another project, and how a source is credited are
[ADR013](adr013-clean-room-and-third-party-code.md)'s decision, which this
license leaves unchanged.

## Consequences

The repository carries the GPL-3.0 text in `LICENSE`. Each source file
carries `// SPDX-License-Identifier: GPL-3.0-or-later`, and `Cargo.toml`
declares the same expression.

A program that needs raw-files under permissive terms can use only what
was published under MIT OR Apache-2.0, and nothing added since.
