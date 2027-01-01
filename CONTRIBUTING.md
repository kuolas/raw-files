# Contributing to raw-files

Thanks for your interest! raw-files is a camera RAW library written in pure
Rust. It is at a very early stage, so ideas, bug reports and sample files are
the help it needs most. Changes to the code and docs come from contributors;
see [Becoming a contributor](#becoming-a-contributor).

This page is the one place the project's rules live. How to run the tests
beyond the seven commands is in [docs/TESTING.md](docs/TESTING.md). If
something here is unclear, that is a bug in this page, and an issue about it
is a fine first contribution.

Everyone taking part is expected to follow the
[Code of Conduct](CODE_OF_CONDUCT.md).

## Getting started

You need:

- a stable Rust toolchain, **Rust 1.95 or later**, with the `rustfmt` and
  `clippy` components (`rustup component add rustfmt clippy`);
- `git`. The GitHub CLI (`gh`) is handy but optional.

Then:

```sh
git clone https://github.com/kuolas/raw-files.git
cd raw-files
cargo build
cargo test
```

To run a single test, or every test whose name contains a word:
`cargo test <name>`.

## Reporting bugs and requesting features

The tracker is [GitHub Issues](https://github.com/kuolas/raw-files/issues).
It is the project's one list of what is broken, deferred or wanted.

- **A bug** — use the *Bug report* form: what happened, how to reproduce it,
  and what you expected instead. Most bugs in a RAW library are about one
  camera's files. So name the camera model, and link a sample file if you
  can share one.
- **A feature** — use the *Feature request* form, and start from the problem
  rather than the solution. A request for a camera or format is input to the
  order in [docs/ROADMAP.md](docs/ROADMAP.md) rather than a place in a queue.
- **Anything else** (a docs fix, a question) — a blank issue is fine.

For anything bigger than a small fix, please open or find an issue
**before** you start. Then we can agree on the approach before you spend
time on it.

### Labels

The maintainer labels each new issue, so there is nothing for you to pick
when you open one. They sort the tracker by what an issue is, where it
belongs, what kind of work it needs and whether it can start. An issue
often has several labels.

What it is:

- `bug` — something doesn't work, or gives a wrong result. The *Bug report*
  form adds it.
- `enhancement` — a new feature or a change in behavior. The *Feature
  request* form adds it.
- `tracking` — a piece of work that takes several pull requests. The issue
  lists them, and each is ticked when it is merged.

Where it belongs, by the format or part of the library it touches:

- `nef` — Nikon NEF and NRW files.
- `arw` — Sony ARW files.
- `jpeg` — camera JPEG files and the JPEG container, with its Exif and MPF
  segments.
- `tiff` — the TIFF container the RAW formats are built on, and the
  TIFF pictures cameras write.
- `makernote` — the MakerNote blocks, where each camera maker records data
  of its own.
- `metadata` — capture data and camera settings, read through the
  `Metadata` API.
- `focus` — focus points, and the layouts of a camera's autofocus points.
- `preview` — the previews embedded in a file, and choosing among them.
- `ci` — the CI workflows, the git hooks and the scripts in `scripts/`.
- `docs` — documentation: `docs/`, the READMEs and the API docs.

What kind of work it is:

- `security` — hardening the readers against hostile files, or a
  vulnerability once it has been disclosed. Report a vulnerability
  privately first, as [Security issues](#security-issues) says.
- `performance` — speed, memory use or allocations.
- `testing` — tests, fixtures, sample files and fuzzing.
- `accessibility` — a barrier for people with disabilities, for example in
  the documentation.
- `camera-support` — a camera body or file variant the readers do not
  handle yet.

Whether it can start:

- `needs-samples` — waits on sample files or test shots from a camera. If
  you own that camera, this is where you can help most: the issue says
  which files or shots it needs.
- `needs-decision` — waits on a decision about how the library should
  behave. Comments on the issue help make it.
- `breaking-change` — changes the public API, so it waits for a release
  that breaks the API anyway.

After an issue is opened:

- `question` — work waits on more information, usually from whoever
  opened the issue. Despite its name, it does not mark an issue that asks
  a question.
- `help wanted` — the maintainer would welcome a contributor taking it on.
- `good first issue` — a small task that needs little knowledge of the
  code, a good first one for a new contributor.
- `duplicate` — another issue already covers it; it is closed with a link
  to that one.
- `invalid` — not a problem in raw-files; it is closed with the reason.
- `wontfix` — decided against; it is closed, and the issue says why.

## Security issues

Please **don't** report security problems in a public issue. See
[SECURITY.md](SECURITY.md) for how to report them privately.

## Becoming a contributor

Pull requests come from contributors. While the project is young, a pull
request from someone not yet a contributor is closed, however good the
change. It is closed with a link to this section. Sample files and test
shots are welcome from anyone, through an issue. The
[sample files page](docs/formats/sample-files.md) says how to propose a
sample file.

You become a contributor by taking part first:

1. **Start in [Discussions](https://github.com/kuolas/raw-files/discussions).**
   Say who you are and what brings you to the project.
2. **Use the library** on your own files, from your own cameras.
3. **Report what you find**: bug reports and feature requests that come from
   that use, through the issue forms.

A contributor also has a public GitHub profile with a visible record of
activity, such as projects, issues and reviews. It lets the maintainer see
how the contributor works.

After you have taken part this way for a while, the maintainer invites you to
work on an issue. Agree on the approach in that issue before you start.

## Making a change

Every change reaches `master` through a pull request — including the
maintainer's own. The flow:

1. **Fork** the repository (or, if you have write access, work in it
   directly) and create a branch from an up-to-date `master`:

   ```sh
   git fetch origin
   git switch -c wip/short-description origin/master
   ```

   Branch names follow GNOME's convention: `wip/short-description` or
   `wip/yournick/short-description`, lower-case, using digits and `. _ -`.
   The `wip/` prefix says the branch's history may still be rewritten — which
   it will be, when you rebase it. If you work from a fork, branch from
   `upstream/master` instead (`git remote add upstream
   https://github.com/kuolas/raw-files.git` once).

2. **Commit in small, atomic steps.** One logical change per commit, and
   **every commit must build and pass the tests on its own** — not just the
   last one. This is what keeps `git bisect` useful, and it is the one rule
   that cannot be fixed after the fact. A few habits that make it easy:

   - Keep refactoring and behavior changes in separate commits.
   - Put tests and docs in the same commit as the change that needs them.
   - Fix a mistake from an earlier commit with `git commit --fixup=<sha>`,
     rather than adding a "fix the previous commit" commit. Then fold the
     fixup commit into its target with
     `git rebase -i --autosquash origin/master`.

3. **Run the checks** (see [Code style and checks](#code-style-and-checks)).

4. **Rebase onto the latest `master`** — never merge `master` into your
   branch:

   ```sh
   git fetch origin
   git rebase origin/master
   git push --force-with-lease   # only your own branch, never master
   ```

5. **Open a pull request.** Describe what changed and why, and link the issue
   it answers. The template has a short checklist. Give the PR a title in the
   same shape as a commit subject (`nef: Read the preview from the SubIFDs`).

### Linear history: why rebase, not merge

`master` has a **linear history**: no merge commits and no squashing. Pull
requests are landed with GitHub's *Rebase and merge*, so every commit you
wrote becomes a commit on `master`. That is why each one has to build and pass
on its own, and why we ask you to rebase rather than merge. The payoff:

- a history that reads as a sequence of small, reviewable steps;
- reverts that touch exactly one idea;
- `git bisect` runs that stop on the commit that actually caused a
  problem.

One consequence worth knowing: GitHub's rebase-merge always writes new commits
with new hashes. When you refer to a commit, use its hash **on `master`**, not
the one from your branch.

### Landing a pull request (maintainers)

Before merging, with the branch rebased onto the current `origin/master`:

```sh
scripts/check-series.sh              # every commit builds and passes tests
gh pr merge --rebase --delete-branch
```

`scripts/check-series.sh` builds and tests each commit of the branch in a
throwaway worktree, so your checkout is untouched. It refuses a branch that is
not on top of the base or that contains a merge commit. `--quick` builds
without testing. It builds without the Cargo feature `jpeg-xs`, so for a series
that changes what the feature adds, run the tests with it on each commit too.
For a fork, pass the base explicitly:
`scripts/check-series.sh upstream/master`. If `master` moves before the merge,
rebase and run it again.

### Preparing a release (maintainers)

Before a release, go through four things.

1. **The Rust API Guidelines.** Go through their
   [checklist](https://rust-lang.github.io/api-guidelines/checklist.html)
   for every public item added since the last release:
   - the common traits;
   - a rustdoc example on each type;
   - an `# Errors` section on each fallible function;
   - the Cargo metadata.

   Where the project departs from a guideline on purpose, it says so
   where a reader would look. In the checklist's order:
   - a name keeps a one-letter word of the name it comes from, as
     `f_number`, `aps_c_capture_setting` and `tags::tiff::X_RESOLUTION`
     do, so that a reader who knows that name finds it (C-CASE);
   - `Xmp::in_namespace` and `Iim::datasets` return an `impl Iterator`,
     not a type named after the method. It adds no public type, and a
     named one can replace it later without breaking a caller
     (C-ITER-TY);
   - `LanguageAlternative::iter` returns a `LanguageAlternativeIter`, not
     an `Iter`. Every type is at the crate's root, where `Iter` would not
     say of what (C-ITER-TY);
   - some types lack a common trait (C-COMMON-TRAITS):
     - a record, such as `Metadata`, `Preview`, `FileBox` or `Flash`, has no
       `Display` and no `Ord`. The decision on the public API's shape says
       why (ADR009);
     - `DateTime`, `Rational`, `SignedRational`, `Rating`,
       `SubjectDistance`, `Latitude`, `Longitude`, `Altitude`,
       `Direction` and `Location` have no `Ord`. Their docs say what to
       sort by, or why nothing would do, and ADR009 says why;
     - an enum with a variant per maker, such as `PictureStyle`, has no
       `Display` and no `Ord`. Neither has one that holds a fraction,
       such as `PictureControlValue`. Their docs say why;
     - `Rating`, `SubjectDistance`, `Latitude`, `Longitude`, `Altitude`,
       `Direction`, `FirmwareVersion` and `LensIdentifier` have no
       `Display`, for want of one obvious text form, as their docs say;
     - a value with no empty state that means anything, such as `Size`,
       has no `Default`, as ADR009 says;
     - a record that may gain a value that cannot be copied, such as
       `Exposure`, is `Clone` and not `Copy`, as ADR009 says;
     - `Value` has no `Eq`, `Hash`, `PartialOrd` or `Display`, as ADR009
       says: it may hold a NaN, its types have no order between them, and
       `Value::display` gives its text;
     - `RawImage`, `Mosaic`, `BalancedMosaic`, `LinearRaw`, `Monochrome`,
       `YCbCr`, `Plane`, `Samples`, `BlackLevels` and `WhiteBalanceGains`
       have no `Eq` and no `Hash`: they hold floating-point numbers, or may,
       as their docs say. They have no `Display` and no `Ord` either:
       samples, levels and gains have neither one text form nor a rank;
     - `OpcodeParameters`, `GainMap`, `WarpRectilinear`,
       `WarpRectilinearCoefficients` and `FixVignetteRadial` have no `Eq` and
       no `Hash` for the same reason, as their docs say. An `Opcode`, which
       holds the bytes they are read from, has both;
     - `CfaPattern` and `BlackLevels` are `Clone` and not `Copy`: a larger
       tile may follow, as the decision on raw sensor data says (ADR026), and
       the levels hold lists;
     - `Error` has no `Clone` and no `PartialEq`, since the `io::Error` it
       may keep has neither, as its docs say;
     - a display adapter, `ValueDisplay`, `ExposureTimeDisplay` or
       `EvDisplay`, has only `Clone`, `Copy`, `Debug` and `Display`, as
       the standard library's `path::Display` has only `Debug` and
       `Display`. It is made to be printed, and a caller compares the
       value it was made from;
   - an enum whose variants hold records of raw-files' own, such as
     `PictureStyle` or `RawImage`, has a `From` for each record. A variant that
     holds a number, a text or a vector, such as those of `Samples` and
     `Value`, has none, since its name says what the value is.
     `OpcodeParameters` has none either: its records come only from
     `Opcode::parameters`, which gives the enum (C-CONV-TRAITS);
   - `Entries` has no `FromIterator` or `Extend`, and nor has `FileBox`, which
     holds the boxes inside it: an `Entry` and a `FileBox` come only from a
     file, as the crate docs say (C-COLLECT);
   - `Xmp`, `Iim` and `MenuSettings` have no `FromIterator` or `Extend`
     either: each is a record, built from `default()` with its `with_…`
     methods, as their docs say;
   - `OpcodeList` has neither, since it also says how many opcodes are
     missing, which an iterator does not. It has a `new()` beside its
     `default()`, since its opcodes are what it is made of (C-COLLECT,
     C-CTOR);
   - `LanguageAlternative` has neither: it is never empty, as its docs
     say, and an iterator may be;
   - there is no serde feature, because the crate has no dependencies,
     and the crate docs say so (C-SERDE);
   - a record that may be empty starts from `default()` and has no
     `new()`, except `Options` and `OpcodeList`, as
     [Code style and checks](#code-style-and-checks) says (C-CTOR);
   - `Options::from_bytes` and `Options::from_reader` take `&self`, though
     a `from_…` function is usually a constructor. The same section says
     why (C-CTOR);
   - a setter for a yes or a no takes a `bool`, as the standard library's
     `TcpStream::set_nodelay` does, since its name says what is on. The
     docs of `CameraSettings` give the rule (C-CUSTOM-TYPE);
   - a record that may be empty has no separate builder type: its `with_…`
     methods build it from `default()`, as ADR009 says (C-BUILDER);
   - `Size`, `Point`, `Rectangle`, `Rational`, `SignedRational`,
     `FirmwareVersion` and `IimKey` have public fields: each is a small
     fixed value, as ADR009 says (C-STRUCT-PRIVATE);
   - the license is the GPL-3.0-or-later, not a permissive one, as the
     [README](README.md#license) and the record on the license say
     (ADR002, C-PERMISSIVE).

   The items about macros, smart pointers and destructors have nothing to
   apply to yet.
2. **Statements that have gone out of date.** Search the pages for words
   and dates that tie a statement to a moment:

   ```sh
   git grep -n -i -E '\b(today|now|currently|at present|so far|yet|as of)\b|\bsince ([0-9]{1,2} [a-z]+ )?20[0-9]{2}' -- '*.md' ':!CHANGELOG.md'
   git grep -n -E '\b(January|February|March|April|May|June|July|August|September|October|November|December) 20[0-9]{2}\b|\b[0-9]{1,2} (January|February|March|April|May|June|July|August|September|October|November|December)\b' -- '*.md' ':!CHANGELOG.md'
   ```

   A hit that still holds stays, and so does a date that says when a
   file was read or a measurement made. Then read these pages against
   the code:
   - the crate docs' tables in `src/lib.rs`, the list of what raw-files
     reads, which the others follow;
   - the [README](README.md): what it does, its formats, and its claims
     on safety, dependencies and the Rust version;
   - the capabilities and the releases in [docs/ROADMAP.md](docs/ROADMAP.md);
   - the Status sections of the [NEF](docs/formats/nef/README.md#status),
     [ARW](docs/formats/arw/README.md#status),
     [JPEG](docs/formats/jpeg/README.md#status),
     [TIFF](docs/formats/tiff/README.md#status),
     [DNG](docs/formats/dng/README.md#status),
     [CR3](docs/formats/cr3/README.md#status) and
     [CR2](docs/formats/cr2/README.md#status) notes, which say what
     has been checked against sample files.
3. **The changelog.** Write the release's opening in
   [CHANGELOG.md](CHANGELOG.md), as the conventions under
   [Code style and checks](#code-style-and-checks) say. It says what the
   release changes and how many entries are marked `**Breaking:**`, and
   links to the API docs of that version.
4. **The checks on macOS.** CI has no macOS job. On a Mac, run the
   commands of [Code style and checks](#code-style-and-checks), those with the
   Cargo feature too, on the commit to be released, with the sample files
   ([The sample files](docs/TESTING.md#the-sample-files)).

## Writing

These rules hold for everything the project writes: the docs, the
comments, the CHANGELOG, commit messages, pull requests and issues.

- **One claim per sentence**, of about 25 words at most. An exception
  gets a sentence of its own.
- **A list or a table** where a sentence would count things off.
- **One home for each rule.** State it once, and link to it from the
  other places that need it. Three kinds of fact have a set home:
  - what a camera body or a file records: the format notes, in
    [docs/formats/](docs/formats/README.md);
  - the committed test files: [tests/fixtures/README.md](tests/fixtures/README.md);
  - the public types: the [API documentation](https://docs.rs/raw-files).
- **The API's own names.** Write `CameraFile::entries`, not "the view of
  every entry". A term of the project's own is defined where it is
  first used.
- **Full URLs in the README.** The crate's page on docs.rs shows the
  README but does not resolve a relative link. So the README links a
  page or file of the repository by its GitHub URL on `master`, such as
  `https://github.com/kuolas/raw-files/blob/master/docs/ROADMAP.md`. It
  shows a picture by its `raw.githubusercontent.com` URL, as
  [docs/images/README.md](docs/images/README.md) says.

**Spelling.** Everything is American, prose and every name in code
alike: color, center, meter, recognize. "License" is the noun and the
verb. The standard is written "Exif". A name keeps the
spelling its owner gives it, such as ExifTool's `EXIF` group or a term
a standard defines. A quoted text keeps its own.

## Commit messages

We follow the
[GNOME commit message guidelines](https://handbook.gnome.org/development/commit-messages.html):

```
nef: Find the full-size preview in the SubIFDs

IFD0 only holds a small thumbnail; the full-size JPEG preview sits in
a SubIFD. Walk the SubIFDs and return the largest JPEG, which is what
a viewer means by "the preview".

Closes: #12
```

- **Subject line:** `component: Summary`.
  - The component tag is optional and a single word naming the part of the
    project the commit touches (`tiff`, `nef`, `arw`, `docs`, `build`,
    `ci`).
  - The summary:
    - is in the imperative ("Add", not "Added");
    - **starts with a capital letter**, or with an identifier written as
      it appears in code (``tiff: `read_ifd()` rejects offsets past the
      end``);
    - has **no trailing period**;
    - stays within about **72 characters**.
- **A blank second line**, always.
- **Body:** plain prose wrapped at 75 columns, explaining *why* the change is
  needed — the diff already shows *how*. It is written as
  [Writing](#writing) says. If the commit fixes a bug an earlier commit
  introduced, name that commit in the body as `64aee44 ("tiff: Read IFDs
  lazily")`. Use its hash on `master`.
- **Issue references** go in the last paragraph, one per line:
  - `Closes: #12` or `Fixes: #12` closes the issue when the commit reaches
    `master` — put it on the commit that actually completes the work;
  - `Issue: #12` refers to an issue without closing it, as each commit of a
    series toward one issue does.

  The value is `#12`, `owner/repo#12` or a full URL.
- **Commits are authored by their human author.** Disclose significant AI help
  with an `Assisted-by:` trailer (see [AI-assisted contributions](#ai-assisted-contributions));
  don't name a tool in `Co-Authored-By:` or add a "Generated with …" footer.
  `Signed-off-by:` is not needed.

More examples:

```
arw: Reject a preview that runs past the end of the file
build: Pin the Rust toolchain for CI
Add a README
```

Git's own subjects are accepted as git writes them:

- `Revert "…"` and `Reapply "…"`;
- `fixup! …`, `squash! …` and `amend! …`;
- the merge subjects git and GitHub write, such as `Merge branch '…'`.

For a revert, add the reason to the body. Only a subject that starts
the way git writes it is exempt: `Revert stuff.` is checked like any
other subject. The rule on authorship holds for these subjects too.

## AI-assisted contributions

You may use AI tools. We follow the
[Fedora AI-Assisted Contributions Policy](https://docs.fedoraproject.org/en-US/council/policy/ai-contribution-policy/);
the full text as it applies here is in
[ADR006](docs/architecture-decisions/adr006-ai-assisted-contributions.md). In
short:

- **You are accountable.** You are always the author. You vouch for the
  quality, license compliance (GPL-3.0-or-later) and usefulness of
  everything you submit, however it was produced.
- **Disclose.** You must disclose AI use when a significant part of the
  contribution is taken from a tool without changes. You should disclose
  other uses where it might be useful. In commits, use an `Assisted-by:`
  trailer; in issues and comments, a short note:

  ```
  nef: Find the full-size preview in the SubIFDs

  …

  Assisted-by: Claude
  ```

  Help with grammar, spelling or clarity needs no disclosure.
- **A human decides.** AI may assist reviewers, but never as the sole or
  final judge of a contribution, nor to evaluate a person's standing in the
  community.
- **Large-scale initiatives** — bots or agents opening pull requests, mass
  changes — need an issue and the maintainers' agreement first.

Concerns about a possible violation go privately to the maintainer (address
in [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)), not to a public issue.

## Code style and checks

Before you open a pull request, run these seven commands — the ones CI's
build job runs on every platform, in the same order:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo build --workspace
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
RUSTDOCFLAGS="--cfg test -D warnings" cargo doc --workspace --no-deps --document-private-items
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items
```

The last two document the private items too:

- The sixth turns the test configuration on. It checks the doc comments
  and links of the modules compiled only for tests, which the normal doc
  build never sees.
- The seventh leaves it off. It fails on a link from the normal docs to
  an item that only the tests build, which the sixth resolves.

None of the seven compiles the decoder of High Efficiency raw data. It is behind
the Cargo feature `jpeg-xs`, which is off by default
([ADR029](docs/architecture-decisions/adr029-high-efficiency-by-our-own-decoder.md)).
So run five of them once more with the feature, as CI does on Linux:

```sh
cargo clippy --workspace --all-targets --features jpeg-xs -- -D warnings
cargo test --workspace --features jpeg-xs
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --features jpeg-xs
RUSTDOCFLAGS="--cfg test -D warnings" cargo doc --workspace --no-deps --document-private-items --features jpeg-xs
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items --features jpeg-xs
```

Some tests read real sample files, which are too large to commit. When
the files are absent, those tests print a note and pass, so the suite
runs offline. `scripts/fetch-samples.sh` downloads them.

Some tests are ignored by default. One runs the reader over a folder of
your own camera files. The others write the fuzz seeds again after a
fixture changes.

[docs/TESTING.md](docs/TESTING.md) lists the ignored tests and says how
to run them. It also says how to fetch the sample files, how to fuzz the
readers and what CI runs.

CI is the real gate: a pull request is merged only when all of its
checks pass.

A breaking change is allowed only once the version in `Cargo.toml`
permits it. Before 1.0, that is a raised minor number, as the
versioning promise in `CHANGELOG.md` says. So the pull request that
makes the first breaking change of a release raises the version, not
the commit that releases it. CI's
[check for breaking changes](docs/TESTING.md#the-check-for-breaking-changes)
catches many breaking changes, but not all. That a patch release adds
nothing to the API is for review to check.

The oldest supported Rust (`rust-version` in `Cargo.toml`) is a stable
release at least six months old. It is raised only when the code needs
something newer, in a minor release, with an entry in the changelog.
Raising it is not a breaking change.

A few conventions:

- **Bug fixes come with a regression test** — one you have seen fail without
  the fix and pass with it. For a file that failed to parse, the test feeds
  the parser the smallest input that shows the problem.
- **A user-visible change adds an entry to [CHANGELOG.md](CHANGELOG.md)**
  under `[Unreleased]`, in the same pull request. For a library,
  user-visible means anything a caller can see: the public API, its
  behavior, a newly supported camera, the minimum Rust version. Internal
  refactors and docs changes don't need one.
- **An entry opens with one sentence that says what changed**, of 25
  words at most, and names the item. The detail follows in short
  sentences or a list. A rule that the item's docs hold is left to
  them: a release's opening links to the API docs of that version.
- **An entry that can break a caller opens with `**Breaking:**`**, and
  comes first in its section. A change is breaking when a caller must
  change their code, or their limits, to keep the results the last
  release gave them. Those results are a file that opened and a
  preview or value that was read. So a lowered default of `Limits` is
  breaking. A raised one, which only a minor release makes, is not,
  though any file may then take more memory or time. The release's
  opening says how many entries are marked.
- **Comments describe the code as it is**, not its history ("added in v0.2"
  belongs in git). A comment marking a known shortcut cites its issue —
  `// See #123` — rather than a bare `TODO`.
- **An item only the tests use is marked `#[cfg(test)]`**, or
  `#[cfg(any(test, fuzzing))]` when the fuzz entry points call it too.
  The library's normal build then leaves it out, so any other caller
  fails that build until the mark is removed.
- **New source files start with the license header:**
  `// SPDX-License-Identifier: GPL-3.0-or-later`.
- **A module with child modules is a file named for it**, such as
  `src/formats.rs`, beside the folder of its children, `src/formats/`.
  No file of `src/` is named `mod.rs`, as the
  [Rust Reference](https://doc.rust-lang.org/reference/items/modules.html#module-source-filenames)
  encourages. Clippy's `mod_module_files` lint checks it.
  [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md#the-layers) says which
  folder a new file belongs in.
- **A file's unit tests are in a file of their own**, `tests.rs`, in the
  folder named for the file: those of `src/limits.rs` are in
  `src/limits/tests.rs`. The file ends with `#[cfg(test)]` and
  `mod tests;`. The Rust project's own repository
  [asks for this form](https://github.com/rust-lang/rust/blob/main/src/tools/tidy/src/unit_tests.rs),
  and its standard library follows it. The Rust Book's convention is a
  `tests` module in the code's own file. raw-files takes the first, so
  that a file shows its code alone. Builders that the tests of several
  files share are in a `testing.rs`. The tests of
  `tests/source_layout.rs` check the rule.
- **Decisions that would surprise someone reading only the code** get a short
  Architecture Decision Record in
  [docs/architecture-decisions/](docs/architecture-decisions/README.md).
- **The public API follows the
  [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/checklist.html)**,
  checked before each release as
  [Preparing a release](#preparing-a-release-maintainers) says.
- **Every setter is a `with_…` method**, but those of a decoded raw image.
  - A value a caller reads, such as `Metadata`, `Exposure` or `Lens`,
    starts from `default()`. Each of its values is set by a `with_…`
    method named after the getter that reads it back: `with_iso` sets
    what `iso()` returns.
  - A value that raw-files computes from others when it is read has no
    `with_…` method. Its docs name the method that sets the value it is
    read from
    ([ADR021](docs/architecture-decisions/adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
  - A value whose parts mean nothing alone has no `default()`.
    `FocusPoints` needs a frame and an origin, and `Flash` needs whether
    it fired. Such a value's constructor takes those parts, or one
    constructor names each state, as `Flash::fired()` and
    `Flash::not_fired()` do. Its `with_…` methods set the rest. Where a
    file may not record such a value, the getter that gives it returns
    an `Option`, as `Metadata::focus_points` and `CameraSettings::flash`
    do.
  - `Mosaic`, `LinearRaw`, `Monochrome` and `YCbCr` hold the samples of a
    whole image. Their setters are `set_…` methods that take `&mut self`, so that a refused value does not
    cost the samples
    ([ADR026](docs/architecture-decisions/adr026-raw-sensor-data-as-the-file-stores-it.md)).
  - `Options`, which opens files, starts from `new()`. Its setters
    follow the same rule: `with_limits` sets what `limits()` returns.
    The methods that read under those limits are named after the
    constructors they stand for: `Options::from_bytes` is
    `CameraFile::from_bytes`, and `Options::xmp_from_bytes` is
    `Xmp::from_bytes`. They take `&self`, as the standard library's
    `OpenOptions::open` does, so one `Options` opens many files.
- **A public function whose only effect is its result is
  `#[must_use]`**, as the standard library marks `Duration::as_secs`. A
  call that drops the result then gives a warning.
  - A function that returns a `Result` or an iterator needs no mark of its
    own, since `Result` and the iterators are marked. An iterator type of
    raw-files' own is marked too, as `LanguageAlternativeIter` is.
  - Clippy's `must_use_candidate` lint finds most of the others. It passes
    over some, such as the methods of `CameraFile` and a constructor that
    takes an `impl Into<String>`. Those are marked by hand.
  - A test of `tests/source_layout.rs` checks them all.
- **A method takes `self` or `&self` as the standard library's do.**
  - A method of a struct takes `&self`, even when the struct is `Copy`,
    as `Duration::as_secs` does. So does a method of an enum whose
    variants hold data, as `IpAddr::is_loopback` does.
  - A method of an enum with no data takes `self`, as `Ordering::is_eq`
    does.
  - A `to_…` conversion of a `Copy` value takes `self`, as
    `f64::to_degrees` does, and so does every `into_…` conversion. The
    guidelines' table of conversions says so (C-CONV).
  - A `with_…` method takes `self` and returns the value changed, so that
    calls chain. `Rational::reduced` and `SignedRational::reduced` take
    `self` too, as `i32::abs` does, and so do
    `Rational::display_exposure_time`, `Rational::display_ev` and
    `SignedRational::display_ev`: their adapter keeps a copy of the
    fraction, not a borrow.
  - A `scaled_to` method takes `&self`, as `str::to_uppercase` does. A
    caller scales the value as read once for each frame, so the method
    leaves it with the caller.
  - `Size::area` takes `self`, as a number's methods do: a `Size` is
    two numbers with public fields.
- **A function that can refuse its arguments returns
  `Result<_, ValueError>`**, and its `# Errors` section lists the
  variants in the order it checks them
  ([ADR009](docs/architecture-decisions/adr009-public-api-shape.md)).
- **A malformed file gets a result, never a panic**, and never
  unbounded memory
  ([ADR008](docs/architecture-decisions/adr008-lints-and-panics.md),
  [ADR009](docs/architecture-decisions/adr009-public-api-shape.md)).
  Fuzzing tests that, as [docs/TESTING.md](docs/TESTING.md#fuzzing)
  says.

## Local git hooks (optional)

The repository ships git hooks that catch the common mistakes before they
reach CI. They are optional — CI checks the same things — but they save a
round trip:

```sh
scripts/install-hooks.sh          # enable them for this checkout
scripts/install-hooks.sh --check  # report whether they are enabled
```

The script points `core.hooksPath` at [`.githooks/`](.githooks/) and sets
`pull.ff only`, so a `git pull` that would create a merge commit stops with an
error instead.

- `commit-msg` checks the commit message against the active grammar.
- `pre-merge-commit` and `pre-commit` refuse merge commits and squash merges
  on any branch — rebase instead.
- `pre-push` refuses a direct push to `master` or a push containing a merge
  commit. Then it runs `cargo fmt --check` and `cargo clippy` on each commit
  the push adds, as it was committed: a fix left uncommitted does not count.
  Clippy runs twice, without the Cargo feature `jpeg-xs` and with it.

To skip them once, set `SKIP_HOOKS=1` (for example `SKIP_HOOKS=1 git push`).

If you change `commit-msg` or `pre-push`, run `scripts/test-hooks.sh`; CI
runs it too. If you change a hook or a script, keep it executable in git:
`git update-index --chmod=+x <file>`. CI checks this. Run
`shellcheck scripts/*.sh .githooks/*` too: CI runs version 0.11.0 and
fails on any note it prints.

## Clean room and third-party code

raw-files is a clean-room implementation: it is written from what the
format notes in [docs/formats](docs/formats/) record, never from another
project's source code
([ADR013](docs/architecture-decisions/adr013-clean-room-and-third-party-code.md)).
In short:

- **Learn facts, write your own code.** A tag number, a field offset or a
  flag's meaning is a fact. Take it from published documentation, from a
  sample file, or from what another program reports about a file. Write
  it into the notes with its source, confirm it on a file where you can,
  and code from the notes.
- **Never copy or translate code, comments or tables from another
  project's source**, whatever its license (dcraw, LibRaw, rawspeed,
  rawler, ExifTool, exiv2 and the like). Reading their source to settle a
  fact is fine. What you learned goes through the notes and a sample file
  like any other fact. It is coded once a file confirms it. The fixed
  tables a decoder needs are decided one by one, as the symbol lists of
  NEF's compression are
  ([ADR027](docs/architecture-decisions/adr027-nef-huffman-lists-as-format-facts.md)).
  Where you
  can, let someone else write the code for a part whose source you have
  read.
- **Never take a program apart.** No firmware or software is disassembled or
  decompiled to learn a format. Do not use a fact that you know was first learned
  so, unless you measured it yourself.
- **Observing what a program does with an input is fine**, an input that you made
  included. Record in the notes what kind of program it is, what you did to its
  input and what you read of its output. Compare the finished code with another
  program too.
- **Permissively licensed code (MIT, BSD, Apache-2.0) enters only by a
  recorded decision.** Its license notice and author are kept in a
  notices file and in a comment at the code. Nothing is copied without
  attribution.
- **Run other programs only to measure or to compare.** ExifTool or exiv2 may be
  run on a file, or their published output read, to see what another reader found.
  Record it as a source, and confirm it on the file's bytes where you can.
  Nothing of theirs is a dependency, and neither the test suite nor CI
  runs them: the samples stay the evidence. The hash of a raw image's samples
  enters the tests once another program gives the same, or a script written apart
  from raw-files where no program does. The tests say which.
- **Say how you used a source.** In a commit, a pull request or a doc,
  name each of these that applies:
  - whether you read a project's documentation or its source;
  - which file confirmed the fact;
  - that you ran a program, to measure with or to compare with.

## Adding a camera's focus points

A DSLR shot through the viewfinder names its autofocus point by number.
Where that point lies on the picture is in no file: it takes a table of
the body's points. Such a table enters raw-files only when measured on
that body, by the project or by a contributor. It must be measured on
frames shot with the body and read in the maker's own software. None is
taken from another project on its license alone
([ADR017](docs/architecture-decisions/adr017-per-body-tables-measured-by-the-project.md)).
A body without a table gives no point for such a shot.

You need no code and no measuring to add a body you own. Shoot the
frames the NEF notes' procedure lists, RAW + JPEG
([autofocus-points.md](docs/formats/nef/autofocus-points.md#1-the-procedure)),
and open an issue naming the body. The maintainer will say where to
send them, measure them, write the record and the table, and credit
you in both. With your agreement, the frames are committed stripped of
their pixels and personal fields, under the repository's license.

A contributor ([Becoming a contributor](#becoming-a-contributor)) can
also measure a body themselves, by the whole procedure
([autofocus-points.md](docs/formats/nef/autofocus-points.md#1-the-procedure)).
It says how to shoot, read and measure the frames, and what the
record, the table and the fixtures hold. In the pull request, say
which software and version you ran, and that the frames are your own.
They are licensed as the repository's fixtures are
([tests/fixtures/README.md](tests/fixtures/README.md)). The maintainer
checks the table against your frames before it enters, so keep them,
and expect to be asked for them.

## License of contributions

raw-files is licensed under the [GNU General Public License](LICENSE),
version 3 or (at your option) any later version. Any contribution you
submit for inclusion in raw-files is licensed under the same terms,
without any additional terms or conditions; a contribution offered under
other terms cannot be accepted. There is no
contributor license agreement (CLA), and you keep the copyright to your work.
