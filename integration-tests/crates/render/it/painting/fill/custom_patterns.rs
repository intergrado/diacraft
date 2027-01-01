//! Custom fill and line patterns: a cell of 254 whose formula
//! is `USE("<name>")` paints the master of that `NameU`, by the bits of its `PatternFlags`. Every test builds its master in code and asserts pixels in paper inches.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_render::{Parallel, Renderer, SkipKind};
use diacraft_testkit::build::{MasterBuilder, PageBuilder, ShapeBuilder};

use crate::support::*;

const BLUE: (u8, u8, u8) = (0, 0, 255);
const RED: (u8, u8, u8) = (255, 0, 0);

/// A master page of `w` by `h` drawing units at 1:1, or at `scale` paper inches to a drawing unit.
fn tile_page(w: f64, h: f64, scale: f64) -> MasterBuilder {
    MasterBuilder::new()
        .cell("PageWidth", &w.to_string())
        .cell("PageHeight", &h.to_string())
        .cell("PageScale", &scale.to_string())
        .cell("DrawingScale", "1")
}

/// A top shape whose box is `w` by `h` and that draws nothing: the tile's box can be larger than the ink.
fn empty_box(id: u32, w: f64, h: f64) -> ShapeBuilder {
    rect(id, 0.0, 0.0, w, h).cell("FillPattern", "0").cell("LinePattern", "0")
}

/// The tile `Gx1`: a box of half an inch with a blue square 0.2 inch wide at its middle, no outline.
fn square_tile(page: f64, side: f64) -> MasterBuilder {
    let at = (page - side) / 2.0;
    tile_page(page, page, 1.0)
        .name("Gx1")
        .shape(rect(5, at, at, side, side).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"))
        .shape(empty_box(6, page, page))
}

/// A document of `page` with `masters` (`ID` 1 up), each with its `PatternFlags`.
pub(crate) fn with_masters(page: PageBuilder, masters: Vec<(MasterBuilder, u32)>) -> Document {
    let mut doc = base();
    let mut flags = Vec::new();
    for (i, (master, f)) in masters.into_iter().enumerate() {
        doc = doc.master(u32::try_from(i + 1).unwrap(), master);
        flags.push(f);
    }
    let mut doc = doc.page(1, page).build();
    for (i, f) in flags.into_iter().enumerate() {
        if let Some(master) = doc.masters.get_mut(i) {
            Arc::make_mut(master).pattern_flags = Some(f);
        }
    }
    doc
}

/// A rectangle 1.8 by 2 inches with its lower-left corner at (1, 1), whose fill is `USE("<name>")` (value 254) over a red foreground, with no outline.
fn patterned(name: &str) -> ShapeBuilder {
    rect(1, 1.0, 1.0, 1.8, 2.0).formula("FillPattern", &format!("USE(\"{name}\")"), "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0")
}

/// A 4 by 4 inch page holding the patterned rectangle, and the tile `Gx1` of `flags`.
fn fill_doc(flags: u32) -> Document {
    with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(square_tile(0.5, 0.2), flags)])
}

#[test]
fn flags_4_repeat_the_tile_from_the_shapes_corner_clipped_to_the_fill() {
    // Flags 4 is a fill pattern repeated. The tiles start at the shape's own corner (1, 1), half an inch apart, each with its square at its middle.
    let pic = draw(&fill_doc(4));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (x, y) in [(1.25, 1.25), (1.75, 1.25), (1.25, 2.75), (2.25, 2.25), (2.7, 1.25)] {
        assert!(pic.is(x, y, BLUE, 12), "a square of a tile at ({x}, {y}): {:?}", pic.at(x, y));
    }
    // Between the squares the master draws nothing, and the shape's red foreground is not painted.
    for (x, y) in [(1.5, 1.5), (1.02, 1.02), (2.0, 2.0)] {
        assert!(pic.is_white(x, y), "nothing between the tiles' squares at ({x}, {y}): {:?}", pic.at(x, y));
    }
    // The last column's square runs from 2.65 to 2.85, and the shape ends at 2.8: what is outside the fill is cut.
    assert!(pic.is_white(2.84, 1.25), "the tile is clipped to the fill: {:?}", pic.at(2.84, 1.25));
}

