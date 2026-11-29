use std::collections::HashSet;

use image::RgbImage;

use crate::net::cell::normalise;
use crate::picture::decode;
use crate::steps::rows;
use crate::steps::shapes::{self, Ink};
use crate::{Error, Reading};

pub use crate::net::cell::SIDE;
pub use crate::net::{Dense, NOT_GLYPH, Net, embedded, softmax};
pub use crate::picture::decode::picture;
pub use crate::steps::rows::GLYPHS;

pub fn read_with(bytes: &[u8], net: &Net) -> Result<Reading, Error> {
    crate::read_with(bytes, net)
}

pub fn glyph_rows(picture: &RgbImage) -> Option<(String, Vec<Vec<Vec<f32>>>)> {
    let glyphs = crate::find_glyphs(picture, embedded())?;
    let rows = glyphs
        .voters
        .iter()
        .filter_map(|cells| cells.iter().map(normalise).collect())
        .collect();
    Some((glyphs.text, rows))
}

pub fn every_row_cells(picture: &RgbImage) -> Vec<Vec<f32>> {
    let layers = shapes::cut(picture, &shapes::ALL);
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (layer, rows) in layers.iter().zip(rows::find(&layers)) {
        for cell in rows.iter().flat_map(|row| &row.cells) {
            if seen.insert((layer.scale.to_bits(), layer.ink, *cell)) {
                out.extend(normalise(&layer.mask.crop(cell)));
            }
        }
    }
    out
}

pub fn shape_cells(picture: &RgbImage, levels: &[u8]) -> Vec<Vec<f32>> {
    let shrunk = decode::shrunk(picture);
    let view = shrunk.as_ref().unwrap_or(picture);
    let inks: Vec<Ink> = levels.iter().map(|&level| Ink::Above(level)).collect();
    let mut out = Vec::new();
    for layer in shapes::cut_view(view, 1.0, &inks) {
        for shape in layer.shapes.iter().filter(|shape| rows::glyph_sized(shape)) {
            out.extend(normalise(&layer.mask.crop(shape)));
        }
    }
    out
}
