# Patents

What raw-files knows of patents on the formats it decodes. **This is not legal
advice.** We are not lawyers.

## Does raw-files use patented methods?

We do not know. Nobody has checked its code against patents.

Of the data that raw-files decodes or will decode, one kind is known to raise the
question: Nikon's High Efficiency raw data. We read no patent to write the
decoder of it, and did not check whether one covers it.

The notes on Sony's files name two patents on Sony's lossy compression, both
listed as expired. The notes did not check a counterpart of one of them
([ARW notes](formats/arw/licenses-and-references.md#5-patents-and-encryption)).

## What is known of High Efficiency

raw-files decodes this data, with a decoder that [a build has to ask
for](#what-a-build-holds).

Nikon's High Efficiency and High Efficiency\* are a form of JPEG XS, the
standard ISO/IEC 21122-1
([how the files store it](formats/nef/high-efficiency.md)). Three things are on
record:

- **JPEG XS has a patent pool.** Fraunhofer IIS and intoPIX formed it, and Vectis
  runs it. It charges license fees. [1]
- **The standard says that patents are claimed.** Its introduction says so, and
  that ISO and IEC take no position on whether those claims are valid. [2]
- **intoPIX calls TicoRAW patented.** That is its codec for raw data, which was
  announced for the Nikon Z 9. [3]

We do not know whether any of those patents covers a decoder of these files, or
ours.

## What a build holds

**The decoder is left out unless a build asks for it.** The Cargo feature
`jpeg-xs` adds it, and is off by default. Without it, raw-files still opens these
files and reads their previews and metadata. It refuses their raw data with an
error that names the feature.

A dependency can ask for the feature too, and a build then has the decoder. So
look at the features of your build before you ship it. Why the feature is off is
in [the decision](architecture-decisions/adr029-high-efficiency-by-our-own-decoder.md).

## Does this concern you?

It depends on where you live, on how the courts there read the law, and on what
you do with the software. Patent law is not the same everywhere.

**A commercial product has more reason to ask** than a person who develops their
own pictures. One that turns the feature on may be asked for license fees. Ask a
lawyer before you ship it.

## What the license covers

raw-files is under the [GPL-3.0-or-later](../LICENSE). Each contributor licenses
their own patents with their contribution, as its section 11 says. It cannot
license patents that others hold.

## Sources

[1] intoPIX, Fraunhofer IIS and Vectis, JPEG XS patent pool —
    <https://www.intopix.com/blogs/post/intoPIX-and-Fraunhofer-IIS-team-with-Vectis-to-offer-JPEG-XS-patent-pool-license>
    and <https://jpegxspool.com/>, read in October 2026.

[2] ISO/IEC 21122-1:2022, "Information technology — JPEG XS low-latency
lightweight image coding system — Part 1: Core coding system", second edition,
March 2022, Introduction.

[3] intoPIX, TicoRAW in the Nikon Z 9, press release, 2021-12-07 —
    <https://www.intopix.com/blogs/post/TicoRAW-technology-added-with-High-Efficiency-RAW-recording-of-Nikon-Z-9-flagship-mirrorless-camera>,
    read in October 2026.

The shape of this page and a few short sentences follow
[FFmpeg's page on legal questions](https://www.ffmpeg.org/legal.html), read on
2026-12-31.
