# The README's pictures

The logo at the top of the [root README](../../README.md).

| File | What it shows |
|---|---|
| `logo.svg` | A sensor's color filter tile, red, green, green and blue, under glass inside the brackets of an autofocus area |

The README shows `logo.svg` by its full URL on `master`, not by a path
in the repository. A relative path does not resolve on the crate's
docs.rs page. The API documentation on docs.rs shows it the same way.
So the file keeps its name and place. A release's README, and a
branch's, show the file as it is on `master`.
