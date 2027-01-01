//! A fill pattern's tile is the box of its one top shape, or its page for two or more.

use diacraft_color::Rgba;
use diacraft_doc::{Document, ShapeType};
use diacraft_render::{SkipKind, TileColours, View, fill_tile_picture};
use diacraft_testkit::build::{MasterBuilder, PageBuilder, ShapeBuilder};

use super::custom_patterns::{patterned_line, with_masters, with_shadow, zigzag};
use crate::support::*;

const BLUE: (u8, u8, u8) = (0, 0, 255);
const RED: (u8, u8, u8) = (255, 0, 0);
/// The side of the hatch master's page, in inches.
const HATCH_SIDE: f64 = 0.1768;

/// The colors of a tile's own marks: white stays white and black black.
const OWN: TileColours = TileColours { first: Rgba::WHITE, second: Rgba::BLACK };

/// A master `name` with one page of `w` by `h` inches at 1:1 and these top shapes.
fn sized_master(name: &str, w: f64, h: f64, shapes: Vec<ShapeBuilder>) -> MasterBuilder {
    let mut master = MasterBuilder::new()
        .name(name)
        .cell("PageWidth", &w.to_string())
        .cell("PageHeight", &h.to_string())
        .cell("PageScale", "1")
        .cell("DrawingScale", "1");
    for shape in shapes {
        master = master.shape(shape);
    }
    master
}

/// A blue circle of diameter `d` centred at `(cx, cy)`, with no outline.
fn circle_at(id: u32, cx: f64, cy: f64, d: f64) -> ShapeBuilder {
    let half = d / 2.0;
    let rows = vec![("Ellipse", vec![("X", half), ("Y", half), ("A", d), ("B", half), ("C", half), ("D", d)])];
    geometry_of(shape_at(id, cx - half, cy - half, d, d), rows).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0")
}

/// A master `name` with a letter page of 8.5 by 11 inches at 1:1 and one blue circle of diameter `d` centred at `(cx, cy)`.
fn letter_circle(name: &str, cx: f64, cy: f64, d: f64) -> MasterBuilder {
    sized_master(name, 8.5, 11.0, vec![circle_at(5, cx, cy, d)])
}

