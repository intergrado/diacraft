//! The strip's layout: where each control of the two bands and Styles stands.

use egui::{Rect, Vec2, pos2, vec2};

use crate::ribbon::controls::row_item_width;
use crate::ribbon::mini_strip::{Band, Place};

/// The height of a button, in logical pixels: two bands of them, the pixels between and the frame of 5 round them make a strip 66 high, for a mouse and a finger alike.
pub(super) const BUTTON: f32 = 27.0;

/// The pixels between two buttons, and between the two bands.
pub(super) const GAP: f32 = 2.0;

/// The width of Styles, the large button at the right: its name under its picture.
const STYLES_WIDTH: f32 = 48.0;

/// A control of the strip and where it stands, from the strip's top left corner.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
    /// Its place in the table of the strip's controls.
    pub at: usize,
    pub rect: Rect,
    /// Styles: the one control as tall as both bands.
    pub tall: bool,
}

/// The places of the strip's controls, in the table's order, and the size of what they fill.
pub(super) struct Layout {
    pub cells: Vec<Cell>,
    pub size: Vec2,
}

/// The layout of `strip`: its top band and its bottom band from the left, with [`GAP`] between buttons, and Styles at the right of the wider band as tall as both.
pub(super) fn layout(strip: &[Place]) -> Layout {
    let widths: Vec<f32> = strip.iter().map(|place| row_item_width(&place.ctl)).collect();
    let band_width = |band: Band| {
        let wanted: Vec<f32> = strip.iter().zip(&widths).filter(|(place, _)| place.band == band).map(|(_, width)| *width).collect();
        (wanted.iter().sum::<f32>() + GAP * wanted.len().saturating_sub(1) as f32).max(0.0)
    };
    let bands = band_width(Band::Top).max(band_width(Band::Bottom));
    let height = 2.0 * BUTTON + GAP;
    let mut x = [0.0_f32; 2];
    let mut cells = Vec::with_capacity(strip.len());
    let mut tall = false;
    for (at, (place, width)) in strip.iter().zip(&widths).enumerate() {
        let row = match place.band {
            Band::Top => 0,
            Band::Bottom => 1,
            Band::Tall => {
                tall = true;
                cells.push(Cell { at, rect: Rect::from_min_size(pos2(bands + GAP, 0.0), vec2(STYLES_WIDTH, height)), tall: true });
                continue;
            }
        };
        let rect = Rect::from_min_size(pos2(x[row], row as f32 * (BUTTON + GAP)), vec2(*width, BUTTON));
        x[row] += width + GAP;
        cells.push(Cell { at, rect, tall: false });
    }
    let width = if tall { bands + GAP + STYLES_WIDTH } else { bands };
    Layout { cells, size: vec2(width, height) }
}
