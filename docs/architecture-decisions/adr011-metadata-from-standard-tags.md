# ADR011: Metadata comes from the standard tags

- Status: Accepted
- Date: 2026-10-15
- Revision: 37, 2027-01-02
- Issue: #13; the camera settings #26, revised in #51; authorship and
  location #97; more capture settings #214; picture style and
  processing #230; XMP and IPTC #237; enciphered and encrypted blocks
  #247; the lens's identifier and its text to show #263; the place
  each menu setting comes from #282; the raw size of a file whose raw
  directory is damaged #370 and #372; the raw size of Sony's lossless
  tiles #364; the raw compression of Sony's older DSLRs #386; DNG files
  #395; CR3 files, Canon's settings and state and the names of the makers'
  variants #420; the sizes, the raw bit depth and the raw compression of CR2
  files #472; Canon's raw image size, auto ISO and JPEG quality #445; Canon's
  offset from UTC #446

## Context

A culler shows a file's metadata beside its previews and renames files
by it: when the picture was taken, by which camera and lens, with what
exposure, and how large the image is. A viewer's information panel also
shows how the camera was set, who made the picture and where it was
taken.

A camera records this metadata twice. The standard tags of TIFF and
Exif are the same in every format and documented in public standards.
Each maker also writes a MakerNote, a block of its own tags. Its layout
differs between brands and between generations, and parts of it are
enciphered.