#[test]
fn flags_4100_draw_one_copy_at_the_centre_of_the_fill() {
    // Flags 4100 (4 and &H1000) is one copy, centred: the tile's middle on the middle of the fill's box, (1.9, 2).
    let pic = draw(&fill_doc(4100));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is(1.9, 2.0, BLUE, 12), "{:?}", pic.at(1.9, 2.0));
    for (x, y) in [(1.25, 1.25), (1.9, 2.3), (2.25, 2.0)] {
        assert!(pic.is_white(x, y), "one copy only, at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

#[test]
fn flags_with_the_stretch_bit_stretch_one_copy_to_the_fill() {
    // &H2000 stretches the tile to the space: the square, 0.4 of the tile, is then 0.72 by 0.8 inch in the middle of the 1.8 by 2 inch box.
    let pic = draw(&fill_doc(4 | 0x2000));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (x, y) in [(1.9, 2.0), (1.6, 1.65), (2.2, 2.35)] {
        assert!(pic.is(x, y, BLUE, 12), "the stretched square at ({x}, {y}): {:?}", pic.at(x, y));
    }
    for (x, y) in [(1.5, 2.0), (1.9, 1.55), (1.25, 1.25)] {
        assert!(pic.is_white(x, y), "outside the stretched square at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

/// A page of 8 by 8 drawing units at 1:2 (4 by 4 paper inches) with the patterned rectangle at (2, 2), 4 by 4 units: (1, 1) to (3, 3) on paper.
fn half_scale_doc(flags: u32) -> Document {
    let page = PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "8").cell("PageScale", "1").cell("DrawingScale", "2");
    let shape = rect(1, 2.0, 2.0, 4.0, 4.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    with_masters(page.shape(shape), vec![(square_tile(0.5, 0.2), flags)])
}

#[test]
fn the_page_scale_bit_scales_the_tile_with_the_drawing_and_without_it_the_tile_keeps_its_size_on_paper() {
    // &H4000: without the bit the tile is half an inch on paper whatever the drawing's scale; with it the tile is half a drawing unit, a quarter inch on this 1:2 page.
    let unscaled = draw(&half_scale_doc(4));
    assert!(unscaled.is(1.25, 1.25, BLUE, 12), "{:?}", unscaled.at(1.25, 1.25));
    assert!(unscaled.is_white(1.375, 1.375), "{:?}", unscaled.at(1.375, 1.375));
    let scaled = draw(&half_scale_doc(4 | 0x4000));
    assert_eq!(scaled.r.count(SkipKind::CustomPattern), 0, "{:?}", scaled.r.skipped);
    assert!(scaled.is(1.125, 1.125, BLUE, 12), "{:?}", scaled.at(1.125, 1.125));
    assert!(scaled.is(1.375, 1.375, BLUE, 12), "{:?}", scaled.at(1.375, 1.375));
    assert!(scaled.is_white(1.25, 1.25), "{:?}", scaled.at(1.25, 1.25));
}

#[test]
fn the_fills_transparency_is_laid_over_the_tile() {
    // A white mark stands for the shape's first color and takes its transparency; a color of the pattern's own, as blue, is not paler.
    let white = tile_page(0.5, 0.5, 1.0)
        .name("Gx1")
        .shape(rect(5, 0.15, 0.15, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", "#FFFFFF").cell("LinePattern", "0"))
        .shape(empty_box(6, 0.5, 0.5));
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1").cell("FillForegndTrans", "0.5")), vec![(white, 4100)]);
    let p = draw(&doc).at(1.9, 2.0);
    assert!(p[0] > 240 && (110..=145).contains(&p[1]) && (110..=145).contains(&p[2]), "half the red over the white paper: {p:?}");
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1").cell("FillForegndTrans", "0.5")), vec![(square_tile(0.5, 0.2), 4100)]);
    let p = draw(&doc).at(1.9, 2.0);
    assert!(p[2] > 240 && p[0] < 10 && p[1] < 10, "the blue of the pattern is not paler: {p:?}");
}

#[test]
fn a_use_with_no_such_master_paints_the_foreground_and_says_so_once() {
    // 254, no custom paint, a warning.
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![]);
    let pic = draw(&doc);
    assert!(pic.is(1.25, 1.25, RED, 12), "{:?}", pic.at(1.25, 1.25));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}

#[test]
fn a_master_that_is_no_fill_pattern_paints_the_foreground_and_says_so() {
    // The bits decide. 0 and 1 (a line pattern) are no fill pattern; 4 and 16388 are.
    for (flags, pattern) in [(0, false), (1, false), (2, false), (4, true), (16388, true), (20484, true)] {
        let pic = draw(&fill_doc(flags));
        assert_eq!(pic.r.count(SkipKind::CustomPattern), usize::from(!pattern), "flags {flags}: {:?}", pic.r.skipped);
        assert_eq!(pic.is(1.25, 1.25, RED, 12), !pattern, "flags {flags}: {:?}", pic.at(1.25, 1.25));
    }
}

#[test]
fn a_tile_too_small_for_the_count_of_copies_paints_the_foreground_and_says_so() {
    // A tile of a thousandth of an inch over a 1.8 by 2 inch fill would be 3,600,000 copies: past the cap, the fill is solid and the frame says why.
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(square_tile(0.001, 0.0004), 4)]);
    let pic = draw(&doc);
    assert!(pic.is(1.25, 1.25, RED, 12), "{:?}", pic.at(1.25, 1.25));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}

/// The tile `Gx1` with `sections` sections of 4 rows each in its square.
fn sectioned_tile(sections: u32) -> MasterBuilder {
    let mut shape = shape_at(5, 0.15, 0.15, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0");
    for ix in 0..sections {
        for (i, (x, y)) in [(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.0)].into_iter().enumerate() {
            let row = diacraft_doc::RowKey::Ix(u32::try_from(i).unwrap());
            shape = shape
                .row_type("Geometry", Some(ix), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" })
                .row_cell("Geometry", Some(ix), row.clone(), "X", &x.to_string())
                .row_cell("Geometry", Some(ix), row, "Y", &y.to_string());
        }
    }
    tile_page(0.5, 0.5, 1.0).name("Gx1").shape(shape)
}

#[test]
fn a_pattern_master_past_the_section_cap_is_not_built_and_paints_the_foreground() {
    let past = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(sectioned_tile(65), 4)]);
    let mut renderer = Renderer::new();
    let pic = draw_with(&mut renderer, &past);
    assert!(pic.is(1.25, 1.25, RED, 12), "{:?}", pic.at(1.25, 1.25));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
    // Nothing of it is built: the frame costs what a fill whose master is missing costs.
    let missing = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![]);
    let mut other = Renderer::new();
    draw_with(&mut other, &missing);
    assert_eq!(renderer.work_done(), other.work_done());
    // Within the cap it is drawn.
    let within = draw(&with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(sectioned_tile(8), 4)]));
    assert_eq!(within.r.count(SkipKind::CustomPattern), 0, "{:?}", within.r.skipped);
}

#[test]
fn a_use_inside_a_pattern_master_is_not_followed() {
    // The tile's own square names the tile as its fill: it paints its own foreground, blue, and the frame ends.
    let tile = tile_page(0.5, 0.5, 1.0)
        .name("Gx1")
        .shape(rect(5, 0.15, 0.15, 0.2, 0.2).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"))
        .shape(empty_box(6, 0.5, 0.5));
    let pic = draw(&with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(tile, 4)]));
    assert!(pic.is(1.25, 1.25, BLUE, 12), "{:?}", pic.at(1.25, 1.25));
    assert!(pic.is_white(1.5, 1.5), "{:?}", pic.at(1.5, 1.5));
}