/// A black line of `HATCH_SIDE` along both axes at 45 degrees whose box has its lower-left corner at `(x, y)`.
fn hatch_line(id: u32, x: f64, y: f64) -> ShapeBuilder {
    let s = HATCH_SIDE;
    geometry_of(shape_at(id, x, y, s, s), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", s), ("Y", s)])])
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.02")
}

/// A master `Hatch` on a page `HATCH_SIDE` square: one line from corner to corner and one across each of the two other corners, both running past the page.
fn hatch_master() -> MasterBuilder {
    let s = HATCH_SIDE;
    let sixth = s / 6.0;
    sized_master("Hatch", s, s, vec![hatch_line(5, 0.0, 0.0), hatch_line(6, -sixth, sixth), hatch_line(7, sixth, -sixth)])
}

/// A 3 by 2 inch page with a 2 by 1 inch rectangle at (0.5, 0.5) filled with the hatch.
fn hatch_doc() -> Document {
    with_masters(page(3.0, 2.0).shape(wearing("Hatch", 0.5, 0.5, 2.0, 1.0)), vec![(hatch_master(), 4)])
}

/// A master `Pair` of two loose squares, blue at (1, 1) and red at (2, 2), on a page whose width and height are given where they are.
fn pair_master(width: Option<&str>, height: Option<&str>) -> MasterBuilder {
    let mut master = MasterBuilder::new().name("Pair").cell("PageScale", "1").cell("DrawingScale", "1");
    if let Some(width) = width {
        master = master.cell("PageWidth", width);
    }
    if let Some(height) = height {
        master = master.cell("PageHeight", height);
    }
    master
        .shape(rect(5, 1.0, 1.0, 0.25, 0.25).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"))
        .shape(rect(6, 2.0, 2.0, 0.25, 0.25).cell("FillPattern", "1").cell("FillForegnd", "#FF0000").cell("LinePattern", "0"))
}

/// A rectangle at `(x, y)` of `w` by `h` whose fill is `USE("<name>")` with value 254, over a red foreground and no outline.
fn wearing(name: &str, x: f64, y: f64, w: f64, h: f64) -> ShapeBuilder {
    rect(1, x, y, w, h).formula("FillPattern", &format!("USE(\"{name}\")"), "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0")
}

fn draw_at(doc: &Document, ppi: f64) -> Pic {
    let mut renderer = untimed();
    let view = View::fit_page(doc, 1, ppi).expect("the page has a size");
    let r = renderer.render(doc, 1, &view);
    Pic { r, ppi, page_h: f64::from(view.height) / ppi }
}

fn circles(pic: &Pic, first: (f64, f64), step: f64, cols: u32, rows: u32) {
    for col in 0..cols {
        for row in 0..rows {
            let x = first.0 + f64::from(col) * step;
            let y = first.1 + f64::from(row) * step;
            assert!(pic.is(x, y, BLUE, 12), "a circle at {col}, {row} around ({x}, {y}): {:?}", pic.at(x, y));
        }
    }
}

#[test]
fn a_fill_tiles_by_the_box_of_its_masters_shapes() {
    // The master's page is 8.5 by 11 inches; its one circle is 0.25 inch at (4.25, 5.5). On a 3 by 2 inch rectangle, twelve across and eight up.
    let doc = with_masters(page(4.0, 4.0).shape(wearing("Dots", 1.0, 1.0, 3.0, 2.0)), vec![(letter_circle("Dots", 4.25, 5.5, 0.25), 4)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    circles(&pic, (1.125, 1.125), 0.25, 12, 8);
    for (x, y) in [(1.02, 1.02), (1.27, 1.02), (3.98, 1.98)] {
        assert!(pic.is_white(x, y), "nothing between the circles at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

#[test]
fn a_hatch_of_three_loose_lines_tiles_by_its_page() {
    let pic = draw(&hatch_doc());
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    let s = HATCH_SIDE;
    let middle = (0.5 + s / 2.0, 0.5 + s / 2.0);
    let first = pic.at(middle.0, middle.1);
    assert!(pic.is_dark(middle.0, middle.1), "the first line at its middle: {first:?}");
    assert_eq!(pic.at(middle.0 + s, middle.1), first, "a copy one whole page to the right has the same colour");
    assert_eq!(pic.at(middle.0, middle.1 + s), first, "a copy one whole page up has the same colour");
    let beside = (0.5 + s / 4.0, 0.5 + s / 4.0 + 2.0 * s / 3.0);
    assert!(pic.is_dark(beside.0, beside.1), "the parallel line between them: {:?}", pic.at(beside.0, beside.1));
    assert_eq!(pic.at(beside.0 + s, beside.1), pic.at(beside.0, beside.1), "its copy a page to the right has the same colour");
}

#[test]
fn the_tile_picture_of_a_hatch_has_the_pages_size() {
    let picture = fill_tile_picture(&hatch_doc(), "Hatch", 100, OWN).expect("a fill pattern's tile");
    assert!((picture.width - HATCH_SIDE).abs() < 1.0e-6, "the page's width: {}", picture.width);
    assert!((picture.height - HATCH_SIDE).abs() < 1.0e-6, "the page's height: {}", picture.height);
}

#[test]
fn two_loose_circles_in_the_middle_of_a_page_draw_nothing_in_a_rectangle_at_the_corner() {
    let master = sized_master("Pair", 8.5, 11.0, vec![circle_at(5, 3.875, 5.5, 0.25), circle_at(6, 4.625, 5.5, 0.25)]);
    let doc = with_masters(page(4.0, 3.0).shape(wearing("Pair", 0.5, 0.5, 3.0, 2.0)), vec![(master, 4)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is_white(0.625, 0.625), "the first circle's old place is empty: {:?}", pic.at(0.625, 0.625));
    assert_eq!(pic.ink_pixels(), 0, "the circles stand outside the rectangle: nothing is drawn");
}

#[test]
fn a_deleted_top_shape_leaves_the_box_of_the_one_that_is_drawn() {
    let deleted = rect(6, 0.0, 0.0, 1.5, 1.5).deleted();
    let master = sized_master("Dots", 8.5, 11.0, vec![circle_at(5, 4.25, 5.5, 0.25), deleted]);
    let doc = with_masters(page(4.0, 4.0).shape(wearing("Dots", 1.0, 1.0, 3.0, 2.0)), vec![(master, 4)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    circles(&pic, (1.125, 1.125), 0.25, 12, 8);
    for (x, y) in [(1.02, 1.02), (1.27, 1.02), (3.98, 1.98)] {
        assert!(pic.is_white(x, y), "nothing between the circles at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

#[test]
fn a_fill_on_a_1_to_48_page_tiles_the_same_scaled_or_not() {
    // Master at 1:1 on a 1:48 page: a scaled pattern takes the page's units, an unscaled one keeps its paper size (48 times the drawing units).
    let page_48 = |w: f64, h: f64| {
        PageBuilder::new().cell("PageWidth", &w.to_string()).cell("PageHeight", &h.to_string()).cell("PageScale", "1").cell("DrawingScale", "48")
    };
    let scaled =
        with_masters(page_48(5.0, 4.0).shape(wearing("Dots", 1.0, 1.0, 3.0, 2.0)), vec![(letter_circle("Dots", 4.25, 5.5, 0.25), 4 | 0x4000)]);
    let pic = draw_at(&scaled, 4800.0);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    circles(&pic, (1.125 / 48.0, 1.125 / 48.0), 0.25 / 48.0, 12, 8);

    let unscaled =
        with_masters(page_48(160.0, 110.0).shape(wearing("Dots", 1.0, 1.0, 144.0, 96.0)), vec![(letter_circle("Dots", 4.25, 5.5, 0.25), 4)]);
    let pic = draw(&unscaled);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    circles(&pic, (7.0 / 48.0, 7.0 / 48.0), 0.25, 12, 8);
}

#[test]
fn a_centred_copy_puts_the_middle_of_the_box_on_the_middle_of_the_fill() {
    let doc = with_masters(page(4.0, 4.0).shape(wearing("Dots", 1.0, 1.0, 3.0, 2.0)), vec![(letter_circle("Dots", 2.0, 3.0, 0.25), 4 | 0x1000)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is(2.5, 2.0, BLUE, 12), "the circle at the middle of the fill: {:?}", pic.at(2.5, 2.0));
    for (x, y) in [(2.7, 2.0), (2.5, 1.8), (1.3, 1.3)] {
        assert!(pic.is_white(x, y), "nothing away from the circle at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

#[test]
fn a_stretched_copy_fills_the_fill_with_the_box() {
    let doc = with_masters(page(4.0, 4.0).shape(wearing("Dots", 1.0, 1.0, 3.0, 2.0)), vec![(letter_circle("Dots", 2.0, 3.0, 0.25), 4 | 0x2000)]);
    let pic = draw(&doc);
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (x, y) in [(2.5, 2.0), (1.2, 2.0), (3.8, 2.0), (2.5, 1.1)] {
        assert!(pic.is(x, y, BLUE, 12), "inside the stretched circle at ({x}, {y}): {:?}", pic.at(x, y));
    }
    for (x, y) in [(1.02, 1.02), (3.98, 2.98)] {
        assert!(pic.is_white(x, y), "outside it at ({x}, {y}): {:?}", pic.at(x, y));
    }
}

#[test]
fn two_loose_shapes_on_a_page_with_no_size_or_a_zero_side_make_one_tile_of_the_box_around_both() {
    for (width, height) in [(None, None), (Some("8.5"), Some("0"))] {
        let doc = with_masters(page(5.0, 5.0).shape(wearing("Pair", 0.5, 0.5, 4.0, 4.0)), vec![(pair_master(width, height), 4)]);
        let pic = draw(&doc);
        assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{width:?} {height:?}: {:?}", pic.r.skipped);
        for (x, y) in [(0.625, 0.625), (1.875, 0.625), (0.625, 1.875)] {
            assert!(pic.is(x, y, BLUE, 12), "the first square at ({x}, {y}) with {width:?} {height:?}: {:?}", pic.at(x, y));
        }
        for (x, y) in [(1.625, 1.625), (2.875, 1.625)] {
            assert!(pic.is(x, y, RED, 12), "the second square at ({x}, {y}) with {width:?} {height:?}: {:?}", pic.at(x, y));
        }
    }
}

/// A blue right triangle of 0.5 by 0.25 inch with its right angle at the lower left of its box, whose lower-left corner is at (`x`, `y`).
fn triangle(id: u32, x: f64, y: f64) -> ShapeBuilder {
    let rows = vec![
        ("MoveTo", vec![("X", 0.0), ("Y", 0.0)]),
        ("LineTo", vec![("X", 0.5), ("Y", 0.0)]),
        ("LineTo", vec![("X", 0.0), ("Y", 0.25)]),
        ("LineTo", vec![("X", 0.0), ("Y", 0.0)]),
    ];
    geometry_of(shape_at(id, x, y, 0.5, 0.25), rows).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0")
}

/// A rectangle of 3 by 2 inches at (1, 1) whose fill is the master `Only` with `shape` as its only top shape, on a letter page.
fn filled_with_only(shape: ShapeBuilder) -> Document {
    with_masters(page(5.0, 4.0).shape(wearing("Only", 1.0, 1.0, 3.0, 2.0)), vec![(sized_master("Only", 8.5, 11.0, vec![shape]), 4)])
}

/// A right triangle as the only top shape gives one picture as it is, turned by 30 degrees and flipped: a copy every half inch across and every quarter inch up, upright.
#[test]
fn the_only_top_shape_is_laid_without_its_own_turn_and_flips() {
    let plain = draw(&filled_with_only(triangle(5, 2.0, 3.0)));
    assert_eq!(plain.r.count(SkipKind::CustomPattern), 0, "{:?}", plain.r.skipped);
    for (across, up) in [(0, 0), (5, 0), (0, 7), (3, 4), (5, 7)] {
        let (x, y) = (1.0 + 0.5 * f64::from(across), 1.0 + 0.25 * f64::from(up));
        assert!(plain.is(x + 0.08, y + 0.06, BLUE, 12), "the right angle of the copy at ({x}, {y}): {:?}", plain.at(x + 0.08, y + 0.06));
        assert!(plain.is_white(x + 0.42, y + 0.19), "the empty half of the copy at ({x}, {y}): {:?}", plain.at(x + 0.42, y + 0.19));
    }
    let turned = triangle(5, 2.0, 3.0).cell("Angle", &std::f64::consts::FRAC_PI_6.to_string());
    for (what, shape) in
        [("turned", turned), ("flipped", triangle(5, 2.0, 3.0).cell("FlipX", "1")), ("upside down", triangle(5, 2.0, 3.0).cell("FlipY", "1"))]
    {
        let doc = filled_with_only(shape);
        assert!(draw(&doc).r.rgba_premul == plain.r.rgba_premul, "{what}: another picture");
        let picture = fill_tile_picture(&doc, "Only", 100, OWN).expect("a fill pattern's tile");
        assert!((picture.width - 0.5).abs() < 1.0e-9 && (picture.height - 0.25).abs() < 1.0e-9, "{what}: {} by {}", picture.width, picture.height);
    }
}

/// The triangle and a circle of 0.1 inch on its right as one group turned by 90 degrees: a copy every 0.6 inch across and 0.25 inch up, upright, with the circle on the right. A member's own turn
/// counts.
#[test]
fn the_members_of_the_only_group_keep_their_places_and_turns() {
    let group = |angle: f64| {
        shape_at(5, 2.0, 3.0, 0.6, 0.25)
            .group()
            .cell("Angle", "1.5707963267948966")
            .child(
                triangle(6, 0.0, 0.0)
                    .cell("LocPinX", "0.25")
                    .cell("LocPinY", "0.125")
                    .cell("PinX", "0.25")
                    .cell("PinY", "0.125")
                    .cell("Angle", &angle.to_string()),
            )
            .child(circle_at(7, 0.55, 0.125, 0.1))
    };
    let pic = draw(&filled_with_only(group(0.0)));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    for (across, up) in [(0, 0), (4, 0), (0, 7), (2, 3)] {
        let (x, y) = (1.0 + 0.6 * f64::from(across), 1.0 + 0.25 * f64::from(up));
        assert!(pic.is(x + 0.08, y + 0.06, BLUE, 12), "the right angle of the copy at ({x}, {y}): {:?}", pic.at(x + 0.08, y + 0.06));
        assert!(pic.is_white(x + 0.42, y + 0.19), "the empty half of the copy at ({x}, {y}): {:?}", pic.at(x + 0.42, y + 0.19));
        assert!(pic.is(x + 0.55, y + 0.125, BLUE, 12), "the circle of the copy at ({x}, {y}): {:?}", pic.at(x + 0.55, y + 0.125));
    }
    // Turned by half a turn in the group, the triangle has its right angle at the upper right.
    let turned = draw(&filled_with_only(group(std::f64::consts::PI)));
    assert!(turned.is(1.42, 1.19, BLUE, 12) && turned.is_white(1.08, 1.06), "{:?} {:?}", turned.at(1.42, 1.19), turned.at(1.08, 1.06));
}

/// An upright line alone is a shape of no height turned by 90 degrees: it gives level rows an inch apart, as a level line does.
#[test]
fn an_upright_line_alone_gives_the_rows_of_a_level_one() {
    let line = |angle: &str| {
        let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.3), ("Y", 0.0)])];
        geometry_of(shape_at(5, 2.0, 5.0, 0.3, 0.0), rows)
            .cell("FillPattern", "0")
            .cell("LinePattern", "1")
            .cell("LineColor", "#000000")
            .cell("LineWeight", "0.08")
            .cell("Angle", angle)
    };
    let (level, upright) = (draw(&filled_with_only(line("0"))), draw(&filled_with_only(line("1.5707963267948966"))));
    assert!(level.is_dark(2.4, 2.02) && level.is_dark(2.4, 1.02) && level.is_white(2.4, 1.5), "rows at 1 and 2");
    assert!(level.r.rgba_premul == upright.r.rgba_premul, "the same rows");
}

/// With two or more top shapes the page is the frame, and the turn of each shape counts.
#[test]
fn one_of_two_top_shapes_keeps_its_turn() {
    let turned = triangle(5, 0.0, 0.0)
        .cell("LocPinX", "0.25")
        .cell("LocPinY", "0.125")
        .cell("PinX", "0.25")
        .cell("PinY", "0.125")
        .cell("Angle", &std::f64::consts::PI.to_string());
    let master = sized_master("Two", 1.0, 0.5, vec![turned, circle_at(6, 0.75, 0.25, 0.1)]);
    let pic = draw(&with_masters(page(5.0, 4.0).shape(wearing("Two", 1.0, 1.0, 3.0, 2.0)), vec![(master, 4)]));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    assert!(pic.is(1.42, 1.19, BLUE, 12) && pic.is_white(1.08, 1.06), "{:?} {:?}", pic.at(1.42, 1.19), pic.at(1.08, 1.06));
    assert!(pic.is(2.42, 1.69, BLUE, 12), "a page to the right and one up: {:?}", pic.at(2.42, 1.69));
}

/// The hatch of three loose lines, whose lines run past the page: its picture repeats with no gap.
#[test]
fn a_picture_of_loose_lines_that_run_past_the_page_repeats_with_no_gap() {
    let (s, sixth) = (0.6, 0.1);
    let line = |id: u32, x: f64, y: f64| {
        geometry_of(shape_at(id, x, y, s, s), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", s), ("Y", s)])])
            .cell("FillPattern", "0")
            .cell("LinePattern", "1")
            .cell("LineColor", "#000000")
            .cell("LineWeight", "0.04")
    };
    let master = sized_master("Loose", s, s, vec![line(5, 0.0, 0.0), line(6, -sixth, sixth), line(7, sixth, -sixth)]);
    assert_picture_is_the_fill("Loose", master, (s, s));
}

/// A master `Rules` on a letter page of one level black line, 0.3 inch long and 0.08 inch thick.
fn level_line() -> MasterBuilder {
    let rows = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.3), ("Y", 0.0)])];
    let shape = geometry_of(shape_at(5, 2.0, 5.0, 0.3, 0.0), rows)
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.08");
    MasterBuilder::new().name("Rules").cell("PageWidth", "8.5").cell("PageHeight", "11").cell("PageScale", "1").cell("DrawingScale", "1").shape(shape)
}

/// How dark each pixel of a PNG of black lines on the white ground of a tile is, its rows from the bottom.
fn darkness(png: &[u8]) -> Vec<Vec<u8>> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("a PNG");
    let mut bytes = vec![0; reader.output_buffer_size().expect("a size")];
    let frame = reader.next_frame(&mut bytes).expect("a frame");
    assert_eq!(frame.color_type, png::ColorType::Rgba);
    let row = |row: &[u8]| row.as_chunks::<4>().0.iter().map(|pixel| 255 - pixel[0]).collect();
    bytes[..frame.buffer_size()].chunks_exact(frame.width as usize * 4).rev().map(row).collect()
}

/// The picture of the tile of the master `master`, `w` by `h` inches of whole pixels at 100 to the inch, is what the page draws at the middle one of nine tiles, so that it repeats as the fill does.
fn assert_picture_is_the_fill(name: &str, master: MasterBuilder, (w, h): (f64, f64)) {
    let doc = with_masters(page(6.0, 6.0).shape(wearing(name, 1.0, 1.0, 3.0 * w, 3.0 * h)), vec![(master, 4)]);
    let picture = fill_tile_picture(&doc, name, (w.max(h) * 100.0).round() as u32, OWN).expect("a fill pattern's tile");
    assert!((picture.width - w).abs() < 1.0e-6 && (picture.height - h).abs() < 1.0e-6, "{} by {}", picture.width, picture.height);
    let (pic, picture) = (draw(&doc), darkness(&picture.png));
    assert_eq!((picture.len(), picture[0].len()), ((h * 100.0).round() as usize, (w * 100.0).round() as usize));
    for (up, row) in picture.iter().enumerate() {
        for (across, dark) in row.iter().enumerate() {
            let (x, y) = (1.0 + w + (across as f64 + 0.5) / 100.0, 1.0 + h + (up as f64 + 0.5) / 100.0);
            let on_the_page = 255 - pic.at(x, y)[0];
            assert!(dark.abs_diff(on_the_page) <= 8, "{name}: pixel {across}, {up} is {dark} in the picture and {on_the_page} on the page");
        }
    }
}

/// A level line alone stands at the lower edge of a tile one inch high: rows at 0, 1, 2 and 3 inches above the lower side of a fill 4 inches high, the lowest cut in half by that side, and none at
/// the upper side.
#[test]
fn a_level_line_alone_has_a_tile_an_inch_high() {
    for high in [4_u32, 2, 1] {
        let doc = with_masters(page(4.0, 6.0).shape(wearing("Rules", 1.0, 1.0, 1.0, f64::from(high))), vec![(level_line(), 4)]);
        let pic = draw(&doc);
        assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
        for row in 0..high {
            let y = 1.0 + f64::from(row);
            assert!(pic.is_dark(1.4, y + 0.02), "{high} inches: the upper half of the line at {y}: {:?}", pic.at(1.4, y + 0.02));
            assert_eq!(pic.is_dark(1.4, y - 0.02), row > 0, "{high} inches: the lower half of the line at {y}: {:?}", pic.at(1.4, y - 0.02));
            assert!(pic.is_white(1.4, y + 0.5), "{high} inches: nothing between two lines at {}", y + 0.5);
        }
        let top = 1.0 + f64::from(high);
        assert!(pic.is_white(1.4, top - 0.02), "{high} inches: no line at the upper side: {:?}", pic.at(1.4, top - 0.02));
    }
}

/// The picture of the level line's tile, 30 by 100 pixels: half of the line, four pixels, at the lower edge and half at the upper.
#[test]
fn a_picture_of_a_level_line_holds_half_of_it_at_either_edge() {
    assert_picture_is_the_fill("Rules", level_line(), (0.3, 1.0));
    let doc = with_masters(page(4.0, 6.0).shape(wearing("Rules", 1.0, 1.0, 1.0, 2.0)), vec![(level_line(), 4)]);
    let rows = darkness(&fill_tile_picture(&doc, "Rules", 100, OWN).expect("a fill pattern's tile").png);
    let dark: Vec<usize> = rows.iter().enumerate().filter(|(_, row)| row.iter().all(|dark| *dark > 250)).map(|(at, _)| at).collect();
    assert_eq!(dark, [0, 1, 2, 3, 96, 97, 98, 99]);
}

/// A hatch: a line from corner to corner of the box and one beside it on either side, which run past the box.
#[test]
fn a_picture_of_a_hatch_whose_lines_run_past_its_box_repeats_with_no_gap() {
    let (s, sixth) = (0.6, 0.1);
    let rows = [(0.0, 0.0), (-sixth, sixth), (sixth, -sixth)]
        .into_iter()
        .flat_map(|(x, y)| [("MoveTo", vec![("X", x), ("Y", y)]), ("LineTo", vec![("X", x + s), ("Y", y + s)])])
        .collect();
    let lines = geometry_of(shape_at(5, 0.0, 0.0, s, s), rows)
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineWeight", "0.04");
    let master = MasterBuilder::new()
        .name("Hatch")
        .cell("PageWidth", "0.6")
        .cell("PageHeight", "0.6")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(geom_flag(lines, "NoFill", "1"));
    assert_picture_is_the_fill("Hatch", master, (s, s));
}

/// A level line of 6 inches and 18 points from (1, 1), and its shadow under it, drawn with the master `Beads` of `shapes` on a page of 0.5 by 0.25 inch by the `PatternFlags` `flags`, sized to the
/// line.
fn beaded_line(shapes: Vec<ShapeBuilder>, flags: u32) -> Pic {
    let line = geometry_of(shape_at(1, 1.0, 1.0, 6.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 6.0), ("Y", 0.0)])])
        .cell("FillPattern", "0")
        .formula("LinePattern", "USE(\"Beads\")", "254")
        .cell("LineWeight", "0.25")
        .cell("LineColor", "#000000")
        .cell("LineCap", "1");
    let pic = draw(&with_masters(page(8.0, 2.0).shape(with_shadow(line, "0")), vec![(sized_master("Beads", 0.5, 0.25, shapes), flags)]));
    assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
    pic
}

/// Asserts a black disc of the radius `radius` round each of `middles` on the line of [`beaded_line`].
fn assert_beads(pic: &Pic, middles: impl Iterator<Item = f64>, radius: f64) {
    for x in middles.map(|along| 1.0 + along) {
        for (by, inside) in [(0.0, true), (radius - 0.015, true), (radius + 0.015, false)] {
            assert_eq!(pic.is_dark(x, 1.0 + by), inside, "{by} above the middle of a disc at {x}: {:?}", pic.at(x, 1.0 + by));
        }
        assert!(pic.is_dark(x - radius + 0.02, 1.0) && pic.is_dark(x + radius - 0.02, 1.0), "the two sides of a disc at {x}");
    }
}

/// Two loose circles of 0.1 inch at (0.125, 0.125) and (0.375, 0.125): the piece is the page, half an inch long and as high as the line is thick, so 12 copies and a circle every quarter inch.
/// Grouped, the piece is their box of 0.35 by 0.1 inch, two and a half times as large on the line: 7 copies.
#[test]
fn a_line_pattern_of_loose_shapes_repeats_by_its_page_and_one_of_a_group_by_its_box() {
    let circle = |id: u32, x: f64, y: f64| circle_at(id, x, y, 0.1).cell("FillForegnd", "#000000");
    let loose = beaded_line(vec![circle(5, 0.125, 0.125), circle(6, 0.375, 0.125)], 1);
    assert_beads(&loose, (0..24).map(|at| 0.125 + 0.25 * f64::from(at)), 0.05);
    assert!((1..24).all(|at| loose.is_white(1.0 + 0.25 * f64::from(at), 1.0)), "nothing halfway between two circles");
    let grouped = beaded_line(vec![shape_at(5, 0.075, 0.075, 0.35, 0.1).group().child(circle(6, 0.05, 0.05)).child(circle(7, 0.3, 0.05))], 1);
    // A copy is 6/7 inch long: each place along it is that share of its 0.35 inch.
    let along = |copy: i32, x: f64| 6.0 / 7.0 * (f64::from(copy) + x / 0.35);
    assert_beads(&grouped, (0..7).flat_map(|copy| [along(copy, 0.05), along(copy, 0.3)]), 0.125);
    assert!((0..7).all(|copy| grouped.is_white(1.0 + along(copy, 0.175), 1.0)), "nothing halfway between the circles of a pair");
}

/// A right triangle as the only shape gives one picture as it is, turned by 90 degrees and flipped, in every mode, with its shadow. Placed as a whole (mode 16) it is 12 copies, one every half inch,
/// the right angle at the lower left.
#[test]
fn the_only_shape_of_a_line_pattern_is_laid_without_its_own_turn_and_flips() {
    let black = || triangle(5, 2.0, 3.0).cell("FillForegnd", "#000000");
    for flags in [17, 1, 33] {
        let plain = beaded_line(vec![black()], flags);
        for copy in (0..12).filter(|_| flags == 17) {
            let x = 1.0 + 0.5 * f64::from(copy);
            assert!(
                plain.is_dark(x + 0.04, 0.915) && plain.is_dark(x + 0.04, 1.08),
                "the right angle of the copy at {x}: {:?}",
                plain.at(x + 0.04, 0.915)
            );
            assert!(plain.is_white(x + 0.42, 1.025), "the empty half of the copy at {x}: {:?}", plain.at(x + 0.42, 1.025));
            assert!(plain.is_dark(x + 0.04, 0.115) && plain.is_white(x + 0.42, 0.225), "the shadow of the copy at {x}");
        }
        for (cell, value) in [("Angle", std::f64::consts::FRAC_PI_2), ("FlipX", 1.0), ("FlipY", 1.0)] {
            let changed = beaded_line(vec![black().cell(cell, &value.to_string())], flags);
            assert!(changed.r.rgba_premul == plain.r.rgba_premul, "flags {flags}: {cell} {value} of the only shape changes the line");
        }
    }
}

/// The dashes of a pattern whose only shape is a group of two level marks are the same when the group is turned.
#[test]
fn the_dashes_of_a_turned_group_are_those_of_the_group() {
    let dashes = |angle: f64| {
        let mark = |id: u32, x: f64| {
            geometry_of(shape_at(id, x, 0.125, 0.1, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.1), ("Y", 0.0)])])
                .cell("FillPattern", "0")
                .cell("LinePattern", "1")
                .cell("LineColor", "#000000")
        };
        let group = shape_at(5, 1.0, 1.0, 0.5, 0.25).group().cell("Angle", &angle.to_string()).child(mark(6, 0.0)).child(mark(7, 0.25));
        let doc = with_masters(page(4.0, 4.0), vec![(sized_master("Marks", 8.5, 11.0, vec![group]), 1)]);
        diacraft_render::PatternDashes::of(&doc, 1).expect("a dash").on_line(0.25, 1.0).expect("a length")
    };
    assert_eq!(dashes(0.0).len(), 4);
    assert_eq!(dashes(std::f64::consts::FRAC_PI_2), dashes(0.0));
}

/// The dashes that a file without patterns has for a line pattern go by the same piece: two loose marks of 0.1 inch, a quarter inch apart, in the middle of a page of half an inch.
#[test]
fn the_dashes_of_loose_marks_are_shares_of_the_page() {
    let mark = |id: u32, x: f64| {
        geometry_of(shape_at(id, x, 0.125, 0.1, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.1), ("Y", 0.0)])])
            .cell("FillPattern", "0")
            .cell("LinePattern", "1")
            .cell("LineColor", "#000000")
    };
    let doc = with_masters(page(4.0, 4.0), vec![(sized_master("Marks", 0.5, 0.25, vec![mark(5, 0.0), mark(6, 0.25)]), 1)]);
    let dashes = diacraft_render::PatternDashes::of(&doc, 1).expect("a dash").on_line(0.25, 1.0).expect("a length");
    let expected = [0.4, 0.6, 0.4, 0.6];
    assert!(dashes.len() == 4 && dashes.iter().zip(expected).all(|(got, want)| (got - want).abs() < 1.0e-9), "{dashes:?}");
}