We checked where files record each value, on the public samples of
[raw.pixls.us](https://raw.pixls.us/), on camera JPEGs from Wikimedia
Commons, and on my own files and frames.
The format notes hold the measurements: the
[NEF notes](../formats/nef/makernote-and-metadata.md#8-viewer-metadata),
the [ARW notes](../formats/arw/makernote-and-metadata.md#9-viewer-metadata)
and the [JPEG notes](../formats/jpeg/container-and-metadata.md#4-exif-the-app1-segment).
In short:

- Nikon bodies before the D780 and the Z 6 record the serial number,
  the lens range and on some bodies the ISO only in the MakerNote, if
  at all. Its CropArea is the only record of the visible size, on the
  bodies that write one, and its WorldTime gives the offset from UTC
  where Exif has none.
- Sony's MakerNote adds a lens range that the Exif tags lack on two
  public files only, of the DSLR-A500 and A550. On the RX100 family it
  gives the 35 mm equivalent instead of the real one.
- Exif records the exposure program, the metering mode, the flash and
  the focal length in 35 mm terms. For the white balance it records
  only auto or manual, and for the color space only sRGB or
  "uncalibrated".
- Plain MakerNote tags record the white balance setting, its color
  temperature and its fine-tuning, the shutter and the image area. Sony
  records the shutter used and APS-C mode only in enciphered blocks.
- Enciphered and encrypted blocks record values nothing else does: a
  shutter count, the camera's state and angles, the lens's firmware,
  Sony's auto ISO. Where a value read through a cipher is checked, and
  where its tables come from, is
  [ADR025](adr025-enciphered-and-encrypted-blocks.md)'s decision.
- Nikon also records the settings of a body's menus, with no names. Some
  bodies write a plain record of tagged values, 0x004E. The Z bodies
  keep a block of them in the encrypted ShotInfo. The two places share
  no key: 0x004E records a setting under a tag, and the block at a byte
  with no tag. The documentation gives one setting different codes in
  each: 0x004E's flicker reduction is 1 or 2, the block's 0 or 1.
- Plain MakerNote tags also record more of how the camera was set:
  - the focus mode, the AF-area mode and AF fine-tune;
  - vibration reduction, auto ISO and the exposure fine-tuning;
  - the release mode and bracketing;
  - the flash's source, control, sync and compensation;
  - the image quality.

  Nikon's AFInfo2 names the AF-area mode on most files that give no
  focus point. Sony records its AF micro adjustment and ISO setting in
  plain blocks laid out by their byte count. Only its DSLRs and first
  SLT and NEX bodies write them; later bodies record both in no plain
  tag.
- Nothing standard gives these settings' codes. ExifTool's published
  tag documentation names most of them, and the measured files agree
  with what it says wherever they hold the code. The files hold only
  part of each list it gives: a mode that nobody happened to shoot in
  is on no file.
- Files also record how the camera made its JPEG from the shot. Exif
  gives six values, each one SHORT: the directions of contrast,
  saturation and sharpness, the scene capture type, custom rendering
  and gain control. Plain MakerNote tags record the rest:
  - the picture style, with its sharpening, contrast and saturation;
  - how the camera treated the dynamic range and the noise;
  - which lens corrections it applied;
  - the scene mode.
- The makers name these settings differently, and cut their kinds
  differently. Nikon has Picture Controls, and an Active D-Lighting
  that is low, normal, high or extra high. Sony has Creative Styles, on
  its later bodies Creative Looks, and a D-Range Optimizer with levels
  of its own. Canon has Picture Styles, an Auto Lighting Optimizer and,
  beside it in the menu, Highlight tone priority. Each maker's manual gives
  its own words.
- **Canon's words can be raw-files' own.** Its manual of the EOS R6 Mark II
  calls three settings Picture Style, Distortion correction and Chromatic
  aberration correction. raw-files had given these words, or nearly these, to
  the values that several makers share.
- **Canon's older bodies write other records than its newer ones.** The 110
  public CR3 files hold 73 MakerNote tags in the block that stands for the
  MakerNote. CR2 is Canon's raw format before CR3. The 138 public CR2 files, of
  102 bodies, hold 95 tags, and 54 of those are in the CR3 files too. We read
  them as TIFF files, to measure.
- **A CR2's raw directory hardly describes its data**
  ([CR2 notes](../formats/cr2/container-and-previews.md#the-fourth-directory)). It
  has no PhotometricInterpretation, no BitsPerSample and no NewSubfileType on any
  file, and a size on 44 of the 138. On 127 files the only samples wider than 8
  bits are those of a small picture, in another directory.
- **A CR3 keeps the whole frame when the camera is set to another aspect
  ratio.** On 25 of the 110 files the MakerNote's AspectInfo gives a crop
  smaller than the picture. Exif's size and every picture in the file are still
  the whole frame
  ([CR3 notes](../formats/cr3/makernote-and-metadata.md#5-the-pictures-size-and-the-aspect-ratio)).
- Nikon's Picture Control is a record whose layout changes with its
  version. ExifTool's published tag documentation gives three layouts,
  and does not say which version takes which. The measured files show
  it: each version has one length, and each length agrees with one
  layout.
- The authorship texts are plain ASCII on every file counted, and
  cameras fill unset ones with NULs or spaces. A GPS IFD seldom holds a
  position.
- What a photographer or a program adds, such as a rating, keywords
  and a title, is in XMP and in IPTC's older IIM block
  ([ADR024](adr024-xmp-and-iptc.md)). The IPTC Photo Metadata Standard
  names each value. Wherever Exif and XMP both record
  the creator, the copyright notice or the description, the two texts
  are equal. The title is in XMP only.
- On the Nikon Z and Sony samples measured, the values read here lie
  near the start of the file. Every text and GPS value counted lies
  inside the blocks that opening a file already reads. So does every
  XMP packet counted, which follows IFD0 wherever IFD0 lies, at the end
  of two edited files ([ADR024](adr024-xmp-and-iptc.md)).

## Decision

We will read the metadata, the camera's settings among it, from the
standard tags. A maker's plain MakerNote tags are read only where
nothing standard records a value. What only an enciphered or encrypted
block records is read where the files check it, as
[ADR025](adr025-enciphered-and-encrypted-blocks.md) decides.

- **Read when the file is opened.** `open` reads the metadata together
  with the file's structure, and `CameraFile::metadata` returns it without
  reading again. On the Nikon Z and Sony samples measured, its values
  lie near the start of the file. The raw IFD, which gives the raw
  size, is one `open` already reads to find the previews.
- **A damaged field costs only that field.** A missing tag, a wrong
  type or count, a value out of range or unreadable, a MakerNote value
  outside the MakerNote, or a code no table names gives `None`, and the
  file still opens. Only an I/O error is
  passed up.
- **A code is named only where its meaning is known**, from one of
  three sources:
  - a standard;
  - a frame shot in a known setting;
  - a reader's published documentation that the measured files agree
    with.

  The documentation gives the codes in lists. A list is the codes it
  gives for one tag at one place: a record's version, a detection
  method or a body family. The files agree with a list when two things
  hold:
  - a measured file holds one of its codes where the documentation
    places it;
  - no other value of that file contradicts the code.

  Then every code of the list is named, those that no file holds among
  them. A code whose documented meaning a measured value contradicts
  stays unnamed, and the rest of its list stands. A list, or a record
  version, of which no file holds anything stays unread. A code the
  documentation names two ways that the files cannot tell apart stays
  unnamed, unless both meanings fold into one variant. Where the
  documentation gives two lists for one place and does not say which
  applies, as for one detection method of Nikon's AFInfo2, a code both
  lists give alike is named, and a code one list gives alone is named
  only where it belongs to the kind of body that writes that place; the
  notes say which. The format notes
  mark each code with what its meaning rests on, beside the count of
  files:
  - **confirmed**: a frame shot in a known setting shows it;
  - **observed**: measured files hold it, the public files counted
    first, and "in my files only" where no public file does;
  - **documented only**: no measured file holds it.

  The documentation's word reaches the codes of the capture
  settings below: focus, stabilization, exposure and drive, flash and
  image quality. It reaches the codes of the picture style and of the
  processing settings too. The white balance texts and codes and the shutter,
  image area and raw size codes keep the stricter rule of a standard or
  a measured file.
- **The standard tags come first.** IFD0, the Exif IFD and the raw IFD
  give every field, and an Exif value always wins. On NEF, the
  MakerNote gives the visible image size from CropArea. Only where the
  standard tags have no value, it gives the serial number, the ISO, the
  lens range and the offset from UTC
  ([NEF notes §10](../formats/nef/makernote-and-metadata.md#10-recommendation-for-raw-files)).
  Sony's MakerNote gives none of these fields. On both, the MakerNote
  is read for the focus point
  ([ADR012](adr012-focus-points-as-the-camera-records-them.md)) and for
  the camera settings that no standard tag records. The short-header
  MakerNote of the earliest Coolpix bodies gives no field: its tags are
  numbered in a scheme of their own, and no file confirms what they
  record, so their files get the Exif fields only.
- **A DNG may keep Exif's tags in IFD0**, as 42 of the 260 public files do
  ([DNG notes](../formats/dng/container-and-metadata.md#4-the-exif-tags)).
  They are read there where the Exif IFD does not give them.
- **Canon's MakerNote is read as Nikon's and Sony's are**, for the settings, the
  camera's state and the focus point that no standard tag records. It is read in
  a CR2, a CR3, a JPEG, a TIFF picture, and a DNG where a converter kept it.
  - What bodies of every generation write is read, by the rule for documented
    codes above. The format notes say where each value lies, body by body.
  - The public files that check the older records are CR2 files, as measured
    above.
  - In a CR3, the settings come from the block that stands for the MakerNote.
    The timed metadata has a copy of some. On 23 files whose raw data is C-RAW,
    that copy names the quality of a JPEG.
  - Where Exif has none, it gives the serial number, the owner's name, the lens's
    name, the two focal lengths of the lens and the offset from UTC. Of the 138
    public CR2 files, 36 have their serial number there alone, 13 the owner's name,
    59 the focal lengths and 85 the offset.
    The focal lengths equal Exif's on the 184 public CR3 and CR2 files that have both.
  - The serial number is given in decimal, with no zeros in front, where the MakerNote
    says that the body prints it so. The file does not say how many digits it prints.
  - An owner named `unknown` is none. Older bodies write that text where no name is set,
    as Sony's write a description.
  - A lens whose longest focal length is 65535 has no range, and the name `1-65535mm`
    is none. A camera writes them for a lens that it does not know, as one public CR2
    file shows.
  - No value is read unless the record that every body writes, CameraSettings, starts
    with its own length. A program can move a MakerNote and leave its offsets as they
    were, and they then lead to other bytes, as in a JPEG of mine.
  - What only the timed metadata records is read from there, where the files
    check it. The shutter count that some bodies keep in CameraInfo is such a
    value. Its place is chosen by the model, where it rises over at least three files
    of one camera. The record has no version, so each file checks its own: a second
    copy of the camera's temperature, before the count, has to equal ShotInfo's. The
    length of the record is no such check, since bodies that keep the count at other
    places write the same length. Asking for the firmware versions measured would leave
    most owners with no count.
- **The MakerNote that a converter kept in a DNG** is read as in the original raw
  file, Nikon's, Sony's or Canon's
  ([ADR023](adr023-every-entry-a-file-records.md)). A code that means something
  else in a JPEG means here what it means in a raw file. How the raw data is
  stored and how large the picture is are what the DNG's own tags say, so
  CropArea does not change the image size. The focus point is given only where
  its frame fits the picture, as a JPEG's is
  ([ADR014](adr014-picture-files-as-formats-of-their-own.md)).
- **The capture time is DateTimeOriginal**, with SubSecTimeOriginal and
  OffsetTimeOriginal. When OffsetTimeOriginal gives no offset, the one of
  the camera's clock in the MakerNote stands in. Nikon's is the WorldTime
  zone, plus an hour under daylight saving time. Canon's is the zone of
  TimeInfo alone, which has that hour in it already. It is given where
  the file names no city too, as on many PowerShots and some EOS M bodies.
  The GPS time of six PowerShot files confirms it
  ([CR3 notes §10](../formats/cr3/makernote-and-metadata.md#how-some-numbers-count)).
  A zone of 0 with no city is given as +00:00. Nothing in the file tells
  a clock set to UTC from a zone never set. The offset is what the
  camera was set to, as the time is.
  An offset is accepted only within ±14:00, since a value rewritten in
  the wrong byte order reads as hundreds of hours. The offset is
  reported the same way whichever tag gave it. DateTimeDigitized and
  IFD0's DateTime, which editors change, are never used for it. A
  clock recorded as zeros or spaces, or an impossible date, is `None`.
  raw-files has its own `DateTime` type.
- **The digitized time is a value of its own**, `Metadata::digitized_time`:
  DateTimeDigitized with SubSecTimeDigitized and OffsetTimeDigitized,
  by the capture time's rules. It equals the capture time on most
  measured files, and the format notes count those where it does not.
- **Sizes as stored.** The raw size is that of the largest IFD holding
  raw data, by pixel count, the first on a tie. A file can hold a small
  full-resolution raw image beside the real one, as the Coolpix E5700
  sample does. An IFD marked as a reduced copy (NewSubfileType) is
  passed over. The Z 6, Z 7 and Z 50 keep a small copy of the raw data
  in one, which would give its own size when the real IFD is damaged.
  Such a file has no raw size. Nor has an E5700's: its small image is a
  copy too, though not marked as one. So in a file of that Model only the
  second SubIFD, where the real image is, counts. Sony's lossless tiles hold more than the
  raw data, and SonyRawImageSize (0x7038) gives its size without that
  ([ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)). A DNG's raw
  size is that of its first raw frame, as the same record says. An enhanced
  image beside the raw data can be as large. The image
  size is the default crop
  (DefaultCropSize) or, on NEF, CropArea, when it lies inside the raw. A
  DNG counts its default crop from the corner of its active area.
  Otherwise it is the raw size, border pixels included. The Exif pixel
  dimensions, per-camera tables and Sony's aspect-ratio crop are not
  used.
- **A CR3's sizes come from other places**, since no IFD describes its raw data.
  - The image size is Exif's pixel dimensions. On all 110 files they are the size
    of the full-size picture.
  - The raw size is the one in the box `CMP1` of the file's third track, which is
    the full-size raw image on all 110 files. It has to hold the whole picture,
    as it does on all of them. Where it does not, or the file gives no image
    size, there is no raw size. So no other raw image stands in for a damaged
    one, neither the small one nor the second of Dual Pixel RAW.
- **A CR2's sizes come from Canon's SensorInfo**, a record of its MakerNote
  ([CR2 notes](../formats/cr2/makernote-and-metadata.md#5-the-sensors-size-and-the-pictures-place)).
  - The raw size is the one it gives. On all 138 public files it is the size of
    the decoded image. A file without it has no raw size, and so has one whose
    header leads to no directory of raw data: the raw size is always that of the
    first raw frame. The largest directory
    with wide samples is never taken for the raw data, since it is that of the small
    picture.
  - The image size is that of the rectangle it gives, by the rule above for a crop
    inside the raw. On all 138 files that is the size in Exif too.
- **The crop of an aspect ratio is a value of its own**,
  `Metadata::aspect_crop`. It is the rectangle that the camera's aspect ratio
  setting keeps of the picture that the image size counts, as recorded. That of a
  CR2 or a CR3 comes from AspectInfo. It is `None` in six cases:
  - the file records no such rectangle;
  - the rectangle is empty, or does not lie inside the picture;
  - the rectangle is the whole picture;
  - the rectangle is not in the picture's middle, where every crop of the public
    files is, to the pixel. Three CR2 files of a reduced raw size record a smaller
    rectangle at the corner, and none of them is cropped;
  - the file is a picture file, such as a JPEG, which the camera cuts to the ratio
    itself;
  - raw-files does not read the place that records it, as in a Sony file or a
    DNG.
- **Numbers as stored.** The exposure time, the f-number, the focal
  length, the exposure bias and the lens range keep the numerator and
  denominator the file recorded (`Rational`, `SignedRational`).
  `10/3200` is not turned into `1/320`; callers reduce for display. A
  zero means unknown, except in the exposure bias, where `0/6` is a
  real zero.
- **The ISO is Exif's PhotographicSensitivity.** When it is absent, 0,
  or 65535 (Exif's "65535 or more"), RecommendedExposureIndex is used,
  else ISOSpeed, each only when above 0. A 65535 that neither replaces
  stands. On NEF, when none of these gives an ISO, the MakerNote's is
  used: the second of exactly two SHORT values, when above 0
  ([NEF notes §8.5](../formats/nef/makernote-and-metadata.md#85-serial-number-iso-and-lens)).
- **Text as written, cleaned.** A text is cut at the first NUL and
  trimmed of spaces at both ends. An empty result, a value longer than
  255 bytes, or a lens named only with `-` characters is `None`. Bytes
  that are not UTF-8 become U+FFFD.
- **A text of either type where Exif allows both.** A text that Exif
  3.1 gives as "ASCII or UTF-8" is read from a value of either type
  ([tag-names.md §2](../formats/tag-names.md#2-field-types) lists
  them). Every other text, and every MakerNote text, is read only
  from type ASCII.
- **A description and a comment are free text.** They have no 255-byte
  limit, only the cap on any value read (`Limits`), and they keep their
  line breaks.
- **A camera's placeholder is no description.** A text that measured
  files show a camera writing in ImageDescription by itself is `None`,
  as a lens named only with dashes is. The list holds `SONY DSC`. It
  matches the whole cleaned text, whatever the Make, and grows only
  from measured files.
- **The exposure program and the metering mode come from Exif alone**,
  with Exif's codes. 0, "not defined" or "unknown", gives none.
- **The flash is Exif's Flash first.** Its bits give whether the flash
  fired and its mode: compulsory firing, compulsory suppression or
  auto. They also give red-eye reduction, and whether return light was
  detected, when the unit can detect it and the flash fired. A file without Exif's Flash
  gives no flash. Plain
  MakerNote tags add what Exif does not record:
  - the source, built-in or external, and how the unit was controlled
    (TTL, auto aperture, manual or repeating), from Nikon's FlashType
    text; an external flash from Sony's FlashAction too. Canon's flash bits
    give both. Its control is read only with a source, since many bodies say
    TTL where no flash is;
  - the sync, front or rear curtain and slow, from Nikon's FlashSetting
    text, whose red-eye reduction text also turns red-eye reduction on. Canon's
    bits say when the second curtain was used, and nothing of the first;
  - the compensation, in EV as recorded: Nikon's, the camera's setting
    for whichever flash fires, in sixths of a stop, and Sony's. Canon counts 32
    steps to an EV and rounds thirds, so a third is given as one. Nikon's
    ExternalFlashExposureComp, a flash unit's own setting beside it, is
    not read.

  Nikon's flash record (FlashInfo), whose layout changes over a dozen
  versions, is not read. So the unit's model and commander mode give
  none. Nikon's flash mode code is not read either: it contradicts
  Exif's "fired" on hundreds of files.
- **The white balance mode comes from the MakerNote first**, since it
  records the setting itself, else from Exif's WhiteBalance and
  LightSource.
  - Nikon's text is looked up whole in a table of the texts files are
    known to hold, and a text the table lacks gives none. Two texts are
    read by their form, since no table could list every number: a
    chosen color temperature, a number followed by `K`, and a preset
    slot, `PRESET` followed by its number.
  - Sony's is 0x0115, never 0xB054, which says auto on files set to
    shade.
  - Canon's is in ShotInfo. Its code for auto gives none, so Exif's mode stands.
    55 JPEGs of compacts have that code in scenes such as beach and sunset, where
    Exif says manual.
  - The modes form one short list in neutral words (auto, daylight,
    cloudy, shade, tungsten, fluorescent, flash, underwater, custom,
    color temperature). Each maker's finer kinds fold into it.
  - Two parts belong to the white balance. The preset slot is the number
    after Nikon's `PRESET`, or that of a PowerShot's two custom white balances. The kind of fluorescent lamp comes from
    Exif's LightSource 12 to 16 under its manual white balance, as the
    mode does; a MakerNote that names another mode drops it. Sony's
    0x0112, which also gives the lamp, is not read, since it repeats
    Exif on every frame measured.
- **The color temperature** is the one the MakerNote records, from 1
  to 99,999 K. Zero means not recorded, and a larger number is no
  temperature a camera is set to. Nikon's is the temperature of the
  white balance the camera applied. When that tag gives none, the
  number of a chosen color temperature's text stands in. Sony's is the
  one chosen under the color-temperature setting, or the custom white
  balance's own; the mode beside it says which. Canon's is read only under a chosen
  color temperature. Under every other setting the file has a number too, mostly
  5200, which does not describe the light.
- **The fine-tuning** is the shift along two axes, amber to blue and
  green to magenta, in the camera's own steps, a recorded zero
  included. Each value is signed as its axis is named, positive towards
  blue and towards magenta. So the reader turns Nikon's green-magenta
  value, Sony's amber-blue value and both of Canon's around. The levels that Canon's
  bodies record for the picture agree with its documented signs. The single value the oldest
  Nikon bodies write gives none, since no file shows its axis or sign.
- **The shutter used** is Nikon's ShutterMode, whose auto codes give
  the shutter the camera chose; a movie code gives none. Canon's is in FileInfo, by
  the three codes that are documented. Sony's comes
  from the enciphered 0x9050's shutter words, on the bodies whose layout
  passes its check: all zero is the electronic shutter. Other words end
  the exposure with the mechanical shutter, and Sony's electronic front
  curtain setting says what started it: on is the electronic front
  curtain, off the mechanical shutter, and no setting gives none. Where
  0x9400 records its documented shutter type, it says mechanical only
  with the setting off, on every file measured. The setting is also a
  value of its own. Sony's APS-C byte is its menu setting, a value
  of its own, never taken for the image area. It is read on the
  full-frame bodies of 0x9050's layout a alone: an APS-C body has no
  such setting, though most hold a 1 there, and layout b gives five
  places for it and names no body for each.
- **The image area** is Nikon's crop code, CropHiSpeed's first value,
  in words that fit any maker: full frame, APS-C, 1:1, 16:9, 5:4, 1.3x
  and 2.7x crops, and the APS-C forms of 1:1 and 16:9. "Off" does not
  say which sensor the body has. Where the code is "off" or missing,
  the body's sensor format comes from raw-files' table of bodies. A
  body the table lacks gives none. The 3:2 crop and the movie codes give
  none, except two that DX bodies write on stills
  ([NEF notes §10](../formats/nef/makernote-and-metadata.md#10-recommendation-for-raw-files)).
  Sony's is none: it records its APS-C capture setting, not the area
  the picture uses. Canon's AspectInfo names the crop of a full-frame body to
  APS-C. Its other codes name a ratio:
  - 3:2, or no AspectInfo at all, as on older bodies, gives the body's sensor
    format from the table;
  - another ratio gives it too in a raw file, whose picture the ratio does not cut.
    The aspect crop says what the ratio keeps;
  - in a JPEG, which the camera cuts, 1:1 and 16:9 give the areas of those shapes,
    and 4:3 and 4:5 none;
  - a code nothing names gives none, such as the EOS 7D's 256.
- **The raw image size** (large, medium or small) is Nikon's
  ImageSizeRAW on a raw file. Where a raw file records none and the
  table says the body offers no raw sizes, it is large. Canon's is a number of
  CameraSettings, where 0 is large: bodies with small raws write it in their full ones. A
  Canon file without the number gives none. A JPEG gives
  none, whatever its MakerNote says, since it holds no raw. A Sony file
  gives none, since its tag gives an APS-C raw the code of a medium one.
- **The table of bodies** gives a listed body's sensor format, and whether it
  offers raw sizes. A body may have one fact without the other. Each fact rests on a
  file and the maker's published document, by the evidence rule of the table of names
  ([ADR022](adr022-names-as-their-makers-write-them.md)).
- **More of how the camera was set**, each a value of the camera
  settings, or a part of the value it belongs to:
  - **The focus mode**, from Nikon's FocusMode text, Sony's
    0x201B and Canon's CameraSettings: manual, single, continuous, automatic, full-time and direct
    manual focus.
  - **The AF-area mode is a setting**, given whether or not the file
    records a focus point, and under manual focus too. Most Canon bodies record
    none then. It comes from four places:
    - Nikon's AFInfo2, at every documented version the files agree
      with ([ADR012](adr012-focus-points-as-the-camera-records-them.md));
    - the first byte of Nikon's older AFInfo, on the bodies without
      AFInfo2;
    - Sony's 0x201C;
    - Canon's AFInfo2 or AFInfo3. Its face and tracking is automatic, since it
      chooses in the whole area where it finds no face. Its older face detection
      gives none, as Nikon's face priority does.
  - **AF fine-tune**, on or off with its value, from Nikon's AFTune,
    and under its "On (Zoom)" code the value at a zoom's long end too.
    Which saved lens the value belongs to is not read. Canon's AF Microadjustment
    is the same setting, with one value, given when it is a whole number of steps.
  - **Stabilization**, on or off with its mode (normal, active or
    sport), from Nikon's VRInfo at each documented version, Sony's
    0xB026 and Canon's CameraSettings, whose modes are none of the three. Which kind of stabilization, in the lens or the body, is
    not read.
  - **Auto ISO**, from a bit of Nikon's ShootingMode or the Coolpix
    ISOSelection text, and from Sony's enciphered ISO record at the
    versions whose files check its place, on the bodies whose files
    write each, where the file's own record agrees with its Exif ISO. A
    zero setting with no bounds, as the camera's auto and scene modes
    record it, gives on where Sony's plain ExposureMode names a mode in
    which the camera chooses the ISO, and none elsewhere
    ([ADR025](adr025-enciphered-and-encrypted-blocks.md)). Canon's CameraSettings holds
    a code for auto or the ISO that was set. Many EOS bodies write a third number, which
    may mean a set ISO. It gives none, since no file shows what most of them write under
    auto ISO.
  - **The exposure fine-tuning**, in EV as recorded, from Nikon's
    ExposureTuning and Sony's 0x202D.
  - **The release mode and bracketing**, from Nikon's ShootingMode,
    Sony's 0xB049 and several of Canon's records. Exif's ExposureMode 2 gives
    exposure bracketing where no MakerNote says. Canon keeps each kind of bracketing
    in a place of its own, and its oldest bodies have no place for that of the white
    balance. So a Canon file says that bracketing was off only where every place
    does.
  - **Daylight saving time**, from Nikon's WorldTime and Canon's TimeInfo.
  - **The raw compression**, from the raw IFD's Compression: TIFF's
    uncompressed code whatever the maker, Nikon's compressed form
    refined by its NEFCompression or its record 0x0051, and Sony's own
    codes. One of Sony's codes is shared by three layouts. They are told
    apart as the decoder tells them, by SonyRawFileType and the size of the
    data's one strip. So for data in one strip the value names what is decoded
    ([ADR026](adr026-raw-sensor-data-as-the-file-stores-it.md)).
    The DSLR-A100 records no code. Its value comes from the layout of its
    data, which has one coding. A DNG's code 7 means lossless JPEG for raw
    data, but three public files hold JPEG with loss under it. The header of
    the first JPEG stream tells them apart, so opening such a DNG reads that
    header. A CR3 has no such code. Its value comes from the box that describes
    the raw data, and not from the Quality in Canon's MakerNote, which a file
    converted to DNG keeps. A CR2's comes from the header of its JPEG stream, which
    says that it is lossless.
  - **The raw bit depth**, from the raw IFD's BitsPerSample when it
    holds one value above zero, and from the DSLR-A100's own block, as that
    file has no such IFD. A DNG gives one value for each sample of a pixel,
    and has a depth when they are all the same. A CR2's comes from the header of its
    lossless JPEG, so opening one reads that header. It is 12 or 14 for a mosaic and
    15 for a small raw. A CR3 has none: the byte that may give it is 14 on every
    measured file, which cannot confirm its meaning.
  - **The JPEG quality**, from Nikon's Quality text in a JPEG and
    Sony's quality tags, and Nikon's choice between size priority and
    optimal quality. A JPEG whose Quality says `RAW`, which a program
    made from a raw file, gives none. Canon's is a number of CameraSettings, in a JPEG
    alone. Most of its raw files shot with a JPEG do not name that one's quality.
- **The words follow the kind of setting.**
  - **The capture settings take neutral words, with each maker's finer
    kinds folded in**, as the white balance modes are. Each variant's
    documentation lists the maker settings folded into it. Nikon's
    dynamic-area sizes are one dynamic mode. Nikon's wide-area and
    group-area and Sony's zone are one zone mode. A ladder the makers
    cut differently is the exception: the JPEG quality keeps each
    maker's step names, as variants of one enum.
  - **The picture style and the processing settings keep each maker's
    own names and kinds.** Active D-Lighting and the D-Range Optimizer
    are two settings, each with a type of its own and its maker's
    steps. Each name is the maker's own word, read in the maker's
    manual, as a body's name is
    ([ADR022](adr022-names-as-their-makers-write-them.md)). Where a
    maker's later bodies have another setting in an earlier one's
    place, each keeps its own word and type. Sony's Creative Style and
    Creative Look are such a pair, and so are Nikon's Quick adjust and
    Quick sharp.
- **One value for each thing several makers set.** A file has one picture
  style, so the camera settings give one value for it,
  `CameraSettings::picture_style`. It is an enum with one variant for
  each maker, named for the maker as `Make` names it. The variant holds
  that maker's own type: `PictureStyle::Nikon` a `PictureControl`,
  `PictureStyle::Sony` a `SonyPictureStyle`, and `PictureStyle::Canon` a
  `CanonPictureStyle`. Six more values have this shape:

  | Value | Nikon | Sony | Canon |
  |---|---|---|---|
  | `dynamic_range_optimization` | Active D-Lighting | D-Range Optimizer | Auto Lighting Optimizer |
  | `high_dynamic_range` | HDR | Auto HDR | HDR Mode |
  | `vignetting_correction` | Vignette control | Shading compensation | Peripheral illumination correction |
  | `distortion_correction` | Auto distortion control | Distortion compensation | Distortion correction |
  | `chromatic_aberration_correction` | | Chromatic aberration compensation | Chromatic aberration correction |
  | `scene` | Scene mode | Scene Selection | Special scene mode |

  Canon's words are those of its manual of the EOS R6 Mark II. A value gets its
  Canon variant once the format notes say where files record the setting.

  Only the getter and its enum carry a word of raw-files' own. Each
  value also gives the maker's word for its setting, such as "Active
  D-Lighting", for a viewer's label.
- **A maker's type has the maker's bare word**, as `ActiveDLighting` has. The
  maker goes in front in two cases:
  - raw-files has taken the word, as for `CanonPictureStyle`;
  - the word would read as a part of another maker's type. `HdrStrength` is a
    part of Nikon's `Hdr`, so Canon's type for its HDR Mode names Canon.
- **A setting that is off is `Off`**, whatever its maker calls that, so that a caller
  asks it alike of every maker. `name()` gives the maker's word. Canon's menus say
  Disable and Enable, so `HighlightTonePriority::Off` is "Disable".
- **An enum with a variant per maker has `is_on()`** where every maker's setting can
  be off: the high dynamic range, the dynamic range optimization and the three lens
  corrections. A caller's own `match` needs a wildcard arm, and gives a wrong answer
  there for a maker that is added later.
- **A value that says what the camera did is not named by the menu.**
  `LensAberrationCorrection` is "Off" and "On". Canon's record says whether the
  picture was corrected. In some files the menu was at Enable, and the picture was
  not corrected.
- **Two settings of one maker for one thing** go two ways:
  - Where later bodies have one in the other's place, the maker's variant holds
    either. Sony's holds a `SonyPictureStyle`, which is a `CreativeStyle` or a
    `CreativeLook`.
  - Where one body has both, one is the variant and the other has a getter of its
    own. Canon's Auto Lighting Optimizer is the variant, and
    `highlight_tone_priority` gives the other. That the first is the counterpart
    of Active D-Lighting is our reading of the makers' manuals. No file says it.
- **A plain getter where one maker alone has the setting**, such as Sony's
  multi-frame noise reduction and Canon's Highlight tone priority, HDR
  shooting (PQ), Digital Lens Optimizer, Clarity, Dual Pixel RAW and anti-flicker
  shooting.
- **One getter where the makers use the same words.** Canon and Nikon both record
  a multiple exposure. `MultipleExposure` and its `MultipleExposureBlendMode` are
  named for neither, and are read from Canon's files alone. Nikon and Sony both call
  them High ISO NR and Long exposure NR. Canon's words are nearly the same: High
  ISO speed NR and Long exp. noise reduction. The makers' high ISO steps
  are variants of one enum, as the JPEG quality's are.
- **These values are camera settings**, each a value of the camera
  settings or a part of the value it belongs to. There is no record of
  its own for how the camera made its JPEG. The white balance and the
  color space, which shape the JPEG too, are camera settings already.
- **A Nikon or a Sony style's name is the file's text**, cleaned as every text:
  `STANDARD`, `Vivid`, or a name the photographer typed. raw-files
  reads nothing into it, so it keeps the plain word
  ([ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
  raw-files keeps no list of Picture Control or Creative Style names.
  Nikon's scene mode is a text given the same way.
- **Nikon's Picture Control is read at every version the measured
  files hold**, by its exact version and length. Version 0100 has 58
  bytes, 0200 has 68, and 0300, 0301, 0302 and 0310 have 108. Each
  length agrees with one documented layout. A record of another
  version, or of another length than its version's, gives no picture
  style. At the 108-byte versions the adjustment kind and Quick sharp
  are read two bytes before their documented places, where the files
  hold them. Nikon's NX Studio, run on a frame as a reader to compare
  with, shows Quick sharp there
  ([NEF notes §8.11](../formats/nef/makernote-and-metadata.md#811-picture-style-and-processing)).
- **A Picture Control's value is given as recorded.** A count of steps
  is the byte less 128, over the divisor recorded beside it, quarter
  steps included. The byte 0, where the camera chose, is "auto". The
  byte 255, where the camera marks the value not available, gives
  `None`.
- **The standard's six values come from Exif alone**, each from one
  SHORT, in the standard's words:
  - the directions of contrast (normal, soft, hard), saturation
    (normal, low, high) and sharpness (normal, soft, hard);
  - the scene capture type: standard, landscape, portrait or night
    scene;
  - custom rendering, a normal or a custom process;
  - gain control: none, low or high gain up, low or high gain down.

  A code the standard reserves gives `None`. No MakerNote fills one of
  the six: the finer values there are the maker's own.
- **Canon's Picture Style is a code**, so its kinds are an enum, and its name is
  Canon's word for the code. A style of the photographer's own has a base, one of
  the same kinds. A code from before Picture Styles gives none. The values are given
  as recorded.
- **The picture style** comes from four places:
  - Nikon's Picture Control record, PictureControlData, which the
    Coolpix bodies write under a second tag;
  - Sony's CreativeStyle text with its contrast, saturation and
    sharpness, given when the file records any of the four;
  - the same four tags as a Creative Look, when the file also records
    the look's five further values. Their presence marks the look, and
    the values themselves are not given;
  - Canon's ProcessingInfo, with values from three more records.
- **Dynamic range optimization** is Nikon's ActiveD-Lighting, Sony's
  0xB025 or a number of Canon's LightingOpt. Sony's 0xB04F, which repeats it in three steps, is not read.
- **High dynamic range** is Nikon's HDRInfo record, the first half of
  Sony's 0x200A or a number of Canon's HDRInfo: on or off, with the parts each maker records.
  - Nikon's are the strength, or the exposure differential and the
    smoothing, by the record's version.
  - Sony's is the exposure difference.
  - The parts are read only where it is on.
  - Whether Sony's camera made the HDR image, the tag's second half, is
    not read.
- **High ISO noise reduction** is Nikon's HighISONoiseReduction, Sony's
  0x2009 or a number of Canon's LightingOpt. In a Sony raw file a 0 gives `None`. On the measured
  shots with both files, the raw file holds 0 where its JPEG holds the
  step.
- **Long exposure noise reduction** is off, on or, on a Canon, auto. Canon's is in
  LightingOpt, or in FileInfo on bodies that lack it there, whose 0 gives none, as Nikon's
  `OFF` does. Sony's is 0x2008, whose low half
  is the setting. Whether the dark frame was taken, its high half, is
  not read. Nikon's NoiseReduction text says whether the reduction ran
  on the picture, not how the camera was set. So its `FPNR` gives on,
  and its `OFF` gives `None`.
- **Multi-frame noise reduction** is Sony's 0x200B.
- **The lens corrections** are a Nikon's and a Sony's menu settings, and what a
  Canon did:
  - the vignetting correction, Nikon's VignetteControl or Sony's
    0x2011;
  - the distortion correction, a byte of Nikon's DistortInfo record at
    the one version files hold, or Sony's 0x2013;
  - the chromatic aberration correction, Sony's 0x2012;
  - all three of Canon's, from VignettingCorr2. A second record seems to hold the
    menu settings. It has the chromatic aberration correction on in 19 files, and
    that of distortion in 9, where VignettingCorr2 has it off
    ([CR3 notes](../formats/cr3/makernote-and-metadata.md#the-lens-corrections-are-recorded-twice)).
    One of its numbers contradicts its documentation, and two have none.

  Sony's come from the MakerNote, which a JPEG holds too, not from the
  raw SubIFD's codes. Sony's three share one type, and so do Canon's three,
  each of which is off or on.
- **The scene** is Nikon's text, VariProgram or on the Coolpix bodies
  SceneMode, or Sony's 0xB023. A blank text gives `None`, and so does
  Sony's 0, which the files hold under the program, priority and manual
  modes. The auto modes are kinds of the scene for every maker. Canon's is a code of
  CameraSettings, by the documented list, with 1 as no scene. That list numbers three
  modes twice, and each pair is one kind.
- **Canon's Clarity is read by a list of models.** Two PowerShots hold a 1 there,
  and the guide of one has no such setting. So a model gives a value only once its manual has been read.
- **The color space** is Exif's whenever Exif records ColorSpace. 1 is
  sRGB, 65535 with InteropIndex `R03` is Adobe RGB, and any other 65535
  is none. So a program's "uncalibrated" is never overruled by a
  MakerNote it left behind. Only when Exif records none, as on every
  Nikon raw file, does Nikon's MakerNote give sRGB or Adobe RGB.
  - **A Canon raw file, or a DNG made from one, is the exception.** Its MakerNote
    gives Adobe RGB beside an "uncalibrated" that names nothing. The 15 public CR2
    files in Adobe RGB have the index of sRGB, `R98`, and the 11 CR3 files have no
    index.
- **The focal length in 35 mm terms** is Exif's; 0 is none.
- **The software** is IFD0's Software, cleaned like every text: the
  camera's firmware, or the program that last wrote the file. Exif's
  CameraFirmware is not read, since no checked file writes it.
- **Authorship is a value of its own**, of seven texts: the artist
  (IFD0's Artist), the copyright notice (Copyright), the description
  (ImageDescription), and from the Exif IFD the photographer
  (Photographer), the editor (ImageEditor), the title (ImageTitle) and
  the comment (UserComment). IFD0's texts are read from IFD0 alone, not
  from the copies Sony writes in IFD1 and IFD2. Nothing is read from a
  MakerNote.
- **A comment is read under the ASCII code alone.** The text after
  UserComment's 8-byte code `ASCII` is cleaned as every text. Under any
  other code, or when the value is no longer than its code, the comment
  is `None`.
- **The camera's owner is the camera's.** CameraOwnerName names whoever
  owns the body, whoever takes the picture, and Exif says it shall in
  principle not be rewritten (4.6.6.9.2). It is read with the camera,
  beside its serial number.
- **A location needs a sound position.** The GPS IFD must record
  GPSLatitudeRef `N` or `S`, GPSLongitudeRef `E` or `W`, and
  GPSLatitude and GPSLongitude as three RATIONAL values each. No
  denominator may be zero, minutes and seconds must be below 60, and
  the latitude may not pass 90° or the longitude 180°. Without such a
  position, no part of the location is given, whatever else the GPS IFD
  records.
- **Coordinates as recorded.** A coordinate keeps the three fractions
  the file records, its degrees, minutes and seconds, and its
  hemisphere. Decimal degrees, negative to the south and west, are
  computed when asked for.
- **The location's other parts** are each read from both their tags,
  and a part whose tags are missing or damaged is `None` alone.
  - The altitude is GPSAltitude in meters as recorded, above
    (GPSAltitudeRef 0 or 2) or below (1 or 3) its reference, without
    naming the surface it is measured from.
  - The time is GPSDateStamp and GPSTimeStamp, one time in UTC. It
    needs whole hours and minutes, and a date and time that exist. Its
    seconds' denominator must be a power of ten, so that the fraction
    of a second the file records is kept.
  - The image direction is GPSImgDirection, below 360°, from the north
    that GPSImgDirectionRef names, `T` true or `M` magnetic. There is
    no default when the reference is missing.
  - The map datum is GPSMapDatum, cleaned as every text.
  - GPSVersionID, GPSStatus and the other GPS tags are not read.
- **What a photographer adds comes from XMP and IIM**, read as the
  record on XMP and IPTC decides ([ADR024](adr024-xmp-and-iptc.md)):
  - the rating and the label, `xmp:Rating` and `xmp:Label`;
  - the 25 Core properties of the IPTC Photo Metadata Standard 2025.1,
    such as the title, the keywords and the creators, under IPTC's own
    names.

  IPTC Core is a published list, and files hold part of it, so it is
  read whole, as a documented list of codes is.
- **Each source is given apart.** The values from the XMP packet and
  those from the IIM block are two values of one type, each with the
  file's own texts. `Metadata::authorship` keeps Exif's seven texts
  unchanged. Nothing is merged or converted between Exif, XMP and IIM.
  The documentation states the Metadata Working Group's rule, for a
  caller that wants one value.
- **XMP's and IIM's texts are cleaned as every text**, with no 255-byte
  limit: XMP gives them none, and the cap on any value bounds them. An
  empty text, list item or language alternative is left out. An IIM
  text is UTF-8 where its dataset 1:90 declares it. Otherwise its bytes
  that are not UTF-8 become U+FFFD.
- **The rating is rejected, unrated, or a number of stars as
  recorded.** A rating of -1 is rejected, and 0 is unrated. A value
  above 0 and at most 5 is the stars, kept as stored: `2.5` is 25/10. Any other value is
  `None`, not clamped into the range. A missing rating is `None`,
  though XMP says to assume 0.
- **The date created needs a time to the second.** It is XMP's
  `photoshop:DateCreated`, or IIM's dataset 2:55 with 2:60, as a
  `DateTime` with its fraction of a second and its offset where
  recorded. A truncated date, such as a year alone or a date with no
  time, is `None`.
- **As recorded, nothing redacted.** The authorship texts, the owner,
  the location and the IPTC values name people and places. raw-files
  gives them as the file records them, with no option to hide them, as
  `CameraFile::entries` does
  ([ADR023](adr023-every-entry-a-file-records.md)). Tests on public
  sample files check them by presence and shape only. Tests on my own
  files print counts only.
- **The shutter counts are Nikon's plain tags**, 0x00A7 and the
  mechanical shutter's 0x0037, which the Z bodies and a few others
  write, where Sony's comes from an enciphered block and Canon's from the timed
  metadata of a CR3.
- **The body's state is a record of its own**, `CameraState`, reached
  by `Metadata::camera_state()`. It holds what is neither the camera's
  identity nor a setting the photographer made. That is the shutter
  counts, the temperatures, the battery level, the camera's angles, a
  picture's place in a burst and the shots since power-up.
- **A picture's place in a burst or bracket is each maker's plain
  value**, `CameraState::sequence_number()`, 1 for the first frame:
  Sony's 0xB04A, byte 8 of Nikon's 0x0056, which the recent Z bodies
  write, and number 9 of Canon's ShotInfo, which some compacts write. Sony's
  and Nikon's hold 0 for a picture taken alone, which gives none, since
  the release mode already says it. Canon's holds 0 on every EOS body, in
  continuous drive too. It is read only where the drive mode is a continuous
  one: PowerShots have a drive mode that nothing names, and write 1 there for
  pictures taken alone. Along a run of files in capture
  order Sony's and Nikon's numbers rise by one or start again at 1
  ([ARW notes §9.10](../formats/arw/makernote-and-metadata.md#910-more-capture-settings),
  [NEF notes §8.10](../formats/nef/makernote-and-metadata.md#810-more-capture-settings)).
- **Canon's camera temperature** is number 12 of ShotInfo, less 128, in degrees
  Celsius, where the record has the 34 numbers of the bodies that write one. The
  oldest have 27, and another number there
  ([CR3 notes §12](../formats/cr3/makernote-and-metadata.md#12-the-cameras-state)).
- **Canon's roll and pitch** are numbers 4 and 5 of LevelInfo, a plain record, in tenths
  of a degree as stored. The roll runs the way Nikon's does, so that turning the
  picture counterclockwise by it sets the picture upright. The lean of upright things in the
  pictures checks that. Every file that has the record is upright. The record names its own
  length and its place is documented, so it is read on every body that writes it.
- **What the enciphered and encrypted blocks give**, each where the
  files check it. The format notes count it body by body
  ([NEF notes §7](../formats/nef/makernote-and-metadata.md#7-lensdata-and-shotinfo),
  [ARW notes §4](../formats/arw/makernote-and-metadata.md#what-the-deciphered-blocks-hold)):
  - Sony's shutter count, from 0x9050, at the place its layout gives;
  - Sony's shutter used, its APS-C setting, and whether ISO was
    automatic;
  - the camera's roll, pitch and yaw, from Nikon's ShotInfo, each an
    angle in degrees as stored;
  - the ambient and camera temperatures and the battery level, from
    Sony's blocks, as recorded;
  - the shots since power-up, from Sony's 0x9400;
  - the lens's firmware, as two numbers;
  - the lens's identifier, given as recorded.
- **The lens's identifier is given as the file records it**, in one enum
  with a variant for each kind of identifier a maker uses. The variants are an F-mount
  identifier, a Z-mount number, an E-mount number, Sony's A-mount
  number, which may be an adapter's, and Canon's two: the number of an RF lens, and
  that of every other lens. Canon counts them in two lists, in two records. An identifier
  raw-files names no lens for is given all the same
  ([ADR022](adr022-names-as-their-makers-write-them.md)).
- **A text built from the range** is the last tier of the lens's text to
  show ([ADR021](adr021-what-the-file-records-and-what-raw-files-reads-into-it.md)).
  Any lens whose four range values are recorded has one, a fixed lens
  too. Its form is `[VR ]<focal>mm f/<aperture>[E|G|D]`:
  - each end of the range is written once where both are equal, by value
    and to at most two decimals;
  - an F-mount identifier's eighth byte, the lens type, adds the rest.
    Bit 3 adds `VR ` in front. Bit 6 adds `E` after the aperture, else
    bit 2 adds `G`, else bit 1 adds `D`;
  - a range with a zero or a missing value gives no text.

  The text equals the recorded model on all 16 public files and 14,629 of
  mine that hold both with an F-mount identifier. Those files hold lens
  types 6, 14 and 206, so they show `G`, `VR ` and `E`. No file pairs a
  recorded text with `D`. ExifTool's tag documentation gives all four
  bits, and no file contradicts one, so the others are read by the same
  rule. The same form serves every maker.
- **The subject distance is Exif's SubjectDistance.** The blocks'
  focus distance has no documented scale, so it is not read.
- **Nikon's menu settings are one list**, `Metadata::menu_settings`,
  for both places that record them. They are the plain record 0x004E,
  and a Z body's menu block where
  [ADR025](adr025-enciphered-and-encrypted-blocks.md) lets it be read.
  - Each entry names its setting by an enum of raw-files' own, one
    variant per setting, whatever the place.
  - It gives the setting's name and its value's name in the words of
    its maker's manual
    ([ADR022](adr022-names-as-their-makers-write-them.md)), and the
    number as recorded, with the place of the file it comes from.
  - Like the raw view and the XMP packet, the list iterates, counts,
    and gives a setting by its item.
  - The item also says where the setting sits: its menu and the items
    above it, a custom setting first under its group. Names repeat
    between menus, and the group tells apart the two Preview buttons
    of the D6.
- **0x004E is read by the rule for documented codes**, tag by tag.
  It is not encrypted, and each of its records names its setting. A tag
  the documentation does not name stays in the raw view, and so does a
  setting no manual names.
  - A code is named for the body the file's Model names, where the
    documentation gives a list per group of bodies. A body no list
    names takes a name only where every list agrees, and no button's
    role.
  - Where two tags hold one setting, or one tag two settings, each tag
    is read only on the bodies the notes list for it, those whose
    measured files hold it, so a body reads each setting from one tag,
    in one list's codes.
  - A setting recorded twice is given where both values agree, and not
    at all where they differ: nothing shows which one is the setting.
- **A file takes its list from one place.** Where a Z body's menu
  block passes its gate and its check, the list is the block's and
  0x004E is not read: the two count their codes apart, and the list
  holds one entry for a setting. Every setting says which of the two
  its number came from. No measured file holds both.
- **One setting gives one number**, signed where the place holds a
  signed number. A setting held in two or three numbers, such as an
  interval timer's interval, is not in the list.
- **A setting a plain tag already gives is not in the list**, such as
  the image area: the plain tag stays its source.
- **Diffraction compensation has a getter of its own**, on or off,
  where the list holds it, read from the list's own byte. It is a
  plain getter, since no other maker's is read, as Sony's multi-frame
  noise reduction has one. Every other setting stays in the
  list until a caller needs a type.

Rejected:

- **Reading the metadata on request** (`metadata(&mut self) ->
  Result<Metadata>`). Every caller would handle an error for data that
  is already in memory.
- **An error per field** (getters returning `Result<Option<T>>`), to
  tell "not recorded" from "damaged". No caller needs the difference,
  and every caller would pay for it.
- **The standard tags and CropArea only.** A decade of Nikon bodies
  would have no serial number and no lens range, and some no ISO,
  though their files record them in plain form.
- **DNG's rule for the raw bit depth in every format.** Sony's YCbCr files
  would get a depth from BitsPerSample, which on those files does not
  reliably say it.
- **The Sony MakerNote for the lens range and the model ID.** It adds a
  range the Exif tags lack on two public files only. On the RX100 family
  it gives the wrong one.
- **A text built for an F-mount lens alone.** A lens of another
  mount and a fixed lens would show nothing, though they record a range.
- **A lens type of its own**, public or stored when the file is opened.
  The identifier's eighth byte equals the lens type tag on all 163
  public and 44,272 of my files that hold an identifier. A public value
  for it can be added later without a break.
- **Each maker's own spelling of the built text.** A Sony body writes
  `F1.8`. The text would need the camera's maker, which the lens does
  not hold, or be stored when the file is opened.
- **The lens's range from LensSpec** where Exif records none. It would
  serve those two public files.
- **Reading no Sony MakerNote at all**, as this record first had it.
  The focus point and the camera settings that only the MakerNote
  records need it.
- **Falling back on DateTimeDigitized or DateTime** for the capture
  time. Every sample has DateTimeOriginal, and IFD0's DateTime is the
  time of the last edit.
- **A separate label for an offset taken from WorldTime.** The files
  show that it is the same offset.
- **Reducing fractions when read, or floating-point values.** Both lose
  what the file recorded. A renamer would have to turn 0.003125 back
  into `1/320`.
- **Trimming only trailing spaces, with no length limit**, as other
  readers do. A leading space is padding too. The longest measured
  value has 65 bytes, so a text past 255 bytes is taken for damage,
  except a description or a comment, which are free text.
- **0x9400's frame number as a picture's place in a burst**, as this
  record had it at revision 11. It repeats Sony's plain 0xB04A, less
  one, on every file that holds both, and it cannot tell a picture
  taken alone from a burst's first frame.
- **Sony's internal serial number** as the serial number of bodies
  that write none in Exif. It is not Exif's serial number: the two are
  equal on none of the 20 files that hold both.
- **Nikon's ShotInfo for the firmware and the image area, and Sony's
  APS-C byte as the image area.** The firmware repeats Software.
  ShotInfo's image area, as ExifTool decodes it when run as a reader to
  compare with, contradicts the crop code on two of four Nikon files.
  Sony's byte is the APS-C menu setting, not the area captured: a file
  cropped to the APS-C width can hold 0.
- **A variant holding a code no table names** (an `Unknown(u16)`). A
  caller could do nothing with the number but print it, and every match
  would have to handle it. A code can be named later, without breaking
  callers, once its meaning is known by the rule above. The same holds for
  ExifTool's "bulb" program, which Exif does not define.
- **Sony's electronic front curtain setting alone as the shutter
  used.** It contradicts the enciphered record of the release, as
  ExifTool decodes it, on four of the 18 files that have one: the
  release was electronic with the setting on or off.
- **Sony's shutter words that are not zero as the mechanical shutter.**
  The electronic front curtain setting, on by default, starts most of
  those exposures electronically, and 0x9400's shutter type never says
  mechanical with it on.
- **Sony's zero shutter words alone read**, other words giving none.
  Most files would give no shutter, though the setting tells the two
  shutters apart.
- **Mapping Nikon's white balance texts by their first letters.** A
  text such as `COOL WHT FL` shows that they cannot be predicted.
- **Nikon's preset texts looked up in the table**, `PRESET1` to
  `PRESET4` as frames show them. The D3X writes `PRESET0`, and a slot is
  a number whatever it is, as a chosen color temperature is.
- **The fine-tuning signed as each maker signs it.** A viewer showing
  or comparing two files' shifts would need to know, for each maker,
  which way a positive value points.
- **Sony's 0x0112 as the fine-tuning**, the tag ExifTool's
  documentation names so. It records the kind of fluorescent lamp, and
  stays 0 when the photographer shifts the white balance.
- **Letting the MakerNote's color space overrule Exif's.** A rewritten
  JPEG can keep a stale one.
- **The authorship texts flat on the metadata, or split**, the artist
  and the copyright in a value and the description and the comment
  flat. Seven more getters would crowd a type whose other values are
  grouped. A split would put the answers to one question, who made the
  picture and what they wrote about it, in two places.
- **The names `Gps` and `Position`.** Exif says its GPS tags also hold
  positions from other satellite systems and from mobile networks
  (4.6.7). And the value holds more than a position: an altitude, a
  time, a direction and a datum.
- **Decimal degrees only, or no decimal degrees.** Degrees alone lose
  what the file records, and a floating-point value would keep the
  metadata from being compared and hashed. Fractions alone make every
  program that shows a map compute the same degrees.
- **A typed value for every GPS tag, or also for those cameras write**:
  the satellites, the status, the measure mode. No measured camera file
  writes most of the tags, and the rest describe the receiver rather
  than the picture. `CameraFile::entries` gives them all.
- **Reading the Unicode code as UTF-8, and text under the undefined
  code.** Exif defines the Unicode code as UTF-8 (Table 4), but no
  measured file shows what writers put there. Exif leaves the undefined
  code to the reader's locale (Table 5). Either reading would be a
  guess, and `CameraFile::entries` gives the bytes.
- **A placeholder given as recorded.** A viewer would show `SONY DSC`
  as the description of every picture those bodies took.
- **The 255-byte limit for every text, or a fixed 64 KiB for the free
  texts.** A program's description is ordinary text at any length, not
  damage. A second number beside the cap on any value would make a
  value readable one way and not the other.
- **The UTF-8 type for the new texts only, or for none.** Make and
  Model would be read by a different rule from Artist in the same IFD.
  With UTF-8 for none, a file that follows Exif 3.0 would lose its
  UTF-8 texts as damaged.
- **A redaction option.** raw-files gives what the file records. A
  program that hides a name or a place decides what to hide, as with
  `CameraFile::entries`.
- **The texts of Exif, XMP and IIM reconciled into one getter each**,
  by the Metadata Working Group's rule, or given both reconciled and
  apart. A reconciled value hides where it came from. The rule weighs
  IIM against XMP by an MD5 digest that raw-files would have to check.
  And a caller reconciles a sidecar with the file in any case.
- **The rating clamped into its range**, as the Metadata Working Group
  advises, **or a missing rating read as 0**, as XMP says. A clamped
  value is not what the file records, and a 0 nobody wrote would read
  as a choice.
- **The surface of the altitude named, or signed meters as a
  floating-point value.** Exif 3.0 changed the meaning of 0 and 1, and
  every measured file records 0 under an older GPS version. So a
  surface would be guessed from a version number. A floating-point
  value loses what the file records.
- **The photographer, the editor, the title and the owner left until a
  file records one.** The standard defines each as plainly as the
  artist, so a file could add nothing their reading needs. Their
  readers are checked on built files, since no measured file records
  one.
- **The owner with the authorship.** The owner is a fact about the
  body, set once in the camera and the same on every picture it takes,
  whoever takes it, as the serial number is. The photographer, the
  editor and the title are facts about the picture.
- **Codes named only from a standard or a frame shot in a known
  setting.** Most of Sony's codes would stay unnamed, and so would the
  AF-area and focus modes of bodies the project has no such frames of.
  Published documentation gives them, and the files agree.
- **The documentation's word for the versioned records alone**, not
  for single codes and not for AFInfo2's versions. A code would be
  named by one rule inside a record and by another beside it.
- **The capture settings grouped by topic**, inside the camera settings
  (focus, image quality) or beside them on the metadata. That is a
  second rule beside the settings' own, and one more level on every
  call. On the metadata, how the camera was set would be split over
  three values.
- **The AF-area mode left with the focus points, or given in both
  places.** Most files that name a mode give no focus point, and so
  would lose it. Of 200 public Nikon files whose record names a mode
  that a frame shot in a known setting confirms, 145 give no focus
  point.
  Two places are two values a caller's built metadata can make
  disagree.
- **Each maker's own names for the kinds of a capture setting, or a
  neutral kind with a second value for the finer one.** A caller would
  match per maker, and the types would grow with every generation of
  bodies; a second value is two getters for one setting.
- **Nikon's flash record at the versions frames confirm.** Its layout
  changes over a dozen versions, each needing frames of its own.
- **The flash from Exif's bits alone.** It gives no compensation and
  no unit, which plain tags record.
- **Nikon's compensation for an external unit from
  ExternalFlashExposureComp.** Files whose flash unit fired hold the
  camera's compensation in FlashExposureComp, and both tags can be set
  at once: the second is the unit's own setting, so reading it in the
  first one's place would mix two settings in one value.
- **Only the image area and raw size a file records.** A body that
  records neither would give none, though its sensor and its offer of
  raw sizes are published facts.
- **The table of bodies for the image area alone**, or left until
  every per-body table is decided. The raw size has the same gap, and
  the same evidence closes both.
- **1:1 or 16:9 as the image area of a Canon raw file** set to that ratio. Its
  picture is the whole sensor's, so the area would contradict the image size, and
  repeat the aspect crop.
- **Only the capture settings the first list of full metadata named**,
  without the release mode and bracketing. The same frames show them,
  and a second round would cost another shoot.
- **Every plain capture setting found**, Exif's SensitivityType,
  Nikon's program shift, exposure difference and ISO expansion, Sony's
  AF tracking among them. The work would double, and
  each is a named gap in the notes, with its count and why it waits.
- **Only the codes a measured file holds**, as this record had it
  before. Every named code would have met a real file. But the gaps
  would follow what happened to be shot and uploaded, and with no frame
  shot to fill them they would never close: a caller would get a mode
  on one file and `None` on the next for two codes of one list.
- **Every documented code, whatever the files hold.** A record version
  that no file holds would be read at offsets nothing has checked.
- **A record of its own for how the camera made its JPEG**, with or
  without the white balance and the color space moved into it. The line
  between capture and processing is not sharp: long exposure noise
  reduction changes the raw data, and Active D-Lighting the exposure.
  And it would be a second rule beside the settings' own.
- **Neutral words for the processing settings too**, with each maker's
  kinds folded into one list. Each setting is its maker's own design,
  and the steps do not correspond: a folded list would declare one
  maker's step equal to another's.
- **A getter for each maker's setting**, one for Active D-Lighting and
  one for the D-Range Optimizer. The getters would grow as makers times
  settings, each `None` on every other maker's file. A value for each
  thing grows with the settings alone, and a viewer shows a later
  maker's value without new code.
- **A variant named for the maker's setting**, such as
  `PictureStyle::PictureControl`, as before. Canon's would have been
  `PictureStyle::PictureStyle`. The variants of one enum would also follow no
  one rule, where `LensIdentifier`'s already name the maker.
- **The maker in front of every type and variant**, such as
  `NikonPictureControl`. The variant says the maker already.
- **Two variants for Sony's picture styles**, `SonyCreativeStyle` and
  `SonyCreativeLook`. A caller that asks which maker's style it has would match
  two variants for Sony, and one for any other maker.
- **A getter each for Canon's Auto Lighting Optimizer and Highlight tone
  priority**, and no Canon variant. `dynamic_range_optimization` would then be
  `None` on every Canon file.
- **A `bool` in Canon's variant of a lens correction.** Every other variant holds
  a type that gives its value's name in the maker's words.
- **Canon's MakerNote in a CR3 alone**, or only the records a CR3 has. A Canon
  JPEG would give no settings, or those that its body happens to share with the
  newer ones.
- **No getter for the crop of an aspect ratio**, with the ratio alone given. A
  viewer would have to guess where the crop lies.
- **The cropped size as the image size.** It would differ from Exif's size and
  from that of every picture in the file.
- **A CR3's image size from its raw track**, which has a rectangle for the
  picture. It has the same size on every file. But only a published description
  says what that rectangle is, where the standard says what Exif's size is.
- **A CR2's image size from Exif**, as a CR3's. The two places agree on every file.
  But SensorInfo's rectangle also says where the picture lies, and the image size
  is then always that of the raw image's crop.
- **SonyCrop as a Sony file's aspect ratio crop.** On some bodies it differs from
  the default crop by a few pixels with no ratio set, and nothing measured tells
  such a difference from a crop.
- **Other words for the shared values.** `dynamic_range` reads as a
  measurement of the sensor. `hdr` cannot name both the value and
  Nikon's own type. "Shading" also means the color shading across a
  sensor. `scene_mode` is Nikon's own word.
- **The Picture Control by its version's first two digits, or only at
  the versions of my own bodies.** A maker's program can be run on
  those bodies' files alone. The first would read a version at offsets
  that no file of it confirmed. The second would leave unread the
  three versions that only public files hold.
- **The adjustment kind and Quick sharp at their documented places in
  the 108-byte record.** Those two bytes hold the same values on every
  measured file, whatever the control.
- **One getter for Quick adjust and Quick sharp, or one type for the
  Creative Style and the Creative Look.** Each pair is two settings in
  the maker's manuals. Quick adjust heightens the whole control, and
  Quick sharp balances its three sharpening values. A Creative Look's
  default sharpness is 4, and a Creative Style's 0.
- **A style's name from a list of raw-files' own.** A name the
  photographer typed would be lost, and a list of names is another
  project's table
  ([ADR013](adr013-clean-room-and-third-party-code.md)). A list can be
  added beside the text later.
- **Exif's scene capture type alone, or Nikon's scene from a list of
  the texts measured.** A shot in an auto mode would have no mode. A
  list would hold only the scenes that happened to be shot.
- **Sony's scene code 0 as a scene, or its auto modes as none.** With
  the first, a Sony file would always have a scene, and a Nikon file
  under the same modes never. With the second, a Nikon shot in an auto
  mode would have a value and a Sony one none.
- **Sony's high ISO noise reduction from a JPEG alone, or as recorded
  in a raw file.** Some bodies' raw files hold a step, which would be
  lost. And a raw file's 0 would say off beside a JPEG of the same shot
  that says normal.
- **Nikon's `OFF` as long exposure noise reduction off.** It stands on
  every short exposure of a camera set to on. Read as off only above
  one second, it would rest on a threshold from the manual, and fail
  where the camera skipped the reduction.
- **Sony's lens corrections from the raw SubIFD's codes.** A JPEG has
  none of them. And they say what a raw developer may apply, with a
  state of their own for "no parameters" under a setting of auto.
- **Every plain processing value found.** Most are off on every
  measured file, and each is a named gap in the notes, with its count.
- **Two shapes for the menu settings**: 0x004E as recorded, and the
  menu block's settings as typed getters. A caller would read one
  setting two ways, by the body.
- **Typed getters alone for the menu settings.** Each of the 203 tags
  the documentation gives 0x004E would need a getter of its own, and
  most have no caller.
- **The file's own key for the list**, 0x004E's tag or the block's
  byte. The two places share neither.
- **The place on the list, not on each setting.** An empty list would
  have no place, a setting taken out of its list would lose what its
  number means, and two unnamed numbers of two places would be equal.
- **No place, the camera's model telling it.** A caller would match on
  models, and that a body records its settings in one place rests on
  the files measured, not on the code.
- **One count for both places.** 0x004E has no single count either:
  its codes differ by body. And a code no guide names cannot be
  mapped.
- **The first or the last of two values a record gives one setting.**
  Each D780 file records its HDMI output's bit depth as a code off the
  list and then as one on it. Neither can be checked.
- **Auto ISO's bounds as typed values beside diffraction
  compensation.** Sony's are not read, so one maker would fill the
  getters.

## Consequences

- Damaged metadata never costs the file or its previews, and a damaged
  field never costs the others.
- Opening a file reads a little more than its structure alone, close
  to what that already reads, and nothing more is read later for the
  metadata.
- Most Sony bodies write no serial number in the Exif tags, so theirs
  stays `None`.
- On the Nikon bodies from the D300 to the D810, the offset from UTC
  rests on WorldTime meaning there what it means on later bodies. If
  one of them recorded a home zone instead, pictures taken while
  traveling would get a wrong offset. No sample can show it, since
  those bodies write no Exif offset to compare with.
- On a body without a recorded crop, the image size includes the
  border pixels. A caller cannot tell such a size from a recorded one.
- The image size counts stored pixels. On a Nikon small raw, that can
  differ from the size the camera's menu names
  ([NEF notes §8.4](../formats/nef/makernote-and-metadata.md#84-image-dimensions)).
- The image size is the default crop, not the aspect ratio chosen in
  the camera. On a CR2 and a CR3, `aspect_crop` gives that ratio's rectangle. Two places
  that can record one are not read: Sony's SonyCrop and a DNG's DefaultUserCrop.
  So `None` does not say that the camera was set to no other ratio.
- Some maker-specific values enter the camera settings: a crop mode as
  the image area, the shutter, the raw size and the JPEG quality's
  steps. So do each maker's picture style and processing settings.
  Others, such as Sony's model ID, are not in the API, and can be added
  later without breaking it.
- DNG files, which use the same standard tags and the same default
  crop, will use the same reader. A new format fills the same
  `Metadata`.
- `DateTime` converts to other crates' date types only through its
  getters, until a caller needs a conversion feature.
- A viewer gets most of the camera's settings from the NEF, ARW and
  JPEG files of the bodies checked. What only an enciphered block
  records is `None` on a body whose files do not check it. So is what
  an older body does not record.
  The notes list both by body
  ([NEF notes §8.7](../formats/nef/makernote-and-metadata.md#87-camera-settings),
  [ARW notes §9.7](../formats/arw/makernote-and-metadata.md#97-camera-settings)).
- Nikon's table of white balance texts grows only from measured files.
  A text not in it yet gives way to Exif's white balance, which says
  only auto or the kind of light, and never to a guess from its
  letters.
- Codes that a later body or a later Exif adds give `None` until they
  are named, which adds to the types without breaking them.
- A code named from published documentation, where the files agree, can
  still be wrong where no file contradicts it. The notes mark which
  codes files hold and which are documented only. A frame shot in a
  known setting can later confirm or correct each of them.
- A code that is documented only is checked on files built in the
  tests, and on nothing else: if its documented meaning is wrong,
  nothing shows it until a file holds it.
- Some settings stay `None`:
  - Sony's AF micro adjustment, which no file can check, and its ISO
    setting beyond whether ISO is automatic, a copy of Exif's ISO;
  - a code of a list, or a record version, of which no measured file
    holds anything;
  - a code a measured value contradicts;
  - a documented kind that no neutral word fits;
  - what the documentation leaves unsaid.
- For the picture style and the six values like it, a caller matches
  on the value to reach a maker's kinds. To label the value, a caller
  reads the maker's word for the setting.
- Each new maker adds a variant and a type to these values.
- A setting one maker alone has becomes an enum when a second maker
  has one, which breaks its getter. Canon's chromatic aberration correction
  did so to Sony's compensation.
- A value printed for debugging names the maker and no longer the setting, so
  `Some(Sony(Auto))` can be more than one of them.
- Canon's custom functions, which are menu settings, are in
  `CameraFile::entries` alone.
- A Picture Control of a version no measured file holds gives no
  picture style, until a file shows which layout it takes.
- A caller compares a style's name, and Nikon's scene mode, as text,
  and cannot match on them.
- A body that records its menu settings in neither place, or at a
  firmware not measured, gives an empty list. A caller compares two
  files' settings by the value's name: the number is each place's own.
- A Nikon file never says that long exposure noise reduction was off, nor does
  that of a Canon body that records it in FileInfo.
  A Sony raw file never says that high ISO noise reduction was.
- Some processing values stay `None`, each a named gap in the notes
  ([NEF notes §12.5](../formats/nef/makernote-and-metadata.md#125-what-the-view-leaves-out),
  [ARW notes §14.5](../formats/arw/makernote-and-metadata.md#145-what-the-view-leaves-out)):
  - Nikon's diffraction compensation, on the bodies and firmware whose
    menu block is not read;
  - Sony's zone matching, which is 0 on every measured file;
  - the plain values this record does not list, such as Nikon's
    multiple exposure and Sony's picture effect.
- A caller cannot tell an image area or raw size the table of bodies
  gave from one the file recorded. A large raw size then also means a
  body that offers no other.
- The AF-area mode moves from `FocusPoints` to the camera settings,
  `FocusPoints::area_mode` is removed, and a caller that read it there
  changes.
- The software names the camera's firmware or the program that last
  wrote the file. A caller cannot tell which without reading the text.
- A comment under the JIS, Unicode or undefined code is `None`, and
  `CameraFile::entries` gives its bytes. No measured file has text under
  one.
- The GPS tags not read, such as the satellites, the status and the
  measure mode, stay in `CameraFile::entries`
  ([NEF notes §8.9](../formats/nef/makernote-and-metadata.md#89-location),
  [ARW notes §9.9](../formats/arw/makernote-and-metadata.md#99-location)).
- Which surface an altitude is measured from is not given. A GPS IFD
  without a sound position gives no time, altitude, direction or datum,
  even where it records them, as a Sony file without a fix records its
  datum.
- A text that only IFD1, IFD2 or a MakerNote holds gives none. No
  measured file holds one there and not in IFD0.
- The photographer, the editor, the title and the owner are read by
  the standard's text alone, and checked on built files only, until a
  file records one.
- A placeholder that another body writes is given as a description
  until a measured file shows it and the list gains it.
- A caller that wants one creator, copyright notice or description
  reconciles Exif's text with XMP's and IIM's values itself.
- A truncated date created is `None` until a file shows one.
- A program that shows these values shows people's names and the
  places they were. raw-files leaves what to show to it.
