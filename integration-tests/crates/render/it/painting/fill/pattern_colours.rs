//! The colors of a fill pattern come from the shape that wears it: black marks take the second color (`FillBkgnd`), white fills the first (`FillForegnd`), each with its own
//! transparency, and every other color stays the pattern's own.

use diacraft_doc::Document;
use diacraft_render::{Renderer, SkipKind};
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};

use super::custom_patterns::with_masters;
use crate::support::*;

const YELLOW: (u8, u8, u8) = (255, 255, 0);
const BLUE: (u8, u8, u8) = (0, 0, 255);
const WHITE: (u8, u8, u8) = (255, 255, 255);
const GRAY: (u8, u8, u8) = (128, 128, 128);
const GREEN: (u8, u8, u8) = (0, 176, 80);

/// The left edges of the four squares of a row of [`eight`], in inches from the tile's corner.
const COLUMNS: [f64; 4] = [0.025, 0.275, 0.525, 0.775];
/// The lower edges of the two rows of squares.
const ROWS: [f64; 2] = [0.1, 0.55];
const SIDE: f64 = 0.2;

/// A square of the tile, filled with `color` and with no line.
fn filled(id: u32, column: usize, color: &str) -> ShapeBuilder {
    rect(id, COLUMNS[column], ROWS[0], SIDE, SIDE).cell("FillPattern", "1").cell("FillForegnd", color).cell("LinePattern", "0")
}

/// A square of the tile that draws its outline alone, 0.04 inch wide, in `color`.
fn outlined(id: u32, column: usize, color: &str) -> ShapeBuilder {
    rect(id, COLUMNS[column], ROWS[1], SIDE, SIDE)
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineColor", color)
        .cell("LineWeight", "0.04")
}

/// The pattern `Eight`: one group of eight squares, black, white, gray and green filled below, and the same four as outlines above, in a tile of 1 by 1 inch.
fn eight() -> MasterBuilder {
    let mut group = shape_at(10, 0.0, 0.0, 1.0, 1.0).group();
    for (i, color) in ["#000000", "#FFFFFF", "#808080", "#00B050"].iter().enumerate() {
        let id = u32::try_from(i).unwrap();
        group = group.child(filled(11 + id, i, color)).child(outlined(21 + id, i, color));
    }
    MasterBuilder::new().name("Eight").cell("PageWidth", "1").cell("PageHeight", "1").cell("PageScale", "1").cell("DrawingScale", "1").shape(group)
}

/// A square of 2 by 2 inches at `(x, y)`, yellow first and blue second, that wears the pattern `name`.
fn wearing(id: u32, name: &str, x: f64, y: f64) -> ShapeBuilder {
    rect(id, x, y, 2.0, 2.0)
        .formula("FillPattern", &format!("USE(\"{name}\")"), "254")
        .cell("FillForegnd", "#FFFF00")
        .cell("FillBkgnd", "#0000FF")
        .cell("LinePattern", "0")
}

/// The middle of the filled square `column` of the first tile of a shape at `(x, y)`.
fn fill_at(x: f64, y: f64, column: usize) -> (f64, f64) {
    (x + COLUMNS[column] + SIDE / 2.0, y + ROWS[0] + SIDE / 2.0)
}

/// The left edge of the outline `column` of the first tile.
fn line_at(x: f64, y: f64, column: usize) -> (f64, f64) {
    (x + COLUMNS[column], y + ROWS[1] + SIDE / 2.0)
}

/// Draws the page of `doc` at 200 pixels to the inch, which holds a line 0.04 inch wide.
fn draw_fine(renderer: &mut Renderer, doc: &Document) -> Pic {
    let view = diacraft_render::View::fit_page(doc, 1, 200.0).expect("the page has a size");
    let r = renderer.render(doc, 1, &view);
    Pic { r, ppi: 200.0, page_h: f64::from(view.height) / 200.0 }
}

fn fine(doc: &Document) -> Pic {
    draw_fine(&mut untimed(), doc)
}

#[track_caller]
fn shows(pic: &Pic, at: (f64, f64), want: (u8, u8, u8), what: &str) {
    assert!(pic.is(at.0, at.1, want, 4), "{what} at {at:?}: {:?} and not {want:?}", pic.at(at.0, at.1));
}