/// A guide at (`x`, `y`) of a master's page, with a line in it that a shape would draw.
pub(crate) fn guide(id: u32, x: f64, y: f64) -> ShapeBuilder {
    geometry_of(shape_at(id, x, y, 0.0, 0.0), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.0), ("Y", 0.2)])])
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .kind(ShapeType::Guide)
}

/// A guide counts as a top shape and is not drawn. One circle in the middle of a letter page and a guide show nothing in a small fill, for the page is the tile; on a page of half an inch they
/// repeat by it, a fill and a line alike, as one circle beside an unseen shape does.
#[test]
fn a_guide_counts_as_a_top_shape_of_a_pattern_and_is_not_drawn() {
    let fill = |shapes: Vec<ShapeBuilder>, (w, h): (f64, f64)| {
        let pic = draw(&with_masters(page(5.0, 4.0).shape(wearing("Dots", 1.0, 1.0, 3.0, 2.0)), vec![(sized_master("Dots", w, h, shapes), 4)]));
        assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
        pic
    };
    assert_eq!(fill(vec![guide(9, 0.1, 0.1), circle_at(5, 4.25, 5.5, 0.25)], (8.5, 11.0)).ink_pixels(), 0, "one shape and a guide on a letter page");
    let paged = fill(vec![guide(9, 0.1, 0.1), circle_at(5, 0.35, 0.25, 0.25)], (0.5, 0.5));
    circles(&paged, (1.35, 1.25), 0.5, 6, 4);
    assert!(paged.is_white(1.1, 1.2) && paged.is_white(1.6, 1.7), "the line in the guide is not drawn: {:?}", paged.at(1.1, 1.2));

    let unseen = || rect(8, 0.0, 0.0, 0.1, 0.1).cell("FillPattern", "0").cell("LinePattern", "0");
    let bead = || circle_at(5, 0.35, 0.125, 0.1).cell("FillForegnd", "#000000");
    let line = beaded_line(vec![guide(9, 0.1, 0.0), bead()], 1);
    assert_beads(&line, (0..12).map(|copy| 0.35 + 0.5 * f64::from(copy)), 0.05);
    assert!(line.r.rgba_premul == beaded_line(vec![unseen(), bead()], 1).r.rgba_premul, "a line of one shape and a guide");
}