/// The tile `Gx1` on a page `side` inches wide, holding one filled square of `sections` sections of 4 rows each.
fn small_tile(side: f64, sections: u32) -> MasterBuilder {
    let at = side * 0.25;
    let mut shape = shape_at(5, at, at, at * 2.0, at * 2.0).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0");
    for ix in 0..sections {
        for (i, (x, y)) in [(0.0, 0.0), (at * 2.0, 0.0), (at * 2.0, at * 2.0), (0.0, 0.0)].into_iter().enumerate() {
            let row = diacraft_doc::RowKey::Ix(u32::try_from(i).unwrap());
            shape = shape
                .row_type("Geometry", Some(ix), row.clone(), if i == 0 { "MoveTo" } else { "LineTo" })
                .row_cell("Geometry", Some(ix), row.clone(), "X", &x.to_string())
                .row_cell("Geometry", Some(ix), row, "Y", &y.to_string());
        }
    }
    tile_page(side, side, 1.0).name("Gx1").shape(shape).shape(empty_box(6, side, side))
}

#[test]
fn a_page_past_the_frames_count_of_tile_rows_is_drawn_the_same_on_one_thread_and_on_many() {
    // Each of six rectangles takes 900 to 961 copies of a tile of 48 sections of 4 rows, 240 counted with the sections: under the 250,000 a shape may draw, and six
    // are over the million a frame may. The last ones are painted plain, whichever threads the page is shared out over.
    let mut paper = page(8.0, 8.0);
    for i in 0..6u32 {
        let (x, y) = (0.2 + f64::from(i % 3) * 2.5, 0.2 + f64::from(i / 3) * 2.5);
        paper = paper.shape(
            rect(10 + i, x, y, 1.8, 1.8).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0"),
        );
    }
    let doc = with_masters(paper, vec![(small_tile(0.06, 48), 4)]);
    let mut one = untimed();
    let alone = draw_with(&mut one, &doc);
    let plain = alone.r.count(SkipKind::CustomPattern);
    assert!((1..6).contains(&plain), "some are drawn from the tile and the ones past the count are plain: {:?}", alone.r.skipped);
    let mut many = untimed();
    many.set_parallel(Parallel::eager(4));
    let shared = draw_with(&mut many, &doc);
    assert_eq!(shared.r.skipped, alone.r.skipped, "what is left out does not depend on the threads");
    assert!(shared.r.rgba_premul == alone.r.rgba_premul, "nor do the pixels");
}