/// What the eight squares of the first tile of a shape at `(x, y)` show: the four filled (black, white, gray, green) and the four outlines (the same).
#[track_caller]
fn eight_show(pic: &Pic, (x, y): (f64, f64), fills: [(u8, u8, u8); 4], lines: [(u8, u8, u8); 4]) {
    for (i, want) in fills.into_iter().enumerate() {
        shows(pic, fill_at(x, y, i), want, &format!("filled square {i}"));
    }
    for (i, want) in lines.into_iter().enumerate() {
        shows(pic, line_at(x, y, i), want, &format!("outline {i}"));
    }
}

fn one(shape: ShapeBuilder) -> Document {
    with_masters(page(4.0, 4.0).shape(shape), vec![(eight(), 4)])
}

#[test]
fn black_takes_the_second_color_white_in_a_fill_the_first_and_every_other_color_stays() {
    let pic = fine(&one(wearing(1, "Eight", 1.0, 1.0)));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    eight_show(&pic, (1.0, 1.0), [BLUE, YELLOW, GRAY, GREEN], [BLUE, WHITE, GRAY, GREEN]);
    shows(&pic, (1.0 + 0.02, 1.0 + 0.45), WHITE, "nothing is painted between the squares");
}

#[test]
fn each_color_takes_its_own_transparency_and_the_others_are_not_paler() {
    let both = fine(&one(wearing(1, "Eight", 1.0, 1.0).cell("FillForegndTrans", "0.5").cell("FillBkgndTrans", "0.5")));
    eight_show(&both, (1.0, 1.0), [(128, 128, 255), (255, 255, 128), GRAY, GREEN], [(128, 128, 255), WHITE, GRAY, GREEN]);
    let first = fine(&one(wearing(1, "Eight", 1.0, 1.0).cell("FillForegndTrans", "0.5")));
    eight_show(&first, (1.0, 1.0), [BLUE, (255, 255, 128), GRAY, GREEN], [BLUE, WHITE, GRAY, GREEN]);
    let second = fine(&one(wearing(1, "Eight", 1.0, 1.0).cell("FillBkgndTrans", "0.5")));
    eight_show(&second, (1.0, 1.0), [(128, 128, 255), YELLOW, GRAY, GREEN], [(128, 128, 255), WHITE, GRAY, GREEN]);
}

#[test]
fn one_centred_copy_goes_by_the_same_rule() {
    let doc = with_masters(page(4.0, 4.0).shape(wearing(1, "Eight", 1.0, 1.0).cell("FillBkgndTrans", "0.5")), vec![(eight(), 4 | 0x1000)]);
    let pic = fine(&doc);
    // The one copy's middle is the middle of the shape, so its corner is half an inch in.
    eight_show(&pic, (1.5, 1.5), [(128, 128, 255), YELLOW, GRAY, GREEN], [(128, 128, 255), WHITE, GRAY, GREEN]);
}

/// Two black lines that cross: each is laid over the other, as strokes are.
#[test]
fn two_black_strokes_that_cross_are_laid_over_one_another() {
    let line = |id: u32, x1: f64, y1: f64, x2: f64, y2: f64| {
        with_geometry(shape_at(id, 0.0, 0.0, 1.0, 1.0), &[("MoveTo", &[("X", x1), ("Y", y1)]), ("LineTo", &[("X", x2), ("Y", y2)])])
            .cell("FillPattern", "0")
            .cell("LinePattern", "1")
            .cell("LineColor", "#000000")
            .cell("LineWeight", "0.1")
    };
    let cross = MasterBuilder::new()
        .name("Cross")
        .cell("PageWidth", "1")
        .cell("PageHeight", "1")
        .shape(shape_at(10, 0.0, 0.0, 1.0, 1.0).group().child(line(11, 0.0, 0.5, 1.0, 0.5)).child(line(12, 0.5, 0.0, 0.5, 1.0)));
    let doc = with_masters(page(4.0, 4.0).shape(wearing(1, "Cross", 1.0, 1.0).cell("FillBkgndTrans", "0.5")), vec![(cross, 4)]);
    let pic = fine(&doc);
    shows(&pic, (1.25, 1.5), (128, 128, 255), "one stroke");
    shows(&pic, (1.5, 1.5), (64, 64, 255), "two strokes");
}