/// One centred copy of a line alone, level or upright, stands in the middle of the fill: the inch that a side of no length has counts for a tile that repeats.
#[test]
fn a_centred_line_alone_stands_in_the_middle_of_the_fill() {
    let upright =
        geometry_of(shape_at(5, 2.0, 5.0, 0.0, 0.3), vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.0), ("Y", 0.3)])])
            .cell("FillPattern", "0")
            .cell("LinePattern", "1")
            .cell("LineColor", "#0000FF")
            .cell("LineWeight", "0.08");
    let centred = |name: &str, master: MasterBuilder| {
        let pic = draw(&with_masters(page(5.0, 5.0).shape(wearing(name, 1.0, 1.0, 3.0, 3.0)), vec![(master, 4 | 0x1000)]));
        assert_eq!(pic.r.count(SkipKind::CustomPattern), 0, "{:?}", pic.r.skipped);
        pic.ink_box().expect("a line")
    };
    let near = |a: f64, b: f64| (a - b).abs() < 0.02;
    let (x0, y0, x1, y1) = centred("Rules", level_line());
    assert!(near((x0 + x1) / 2.0, 2.5) && near((y0 + y1) / 2.0, 2.5) && near(y1 - y0, 0.08), "a level line: {x0} to {x1}, {y0} to {y1}");
    let (x0, y0, x1, y1) = centred("Post", sized_master("Post", 8.5, 11.0, vec![upright]));
    assert!(near((x0 + x1) / 2.0, 2.5) && near((y0 + y1) / 2.0, 2.5) && near(x1 - x0, 0.08), "an upright line: {x0} to {x1}, {y0} to {y1}");
}