// --- Line patterns ---

/// The line pattern `Zigzag`: a master page of `len` by 0.2 drawing units at 1:1, holding a zigzag up to the middle of the page and back down, outlined and not filled.
pub(crate) fn zigzag(len: f64) -> MasterBuilder {
    zigzag_of(len, "0.02")
}

/// [`zigzag`] with a stroke `weight` thick.
pub(crate) fn zigzag_of(len: f64, weight: &str) -> MasterBuilder {
    let shape = geometry_of(
        shape_at(5, 0.0, 0.0, len, 0.2),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", len / 2.0), ("Y", 0.2)]), ("LineTo", vec![("X", len), ("Y", 0.0)])],
    )
    .cell("FillPattern", "0")
    .cell("LinePattern", "1")
    .cell("LineWeight", weight);
    tile_page(len, 0.2, 1.0).name("Zigzag").shape(geom_flag(shape, "NoFill", "1"))
}

/// A black line of 0.02 inch from (`x0`, `y0`) to (`x1`, `y1`) drawing units, whose `LinePattern` is `USE("<name>")`.
pub(crate) fn patterned_line(name: &str, from: (f64, f64), to: (f64, f64)) -> ShapeBuilder {
    let (w, h) = (to.0 - from.0, to.1 - from.1);
    geometry_of(shape_at(1, from.0, from.1, w.abs(), h.abs()), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", w), ("Y", h)])])
        .cell("FillPattern", "0")
        .formula("LinePattern", &format!("USE(\"{name}\")"), "254")
        .cell("LineWeight", "0.02")
        .cell("LineColor", "#000000")
        .cell("LineCap", "1")
}

fn line_doc(shape: ShapeBuilder, len: f64, flags: u32) -> Document {
    with_masters(page(4.0, 4.0).shape(shape), vec![(zigzag(len), flags)])
}

#[test]
fn flags_81_lay_copies_of_the_master_along_the_line_end_to_end() {
    // 1, 16 and 64, a line pattern tiled and scaled, which keeps its size. Each copy is the master's length (half an inch) along the line, its page's middle on the line: the zigzag peaks 0.1 inch above the line
    // at 0.75, 1.25, ... and crosses it at 0.625.
    let pic = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.5, 81));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (x, y) in [(0.75, 2.095), (1.25, 2.095), (3.25, 2.095), (0.625, 2.0)] {
        assert!(pic.is_dark(x, y), "the zigzag at ({x}, {y}): {:?}", pic.at(x, y));
    }
    // A solid line would be dark here; the zigzag is above it.
    assert!(!pic.is_dark(0.75, 2.0), "{:?}", pic.at(0.75, 2.0));
}

#[test]
fn flags_65_scale_the_copies_with_the_page() {
    // Flags 65 (1 and 64, mode 0): tiled along the line, and scaled by the page. On a 1:2 page the half-unit master is a quarter inch on paper, a tenth of an inch high.
    let page = PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "8").cell("PageScale", "1").cell("DrawingScale", "2");
    let doc = with_masters(page.shape(patterned_line("Zigzag", (1.0, 4.0), (7.0, 4.0))), vec![(zigzag(0.5), 65)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is_dark(0.625, 2.045), "the first peak a quarter of the way along: {:?}", pic.at(0.625, 2.045));
    assert!(pic.is_dark(0.75, 1.955), "the first copy ends at 0.75 on the line's lower side: {:?}", pic.at(0.75, 1.955));
    assert!(!pic.is_dark(0.75, 2.095), "{:?}", pic.at(0.75, 2.095));
    // A line that a drop beyond the range of the page's scale made holds the scale it was made by, and its copies follow it: half an inch on paper at 1:20.
    let page = PageBuilder::new().cell("PageWidth", "80").cell("PageHeight", "80").cell("PageScale", "1").cell("DrawingScale", "20");
    let dropped = patterned_line("Zigzag", (10.0, 40.0), (70.0, 40.0)).cell("DropOnPageScale", "20");
    let pic = draw(&with_masters(page.shape(dropped), vec![(zigzag(0.5), 65)]));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is_dark(0.75, 2.095) && pic.is_dark(3.25, 2.095) && !pic.is_dark(1.0, 2.095), "{:?}", pic.at(0.75, 2.095));
    // Without the bit the line's weight sizes it, whatever the page's scale: the zigzag is 0.02 inch high, and its outline as wide again.
    let page = PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "8").cell("PageScale", "1").cell("DrawingScale", "2");
    let doc = with_masters(page.shape(patterned_line("Zigzag", (1.0, 4.0), (7.0, 4.0))), vec![(zigzag(0.5), 1)]);
    let (_, y0, _, y1) = draw(&doc).ink_box().unwrap();
    assert!(y0 >= 1.965 && y1 <= 2.035, "{y0} to {y1}");
}

