# The README's pictures

The logo and the picture at the top of the [root README](../../README.md).
Where this page says *I*, it is me, Alvaro Kuolas, who maintains
raw-files.

| File | What it shows |
|---|---|
| `logo.svg` | A sensor's color filter tile, red, green, green and blue, under glass inside the brackets of an autofocus area |
| `hero.webp` | An airliner I photographed with my Nikon Z 9, with what raw-files reads about that frame |

The README shows both files by their full URL on `master`, not by a
path in the repository. A relative path does not resolve on the crate's
docs.rs page. The API documentation on docs.rs shows `logo.svg` the same
way. So both files keep their names and places. A release's README, and
a branch's, show the files as they are on `master`.

## How the hero was made

The hero shows one frame in two files: the NEF my Z 9 wrote, and the
JPEG I developed from it.

- **The picture** and the thumbnail behind it are the two previews
  raw-files reads in the JPEG.
- **The focus area** is the one raw-files reads in the NEF. This
  export kept none.
- **The crop.** The JPEG is the NEF's frame cut to 6880 pixels wide,
  790 pixels in from its left edge, at full height and scale. I
  measured that by matching the two pictures. raw-files reads the
  area's center at 4614, 2807 in the NEF's 8256 × 5504 frame. So the
  brackets are centered at 3824, 2807 in the JPEG.
- **The magnifier** shows the focus area closer, from the JPEG's own
  pixels.
- **The panel** gives the values raw-files reads in the NEF. Its last
  line gives the focus area's size and whether the camera confirmed
  focus. The crop changes neither.

A short script outside the repository drew the cards, the panel and the
magnifier from those values. The hero is 1600 × 640 pixels, with a
transparent background, saved as WebP at quality 88.

## The airliner

I photographed the airliner from the ground as it flew over. Its name
and livery are the airline's, ITA Airways. raw-files is not affiliated
with, endorsed by or sponsored by the airline.
