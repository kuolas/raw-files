# Nikon's two key tables, measured

Nikon encrypts three MakerNote records, ShotInfo, ColorBalance and
LensData, with a stream cipher whose key is two bytes
([makernote-and-metadata.md](makernote-and-metadata.md#5-the-decryption-algorithm)).
The first byte, a, comes from the serial number through a table of 256
entries. The second, x_0, comes from the shutter count through another.
No file carries either table. This page holds raw-files' own copy of
both. It gives the procedure that measures an entry, what it measured,
and every entry, each with its count of files. The tables in the code
are written from this page alone, in
[`src/formats/makernote/nikon/cipher.rs`](../../../src/formats/makernote/nikon/cipher.rs),
and a test checks them against it.

Every entry is measured on files, never transcribed from another
project's table. That is the decision of
[ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md),
built on the clean room of
[ADR013](../../architecture-decisions/adr013-clean-room-and-third-party-code.md)
and on [ADR017](../../architecture-decisions/adr017-per-body-tables-measured-by-the-project.md)'s
rule for tables. No reader's source was read for it, and no other
project's table was compared with it. Claims carry the confidence tags
of the NEF notes ([README.md](README.md#confidence-tags)).

## 1. The procedure

A file states its own key in the clear, twice over on most bodies:

1. **LensData against the plain range.** LensData holds the lens's
   shortest and longest focal length and their apertures, four bytes,
   which the plain tag 0x0084 repeats as four fractions. A focal length
   f is stored as 24 log2(f / 5) and an aperture A as 24 log2(A),
   rounded. A byte within one step of the plain value fits. On a Nikon 1
   body, LensData's lens model text against Exif's LensModel takes their
   place.
2. **ShotInfo against IFD0's Software.** From version 0210, ShotInfo
   holds the firmware's version from byte 4, as Software holds it after
   `Ver.`: `1.01` at bytes 4 to 7 for `Ver.1.01`, or `05.30` at bytes 4
   to 8 for a Z 9's `Ver.05.30`.

For each file:

1. Try all 65,536 pairs (a, x_0) against each way that applies, and
   keep the file when exactly one pair fits. Where both ways apply, the
   two pairs must be the same.
2. Take s, the serial number's low byte: the number modulo 256, for a
   serial number of digits only. Take k, the shutter count's four bytes
   XOR-ed together.
3. Entry s of the first table is a, and entry k of the second is x_0.

The procedure reads the MakerNote and IFD0 alone. A JPEG file keeps
both in its Exif segment, which lies before its frame header, near the
file's start. So the procedure runs on a JPEG file's first bytes, up to
the frame header, as on the whole file. On the repository's sample
JPEGs and on 235 Nikon JPEGs of mine, those bytes give the same key, s
and k as the whole file. **[F]**

An entry is accepted when every file that names it gives the same
value. The first table's index is a serial number's low byte. So an
entry seen only on files of mine stays off this page and out of the
code. My files are read by their own key instead. The second
table's index says nothing about a camera, so it is given whole
([ADR025](../../architecture-decisions/adr025-enciphered-and-encrypted-blocks.md)).

## 2. What was measured

Three sets of files were measured, each on its own. **[F]**

- **raw.pixls.us**, on 2026-11-29: the samples of
  [raw.pixls.us](https://raw.pixls.us/) and the repository's sample
  JPEGs.
- **Commons**, on 2026-12-08: the first bytes of Nikon JPEG files of
  [Wikimedia Commons](https://commons.wikimedia.org/), picked as
  [section 2.1](#21-the-commons-set) says. The repository's sample
  JPEGs that Commons holds count in raw.pixls.us alone.
- **Mine**: my own files.

raw.pixls.us and Commons are the public sets. An entry of the first
table comes from them alone.

What each set gave, a file's own key solved from its plain values:

| | raw.pixls.us | Commons | Mine, 2026-11-29 |
|---|---|---|---|
| Files with an encrypted record | 263 | 692 | 30,941 |
| Exactly one key fits | 259 | 686 | 30,939 |
| Both ways apply, and give the same key | 140 | 352 | 30,517 |
| Both ways apply, and give two keys | 0 | 1 | 0 |
| No key from the file itself | 4 | 5 | 2 |

Mine, on 2026-11-29, is the corpus subset, my Z 9 card folders and my
photo archive.

How each set is read with the tables of section 4, of the files with
an encrypted record:

| | raw.pixls.us | Commons |
|---|---|---|
| Read by the tables, the file's own key agreeing | 256 | 656 |
| Read by the tables alone | 4 | 5 |
| Read by its own key alone: a serial number not all digits, or an empty entry | 3 | 30 |
| Not read | 0 | 1 |

I read my photo archive and my Z 9 card folders again on 2026-12-08,
44,285 files with an encrypted record. No file of mine gives a key that
disagrees with the tables. How many the tables read is not given: it
would tell which of my cameras' serial numbers name an empty entry.

- **No entry holds two values**, over every file read.
- **The first table**: 234 entries seen on public files, of 256.
  - 67 were seen on raw.pixls.us. Commons shows 62 of them, each with
    the same value, and contradicts none.
  - 167 are seen on Commons alone: 119 on files of two cameras or
    more, 48 on files of one camera. 43 of the 48 rest on one file. A
    camera's other files came from a second uploader, or from the
    category of a body and a lens beside the body's own.
  - Every value is odd.
- **The second table**: all 256 entries. 161 are seen on raw.pixls.us
  and 240 on Commons. Every Commons file agrees with it, and every
  entry is seen on 108 to 131 of my files.
- **The file with two keys** is a D850's. Its ShotInfo gives the
  tables' key, and its LensData a key whose x_0 is one more. It enters
  neither table, and raw-files reads none of its encrypted values.
- **The files with no key of their own.** raw.pixls.us, four files:
  - the COOLPIX A, with no LensData and a plain ShotInfo;
  - two Nikon 1 J5 files whose LensModel is too short to solve a key;
  - a Nikon 1 V1 file behind the FT1 adapter.

  The tables read all four. The COOLPIX A's own file gives no entry.
  Its entry, 61, comes from three Commons files of other bodies. It is
  the value its ColorBalance gives
  ([makernote-and-metadata.md §4](makernote-and-metadata.md#4-encrypted-blocks)).
  Commons, five files: three Nikon 1 files, a D300's and a D90's. The
  tables read all five.
- **Serial numbers that are not all digits.** Two raw.pixls.us D200
  files record an empty serial number, and one D50 file a letter and
  digits. Their own key's a equals the first table's entry 142 on the
  D200 and entry 34 on the D50
  ([makernote-and-metadata.md §5.1](makernote-and-metadata.md#51-non-numeric-serial-numbers)).
  On Commons, 3 files record an empty serial number and 27 a letter and
  digits. Each is read by its own key.

### 2.1 The Commons set

Commons sorts pictures by the camera Exif names, in categories such as
"Taken with Nikon D90". The set was picked from them on 2026-12-08,
through the MediaWiki API, by these rules:

1. The categories whose names start "Taken with Nikon D", "Taken with
   Nikon Z" or "Taken with Nikon 1 ", a body's or a body's and a
   lens's.
2. Not the bodies whose raw.pixls.us files give no key: the D1, D1H,
   D1X, D100, D2H, D70, D70s and Nikon 1 J5. The COOLPIX A's category
   was left out for the same reason.
3. The first 2,000 files of each category, in the API's order, and of
   them the JPEG files.
4. At most one file for each pair of uploader and body, so that most
   files come from different cameras, and at most 60 for each body.
5. For each file, its first 70,000 bytes, by a range request. Where the
   frame header lies further on, the bytes up to it, to 256 KiB.

| Commons files | Count |
|---|---|
| Asked for | 3,674 |
| Not read: no Exif segment before the frame header, or none within 256 KiB | 39 |
| Not read: not a Nikon file | 77 |
| Not read: a Nikon file with no MakerNote record | 2,433 |
| Left out: IFD0's Software names a program, not the camera's firmware | 425 |
| Left out: no Software | 7 |
| Kept | 693 |
| Kept, with an encrypted record | 692 |
| Kept, and exactly one key fits | 686, from 551 cameras |

A file is kept when its Software is the camera's own text: `Ver.`, then
the firmware's version, such as `Ver.1.02` or `Ver.01.00`. A program
may have written its MakerNote again. The rule is a guard, not a proof:
the D850 file of two keys passes it. Of the files it left out, 357 give
a key of their own. Every one agrees with the second table, and 310
name a filled entry of the first and agree with it.

The list of files is kept outside the repository. The rules and the
date let the measurement be made again. A second run will not find the
same files: a category's order moves as files are added, and a later
upload can replace the file behind a name.

## 3. Adding an entry

A file of a body not yet measured can fill an entry of the first table.
Run the procedure of section 1 on a public file: the key it gives fills
entry s. If that entry already holds a value, the two must be equal. A
different value is a fault in the procedure or in the file, and enters
nothing. Until an entry is filled, raw-files reads such a file by its
own key.

A JPEG file of Commons serves as a raw file does, if its Software is
the camera's own text. Its first bytes, up to the frame header, hold
everything the procedure reads.

## 4. The tables

### 4.1 The first table: a, by s

234 entries, each seen on public files, with its count of files of
each public set. The 22 indexes the table does not list are empty.

| Index | Value | raw.pixls.us files | Commons files |
|---|---|---|---|
| 0 | 193 | 0 | 4 |
| 1 | 191 | 0 | 2 |
| 2 | 109 | 4 | 0 |
| 3 | 13 | 2 | 2 |
| 4 | 89 | 2 | 5 |
| 5 | 197 | 1 | 3 |
| 8 | 131 | 0 | 2 |
| 9 | 97 | 0 | 7 |
| 10 | 107 | 1 | 1 |
| 11 | 79 | 0 | 5 |
| 12 | 199 | 0 | 4 |
| 13 | 127 | 0 | 2 |
| 14 | 61 | 0 | 4 |
| 15 | 61 | 0 | 3 |
| 16 | 83 | 3 | 3 |
| 17 | 89 | 0 | 4 |
| 18 | 227 | 0 | 4 |
| 19 | 199 | 0 | 5 |
| 20 | 233 | 0 | 3 |
| 21 | 47 | 0 | 4 |
| 22 | 149 | 8 | 1 |
| 23 | 167 | 0 | 3 |
| 24 | 149 | 0 | 2 |
| 25 | 31 | 0 | 1 |
| 26 | 223 | 0 | 3 |
| 27 | 127 | 0 | 5 |
| 28 | 43 | 0 | 2 |
| 29 | 41 | 0 | 1 |
| 30 | 199 | 0 | 1 |
| 31 | 13 | 0 | 5 |
| 32 | 223 | 0 | 1 |
| 33 | 7 | 0 | 1 |
| 34 | 239 | 1 | 1 |
| 35 | 113 | 12 | 4 |
| 36 | 137 | 0 | 1 |
| 37 | 61 | 0 | 3 |
| 38 | 19 | 0 | 2 |
| 39 | 61 | 2 | 3 |
| 40 | 59 | 0 | 1 |
| 41 | 19 | 0 | 2 |
| 42 | 251 | 0 | 1 |
| 44 | 137 | 0 | 1 |
| 46 | 101 | 1 | 1 |
| 47 | 31 | 0 | 1 |
| 48 | 179 | 0 | 2 |
| 49 | 13 | 0 | 4 |
| 50 | 107 | 6 | 1 |
| 51 | 41 | 1 | 1 |
| 52 | 227 | 4 | 5 |
| 53 | 251 | 4 | 2 |
| 54 | 239 | 0 | 6 |
| 55 | 163 | 0 | 1 |
| 58 | 127 | 0 | 2 |
| 59 | 149 | 0 | 8 |
| 60 | 53 | 6 | 3 |
| 61 | 167 | 2 | 2 |
| 63 | 79 | 0 | 1 |
| 64 | 199 | 0 | 1 |
| 65 | 241 | 4 | 1 |
| 66 | 89 | 2 | 3 |
| 67 | 149 | 5 | 6 |
| 68 | 53 | 7 | 0 |
| 69 | 17 | 0 | 4 |
| 70 | 41 | 0 | 3 |
| 71 | 97 | 0 | 1 |
| 72 | 241 | 0 | 1 |
| 73 | 61 | 0 | 3 |
| 74 | 179 | 0 | 1 |
| 76 | 13 | 0 | 1 |
| 77 | 67 | 0 | 4 |
| 78 | 137 | 3 | 4 |
| 79 | 193 | 2 | 4 |
| 80 | 157 | 0 | 6 |
| 81 | 157 | 0 | 3 |
| 82 | 137 | 2 | 3 |
| 83 | 101 | 1 | 0 |
| 85 | 233 | 8 | 4 |
| 86 | 223 | 0 | 3 |
| 87 | 191 | 0 | 5 |
| 88 | 61 | 6 | 1 |
| 89 | 127 | 0 | 12 |
| 90 | 83 | 0 | 2 |
| 91 | 151 | 1 | 4 |
| 92 | 229 | 3 | 3 |
| 93 | 233 | 0 | 6 |
| 94 | 149 | 0 | 3 |
| 95 | 23 | 1 | 1 |
| 96 | 29 | 0 | 3 |
| 97 | 61 | 0 | 3 |
| 98 | 139 | 0 | 2 |
| 99 | 251 | 0 | 2 |
| 100 | 199 | 0 | 3 |
| 101 | 227 | 0 | 14 |
| 102 | 103 | 0 | 1 |
| 103 | 167 | 0 | 11 |
| 104 | 7 | 0 | 1 |
| 105 | 241 | 6 | 6 |
| 107 | 167 | 0 | 3 |
| 109 | 181 | 0 | 3 |
| 110 | 41 | 3 | 2 |
| 111 | 137 | 9 | 3 |
| 112 | 229 | 0 | 1 |
| 113 | 43 | 1 | 1 |
| 114 | 167 | 0 | 6 |
| 115 | 23 | 1 | 4 |
| 116 | 41 | 0 | 2 |
| 117 | 233 | 0 | 2 |
| 118 | 79 | 0 | 3 |
| 119 | 197 | 0 | 3 |
| 120 | 101 | 0 | 3 |
| 121 | 109 | 7 | 2 |
| 122 | 107 | 0 | 1 |
| 123 | 239 | 0 | 1 |
| 124 | 13 | 0 | 7 |
| 125 | 137 | 0 | 4 |
| 126 | 73 | 0 | 3 |
| 127 | 47 | 0 | 1 |
| 128 | 179 | 2 | 1 |
| 129 | 67 | 11 | 2 |
| 130 | 83 | 7 | 3 |
| 131 | 101 | 1 | 2 |
| 132 | 29 | 0 | 1 |
| 134 | 163 | 0 | 4 |
| 135 | 19 | 0 | 3 |
| 136 | 137 | 0 | 3 |
| 137 | 89 | 0 | 3 |
| 138 | 239 | 0 | 1 |
| 139 | 107 | 0 | 2 |
| 141 | 101 | 0 | 3 |
| 142 | 29 | 3 | 2 |
| 143 | 11 | 0 | 2 |
| 145 | 19 | 0 | 4 |
| 146 | 227 | 8 | 2 |
| 147 | 79 | 1 | 0 |
| 148 | 157 | 0 | 3 |
| 149 | 179 | 0 | 3 |
| 150 | 41 | 1 | 1 |
| 151 | 67 | 0 | 2 |
| 152 | 43 | 0 | 2 |
| 153 | 7 | 0 | 2 |
| 154 | 29 | 0 | 3 |
| 155 | 149 | 1 | 2 |
| 156 | 89 | 0 | 2 |
| 157 | 89 | 0 | 2 |
| 159 | 251 | 0 | 1 |
| 160 | 229 | 0 | 6 |
| 161 | 233 | 0 | 3 |
| 162 | 97 | 0 | 4 |
| 163 | 71 | 0 | 2 |
| 164 | 47 | 1 | 1 |
| 165 | 53 | 0 | 4 |
| 166 | 127 | 0 | 1 |
| 167 | 23 | 1 | 2 |
| 168 | 127 | 1 | 3 |
| 169 | 239 | 0 | 4 |
| 171 | 149 | 0 | 3 |
| 172 | 149 | 0 | 2 |
| 173 | 113 | 4 | 3 |
| 174 | 211 | 9 | 3 |
| 175 | 163 | 0 | 4 |
| 176 | 11 | 0 | 3 |
| 177 | 113 | 0 | 2 |
| 178 | 163 | 1 | 2 |
| 179 | 173 | 12 | 0 |
| 181 | 59 | 0 | 2 |
| 182 | 181 | 0 | 6 |
| 183 | 251 | 0 | 3 |
| 184 | 163 | 0 | 4 |
| 185 | 191 | 0 | 1 |
| 186 | 79 | 0 | 5 |
| 187 | 131 | 0 | 2 |
| 188 | 29 | 0 | 4 |
| 189 | 173 | 0 | 1 |
| 190 | 233 | 0 | 1 |
| 191 | 47 | 0 | 2 |
| 192 | 113 | 0 | 2 |
| 193 | 101 | 0 | 6 |
| 194 | 163 | 8 | 4 |
| 196 | 7 | 1 | 1 |
| 197 | 53 | 0 | 10 |
| 198 | 61 | 0 | 1 |
| 199 | 13 | 0 | 4 |
| 200 | 181 | 0 | 3 |
| 201 | 233 | 0 | 3 |
| 202 | 229 | 6 | 3 |
| 203 | 71 | 0 | 3 |
| 204 | 59 | 0 | 1 |
| 205 | 157 | 7 | 7 |
| 206 | 239 | 0 | 2 |
| 207 | 53 | 1 | 1 |
| 208 | 163 | 0 | 2 |
| 209 | 191 | 0 | 4 |
| 210 | 179 | 0 | 1 |
| 211 | 223 | 0 | 1 |
| 212 | 83 | 0 | 4 |
| 213 | 211 | 0 | 3 |
| 214 | 151 | 7 | 1 |
| 215 | 83 | 0 | 7 |
| 216 | 73 | 4 | 1 |
| 217 | 113 | 6 | 7 |
| 218 | 7 | 0 | 5 |
| 219 | 53 | 0 | 1 |
| 220 | 97 | 0 | 1 |
| 221 | 113 | 0 | 3 |
| 222 | 47 | 0 | 2 |
| 223 | 67 | 0 | 2 |
| 224 | 47 | 0 | 2 |
| 225 | 17 | 0 | 4 |
| 226 | 223 | 0 | 1 |
| 228 | 151 | 3 | 2 |
| 229 | 251 | 0 | 6 |
| 230 | 149 | 0 | 3 |
| 231 | 59 | 3 | 1 |
| 232 | 127 | 1 | 1 |
| 233 | 107 | 0 | 1 |
| 234 | 211 | 0 | 4 |
| 235 | 37 | 0 | 1 |
| 237 | 173 | 0 | 2 |
| 238 | 199 | 0 | 4 |
| 240 | 197 | 4 | 1 |
| 241 | 181 | 0 | 1 |
| 242 | 139 | 0 | 2 |
| 243 | 239 | 0 | 6 |
| 244 | 47 | 0 | 6 |
| 245 | 211 | 0 | 2 |
| 246 | 7 | 2 | 1 |
| 247 | 107 | 0 | 4 |
| 248 | 37 | 6 | 1 |
| 249 | 73 | 1 | 2 |
| 250 | 149 | 0 | 5 |
| 252 | 73 | 0 | 1 |
| 253 | 109 | 0 | 4 |
| 254 | 113 | 0 | 1 |
| 255 | 199 | 0 | 1 |

### 4.2 The second table: x_0, by k

256 entries, 161 of them seen on raw.pixls.us and 240 on Commons.

| Index | Value | raw.pixls.us files | Commons files | My files |
|---|---|---|---|---|
| 0 | 167 | 1 | 2 | 112 |
| 1 | 188 | 1 | 2 | 119 |
| 2 | 201 | 2 | 3 | 122 |
| 3 | 173 | 3 | 3 | 123 |
| 4 | 145 | 1 | 6 | 113 |
| 5 | 223 | 1 | 4 | 120 |
| 6 | 133 | 1 | 1 | 114 |
| 7 | 229 | 2 | 0 | 121 |
| 8 | 212 | 2 | 1 | 118 |
| 9 | 120 | 2 | 3 | 121 |
| 10 | 213 | 1 | 3 | 118 |
| 11 | 23 | 3 | 1 | 117 |
| 12 | 70 | 4 | 6 | 113 |
| 13 | 124 | 3 | 3 | 117 |
| 14 | 41 | 3 | 5 | 111 |
| 15 | 76 | 3 | 2 | 118 |
| 16 | 77 | 2 | 1 | 114 |
| 17 | 3 | 1 | 2 | 119 |
| 18 | 233 | 1 | 2 | 119 |
| 19 | 37 | 1 | 3 | 127 |
| 20 | 104 | 0 | 2 | 121 |
| 21 | 17 | 0 | 2 | 122 |
| 22 | 134 | 0 | 3 | 120 |
| 23 | 179 | 1 | 3 | 116 |
| 24 | 189 | 1 | 1 | 120 |
| 25 | 247 | 2 | 2 | 111 |
| 26 | 111 | 0 | 0 | 120 |
| 27 | 97 | 2 | 3 | 116 |
| 28 | 34 | 2 | 3 | 116 |
| 29 | 162 | 2 | 3 | 123 |
| 30 | 38 | 2 | 4 | 117 |
| 31 | 52 | 2 | 2 | 122 |
| 32 | 42 | 1 | 3 | 124 |
| 33 | 190 | 0 | 4 | 118 |
| 34 | 30 | 0 | 4 | 125 |
| 35 | 70 | 0 | 2 | 127 |
| 36 | 20 | 1 | 4 | 119 |
| 37 | 104 | 1 | 4 | 121 |
| 38 | 157 | 1 | 1 | 121 |
| 39 | 68 | 0 | 2 | 125 |
| 40 | 24 | 1 | 1 | 120 |
| 41 | 194 | 0 | 3 | 122 |
| 42 | 64 | 1 | 3 | 121 |
| 43 | 244 | 2 | 3 | 123 |
| 44 | 126 | 1 | 0 | 121 |
| 45 | 95 | 1 | 5 | 119 |
| 46 | 27 | 1 | 5 | 124 |
| 47 | 173 | 2 | 2 | 125 |
| 48 | 11 | 2 | 1 | 119 |
| 49 | 148 | 3 | 2 | 122 |
| 50 | 182 | 3 | 5 | 121 |
| 51 | 103 | 3 | 1 | 123 |
| 52 | 180 | 1 | 2 | 123 |
| 53 | 11 | 2 | 3 | 124 |
| 54 | 225 | 2 | 1 | 126 |
| 55 | 234 | 0 | 12 | 125 |
| 56 | 149 | 2 | 2 | 116 |
| 57 | 156 | 2 | 5 | 117 |
| 58 | 102 | 1 | 2 | 121 |
| 59 | 220 | 1 | 4 | 120 |
| 60 | 231 | 5 | 2 | 122 |
| 61 | 93 | 4 | 2 | 122 |
| 62 | 108 | 4 | 5 | 121 |
| 63 | 5 | 3 | 4 | 120 |
| 64 | 218 | 1 | 3 | 126 |
| 65 | 213 | 1 | 1 | 121 |
| 66 | 223 | 3 | 2 | 119 |
| 67 | 122 | 2 | 1 | 122 |
| 68 | 239 | 1 | 2 | 121 |
| 69 | 246 | 0 | 1 | 118 |
| 70 | 219 | 0 | 1 | 117 |
| 71 | 31 | 2 | 7 | 124 |
| 72 | 130 | 0 | 4 | 119 |
| 73 | 76 | 0 | 1 | 118 |
| 74 | 192 | 0 | 2 | 123 |
| 75 | 104 | 0 | 7 | 117 |
| 76 | 71 | 0 | 10 | 122 |
| 77 | 161 | 0 | 4 | 117 |
| 78 | 189 | 0 | 2 | 121 |
| 79 | 238 | 1 | 3 | 118 |
| 80 | 57 | 0 | 1 | 114 |
| 81 | 80 | 0 | 1 | 122 |
| 82 | 86 | 0 | 5 | 120 |
| 83 | 74 | 0 | 4 | 120 |
| 84 | 221 | 0 | 2 | 119 |
| 85 | 223 | 0 | 6 | 117 |
| 86 | 165 | 0 | 4 | 118 |
| 87 | 248 | 0 | 5 | 122 |
| 88 | 198 | 2 | 3 | 117 |
| 89 | 218 | 3 | 2 | 123 |
| 90 | 202 | 1 | 1 | 117 |
| 91 | 144 | 1 | 3 | 120 |
| 92 | 202 | 0 | 2 | 120 |
| 93 | 1 | 0 | 1 | 120 |
| 94 | 66 | 0 | 3 | 117 |
| 95 | 157 | 0 | 3 | 115 |
| 96 | 139 | 0 | 3 | 119 |
| 97 | 12 | 1 | 2 | 118 |
| 98 | 115 | 1 | 2 | 122 |
| 99 | 67 | 1 | 2 | 122 |
| 100 | 117 | 0 | 8 | 123 |
| 101 | 5 | 1 | 5 | 119 |
| 102 | 148 | 0 | 2 | 128 |
| 103 | 222 | 0 | 3 | 116 |
| 104 | 36 | 0 | 2 | 124 |
| 105 | 179 | 1 | 3 | 123 |
| 106 | 128 | 0 | 4 | 126 |
| 107 | 52 | 0 | 1 | 123 |
| 108 | 229 | 0 | 4 | 127 |
| 109 | 44 | 1 | 3 | 123 |
| 110 | 220 | 1 | 3 | 127 |
| 111 | 155 | 1 | 3 | 119 |
| 112 | 63 | 2 | 1 | 115 |
| 113 | 202 | 1 | 6 | 121 |
| 114 | 51 | 2 | 1 | 122 |
| 115 | 69 | 1 | 4 | 126 |
| 116 | 208 | 2 | 5 | 123 |
| 117 | 219 | 1 | 2 | 121 |
| 118 | 95 | 2 | 1 | 122 |
| 119 | 245 | 1 | 3 | 115 |
| 120 | 82 | 2 | 2 | 116 |
| 121 | 195 | 1 | 4 | 122 |
| 122 | 33 | 1 | 5 | 122 |
| 123 | 218 | 0 | 6 | 108 |
| 124 | 226 | 3 | 1 | 121 |
| 125 | 34 | 2 | 0 | 119 |
| 126 | 114 | 2 | 3 | 123 |
| 127 | 107 | 2 | 5 | 119 |
| 128 | 62 | 0 | 3 | 126 |
| 129 | 208 | 0 | 2 | 130 |
| 130 | 91 | 1 | 1 | 128 |
| 131 | 168 | 1 | 1 | 130 |
| 132 | 135 | 0 | 2 | 126 |
| 133 | 140 | 1 | 4 | 124 |
| 134 | 6 | 0 | 4 | 127 |
| 135 | 93 | 0 | 6 | 128 |
| 136 | 15 | 1 | 5 | 124 |
| 137 | 221 | 1 | 6 | 117 |
| 138 | 9 | 1 | 3 | 124 |
| 139 | 25 | 0 | 0 | 116 |
| 140 | 147 | 0 | 2 | 123 |
| 141 | 208 | 2 | 1 | 121 |
| 142 | 185 | 1 | 2 | 122 |
| 143 | 252 | 4 | 3 | 119 |
| 144 | 139 | 1 | 3 | 126 |
| 145 | 15 | 0 | 2 | 130 |
| 146 | 132 | 0 | 0 | 131 |
| 147 | 96 | 0 | 5 | 127 |
| 148 | 51 | 0 | 2 | 123 |
| 149 | 28 | 0 | 2 | 122 |
| 150 | 155 | 0 | 3 | 125 |
| 151 | 69 | 0 | 0 | 126 |
| 152 | 241 | 0 | 3 | 127 |
| 153 | 240 | 0 | 2 | 129 |
| 154 | 163 | 0 | 2 | 127 |
| 155 | 148 | 1 | 4 | 127 |
| 156 | 58 | 2 | 2 | 125 |
| 157 | 18 | 1 | 2 | 129 |
| 158 | 119 | 1 | 3 | 118 |
| 159 | 51 | 1 | 2 | 125 |
| 160 | 77 | 1 | 4 | 125 |
| 161 | 68 | 0 | 1 | 121 |
| 162 | 120 | 1 | 2 | 125 |
| 163 | 40 | 0 | 1 | 122 |
| 164 | 60 | 1 | 3 | 129 |
| 165 | 158 | 0 | 2 | 120 |
| 166 | 253 | 1 | 0 | 128 |
| 167 | 101 | 1 | 5 | 122 |
| 168 | 87 | 1 | 4 | 127 |
| 169 | 22 | 1 | 3 | 117 |
| 170 | 148 | 1 | 0 | 128 |
| 171 | 107 | 2 | 3 | 122 |
| 172 | 251 | 0 | 1 | 127 |
| 173 | 89 | 0 | 4 | 124 |
| 174 | 208 | 0 | 2 | 125 |
| 175 | 200 | 0 | 1 | 126 |
| 176 | 34 | 1 | 3 | 123 |
| 177 | 54 | 2 | 6 | 125 |
| 178 | 219 | 1 | 0 | 119 |
| 179 | 210 | 1 | 3 | 125 |
| 180 | 99 | 0 | 0 | 125 |
| 181 | 152 | 0 | 2 | 126 |
| 182 | 67 | 1 | 1 | 125 |
| 183 | 161 | 0 | 2 | 120 |
| 184 | 4 | 1 | 0 | 115 |
| 185 | 135 | 1 | 2 | 123 |
| 186 | 134 | 0 | 1 | 118 |
| 187 | 247 | 1 | 1 | 123 |
| 188 | 166 | 1 | 3 | 118 |
| 189 | 38 | 1 | 2 | 120 |
| 190 | 187 | 1 | 7 | 121 |
| 191 | 214 | 1 | 1 | 123 |
| 192 | 89 | 1 | 3 | 115 |
| 193 | 77 | 1 | 2 | 118 |
| 194 | 191 | 3 | 1 | 120 |
| 195 | 106 | 2 | 2 | 119 |
| 196 | 46 | 1 | 3 | 115 |
| 197 | 170 | 2 | 3 | 118 |
| 198 | 43 | 1 | 2 | 118 |
| 199 | 239 | 1 | 1 | 119 |
| 200 | 230 | 0 | 2 | 122 |
| 201 | 120 | 3 | 5 | 122 |
| 202 | 182 | 1 | 3 | 122 |
| 203 | 78 | 1 | 1 | 122 |
| 204 | 224 | 1 | 2 | 119 |
| 205 | 47 | 0 | 2 | 122 |
| 206 | 220 | 2 | 3 | 118 |
| 207 | 124 | 1 | 2 | 120 |
| 208 | 190 | 1 | 0 | 124 |
| 209 | 87 | 2 | 2 | 122 |
| 210 | 25 | 2 | 3 | 125 |
| 211 | 50 | 0 | 1 | 123 |
| 212 | 126 | 0 | 2 | 123 |
| 213 | 42 | 1 | 2 | 125 |
| 214 | 208 | 0 | 1 | 127 |
| 215 | 184 | 3 | 2 | 124 |
| 216 | 186 | 0 | 1 | 120 |
| 217 | 41 | 1 | 4 | 126 |
| 218 | 0 | 0 | 1 | 128 |
| 219 | 60 | 2 | 1 | 124 |
| 220 | 82 | 0 | 4 | 122 |
| 221 | 125 | 2 | 5 | 121 |
| 222 | 168 | 0 | 5 | 120 |
| 223 | 73 | 0 | 2 | 119 |
| 224 | 59 | 2 | 2 | 119 |
| 225 | 45 | 2 | 5 | 121 |
| 226 | 235 | 1 | 1 | 118 |
| 227 | 37 | 0 | 4 | 117 |
| 228 | 73 | 2 | 3 | 122 |
| 229 | 250 | 4 | 3 | 120 |
| 230 | 163 | 1 | 3 | 118 |
| 231 | 170 | 3 | 1 | 116 |
| 232 | 57 | 2 | 1 | 116 |
| 233 | 167 | 0 | 3 | 118 |
| 234 | 197 | 1 | 2 | 116 |
| 235 | 167 | 3 | 2 | 117 |
| 236 | 80 | 0 | 4 | 118 |
| 237 | 17 | 1 | 0 | 118 |
| 238 | 54 | 2 | 8 | 123 |
| 239 | 251 | 1 | 2 | 115 |
| 240 | 198 | 0 | 4 | 115 |
| 241 | 103 | 0 | 1 | 115 |
| 242 | 74 | 0 | 1 | 113 |
| 243 | 245 | 0 | 0 | 116 |
| 244 | 165 | 0 | 3 | 112 |
| 245 | 18 | 0 | 3 | 116 |
| 246 | 101 | 0 | 4 | 110 |
| 247 | 126 | 0 | 0 | 116 |
| 248 | 176 | 0 | 2 | 120 |
| 249 | 223 | 0 | 4 | 119 |
| 250 | 175 | 0 | 4 | 118 |
| 251 | 78 | 0 | 4 | 119 |
| 252 | 179 | 0 | 2 | 109 |
| 253 | 97 | 1 | 1 | 123 |
| 254 | 127 | 1 | 5 | 114 |
| 255 | 47 | 0 | 3 | 116 |