#[test]
fn each_copy_is_turned_to_the_way_the_line_runs() {
    // A line running up the page: the zigzag's peaks are on its left, at x 1.9.
    let pic = draw(&line_doc(patterned_line("Zigzag", (2.0, 0.5), (2.0, 3.5)), 0.5, 81));
    assert!(pic.is_dark(1.905, 0.75), "{:?}", pic.at(1.905, 0.75));
    assert!(!pic.is_dark(2.095, 0.75), "{:?}", pic.at(2.095, 0.75));
    assert!(!pic.is_dark(2.0, 0.75), "{:?}", pic.at(2.0, 0.75));
}

#[test]
fn copies_follow_a_curved_line() {
    // A half circle of radius 1 about (2, 1): every copy is turned to the curve where it lies, so the zigzag stays within its own height of the circle.
    let shape = geometry_of(
        shape_at(1, 1.0, 1.0, 2.0, 1.0),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("ArcTo", vec![("X", 2.0), ("Y", 0.0), ("A", -1.0)])],
    )
    .cell("FillPattern", "0")
    .formula("LinePattern", "USE(\"Zigzag\")", "254")
    .cell("LineWeight", "0.02")
    .cell("LineColor", "#000000");
    let pic = draw(&line_doc(shape, 0.25, 81));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    let (mut inside, mut outside) = (0, 0);
    for py in 0..400 {
        for px in 0..400 {
            let (x, y) = ((f64::from(px) + 0.5) / PPI, (f64::from(py) + 0.5) / PPI);
            if !pic.is_dark(x, y) {
                continue;
            }
            let r = ((x - 2.0).powi(2) + (y - 1.0).powi(2)).sqrt();
            assert!((r - 1.0).abs() <= 0.13, "ink at ({x}, {y}) is {r} from the centre");
            if r < 0.95 {
                inside += 1;
            }
            if r > 1.05 {
                outside += 1;
            }
        }
    }
    assert!(inside > 20 && outside > 20, "the zigzag crosses the curve both ways: {inside} inside, {outside} outside");
}

#[test]
fn a_line_takes_a_whole_count_of_copies_spread_over_it() {
    // 3 inches over 0.42 is 7.14: seven copies, one every 0.4286, the first peak in the middle of its share and the last as far from the line's end.
    let pic = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.42, 81));
    for i in 0..7 {
        let peak = 0.5 + 3.0 / 7.0 * (f64::from(i) + 0.5);
        assert!(pic.is_dark(peak, 2.095), "the peak at {peak}: {:?}", pic.at(peak, 2.095));
    }
    assert!(!pic.is_dark(3.55, 2.0) && !pic.is_dark(3.6, 2.05), "nothing past the line's end: {:?}", pic.at(3.55, 2.0));
}

#[test]
fn flags_97_stretch_one_copy_over_the_whole_line() {
    // Mode 32: the one copy's peak is at the middle of the line, 2.0, and its height is its own.
    let stretched = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.4, 97));
    assert_eq!(stretched.r.count(SkipKind::CustomPattern), 0, "{:?}", stretched.r.skipped);
    for (x, y) in [(2.0, 2.095), (1.25, 2.0), (2.75, 2.0), (0.6, 1.913)] {
        assert!(stretched.is_dark(x, y), "one zigzag at ({x}, {y}): {:?}", stretched.at(x, y));
    }
    assert!(!stretched.is_dark(0.7, 2.095) && !stretched.is_dark(2.0, 2.0), "{:?}", stretched.at(0.7, 2.095));
}

#[test]
fn a_stretched_line_pattern_of_one_copy_still_draws_the_outline() {
    // A closed 1 inch square has a 4 inch perimeter: a 4 inch stretched tile makes one copy, which covers the whole outline and has no chord. It is bent
    // round the corners: the zigzag is 0.05 inch off the middle of each edge, outside the square on the bottom and the left, inside it on the others, where it runs to the
    // peak on the line that halves the corner between them.
    let square = rect(1, 1.5, 1.5, 1.0, 1.0)
        .cell("FillPattern", "0")
        .formula("LinePattern", "USE(\"Zigzag\")", "254")
        .cell("LineWeight", "0.02")
        .cell("LineColor", "#000000");
    let pic = draw(&line_doc(square, 4.0, 97));
    for (x, y) in [(2.0, 1.45), (2.445, 2.0), (2.0, 2.445), (1.45, 2.0)] {
        assert!(pic.is_dark(x, y), "the outline is drawn at ({x}, {y}): {:?}", pic.at(x, y));
    }
    assert!(!pic.is_dark(2.0, 1.5), "as the pattern, not as a plain stroke: {:?}", pic.at(2.0, 1.5));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
}