/// The picture of a centred level line, 30 by 100 pixels, has the line in its middle, for the program that shows it centres the picture.
#[test]
fn a_picture_of_a_centred_level_line_has_the_line_in_its_middle() {
    let doc = with_masters(page(4.0, 6.0).shape(wearing("Rules", 1.0, 1.0, 1.0, 2.0)), vec![(level_line(), 4 | 0x1000)]);
    let picture = fill_tile_picture(&doc, "Rules", 100, OWN).expect("a fill pattern's tile");
    assert!((picture.width - 0.3).abs() < 1.0e-6 && (picture.height - 1.0).abs() < 1.0e-6, "{} by {}", picture.width, picture.height);
    let rows = darkness(&picture.png);
    let dark: Vec<usize> = rows.iter().enumerate().filter(|(_, row)| row.iter().all(|dark| *dark > 250)).map(|(at, _)| at).collect();
    assert_eq!(dark, (46..54).collect::<Vec<_>>());
}

fn zigzag_on_letter() -> MasterBuilder {
    let shape = geometry_of(
        shape_at(5, 0.0, 0.0, 0.5, 0.2),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.25), ("Y", 0.2)]), ("LineTo", vec![("X", 0.5), ("Y", 0.0)])],
    )
    .cell("FillPattern", "0")
    .cell("LinePattern", "1")
    .cell("LineWeight", "0");
    MasterBuilder::new()
        .name("Zigzag")
        .cell("PageWidth", "8.5")
        .cell("PageHeight", "11")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(geom_flag(shape, "NoFill", "1"))
}

#[test]
fn a_line_pattern_draws_the_same_bytes_whatever_the_masters_page() {
    let small = with_masters(page(4.0, 4.0).shape(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0))), vec![(zigzag(0.5), 1)]);
    let letter = with_masters(page(4.0, 4.0).shape(patterned_line("Zigzag", (0.5, 2.0), (3.5, 2.0))), vec![(zigzag_on_letter(), 1)]);
    let (small, letter) = (draw(&small), draw(&letter));
    assert_eq!(small.r.count(SkipKind::CustomPattern), 0, "{:?}", small.r.skipped);
    assert_eq!(letter.r.count(SkipKind::CustomPattern), 0, "{:?}", letter.r.skipped);
    assert!(small.r.rgba_premul == letter.r.rgba_premul, "the same line pattern on a letter page and a fitted page");
}