#[test]
fn a_color_that_a_shape_of_the_pattern_inherits_counts_and_so_do_a_gradients_first_stop_and_a_hatchs_marks() {
    // The root style's fill is white, and its line black.
    let inherited = rect(5, 0.1, 0.1, 0.3, 0.3).cell("FillPattern", "1").cell("LinePattern", "0");
    let inherited_line = rect(6, 0.6, 0.1, 0.3, 0.3).cell("FillPattern", "0").cell("LineWeight", "0.04");
    let gradient = rect(7, 0.1, 0.6, 0.3, 0.3)
        .cell("FillPattern", "1")
        .cell("FillGradientEnabled", "1")
        .cell("LinePattern", "0")
        .row_cell("FillGradient", None, diacraft_doc::RowKey::Ix(0), "GradientStopColor", "#000000")
        .row_cell("FillGradient", None, diacraft_doc::RowKey::Ix(0), "GradientStopPosition", "0")
        .row_cell("FillGradient", None, diacraft_doc::RowKey::Ix(1), "GradientStopColor", "#00B050")
        .row_cell("FillGradient", None, diacraft_doc::RowKey::Ix(1), "GradientStopPosition", "1");
    let hatch =
        rect(8, 0.6, 0.6, 0.3, 0.3).cell("FillPattern", "2").cell("FillForegnd", "#FFFFFF").cell("FillBkgnd", "#00B050").cell("LinePattern", "0");
    let tile = MasterBuilder::new()
        .name("Marks")
        .cell("PageWidth", "1")
        .cell("PageHeight", "1")
        .shape(shape_at(10, 0.0, 0.0, 1.0, 1.0).group().child(inherited).child(inherited_line).child(gradient).child(hatch));
    let doc = with_masters(page(4.0, 4.0).shape(wearing(1, "Marks", 1.0, 1.0)), vec![(tile, 4)]);
    let pic = fine(&doc);
    shows(&pic, (1.25, 1.25), YELLOW, "inherited white fill");
    shows(&pic, (1.6, 1.25), BLUE, "inherited black line");
    shows(&pic, (1.25, 1.75), BLUE, "the black first stop of a gradient");
    shows(&pic, (1.75, 1.75), YELLOW, "the white marks of a hatch");
}

#[test]
fn a_transparency_of_a_shape_of_the_pattern_is_laid_over_the_color_it_is_given() {
    let half =
        rect(5, 0.3, 0.3, 0.4, 0.4).cell("FillPattern", "1").cell("FillForegnd", "#000000").cell("FillForegndTrans", "0.5").cell("LinePattern", "0");
    let tile =
        MasterBuilder::new().name("Half").cell("PageWidth", "1").cell("PageHeight", "1").shape(shape_at(10, 0.0, 0.0, 1.0, 1.0).group().child(half));
    let doc = with_masters(page(4.0, 4.0).shape(wearing(1, "Half", 1.0, 1.0)), vec![(tile, 4)]);
    shows(&fine(&doc), (1.5, 1.5), (128, 128, 255), "a half clear black square");
}

#[test]
fn two_shapes_with_one_pattern_and_other_colors_each_show_their_own() {
    let second = rect(2, 3.1, 1.0, 1.0, 2.0)
        .formula("FillPattern", "USE(\"Eight\")", "254")
        .cell("FillForegnd", "#FF0000")
        .cell("FillBkgnd", "#00FF00")
        .cell("LinePattern", "0");
    let doc = with_masters(page(5.0, 4.0).shape(wearing(1, "Eight", 0.5, 1.0)).shape(second), vec![(eight(), 4)]);
    let pic = fine(&doc);
    shows(&pic, fill_at(0.5, 1.0, 0), BLUE, "the first shape's black");
    shows(&pic, fill_at(3.1, 1.0, 0), (0, 255, 0), "the second shape's black");
    shows(&pic, fill_at(3.1, 1.0, 1), (255, 0, 0), "the second shape's white");
}

#[test]
fn a_shape_whose_colors_change_shows_the_new_ones() {
    let mut renderer = untimed();
    let before = draw_fine(&mut renderer, &one(wearing(1, "Eight", 1.0, 1.0)));
    shows(&before, fill_at(1.0, 1.0, 0), BLUE, "before");
    let after = one(wearing(1, "Eight", 1.0, 1.0).cell("FillBkgnd", "#00FF00").cell("FillForegnd", "#FF0000"));
    let pic = draw_fine(&mut renderer, &after);
    shows(&pic, fill_at(1.0, 1.0, 0), (0, 255, 0), "black after");
    shows(&pic, fill_at(1.0, 1.0, 1), (255, 0, 0), "white after");
}

#[test]
fn a_pattern_on_a_shape_in_a_group_takes_that_shapes_colors() {
    let member = wearing(2, "Eight", 0.0, 0.0);
    let group = shape_at(1, 1.0, 1.0, 2.0, 2.0).group().child(member);
    let pic = fine(&one(group));
    eight_show(&pic, (1.0, 1.0), [BLUE, YELLOW, GRAY, GREEN], [BLUE, WHITE, GRAY, GREEN]);
}