#[test]
fn no_line_pattern_and_no_master_draw_a_solid_line_and_say_so() {
    // A `USE` that finds no master, and a master that is no line pattern: the line is solid and the frame says so.
    for (flags, with_master) in [(4, true), (0, true), (17, false)] {
        let shape = patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0));
        let doc = if with_master { line_doc(shape, 0.5, flags) } else { with_masters(page(4.0, 4.0).shape(shape), vec![]) };
        let pic = draw(&doc);
        assert!(pic.is_dark(0.75, 2.0), "flags {flags}: a solid line: {:?}", pic.at(0.75, 2.0));
        assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "flags {flags}: {:?}", pic.r.skipped);
    }
}

#[test]
fn a_line_pattern_of_too_many_copies_is_drawn_solid_and_says_so() {
    let pic = draw(&line_doc(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), 0.0001, 17));
    assert!(pic.is_dark(0.75, 2.0), "{:?}", pic.at(0.75, 2.0));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}

/// A page of the patterns, written as a PNG to the folder `PATTERN_DUMP` names, for a person to look at: a repeated, a centred and a stretched fill, a tiled line along a curve and a
/// stretched one along a straight line. Not a test of anything.
#[test]
#[ignore = "writes a picture of the patterns to PATTERN_DUMP, for a person to look at"]
fn a_look_at_the_patterns() {
    let dir = std::path::PathBuf::from(std::env::var_os("PATTERN_DUMP").expect("PATTERN_DUMP names the folder to write to"));
    let fill = |id: u32, x: f64, name: &str| {
        rect(id, x, 2.5, 1.0, 1.2).formula("FillPattern", &format!("USE(\"{name}\")"), "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "1")
    };
    let curve = geometry_of(
        shape_at(4, 0.5, 0.6, 2.0, 1.0),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("ArcTo", vec![("X", 2.0), ("Y", 0.0), ("A", -0.8)])],
    )
    .cell("FillPattern", "0")
    .formula("LinePattern", "USE(\"Zigzag\")", "254")
    .cell("LineWeight", "0.01")
    .cell("LineColor", "#1060C0");
    let straight = patterned_line("Stretch", (2.8, 1.0), (3.8, 1.0)).cell("LineColor", "#008000");
    let page = page(4.0, 4.0)
        .shape(fill(1, 0.2, "Rep"))
        .shape(fill(2, 1.5, "Mid"))
        .shape(fill(3, 2.8, "Big"))
        .shape(curve)
        .shape(straight.cell("LineWeight", "0.01"));
    let square = |name: &str| square_tile(0.25, 0.15).name(name);
    let doc = with_masters(
        page,
        vec![(square("Rep"), 4), (square("Mid"), 4100), (square("Big"), 8196), (zigzag(0.25).name("Zigzag"), 81), (zigzag(0.3).name("Stretch"), 97)],
    );
    let mut renderer = Renderer::new();
    let view = diacraft_render::View::fit_page(&doc, 1, 150.0).expect("the page has a size");
    let r = renderer.render(&doc, 1, &view);
    let png = diacraft_render::export::encode_png(r.width, r.height, &diacraft_render::export::unpremultiply(&r.rgba_premul), Some(150.0)).unwrap();
    std::fs::write(dir.join("patterns-page.png"), png).unwrap();
}

