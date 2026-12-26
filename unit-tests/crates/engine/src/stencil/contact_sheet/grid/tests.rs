use super::{Grid, size_for};
use crate::stencil::contact_sheet::SheetOptions;

#[test]
fn a_tile_at_the_default_size_has_two_lines_of_a_name_under_it() {
    let options = SheetOptions::default();
    let grid = Grid::of(10, &options);
    assert_eq!(grid.tile_at(0), (0, 0, 96));
    assert_eq!(grid.name_at(0), (0, 96, 96, 33), "two lines of 14.4 pixels and a gap of 4");
    assert_eq!(grid.tile_at(9), (96, 129, 96), "the tenth of eight a row is the second of the second row");
    assert_eq!(size_for(10, &options), (768, 258));
}

#[test]
fn a_sheet_without_names_has_square_cells_and_a_scale_makes_every_pixel_more() {
    let options = SheetOptions { columns: 4, tile: 32, names: false, scale: 3.0, ..SheetOptions::default() };
    assert_eq!(size_for(5, &options), (384, 192));
}

#[test]
fn a_size_past_a_number_is_held_at_the_most() {
    let options = SheetOptions { columns: u32::MAX, tile: u32::MAX, scale: f64::MAX, ..SheetOptions::default() };
    assert_eq!(size_for(usize::MAX, &options).0, u32::MAX);
}
