use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{FontDb, FontStyle};

use super::*;
use crate::frames::skips::SkipKind;

fn face(font: &SynthFont) -> Face {
    let mut db = FontDb::empty();
    assert_eq!(db.add_font_data(font.build()).added, 1);
    db.pick(&font.family, FontStyle::default())
}

fn letters() -> Face {
    face(&SynthFont::new("Sheet").chars("AB ", 800))
}

/// The columns of cell `cell`, counted from its left edge, that hold a pixel with ink.
fn ink_columns(picture: &Rendered, side: u32, cell: u32) -> Vec<u32> {
    let has_ink = |x: u32| (0..picture.height).any(|y| picture.rgba_premul[((y * picture.width + x) * 4 + 3) as usize] != 0);
    (0..side).filter(|x| has_ink(cell * side + x)).collect()
}

#[test]
fn a_cell_holds_ink_only_where_its_face_has_a_glyph_to_draw() {
    let face = letters();
    let cells = [('A', face.clone()), ('B', face.clone()), (' ', face.clone()), ('Z', face)];
    let picture = glyph_sheet(&cells, 48, 32.0);
    assert_eq!((picture.width, picture.height), (192, 48));
    assert!(picture.skipped.is_empty());
    assert!(!ink_columns(&picture, 48, 0).is_empty() && !ink_columns(&picture, 48, 1).is_empty());
    assert_eq!(ink_columns(&picture, 48, 2), [0u32; 0]);
    assert_eq!(ink_columns(&picture, 48, 3), [0u32; 0]);
    assert!(picture.rgba_premul.chunks(4).all(|p| p[..3] == [0, 0, 0]), "black on nothing");
}

#[test]
fn an_em_wide_glyph_is_whole_and_stands_in_the_middle_of_its_cell() {
    // The synth box glyph is three quarters of its advance wide: an advance of 1,334 makes it one em.
    let wide = face(&SynthFont::new("Wide").chars("W", 1334));
    let picture = glyph_sheet(&[('W', wide)], 64, 48.0);
    let columns = ink_columns(&picture, 64, 0);
    let (left, right) = (columns[0], columns[columns.len() - 1]);
    assert!((47..=49).contains(&(right - left + 1)), "{left}..={right}");
    assert!(left.abs_diff(63 - right) <= 1, "{left}..={right}");
}

#[test]
fn a_glyph_wider_than_its_cell_is_made_to_fit_it() {
    let wide = face(&SynthFont::new("Wider").chars("W", 4000));
    let picture = glyph_sheet(&[('W', wide.clone()), (' ', wide)], 32, 24.0);
    assert!(ink_columns(&picture, 32, 1).is_empty(), "nothing runs into the next cell");
    assert!(ink_columns(&picture, 32, 0).len() >= 31);
}

#[test]
fn sixty_four_cells_at_twice_the_size_are_drawn_whole() {
    let face = letters();
    let cells: Vec<(char, Face)> = (0..64).map(|_| ('A', face.clone())).collect();
    let picture = glyph_sheet(&cells, 128, 96.0);
    assert_eq!((picture.width, picture.height), (8192, 128));
    assert!(picture.skipped.is_empty());
    assert!(!ink_columns(&picture, 128, 63).is_empty());
}

#[test]
fn a_face_whose_outlines_cannot_be_read_leaves_its_cell_empty() {
    let mut broken = SynthFont::new("Broken").chars("A", 800);
    broken.omit_outlines = true;
    let picture = glyph_sheet(&[('A', face(&broken)), ('A', letters())], 48, 32.0);
    assert_eq!((picture.width, picture.height), (96, 48));
    assert!(ink_columns(&picture, 48, 0).is_empty());
    assert!(!ink_columns(&picture, 48, 1).is_empty());
}

#[test]
fn a_sheet_past_its_limits_is_refused_and_draws_nothing() {
    let face = letters();
    let row = |n: usize| (0..n).map(|_| ('A', face.clone())).collect::<Vec<_>>();
    for (cells, side, size) in [
        (row(0), 32, 24.0),
        (row(65), 32, 24.0),
        (row(1), 0, 24.0),
        (row(64), 257, 24.0),
        (row(1), 32, f64::NAN),
        (row(1), 32, -1.0),
        (row(1), 32, 1e9),
    ] {
        let picture = glyph_sheet(&cells, side, size);
        assert_eq!(picture.count(SkipKind::ViewRefused), 1, "{} cells, side {side}, size {size}", cells.len());
        assert!(picture.rgba_premul.is_empty() && picture.width == 0);
    }
}