#[test]
fn a_tile_whose_one_row_holds_two_thousand_points_is_held_to_the_copies_its_points_allow() {
    // The rows of a tile are counted so that a shape draws no more than 250,000 pieces of outline. A `PolylineTo` is one row of up to 50,000 points: 1,000 copies
    // of a tile of one row of 2,000 points are 2,000,000 pieces.
    let points: String = (0..2_000).map(|i| format!(",{},{}", f64::from(i) / 2_000.0, if i % 2 == 0 { 0.2 } else { 0.8 })).collect();
    let row = diacraft_doc::RowKey::Ix;
    let shape = shape_at(5, 0.01, 0.01, 0.04, 0.04)
        .cell("FillPattern", "1")
        .cell("FillForegnd", "#0000FF")
        .cell("LinePattern", "0")
        .row_type("Geometry", Some(0), row(0), "MoveTo")
        .row_cell("Geometry", Some(0), row(0), "X", "0")
        .row_cell("Geometry", Some(0), row(0), "Y", "0")
        .row_type("Geometry", Some(0), row(1), "PolylineTo")
        .row_cell("Geometry", Some(0), row(1), "X", "0")
        .row_cell("Geometry", Some(0), row(1), "Y", "0")
        .row_cell("Geometry", Some(0), row(1), "A", &format!("POLYLINE(0,0{points})"));
    let tile = tile_page(0.06, 0.06, 1.0).name("Gx1").shape(shape);
    let doc = with_masters(page(4.0, 4.0).shape(patterned("Gx1")), vec![(tile, 4)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 1, "{:?}", pic.r.skipped);
}

#[test]
fn a_pattern_named_in_other_letters_paints_the_fill_and_the_line() {
    // A fill pattern `Gx1` named `GX1`, and a line pattern `Zigzag` named `ZIGZAG`.
    let fill = draw(&with_masters(page(4.0, 4.0).shape(patterned("GX1")), vec![(square_tile(0.5, 0.2), 4100)]));
    assert_eq!(fill.r.count(SkipKind::CustomPattern), 0, "{:?}", fill.r.skipped);
    assert!(fill.is(1.9, 2.0, BLUE, 12), "{:?}", fill.at(1.9, 2.0));
    let line = draw(&line_doc(patterned_line("ZIGZAG", (0.5, 2.0), (3.5, 2.0)), 0.5, 81));
    assert_eq!(line.r.count(SkipKind::CustomPattern), 0, "{:?}", line.r.skipped);
    assert!(line.is_dark(0.75, 2.095), "the zigzag's peak: {:?}", line.at(0.75, 2.095));
}

/// `sb` with a black shadow 0.8 inch below it, this much of it clear.
pub(crate) fn with_shadow(sb: ShapeBuilder, clear: &str) -> ShapeBuilder {
    sb.cell("ShdwPattern", "1")
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0")
        .cell("ShapeShdwOffsetY", "-0.8")
        .cell("ShdwForegnd", "#000000")
        .cell("ShdwForegndTrans", clear)
}

#[test]
fn the_shadow_of_a_line_drawn_with_a_master_is_the_shadow_of_its_tiles() {
    // The strokes a shadow is made from are the line as drawn. Six copies of half an inch along 3 inches: a black shadow is the zigzag again.
    let zigzagged = || patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0));
    let pic = draw(&line_doc(with_shadow(zigzagged(), "0"), 0.5, 81));
    assert_eq!(pic.r.count(SkipKind::ShadowApproximate) + pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is_dark(0.75, 1.295) && !pic.is_dark(0.75, 1.2), "a peak of the zigzag, and nothing on the line's own path: {:?}", pic.at(0.75, 1.2));
    for (px, py) in (0..400u32).flat_map(|px| (180..220u32).map(move |py| (px, py))) {
        let (x, y) = ((f64::from(px) + 0.5) / PPI, (f64::from(py) + 0.5) / PPI);
        let (line, shadow) = (pic.at(x, y)[0], pic.at(x, y - 0.8)[0]);
        assert!(line.abs_diff(shadow) <= 24, "at ({x}, {y}): the line is {line} and its shadow {shadow}");
    }
    // See-through, the copies lie over one another where they meet, and the shadow is one shade all the same: black at 40 percent is 153.
    let clear = draw(&line_doc(with_shadow(zigzagged(), "0.6"), 0.5, 81));
    let darkest = (0..400u32)
        .flat_map(|px| (100..140u32).map(move |py| (px, py)))
        .map(|(px, py)| clear.at(f64::from(px) / PPI + 0.005, f64::from(py) / PPI + 0.005)[0])
        .min();
    assert!(darkest.is_some_and(|d| (152..=160).contains(&d)), "{darkest:?}");
    assert_eq!(clear.r.count(SkipKind::ShadowApproximate), 0, "{:?}", clear.r.skipped);
}

#[test]
fn a_line_drawn_solid_for_want_of_its_master_casts_a_solid_shadow_and_says_so_once() {
    let pic = draw(&line_doc(with_shadow(patterned_line("Nothing", (0.5, 2.0), (3.5, 2.0)), "0"), 0.4, 17));
    assert!(pic.is_dark(2.0, 2.0) && pic.is_dark(2.0, 1.2), "{:?}", pic.at(2.0, 1.2));
    assert_eq!((pic.r.count(SkipKind::CustomPattern), pic.r.count(SkipKind::ShadowApproximate)), (1, 0), "{:?}", pic.r.skipped);
}

