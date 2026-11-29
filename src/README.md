Reads the portal address and the galaxy from a No Man's Sky screenshot.

`read` takes the bytes of a picture file and returns a `Reading`: the
portal address as twelve hex digits, such as `217EB09D79D7`, and the
galaxy's English name, such as `Euclid`.

```rust,no_run
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("portal.jpg")?;
    let reading = nms_glyph_reader::read(&bytes)?;
    match (reading.address, reading.galaxy) {
        (Some(address), Some(galaxy)) => println!("{address} in {galaxy}"),
        (Some(address), None) => println!("{address}, galaxy unknown"),
        (None, _) => println!("no address"),
    }
    Ok(())
}
```

# What it reads

- **The address**: twelve portal glyphs in a row, wherever they are on the
  screen. A small neural net reads each glyph.
- **The galaxy**: the line the game's photo mode prints under the glyphs. All
  256 names are recognised in English, and the five named galaxies (Euclid,
  Hilbert Dimension, Calypso, Hesperius Dimension, Hyades) also in nine other
  languages. The answer is always the English name.
- **Where they are**: `glyphs_area` and `galaxy_area` give the rectangle of the
  glyph row and of the galaxy name in the picture, to show or crop them.
- **Pictures**: JPEG, PNG, GIF (the first frame) and WebP, up to 50 megapixels.
  EXIF orientation is applied. A picture under 200 pixels both ways reads
  nothing.

# Accuracy

How often the address and the galaxy are read right, measured on screenshots
from Reddit posts: the README's
[Accuracy section](https://github.com/imurashka/nms-glyph-reader#accuracy).

# Performance

Two calls take longer than the rest: the first one that finds glyphs, which draws the galaxy
names once, and one on a picture without an address the reader accepts, which
searches the picture again for glyphs lighter or darker than what is around
them. `read` keeps no state between calls besides those drawn names (about
5 MB), and can be called from several threads at once.

# Building

The crate is pure Rust.

# Command line

The crate is also an app: `cargo install nms-glyph-reader`. Ready builds are
on the [releases page](https://github.com/imurashka/nms-glyph-reader/releases).
How to run the app and its output formats: the
[Usage section](https://github.com/imurashka/nms-glyph-reader#usage).

How the reader works and how its net is trained: the
[README](https://github.com/imurashka/nms-glyph-reader#readme).
