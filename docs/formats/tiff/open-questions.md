# TIFF pictures: open questions

What the [TIFF notes](README.md) do not yet settle. Part 1 lists facts
that files can establish. Part 2 lists sources that were not read. Part
3 lists questions already settled. Each item names the page it affects.

## 1. Facts to establish from files

- **The D810 file through raw-files.** Its directories were read by a
  script, and raw-files did not open it
  ([container-and-metadata.md, section 1.3](container-and-metadata.md#13-one-file-a-d810-wrote)).
  By what was written down of them, the four points take it for a
  picture, but its SamplesPerPixel was not written down. Opening the
  file with raw-files would settle it, and show which of its MakerNote's
  60 entries the Nikon reader reads. **[I]**
- **A body older than the D810.** Nikon's manual says the D300S writes
  a TIFF picture, and how large it is. How the D300S lays the file out
  is not known from a file, nor is it for the D3, the D300 or any other
  Nikon body. **[P]** **[I]**
- **A Sony body, or any other maker's.** No TIFF picture of a camera
  that is not a Nikon was read. Whether any carries the Make `SONY` is
  not known. **[I]**
- **A picture in YCbCr.** The standard defines one, and no file read
  holds one. The four points take it for a picture by its
  PhotometricInterpretation alone, and its picture is no preview
  ([container-and-metadata.md, section 4.2](container-and-metadata.md#42-what-the-rule-leaves-out)).
  A camera's file in YCbCr would say whether converting it is worth a
  preview. **[P]** **[I]**
- **A picture in more than one strip from a camera.** The standard's
  sample has 96 strips, one after the other, and the D810 file one.
  Whether a camera ever leaves a gap between strips, or lists them out
  of order, which costs the picture's preview, is not known from a
  file. **[P]** **[F]** **[I]**
- **Size tags in a camera's picture.** The standard says an
  uncompressed file has neither PixelXDimension nor PixelYDimension,
  and the D810 file has neither. A camera that writes them with another
  size than the picture's would have its file refused. **[P]** **[F]**
  **[I]**
- **An editor's export.** Five of my own, 16-bit and uncompressed, went
  through the four points by a script, and are pictures
  ([container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement)).
  Adobe Photoshop's exports in CMYK and grayscale, with no Make, pass
  point 2 by the script too. An editor's export of 32 bits, with extra
  samples or in tiles was not measured. Whether editors keep a camera's size tags
  after scaling a picture is not measured. **[F]** **[I]**
- **A raw format that passes all four points.** None of the 1,084
  public files does
  ([container-and-metadata.md, section 2.5](container-and-metadata.md#25-what-the-points-do-not-see)).
  The ORF files of raw.pixls.us would, but for their header's number,
  which is not 42. A raw file of a format not among them might. **[F]**
  **[I]**

## 2. Sources not consulted

- The manuals of the other Nikon bodies that write a TIFF picture, and
  of any other maker's.
- The earlier editions of Exif (2.32, 3.0). The pages cite the edition
  listed in [licenses-and-references.md](licenses-and-references.md).
- DCF (CIPA DC-009), for what it says of a `.TIF` file in a camera's
  folders.
- The ICC profile specification, for the profile a D300S embeds in a
  TIFF taken in Adobe RGB.

## 3. Questions settled by files or a decision

- **A TIFF picture opens as a format of its own**, `Format::Tiff`, with
  the metadata and the previews of a JPEG
  ([container-and-metadata.md, section 3](container-and-metadata.md#3-what-raw-files-reads);
  [#302](https://github.com/kuolas/raw-files/issues/302)).
- **A TIFF picture is not a NEF or an ARW.** A NEF or an ARW is claimed
  only when the four points say the file is no picture
  ([container-and-metadata.md, section 2](container-and-metadata.md#2-how-a-picture-is-told-from-a-raw-file);
  [#301](https://github.com/kuolas/raw-files/issues/301)).
- **An editor's export in grayscale, CMYK, of 32 bits, with extra
  samples or in tiles is a picture**, but for grayscale in tiles. A file
  whose first IFD is in tiles is no NEF or ARW
  ([container-and-metadata.md, section 2.2](container-and-metadata.md#22-the-four-points);
  [#314](https://github.com/kuolas/raw-files/issues/314)).
- **Any maker's picture, not Nikon's and Sony's alone.** The four
  points name no maker, so that a TIFF picture can open whatever its
  Make, as a JPEG does
  ([#302](https://github.com/kuolas/raw-files/issues/302)).
- **A TIFF picture's pixels are previews.** The picture and the
  thumbnail are offered as the pixels the file stores,
  `PreviewFormat::Rgb8`, when each is 8-bit RGB with each pixel's
  samples together, in one run of strips
  ([container-and-metadata.md, section 4](container-and-metadata.md#4-pixels-as-previews);
  [#302](https://github.com/kuolas/raw-files/issues/302)).
- **A file's name does not decide.** 14 public raw files that pass the
  first two points are named `.tif`
  ([container-and-metadata.md, section 2.4](container-and-metadata.md#24-the-measurement)).
  **[F]**