#[test]
fn a_line_pattern_of_too_many_pieces_for_a_shadow_casts_a_solid_one_and_says_so() {
    // Copies of a thousandth of an inch: 3,000 of them with 3 pieces of path each are within a line's count and its shadow's. Of 0.0004 inch they are 7,500, within a line's and past the
    // 20,000 pieces of a shadow.
    let drawn = |len: f64| draw(&line_doc(with_shadow(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0)), "0"), len, 81));
    let few = drawn(0.001);
    assert_eq!((few.r.count(SkipKind::CustomPattern), few.r.count(SkipKind::ShadowApproximate)), (0, 0), "{:?}", few.r.skipped);
    let many = drawn(0.0004);
    assert_eq!((many.r.count(SkipKind::CustomPattern), many.r.count(SkipKind::ShadowApproximate)), (0, 1), "{:?}", many.r.skipped);
    assert!(many.is_dark(2.0, 1.2), "the solid stroke: {:?}", many.at(2.0, 1.2));
}

#[test]
fn a_tile_bent_round_a_thousand_edges_casts_a_solid_shadow_once_its_pieces_are_past_those_of_one_outline() {
    // One copy of a tile longer than the closed outline it goes round has a point at every edge a stroke of it passes. A scribble of 100 strokes, over more than a quarter of 1,000 edges
    // each, is past the 20,000 pieces of a shadow.
    let scribble = |strokes: u32| {
        let at = |k: u32| (f64::from(k * 7 % 41) / 41.0 * 8.0, f64::from(k * 11 % 41) / 41.0 * 0.2);
        let rows = (0..strokes).map(|k| (if k == 0 { "MoveTo" } else { "LineTo" }, vec![("X", at(k).0), ("Y", at(k).1)])).collect();
        let shape = geometry_of(shape_at(5, 0.0, 0.0, 8.0, 0.2), rows).cell("FillPattern", "0").cell("LinePattern", "1").cell("LineWeight", "0");
        tile_page(8.0, 0.2, 1.0).name("Zigzag").shape(geom_flag(shape, "NoFill", "1"))
    };
    let ring = |edges: u32| {
        let at = |k: u32| (f64::from(k % edges) / f64::from(edges) * std::f64::consts::TAU).sin_cos();
        let rows = (0..=edges).map(|k| (if k == 0 { "MoveTo" } else { "LineTo" }, vec![("X", 1.0 + at(k).1), ("Y", 1.0 + at(k).0)])).collect();
        let shape = geometry_of(shape_at(1, 1.0, 1.5, 2.0, 2.0), rows).cell("FillPattern", "0").formula("LinePattern", "USE(\"Zigzag\")", "254");
        with_shadow(shape.cell("LineWeight", "0.02").cell("LineColor", "#000000"), "0")
    };
    let drawn = |edges: u32, strokes: u32| draw(&with_masters(page(4.0, 4.0).shape(ring(edges)), vec![(scribble(strokes), 81)]));
    let few = drawn(8, 4);
    assert_eq!((few.r.count(SkipKind::CustomPattern), few.r.count(SkipKind::ShadowApproximate)), (0, 0), "{:?}", few.r.skipped);
    let many = drawn(1_000, 100);
    assert_eq!((many.r.count(SkipKind::CustomPattern), many.r.count(SkipKind::ShadowApproximate)), (0, 1), "{:?}", many.r.skipped);
}

/// A page whose square of 2 by 2 inches at (1, 1) is filled with a tile of half an inch, on which one blue line 0.1 inch thick runs from the tile's corner to (`x`, `y`).
fn lined_doc(x: f64, y: f64) -> Document {
    let line = geometry_of(shape_at(5, 0.0, 0.0, x, y), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", x), ("Y", y)])])
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineWeight", "0.1")
        .cell("LineColor", "#0000FF");
    let tile = tile_page(0.5, 0.5, 1.0).name("Gx1").shape(geom_flag(line, "NoFill", "1")).shape(empty_box(6, 0.5, 0.5));
    let filled = rect(1, 1.0, 1.0, 2.0, 2.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("LinePattern", "0");
    with_masters(page(4.0, 4.0).shape(filled), vec![(tile, 4)])
}

/// The line on the left side of the tile stands on the left side of the fill, half of it inside, and one on the lower side at the bottom. None stands on the side where the fill ends.
#[test]
fn a_line_on_the_side_of_a_tile_stands_where_the_fill_begins_and_not_where_it_ends() {
    let (upright, level) = (draw(&lined_doc(0.0, 0.5)), draw(&lined_doc(0.5, 0.0)));
    for along in [1.02, 1.5, 2.0, 2.5] {
        assert!(upright.is(along, 2.2, BLUE, 12), "an upright line at {along}: {:?}", upright.at(along, 2.2));
        assert!(level.is(2.2, along, BLUE, 12), "a level line at {along}: {:?}", level.at(2.2, along));
    }
    for between in [1.25, 2.25, 2.75, 2.98] {
        assert!(upright.is_white(between, 2.2) && level.is_white(2.2, between), "no line at {between}");
    }
}
