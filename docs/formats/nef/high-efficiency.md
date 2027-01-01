# NEF: High Efficiency raw data

How a NEF stores its raw data as High Efficiency (HE) or High Efficiency\*
(HE\*). The page goes from the first byte of the strip to the 14-bit samples.
[raw-data.md](raw-data.md#he-and-he) says which bodies write it and how such
a file is told. Back to [the NEF overview](README.md).

raw-files decodes this data in a build with the Cargo feature `jpeg-xs`. Its
decoder is written from this page.

## Contents

1. [How to read this page](#1-how-to-read-this-page)
2. [From the stream to the samples](#2-from-the-stream-to-the-samples)
3. [The stream and its header](#3-the-stream-and-its-header)
4. [Where the files leave the standard](#4-where-the-files-leave-the-standard)
5. [Bands, precincts and slices](#5-bands-precincts-and-slices)
6. [Packets](#6-packets)
7. [The entropy coding](#7-the-entropy-coding)
8. [The quantization](#8-the-quantization)
9. [The wavelet](#9-the-wavelet)
10. [The components and the mosaic](#10-the-components-and-the-mosaic)
11. [The last step](#11-the-last-step)
12. [The rows a precinct reaches](#12-the-rows-a-precinct-reaches)
13. [The largest values](#13-the-largest-values)
14. [What a damaged stream can claim](#14-what-a-damaged-stream-can-claim)
15. [How it was measured](#15-how-it-was-measured)
16. [What is not known](#16-what-is-not-known)

## 1. How to read this page

The data is a form of JPEG XS, the standard ISO/IEC 21122-1. [1] Nikon
publishes nothing about how it uses it. So each fact has one of three sources,
and a tag says which:

- **[P]**: a clause of the standard says it, named as in "(C.6.2)". The
  standard is stated here in my own words, and with formulas of my own.
- **[F]**: the files show it by themselves. A script of mine read them by this
  page and counted where the reading fails.
- **[M]**: measured by running a program, a raw converter that decodes these
  files. I ran it on files, on copies whose raw data or header I had changed, and
  on streams I wrote. I read its output, and whether it refused the input.
  [Section 15](#15-how-it-was-measured) says how. This tag is this page's own:
  the other pages put a program's output under [S].

**[I]** marks what follows from the rest by arithmetic, as in the
[other pages](README.md#confidence-tags).

No fact on this page comes from another decoder's code or documentation. Each
comes from the standard, the files or the converter's output, as its tag says.
The converter was run as a program and never taken apart. LibRaw was run too, once
raw-files' decoder was written, and only to compare. What it gave is marked
**[S]** ([section 15](#the-check-against-libraw)).

**What was counted.** The [28 public files](test-data.md#25-the-high-efficiency-files)
of six bodies, half of them HE and half HE\*. The lengths and the headers are
from all 28. The values inside the packets were decoded on 27, all but file
6886.

**The ZR.** [Two files of it](test-data.md#two-files-of-the-zr), both HE\*, were
found once the decoder was written. Their headers were compared and their samples
decoded. They are not among the 28.

**My own files.** I read the headers of 14,173 HE\* files of my own Z 9 too. I
also decoded the packets of nine files of that body. Four of the nine have two
other sizes, and are not among the 14,173. Their header is the same.

**Notation.** `a >> n` divides by 2 to the power n and rounds down, also where
a is negative. ⌈a⌉ rounds up. Rows, columns and lines count from 0. Numbers of
several bytes are big-endian, whatever the byte order of the NEF, and bits are
read from the highest of each byte. **[P]** (A.1.2) **[F]**

## 2. From the stream to the samples

A stream holds four components, each half as wide and half as high as the raw
image. Decoding takes six steps:

1. Find the packets by the lengths the stream states
   ([sections 5](#5-bands-precincts-and-slices) and [6](#6-packets)).
2. Decode each packet to quantization indices
   ([section 7](#7-the-entropy-coding)).
3. Turn each index into a wavelet coefficient
   ([section 8](#8-the-quantization)).
4. Turn the coefficients of each component into a plane
   ([section 9](#9-the-wavelet)).
5. Turn the four planes into one mosaic of red, green, green and blue
   ([section 10](#10-the-components-and-the-mosaic)).
6. Turn each value of the mosaic into a sample of 14 bits
   ([section 11](#11-the-last-step)).

Steps 2 to 4 follow the standard. Step 5 is the standard's arithmetic on an
arrangement of the files' own. Step 6 is not in the standard.

Nothing outside the stream was seen to take part. I put one stream into the file
of another body, of the same size and mode. It gave the same samples. **[M]**

## 3. The stream and its header

- **One strip holds one stream.** Its first two bytes are the start marker,
  `FF 10`, and its last two the end marker, `FF 11`. **[F]**
- **The mode sets its length.** That is width × height × 5 bits for HE\*, or
  3 bits for HE, in bytes, rounded down to a multiple of 512. **[F]** So one
  size and mode always takes the same number of bytes.
- **Five segments come before the raw data**, in this order. **[F]**

| Byte | Segment | Marker | Length | Holds |
|---|---|---|---|---|
| 0 | Start of the stream | `FF 10` | none | |
| 2 | Capabilities | `FF 50` | 34 | the text `CONTACT_INTOPIX_`, `EF C0` and 14 zero bytes |
| 38 | Picture header | `FF 12` | 39 | the fields below |
| 79 | Component table | `FF 13` | 14 | three bytes for each component |
| 95 | Weights table | `FF 14` | 52 | a gain and a priority for each of 25 bands |
| 149 | The first slice header | `FF 20` | 4 | [section 5](#5-bands-precincts-and-slices) |

A segment's length counts itself and what follows it, and not the marker.
**[P]** (A.4) **[F]**

**The header is the same in every file** but for the length of the stream, the
width and the height. That holds for the 28 public files, of both modes, for the
two of the ZR, and for the 14,173 and the nine of my Z 9. **[F]** These are its 149
bytes, with
`LL` for the length, `WW` for the width and `HH` for the height:

```text
  0: ff 10 ff 50 00 22 43 4f 4e 54 41 43 54 5f 49 4e
 16: 54 4f 50 49 58 5f ef c0 00 00 00 00 00 00 00 00
 32: 00 00 00 00 00 00 ff 12 00 27 LL LL LL LL 00 00
 48: 00 00 WW WW HH HH 00 00 00 10 04 04 08 12 44 10
 64: 51 14 50 88 70 83 f0 15 23 d1 49 cd 3f 7f 07 ff
 80: 13 00 0e 0e 11 51 0e 11 51 0e 11 00 0e 11 51 ff
 96: 14 00 34 03 02 03 13 02 09 02 16 01 0a 01 15 02
112: 05 01 03 01 11 00 01 00 07 00 0d 00 0b 02 06 01
128: 04 01 10 00 00 00 08 00 0e 01 14 00 12 00 0f 00
144: 17 00 0c 00 18
```

- **The stated length is the strip's**, StripByteCounts. **[F]**
- **The stated size is the raw IFD's** width and height. **[F]**

### The picture header

Its first 24 bytes read as the standard has them: **[P]** (A.4.4) **[F]**

| Bytes | Value | Meaning |
|---|---|---|
| 42 to 45 | | Length of the whole stream |
| 46 to 49 | 0, 0 | Profile and level: none stated |
| 50 to 53 | | Width and height |
| 54, 55 | 0 | A precinct is as wide as the picture |
| 56, 57 | 16 | Precincts a slice |
| 58 | 4 | Components |
| 59 | 4 | Coefficients a code group |
| 60 | 8 | Code groups a significance group |
| 61 | 18 | Nominal bits of a coefficient |
| 62, high half | 4 | Fraction bits of a coefficient |
| 62, low half | 4 | Bits of a bitplane count in raw mode |
| 63, first bit | 0 | The wavelet runs across slices |
| 63, next three bits | 1 | Order of the bands. The standard defines 0 alone |
| 63, low half | 0 | No color transformation, by the standard's codes |
| 64 | 5, 1 | Levels of the wavelet across and down |
| 65, first bit | 0 | Long packet headers are not enforced |
| 65, second bit | 0 | All packets of a band in a precinct agree on [raw mode](#the-other-ways-of-coding) |
| 65, next two bits | 1 | The uniform quantizer |
| 65, next two bits | 1 | The signs are stored apart |
| 65, last two bits | 0 | A marked group has no change of its bitplane counts |

### The picture header's own bytes

The 13 bytes 66 to 78 are not the standard's. I changed each of their 104 bits
alone, and the converter answered as follows. **[M]** Bit 0 is the first bit
of byte 66.

| Bits | Value | Changed alone |
|---|---|---|
| 0 to 4 | 01010 | the same samples |
| 5 to 7 | 000 | refused |
| 8 | 1 | no curve: the [last step](#11-the-last-step) becomes a linear one |
| 9 to 11 | 000 | refused |
| 12 | 1 | the converter fails, or gives output that does not repeat |
| 13 to 15 | 000 | the same samples |
| 16, 17 | 01 | the curve with the offset 0, for bit 16, or 768, for bit 17 |
| 18 to 20 | 110 | the same samples |
| 21 to 23 | 000 | refused |
| 24 to 28 | 10000 | refused |
| 29 to 39 | 1008 | the curve with the changed offset |
| 40, 41 | 00 | the same samples |
| 42, 43 | 01 | another curve |
| 44 to 61 | 84212 | the same samples |
| 62 to 79 | 84429 | the curve with the changed scale |
| 80 to 95 | 16255 | the curve with the changed turning point |
| 96 | 0 | refused |
| 97 to 100 | 0000 | the same samples |
| 101 to 103 | 111 | refused |

So three fields are known: the offset, the scale and the turning point of the
last step. The files show nothing of a header with other values. So raw-files
accepts these bytes as they are and refuses a file that has others.

### The component table

Each component has a depth of 14 bits (`0E`) and no subsampling (`11`). **[P]**
(A.4.5) **[F]** The third byte is not the standard's. It is `51` for components
0, 1 and 3, and `00` for component 2. That fits the levels of the wavelet, 5
across and 1 down or none, which the files show. **[I]** I tried five other
values for each of the four, and the converter refused them all. **[M]**

### The weights table

It holds a gain and a priority for each band, a byte each. **[P]** (A.4.11)
**[F]**
[Section 5](#5-bands-precincts-and-slices) gives them. The priorities are the
numbers 0 to 24, each once. **[F]**

## 4. Where the files leave the standard

A decoder of the standard cannot read these files. They differ in the header:

| Part | The standard | The files |
|---|---|---|
| Capabilities (A.4.3) | An array of bits, as short as it can be | A text, two bytes and 14 zeros |
| Picture header (A.4.4) | 26 bytes long | 39 |
| Order of the bands (A.4.4) | Code 0 | Code 1 |
| Nominal and fraction bits (A.4.4) | 20 and 8, 18 and 6, or the depth and 0 | 18 and 4 |
| Component table (A.4.5) | Two bytes a component | Three |
| Width and height (B.1) | Those of a component without subsampling | Twice a component's |
| A component without a wavelet (A.4.7) | Stated by a segment of its own, and only for the last components | No such segment, and the third of four |

And in the raw data:

| Part | The standard | The files |
|---|---|---|
| Numbering of the bands (B.3) | The component changes fastest | [All bands of a line of one component, then the next](#the-25-bands) |
| Content of a packet (B.7) | By the wavelet's levels first | [One line of one component](#6-packets) |
| Packet header (C.3) | Short where width × components is under 32,752 | [Always long](#6-packets) |
| First line of a slice (C.2) | Never says that it is predicted from the line above | [Says so, and is not](#the-prediction) |
| Color transformation (A.4.4, A.4.8, A.4.9) | Code 3, with two segments that arrange it | [Code 0, no segment, and it is applied](#10-the-components-and-the-mosaic) |
| Last step (Annex G) | One of three functions | [Another](#11-the-last-step) |

## 5. Bands, precincts and slices

Let W and H be the raw image's width and height.

- **A component is W/2 by H/2.** Each has its own plane of values. **[F]**
- **Components 0, 1 and 3 are stored as eight bands**, the wavelet's parts.
  Component 2 is stored as its values, which counts as one band. **[F]**
- **A band's name** gives the part across, then the part down: L for low, H for
  high. Its number is the level across. **[P]** (B.2)

All measured sizes are multiples of 8 each way. The public files have eight:
8280 × 5520, 6064 × 4040, 6064 × 3416, 5600 × 3728, 5600 × 3144, 4048 × 4040,
4000 × 2672 and 3728 × 3728. The nine files of my Z 9 add 8280 × 4656,
5520 × 5520 and 5408 × 3608. **[F]**

### The widths of the bands

A band at level d has these widths, for a component of width w: **[P]** (B.2)
**[F]**

- a low one, ⌈w / 2^d⌉;
- a high one, ⌈w / 2^(d − 1)⌉ / 2, rounded down.

| W | w | LL5 | HL5 | HL4 | HL3 | HL2 | HL1, LH1 and HH1 |
|---|---|---|---|---|---|---|---|
| 8280 | 4140 | 130 | 129 | 259 | 517 | 1035 | 2070 |
| 6064 | 3032 | 95 | 95 | 189 | 379 | 758 | 1516 |
| 5600 | 2800 | 88 | 87 | 175 | 350 | 700 | 1400 |
| 5520 | 2760 | 87 | 86 | 172 | 345 | 690 | 1380 |
| 5408 | 2704 | 85 | 84 | 169 | 338 | 676 | 1352 |
| 4048 | 2024 | 64 | 63 | 126 | 253 | 506 | 1012 |
| 4000 | 2000 | 63 | 62 | 125 | 250 | 500 | 1000 |
| 3728 | 1864 | 59 | 58 | 116 | 233 | 466 | 932 |

### The 25 bands

The bands are numbered in the order the packets hold them. Band k has pair k of
the weights table. **[F]** **[M]**

| Band | Component | Line | Part | Gain | Priority |
|---|---|---|---|---|---|
| 0 | 0 | 0 | LL5 | 3 | 2 |
| 1 | 0 | 0 | HL5 | 3 | 19 |
| 2 | 0 | 0 | HL4 | 2 | 9 |
| 3 | 0 | 0 | HL3 | 2 | 22 |
| 4 | 0 | 0 | HL2 | 1 | 10 |
| 5 | 0 | 0 | HL1 | 1 | 21 |
| 6 | 1 | 0 | LL5 | 2 | 5 |
| 7 | 1 | 0 | HL5 | 1 | 3 |
| 8 | 1 | 0 | HL4 | 1 | 17 |
| 9 | 1 | 0 | HL3 | 0 | 1 |
| 10 | 1 | 0 | HL2 | 0 | 7 |
| 11 | 1 | 0 | HL1 | 0 | 13 |
| 12 | 2 | 0 and 1 | the whole line | 0 | 11 |
| 13 | 3 | 0 | LL5 | 2 | 6 |
| 14 | 3 | 0 | HL5 | 1 | 4 |
| 15 | 3 | 0 | HL4 | 1 | 16 |
| 16 | 3 | 0 | HL3 | 0 | 0 |
| 17 | 3 | 0 | HL2 | 0 | 8 |
| 18 | 3 | 0 | HL1 | 0 | 14 |
| 19 | 0 | 1 | LH1 | 1 | 20 |
| 20 | 0 | 1 | HH1 | 0 | 18 |
| 21 | 1 | 1 | LH1 | 0 | 15 |
| 22 | 1 | 1 | HH1 | 0 | 23 |
| 23 | 3 | 1 | LH1 | 0 | 12 |
| 24 | 3 | 1 | HH1 | 0 | 24 |

### Precincts and slices

- **A precinct is two lines of every component**, over the whole width. So it
  is four rows of the raw image, and a picture has H/4 precincts. **[F]**
- **A slice is 16 precincts**, 64 rows. The last one has what is left, which is
  fewer on every public file. **[F]**
- **A slice starts with six bytes**: `FF 20`, the length 4, and the slice's
  number in two bytes, counted from 0. **[P]** (A.4.12) **[F]**
- **The stream goes on** with that slice's precincts, one after another, then
  the next slice, and after the last one the end marker. **[F]**

A precinct starts with 12 bytes: **[P]** (C.2) **[F]**

| Bytes | Holds | In the files |
|---|---|---|
| 3 | Length of the precinct after these 12 bytes, filler included | Two values in a file, one more than the other |
| 1 | Q, its quantization | 0 to 7 |
| 1 | R, its refinement | 0 to 24 |
| 7 | The coding mode of each band, two bits a band in the order of the bands, then six bits of padding | Every mode is 3, and the padding is zero |

After its eight packets a precinct may have filler, which a decoder skips
unread. **[P]** (C.2) It is all zeros in the files. **[F]** The converter
gives the same samples with one of its bytes changed. **[M]**

## 6. Packets

A precinct has eight packets, each with one line of one component. The four
lines 0 come first, then the four lines 1. **[F]**

| Packet | Component | Line | Bands, in order |
|---|---|---|---|
| 0 | 0 | 0 | 0 to 5 |
| 1 | 1 | 0 | 6 to 11 |
| 2 | 2 | 0 | 12 |
| 3 | 3 | 0 | 13 to 18 |
| 4 | 0 | 1 | 19, 20 |
| 5 | 1 | 1 | 21, 22 |
| 6 | 2 | 1 | 12 |
| 7 | 3 | 1 | 23, 24 |

A packet starts with seven bytes: **[P]** (C.3) **[F]**

| Bits | Holds |
|---|---|
| 1 | Raw mode. It is 0 in every packet of the files |
| 20 | Bytes of the data |
| 20 | Bytes of the bitplane counts |
| 15 | Bytes of the signs |

Four parts follow, in another order than their lengths: **[P]** (C.4) **[F]**

1. the significance flags, whose length is not stated but worked out;
2. the bitplane counts;
3. the data;
4. the signs.

**The length of the flags** is one bit for each
[significance group](#7-the-entropy-coding) of the packet's bands, rounded up to
a whole byte. A band n coefficients wide has ⌈n / 32⌉ of them. **[P]** (B.9,
C.5.2) **[F]** A band in mode 0 or 1 adds none, and a packet in raw mode has no
flags at all. **[P]** (C.5.2)

Each part runs through the bands of the packet in their order, with nothing
between two bands. **[P]** (C.5) **[F]** Two things can follow in a part, and a
decoder passes over both: **[P]** (A.1.2, C.5)

- bits that fill the last byte. They are zero in the files. **[F]**
- whole filler bytes, in the last three parts. No file has one. **[F]** LibRaw
  passes over them where one packet of the picture has some. It refuses a stream
  with a filler byte in every packet. **[S]**

**The lengths prove this layout.** Followed from the first slice, they end at
the end marker on all 28 files, over 1,708 slices, 27,008 precincts and
216,064 packets. **[F]**

## 7. The entropy coding

Four coefficients of a band are one **code group**. Eight code groups are one
**significance group**. **[P]** (B.8, B.9) **[F]**

- Each band starts new groups. A band of n coefficients has ⌈n / 4⌉ code groups
  and ⌈n / 32⌉ significance groups. **[P]** (B.8, B.9) **[F]**
- So the last code group can have up to three coefficients past the band's end.
  They are coded like the others, signs included, and then dropped. **[P]**
  (B.8, C.5.5) They are zero in every file. **[F]**

A code group has a **bitplane count** M, which says how many bits its
magnitudes need. A band has a **truncation position** T in each precinct: the
bits under it were not stored. So M − T bits are stored of each magnitude.

### The truncation position

```text
T = Q − gain − r, held to 0 … 15
r = 1 where priority < R, else 0
```

**[P]** (C.6.2) **[F]** **[M]** Q and R are the precinct's, the gain and the
priority the band's.

### The prediction

Each bitplane count is stored as its difference from a prediction P.

```text
P = T                          on the first line of a band in a slice
P = max(M above, T above, T)   on every other line of it
```

- **M above** is the bitplane count of the same code group, in the line above of
  the same band. **T above** is that line's truncation position. **[P]**
  (C.6.3, C.6.5) **[F]**
- **The line above**, for a band with one line a precinct, is its line in the
  precinct above. For band 12 it is line 0 for line 1. For line 0 it is line 1
  of the precinct above. **[P]** (C.6.3) **[F]**
- **The first line of a band in a slice has no line above**, though its coding
  mode asks for one. **[F]** The standard forbids that request. (C.2) So a slice
  can be decoded without any other.

So P is T in packets 0 to 5 and 7 of a slice's first precinct. Packet 6 holds
the second line of band 12, which is predicted from packet 2.

### The flags and the codes

- **A significance flag of 1 marks a group whose eight differences are zero.**
  Its bitplane counts are their predictions, and it has no codes. **[P]**
  (C.6.5) **[F]** Its magnitudes are stored all the same, where M is over T.
- **Every other code group has one code**: a run of 1 bits, then one 0 bit.
  **[P]** (C.7.1) **[F]**

Let n be the number of 1 bits, and let t be P − T. The difference is: **[P]**
(C.7.1) **[F]**

```text
n − t          where n > 2t
n / 2          else, where n is even
−(n + 1) / 2   else
```

and M is P plus the difference. For small t:

| n | t = 0 | t = 1 | t = 2 | t = 3 |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 |
| 1 | 1 | −1 | −1 | −1 |
| 2 | 2 | 1 | 1 | 1 |
| 3 | 3 | 2 | −2 | −2 |
| 4 | 4 | 3 | 2 | 2 |
| 5 | 5 | 4 | 3 | −3 |
| 6 | 6 | 5 | 4 | 3 |
| 7 | 7 | 6 | 5 | 4 |

So M is never under T here. **[I]** The standard keeps M to 15 and calls a run
of 32 bits an error. **[P]** (C.6.5, C.7.1) The longest run of the files has
17. **[F]** The converter refuses a file with an M of 16. **[M]**

### The magnitudes and the signs

- **The data** holds, for each code group whose M is over T, M − T planes of
  four bits, the highest plane first. A plane has one bit for each of the four
  coefficients, in their order. **[P]** (C.5.4) **[F]** A code group whose M is
  not over T has no bits, and its four indices are zero.
- **The signs** hold one bit for each index that is not zero, in order: 1 for a
  negative one. **[P]** (C.5.5) **[F]** **[M]**

The result is a signed **quantization index** for each coefficient.

### A code group worked out

Let T be 2 and P be 3, so that t is 1. Let the indices be 1, 0, −3 and 2.

| Part | Bits | They say |
|---|---|---|
| Code | `110` | n is 2. It is not over 2t, and even, so the difference is 1 and M is 4 |
| Data | `0011`, then `1010` | M − T is 2 planes: the magnitudes are 1, 0, 3 and 2 |
| Signs | `010` | +1, −3, +2. The zero has no bit |

By [section 8](#8-the-quantization) the coefficients are 4, 0, −13 and 9. **[I]**

### The other ways of coding

The files code every band in one mode and no packet in raw mode. The standard
has other ways, and the header does not rule them out.

A band's coding mode has two bits. The first says that it has significance flags,
the second that it is predicted from the line above. **[P]** (C.2, C.6.5, C.6.6)

| Mode | Flags | P | Seen |
|---|---|---|---|
| 3 | yes | as above | in every file |
| 2 | yes | T on every line | in no file; the converter reads it so **[M]** |
| 1 | no | as above | in no file; the converter refuses it **[M]**, and LibRaw reads it so **[S]** |
| 0 | no | T on every line | in no file; the same |

In a band without flags, every code group has a code. **[P]** (C.6.5, C.6.6)

A packet whose first bit is 1 is in **raw mode**, whatever the modes of its
bands. It has no flags. Each bitplane count is stored as itself, in 4 bits. The
data and the signs are as in any packet. **[P]** (C.3, C.6.4) No file has such a
packet. The converter reads it so. **[M]**

- **A line after a raw packet** is predicted from that packet's bitplane counts
  as from any others. **[P]** (C.6.3) **[M]**
- **In raw mode M can be under T.** The code group then has no data. **[P]**
  (C.5.4)
- **The two packets of band 12** have to agree on raw mode, by the standard.
  (C.3) The converter does not ask for it. **[M]**

### What the files prove

The lengths check the reading of every packet three times. The codes, the
magnitudes and the signs each have to end in the last byte of their part. Only
zero bits may follow. All 207,984 packets of the 27 files pass, and so do the
84,432 of nine files of my own. **[F]** This is evidence of the reading, and no
rule for a decoder: filler bytes after a part are allowed. Each wrong reading
fails on the 27 files:

| Wrong reading | Packets that fail |
|---|---|
| The first line of a slice is predicted from the slice above | 204,404 |
| Line 0 of band 12 is predicted from line 0 of the precinct above | 50,352 |
| The bands of a packet are in the reverse order | 105,039 |

For each band I also tried the other 24 priorities, and each other gain from 0
to 3. Over the files together, every one breaks packets. **[F]** In a single
file many break none. The weakest case is a gain of 1 for band 24, which breaks
six packets in one file. The converter confirms each gain. **[M]**

The files also show how a stream was written. M is T plus the bits of the
largest magnitude in the code group. A significance group is marked wherever its
differences are all zero. Six files, written again from their indices by those
two rules, came out the same byte for byte. **[F]**

## 8. The quantization

The standard's uniform quantizer turns an index into a coefficient. **[P]**
(D.3) **[M]** An index of 0 gives 0. For any other, let q be the index without its
sign, and s be M − T + 1:

```text
c = a + (a >> s) + (a >> 2s) + (a >> 3s) + …   with a = q × 2^T
```

until a term is zero. The coefficient is c with the sign of the index.

| q | T | M | c |
|---|---|---|---|
| 1 | 0 | 1 | 1 |
| 1 | 3 | 4 | 10 |
| 1 | 3 | 6 | 8 |
| 5 | 3 | 6 | 42 |
| 7 | 3 | 6 | 59 |

- **Where T is 0, c is q.** **[I]**
- **M is the code group's**, not the bits of q. So one index can give two
  coefficients.
- **The standard's other quantizer does not fit**: put in place of this one, it
  changes 6,677,272 samples of a stream written to tell them apart. **[M]**

## 9. The wavelet

Each coefficient of all four components is first multiplied by 16, the four
fraction bits of the header. **[P]** (E.3) **[M]** Component 2 is then done:
its two lines a precinct are two rows of its plane.

One step of the 5-3 filter joins a low part and a high part into a line of
their lengths together. Even places come from the low part, odd places from the
high part: **[P]** (E.4 to E.7) **[M]**

```text
line[2i]     = low[i]  − ((high[i − 1] + high[i] + 2) >> 2)
line[2i + 1] = high[i] + ((line[2i] + line[2i + 2]) >> 1)
```

All even places are computed first. At an end, a place that is not there takes
the value on the other side: **[P]** (E.6) **[M]**

- `high[−1]` is `high[0]`;
- the `high[i]` after the last one is the last one, in a line of odd length;
- the `line[2i + 2]` after the last one is `line[2i]`, in a line of even length.

| Low | High | Line |
|---|---|---|
| 16, 32, 48 | 4, −8 | 14, 27, 33, 34, 52 |
| 16, 32 | 4, −8 | 14, 27, 33, 25 |

Components 0, 1 and 3 take the steps in this order: **[P]** (E.2) **[M]**

1. **Across, the low line.** Join LL5 with HL5, the result with HL4, then with
   HL3, HL2 and HL1. This gives a line of W/2 values.
2. **Across, the high line.** Join LH1 with HH1, once. This gives a line of W/2.
3. **Down.** In each column, the low lines of all precincts are the low part and
   the high lines the high part. Join them once. Precinct p gives rows 2p and
   2p + 1.

The step down runs across slices, over the whole height of the picture. **[M]**

## 10. The components and the mosaic

The four components are the standard's for a mosaic, in another order: **[M]**

| Component | It is | Place in each 2 × 2 cell |
|---|---|---|
| 0 | the average of two lumas | row 0, column 1 |
| 1 | the red difference | row 0, column 0 |
| 2 | the difference of the two lumas | row 1, column 0 |
| 3 | the blue difference | row 1, column 1 |

Put the value at column x and row y of each plane at its place in cell (x, y).
The result is a grid of W by H. Four steps on this grid follow, each over the
whole picture before the next: **[P]** (F.5.2 to F.5.5) **[M]**

| Step | Places in each cell | New value | Gives |
|---|---|---|---|
| 1 | row 0, column 1 | value − (diagonal sum >> 3) | the second luma |
| 2 | row 1, column 0 | value + (diagonal sum >> 2) | the first luma |
| 3 | the places of steps 1 and 2 | value − (cross sum >> 3) | the two greens |
| 4 | the other two | value + (cross sum >> 2) | red and blue |

The diagonal sum is that of the four neighbors at the corners. The cross sum is
that of the neighbors left, right, above and below.

At the picture's edge, a neighbor outside takes the value of the one on the
other side. Row −1 is row 1, and row H is row H − 2. The same holds for
columns. **[P]** (F.5.7) **[M]**

The grid is now a mosaic of red, green, green and blue, as CFAPattern says on
all 28 files. **[F]**

These flat fields check an implementation. Each has the value K in the lowest
band of one component, zero elsewhere, and T of 0. The table gives the value
before the last step, in units of 16 K, far from every edge: **[M]**

| Component | Red | Green, row 0 | Green, row 1 | Blue |
|---|---|---|---|---|
| 0 | 1 | 1 | 1 | 1 |
| 1 | 3/4 | −1/4 | −1/4 | −1/4 |
| 2 | 0 | −1/2 | 1/2 | 0 |
| 3 | −1/4 | −1/4 | −1/4 | 3/4 |

## 11. The last step

Each value x of the mosaic becomes one sample. **None of the standard's three
functions gives it** (Annex G). This one was measured: **[M]**

```text
v = x + 32768, held to 0 … 65535
d = v − 16255
w = −(d × d)      where d < 0
w = u × u         where d ≥ 0, with u = (d × 84429 + 32768) >> 16
sample = 1008 + ((w + 163840) >> 18), held to 0 … 16383
```

| x | Sample |
|---|---|
| −32768 and under | 0 |
| −20000 | 962 |
| −16513 | 1008 |
| 0 | 2734 |
| 10000 | 5458 |
| 32767 and over | 16383 |

- **It is a curve of two branches.** Both are squares of the distance to a
  turning point. The one above it is scaled by 84429 / 65536, about 1.288.
- **1008 is the black level** that the MakerNote of these bodies records.
  [raw-data.md](raw-data.md#black-level) **[F]**
- **The three numbers are in the header**, in the
  [picture header's own bytes](#the-picture-headers-own-bytes). With any of
  their 45 bits changed, the converter gives the same function with the changed
  number. **[M]**
- **It never falls, and it takes every value** from 0 to 16383. **[I]** The hold
  to 14 bits acts on one value of v alone, 65535.
- **Sound files go past both ends** of the 16 bits of v. The holds are part of
  the decoding, and no sign of damage. **[F]**

  | Files | Past the upper end | Past the lower end |
  |---|---|---|
  | The 28 public ones | 21 files, 1,097,174 samples | none |
  | 24 of my own Z 9 | 17 files, 1,341,645 samples | 4 files, 620 samples |

  Nearly all of the public ones are in two files of the Z 8, 6616 and 6618. The
  28 files have 625,602,304 samples together.

The measurement covers every value of x from −32768 to 32767, and values out to
−523,200 and 524,272. All 373,054 pairs of a value and a sample fit. **[M]**

## 12. The rows a precinct reaches

The entropy coding stays within a slice. The wavelet's step down and the four
steps of the mosaic do not. So precinct p, whose own rows are 4p to 4p + 3,
takes part in rows 4p − 4 to 4p + 9. **[I]** I checked it by the formulas of
this page, on coefficients drawn at random.

Turned around, the four rows of precinct p need the coefficients of precincts
p − 2 to p + 1. So the last precinct of a slice cannot be finished before the
first one of the next slice.

A slice of precincts a to b takes part in rows 4a − 4 to 4b + 9. So where one
breaks at its first precinct, 74 rows are lost and not 64: four above its own and
six below.

## 13. The largest values

These bounds hold for any stream whose T and M are 0 to 15, damaged or not.
**[I]** The last column is the largest that the 27 public files and nine of my
own reach. **[F]** Let B be 2^19, which is 524,288.

| Step | Bound | Reached |
|---|---|---|
| Index, without its sign | under 2^15 | 2,865 |
| Coefficient | under 2^15 | 3,499 |
| Coefficient times 16 | under B | 55,984 |
| One step of the filter, from a low part under L and a high part under B | L + 0.5 B at an even place, L + 1.5 B at an odd one | |
| The low line, and the high line | 8.5 B and 2.5 B | |
| A plane | 12.25 B | 45,293 |
| The second and the first luma | 12.75 B and 13.75 B | |
| The two greens | 18.875 B and 19.875 B | |
| Red and blue, the values before the last step | 31.625 B, about 16.6 million | −33,265 to 33,819 |
| A sum of four neighbors | 77.5 B, about 40.6 million | |
| d × 84429 | 4,160,661,120 | |
| u | 63,487 | |
| u × u + 163840 | 4,030,763,009 | |

The rounding of each step can add a few units to a bound given in B. So signed
32 bits hold every step up to the last one with much to spare. The products of
the last step need unsigned 32 bits or signed 64.

## 14. What a damaged stream can claim

Everything after the header comes from the file, and each field can hold more
than the files do:

| Field | Can say | In the files |
|---|---|---|
| Number of a slice | up to 65,535 | its place |
| Length of a precinct | up to 16,777,215 bytes | 5,579 to 20,688 |
| Q | up to 255; the standard stops at 31 (C.2) | 0 to 7 |
| R | up to 255; the standard stops at 24 (C.2) | 0 to 24 |
| Bytes of the data, and of the bitplane counts | up to 1,048,575 each | within the precinct |
| Bytes of the signs | up to 32,767 | within the precinct |
| A code | a run of 1 bits of any length | a run of 17 |

- **The number of precincts comes from the size**, never from the stream. A
  precinct has at least 68 bytes, its own header and those of its eight packets.
  A slice header has six more. **[I]** So a strip that is too short for its size shows it before any memory
  is taken.
- **A part can be too short** for its flags, codes, magnitudes or signs. Each
  read has to stop at the end of its part.
- **A code can take M over 15**, and a run can go on for 32 bits or more. The
  bounds of [section 13](#13-the-largest-values) hold only where such a code is
  refused.
- **A wrong bit in Q, R, the flags or the codes can reach the rest of its
  slice.** The bitplane counts of a line are predicted from the line above. So
  nothing after such a fault in that slice can be trusted. The next slice starts
  anew.
- **A wrong bit in the magnitudes or the signs stays in its packet**, and often
  breaks no length. In one test it changed 26 samples. Where it makes a magnitude
  zero, or not zero, every later sign of the packet moves. In another test that
  changed 18,982 samples. **[M]** The signs can then stop fitting their part.

The converter takes a Q of 15 and refuses 16, where the standard goes to 31. It
takes an R of 255, which refines every band, where the standard stops at 24.
**[M]** These are one program's limits in December 2026, not the format's. LibRaw
reads a Q from 16 to 31 as the standard has it. **[S]** What raw-files does with such values is the decision record's to say
([ADR029](../../architecture-decisions/adr029-high-efficiency-by-our-own-decoder.md)).

## 15. How it was measured

**The standard** was read for the entropy coding, and for what each later step
could be.

**The files** were read by scripts of my own, kept outside the repository. They
prove the header, the layout and the entropy coding with no program's help.

**The converter** was run in December 2026. It is a raw converter that decodes
these files. Its output holds the samples as decoded, over the whole frame,
before any development. I checked that on 11 lossless files of five bodies: its
samples are the ones raw-files decodes. It was given three kinds of input:

- files as they are;
- copies with a bit, a byte or a field of the raw data or the header changed;
- copies whose slices I had written from indices of my own choosing.

Only its output was read: the samples, the tags beside them, and whether it
refused a file. It was never taken apart, and nothing of the program itself was
read.

The written streams stand in copies of file 7737, from a Z5II. One of them was
also put into file 7810, and its indices were written into file 7742. Each
kept some step out of the way, so that one thing was measured at a time:

| Written stream | What it settled |
|---|---|
| Zero in every index after the first slice | A value of 0 gives 2734 in all four places |
| One flat value, in one component at a time | What the components are, and their places |
| Ramps over the whole range | The last step, as a table of every value |
| 312 coefficients, each alone in its precinct, in every band | The wavelet, the four steps of the mosaic and their edges |
| 175 precincts with Q from 1 to 11 and R from 0 to 25 | The quantizer, and the gain of each band |
| The same indices in the other modes, and in raw mode | [The other ways of coding](#the-other-ways-of-coding) |
| Q, R and M past their ranges | What the converter refuses, and what it takes |

This page's steps give every sample of the output for the zeros, the ramps, the
single coefficients and the streams with Q above 0. Wrong readings do not:

- a gain that is one off changes at least 2,483,246 samples, for each of the 38
  tried;
- on file 7737 as it is, one value before the last step has to give one sample.
  It does. With division that rounds toward zero, 5,300 values give more than
  one. With neighbors taken inside a cell's own two rows, 23,594 do.

### The check against LibRaw

LibRaw had no part in the measuring. On 1 January 2027, with raw-files' decoder
written from this page, I ran LibRaw as a program and compared the samples of the
two. It was the development version of 31 December 2026 (commit 237a617d). Its
source was not read. **[S]**

| Files | Result |
|---|---|
| The 28 public ones | every sample equal ([their hashes](test-data.md#25-the-high-efficiency-files)) |
| Two of the ZR | every sample equal ([their hashes](test-data.md#two-files-of-the-zr)) |
| 14,173 of my own Z 9, all HE\*: 13,797 of 8280 × 5520 and 376 of 5408 × 3608 | every sample equal |
| 24 of my own Z 9, of four sizes, read before those | every sample equal |
| 11 streams that I wrote | every sample equal |
| 12 more, with filler in one packet | every sample equal |
| 12 more, with filler in every packet | LibRaw refuses them |

The streams stand in copies of file 7737, and were written by the encoder of
raw-files' tests. They hold what no camera file does: the modes 0 to 2, raw mode, and a
Q over 7. The filler was 1, 2, 3 or 40 bytes, after the bitplane counts, the
data or the signs.

## 16. What is not known

- **What most of the header's own bytes mean**:
  - the picture header's, but for the last step's three numbers;
  - the third byte of each component;
  - the two bytes after the text of the capabilities. Read as the standard's
    bits, they would ask for its color transformation for a mosaic and its
    quadratic curve, among others. (A.4.3) **[I]**
- **What a file with another header holds.** I have seen none.
- **A size that is no multiple of 8** each way. No file has one. Under 40 columns
  a band would also be empty, and the filter has no rule for that. **[I]**
- **Whether a camera ever writes the forms that no file shows**: a Q over 7, a band
  in another mode than 3, a packet in raw mode, or filler after a part. The
  standard allows each. For each, another program reads it as the standard has it
  ([section 15](#the-check-against-libraw)), filler in every packet left out.

## Sources

[1] ISO/IEC 21122-1:2022, "Information technology — JPEG XS low-latency
lightweight image coding system — Part 1: Core coding system", second edition,
March 2022, read in December 2026.
