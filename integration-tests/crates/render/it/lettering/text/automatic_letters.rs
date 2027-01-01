//! Letters of the automatic colour: black or white by the ground they are drawn on, which is worked out when they are drawn. The shape is 3 by 2 inches over the lower left of
//! the page, with one word in its middle, and its `Color` holds the mark of an automatic colour unless a test says otherwise.

use diacraft_color::Rgba;
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, RowKey, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_render::with_face_reader;
use diacraft_testkit::build::{DocBuilder, ShapeBuilder};

use crate::support::*;

const NAVY: &str = "#000080";
const CREAM: &str = "#ffffcc";
const WHITE: Option<&str> = Some("FFFFFF");
const BLACK: Option<&str> = Some("000000");
/// The words have the colour of their cell.
const THE_CELLS: Option<&str> = None;

fn colour_cell() -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")
}

/// The shape with a word of a quarter of an inch over all of it.
fn worded(shape: ShapeBuilder) -> ShapeBuilder {
    let block =
        [("TxtWidth", "3"), ("TxtHeight", "2"), ("TxtPinX", "1.5"), ("TxtPinY", "1"), ("TxtLocPinX", "1.5"), ("TxtLocPinY", "1"), ("TxtAngle", "0")];
    let shape = block.into_iter().fold(shape, |shape, (cell, value)| shape.cell(cell, value));
    shape.row_cell("Character", None, RowKey::Ix(0), "Size", "0.25").text("Word")
}

fn automatic(shape: ShapeBuilder) -> ShapeBuilder {
    worded(shape).set(colour_cell(), Cell::automatic_colour())
}

fn plate(id: u32, fill: &str) -> ShapeBuilder {
    rect(id, 0.5, 0.5, 3.0, 2.0).cell("FillForegnd", fill)
}

pub(super) fn ring(shape: ShapeBuilder, fill: &str) -> ShapeBuilder {
    let hole = [(0.8, 0.55), (0.8, 1.45), (2.2, 1.45), (2.2, 0.55), (0.8, 0.55)];
    let mut rows = rect_rows(3.0, 2.0);
    rows.extend(hole.into_iter().zip(["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]).map(|((x, y), kind)| (kind, vec![("X", x), ("Y", y)])));
    geometry_of(shape, rows).cell("FillForegnd", fill)
}

fn place_block(shape: ShapeBuilder, [x, y]: [&str; 2], [w, h]: [&str; 2], [local_x, local_y]: [&str; 2]) -> ShapeBuilder {
    let pairs = [("TxtPinX", x), ("TxtPinY", y), ("TxtWidth", w), ("TxtHeight", h), ("TxtLocPinX", local_x), ("TxtLocPinY", local_y)];
    pairs.into_iter().fold(shape, |shape, (cell, value)| shape.cell(cell, value))
}

/// A plate of the pattern `number` with the marks `fore` on `back`.
fn patterned(number: &str, [fore, back]: [&str; 2]) -> ShapeBuilder {
    plate(1, fore).cell("FillPattern", number).cell("FillBkgnd", back)
}

/// A plate of a gradient with a stop of each of `colours`, evenly spread.
fn gradient(dir: &str, colours: &[&str]) -> ShapeBuilder {
    let last = colours.len().saturating_sub(1).max(1) as f64;
    colours.iter().zip(0_u32..).fold(plate(1, "#00ff00").cell("FillGradientEnabled", "1").cell("FillGradientDir", dir), |shape, (colour, ix)| {
        let place = (f64::from(ix) / last).to_string();
        shape.row_cell("FillGradient", None, RowKey::Ix(ix), "GradientStopColor", colour).row_cell(
            "FillGradient",
            None,
            RowKey::Ix(ix),
            "GradientStopPosition",
            &place,
        )
    })
}

fn at(path: &[u32]) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: path.to_vec() }
}

/// The colour that the words of the shape at `path` are drawn in, where it is not their cell's.
fn colour_at(doc: &Document, path: &[u32]) -> Option<String> {
    with_face_reader(doc, |read| read.words_colour(&at(path), 0)).map(|colour| colour.hex())
}

fn colour(shape: ShapeBuilder) -> Option<String> {
    colour_at(&one_page(vec![shape]), &[0])
}

/// How many pixels of the picture are `colour`, or as good as.
fn pixels_of(pic: &Pic, colour: Rgba) -> usize {
    let near = |a: u8, b: u8| a.abs_diff(b) <= 3;
    pic.r.rgba_premul.as_chunks::<4>().0.iter().filter(|p| near(p[0], colour.r) && near(p[1], colour.g) && near(p[2], colour.b)).count()
}

#[test]
fn letters_on_a_plain_fill_are_white_up_to_the_threshold_and_black_past_it() {
    for fill in ["#000000", NAVY, "#ff0000", "#0000ff", "#008080", "#808080", "#9e9e9e", "#00b800", "#729fce"] {
        assert_eq!(colour(automatic(plate(1, fill))).as_deref(), WHITE, "{fill}");
    }
    for fill in ["#9f9f9f", "#00b900", "#729fcf", "#ff8000", "#ffcc99", "#ffffff"] {
        assert_eq!(colour(automatic(plate(1, fill))).as_deref(), BLACK, "{fill}");
    }
}

/// The picture has no white but the page's one and three quarter inches round the shape, unless the letters are white.
#[test]
fn the_letters_of_the_picture_have_that_colour() {
    let letters = |fill: &str, colour: Rgba| {
        let without = one_page(vec![plate(1, fill)]);
        let with = one_page(vec![automatic(plate(1, fill))]);
        pixels_of(&draw(&with), colour).saturating_sub(pixels_of(&draw(&without), colour))
    };
    assert!(letters(NAVY, Rgba::WHITE) > 50, "white letters on navy: {}", letters(NAVY, Rgba::WHITE));
    assert_eq!(letters(NAVY, Rgba::BLACK), 0);
    assert!(letters(CREAM, Rgba::BLACK) > 50, "black letters on cream: {}", letters(CREAM, Rgba::BLACK));
    assert_eq!(letters(CREAM, Rgba::WHITE), 0);
}

#[test]
fn letters_wholly_beside_a_dark_plate_are_black_on_the_page() {
    let plate = || plate(1, NAVY).cell("PinX", "2").cell("PinY", "2").cell("LinePattern", "0");
    let on_page = |shape| base().page(1, page(7.0, 6.0).shape(shape)).build();
    let bare = draw(&on_page(plate()));
    for (side, pin) in [("below", ["1.5", "-0.6"]), ("above", ["1.5", "2.6"]), ("left", ["-1", "1"]), ("right", ["4", "1"])] {
        let shape = place_block(automatic(plate()), pin, ["1.5", "0.6"], ["0.75", "0.3"]);
        let doc = on_page(shape);
        let pic = draw(&doc);
        let (width, height) = (pic.r.width, pic.r.height);
        let pixel = |x, y| ((f64::from(x) + 0.5) / pic.ppi, pic.page_h - (f64::from(y) + 0.5) / pic.ppi);
        let mut on_plate =
            (0..height).flat_map(|y| (0..width).map(move |x| pixel(x, y))).filter(|(x, y)| (2.0..5.0).contains(x) && (2.0..4.0).contains(y));
        assert!(on_plate.all(|(x, y)| pic.at(x, y) == bare.at(x, y)), "{side}: the plate keeps its colour");
        assert!(pixels_of(&pic, Rgba::BLACK) > 50, "{side}: black letters outside the plate");
        assert_eq!(colour_at(&doc, &[0]).as_deref(), BLACK, "{side}");
    }
}

#[test]
fn letters_touching_the_edge_are_black_and_overlapping_letters_are_white() {
    let on = |y| {
        let shape =
            automatic(plate(1, NAVY)).cell("TxtPinY", y).cell("VerticalAlign", "0").row_cell("Character", None, RowKey::Ix(0), "Size", "0.08");
        colour(shape)
    };
    assert_eq!(on("-1").as_deref(), BLACK, "touching");
    assert_eq!(on("-0.9995").as_deref(), BLACK, "within the edge tolerance");
    assert_eq!(on("-0.9").as_deref(), WHITE, "overlapping by a tenth of an inch");
}

#[test]
fn letters_below_the_plate_are_white_on_a_dark_text_background() {
    let below = || automatic(plate(1, NAVY)).cell("TxtPinY", "-1.2").cell("TextBkgnd", NAVY);
    assert_eq!(colour(below().cell("TextBkgndTrans", "0")).as_deref(), WHITE);
    assert_eq!(colour(below().cell("TextBkgndTrans", "1")).as_deref(), BLACK);
}

#[test]
fn the_turn_of_the_text_block_decides_which_ground_the_letters_take() {
    let below_when_turned = || place_block(automatic(plate(1, NAVY)), ["1.5", "-0.45"], ["0.8", "2.4"], ["0.7", "0.3"]);
    let over_when_turned = || place_block(automatic(plate(1, NAVY)), ["-0.15", "1.5"], ["2.4", "0.8"], ["2.2", "0.8"]);
    let quarter = std::f64::consts::FRAC_PI_2.to_string();
    for (flip_x, flip_y) in [("0", "0"), ("0", "1"), ("1", "0")] {
        let on = |shape: ShapeBuilder, angle| colour(shape.cell("FlipX", flip_x).cell("FlipY", flip_y).cell("TxtAngle", angle));
        assert_eq!(on(below_when_turned(), &quarter).as_deref(), BLACK, "turned away, FlipX {flip_x}, FlipY {flip_y}");
        assert_eq!(on(below_when_turned(), "0").as_deref(), WHITE, "over the plate without a turn");
        assert_eq!(on(over_when_turned(), &quarter).as_deref(), WHITE, "turned over the plate, FlipX {flip_x}, FlipY {flip_y}");
        assert_eq!(on(over_when_turned(), "0").as_deref(), BLACK, "beside the plate without a turn");
    }
}

#[test]
fn letters_with_no_text_block_cells_take_the_shapes_fill() {
    let shape = plate(1, NAVY).text("Word").set(colour_cell(), Cell::automatic_colour());
    assert_eq!(colour(shape).as_deref(), WHITE);
}

#[test]
fn automatic_letters_in_the_hole_of_a_dark_ring_are_black() {
    let at = |y| colour(automatic(ring(shape_at(1, 0.5, 0.5, 3.0, 2.0), NAVY)).cell("TxtPinY", y));
    assert_eq!(at("1.75").as_deref(), WHITE, "over the ring");
    assert_eq!(at("1").as_deref(), BLACK, "in its hole");
}

#[test]
fn automatic_letters_stay_white_when_most_of_the_word_is_over_the_fill() {
    let on = |w: f64| {
        let shape = automatic(rect(1, 1.0, 0.5, w, 2.0).cell("FillForegnd", NAVY)).cell("TxtPinX", &(w / 2.0).to_string());
        colour(shape)
    };
    assert_eq!(on(0.55).as_deref(), WHITE, "the word is a little wider than the plate");
    assert_eq!(on(0.21).as_deref(), BLACK, "the word is three times as wide as the plate");
}

#[test]
fn automatic_letters_stay_white_on_translucent_dark_fill_and_dark_hatch() {
    assert_eq!(colour(automatic(plate(1, NAVY)).cell("FillForegndTrans", "0.3")).as_deref(), WHITE);
    assert_eq!(colour(automatic(patterned("5", [NAVY, NAVY]))).as_deref(), WHITE);
}

#[test]
fn a_text_block_cell_without_a_number_keeps_the_shapes_fill() {
    let below = || automatic(plate(1, NAVY)).cell("TxtPinY", "-1.2");
    for (cell, value) in [("TxtWidth", "unknown"), ("TxtAngle", "unknown"), ("TxtAngle", ""), ("TxtAngle", "1.#INF"), ("TxtPinY", "-1.#INF")] {
        assert_eq!(colour(below().cell(cell, value)).as_deref(), WHITE, "{cell} = {value:?}");
    }
}

#[test]
fn the_letters_follow_a_move_of_the_block_below_the_shape() {
    let mut doc = one_page(vec![automatic(plate(1, NAVY).cell("PinY", "1.5").cell("LinePattern", "0"))]);
    let sheet = SheetRef::Shape(at(&[0]));
    let mut renderer = untimed();
    assert_eq!(colour_at(&doc, &[0]).as_deref(), WHITE);
    assert_eq!(pixels_of(&draw_with(&mut renderer, &doc), Rgba::BLACK), 0);

    let edit = CellEdit::Value(Value::from_text("-1.2"));
    doc.write_cell(&sheet, &CellAddr::direct("TxtPinY"), edit, WriteOrigin::Drawing).unwrap();
    assert_eq!(colour_at(&doc, &[0]).as_deref(), BLACK);
    assert!(pixels_of(&draw_with(&mut renderer, &doc), Rgba::BLACK) > 50);
    let Lookup::Found(stored) = doc.sheet_of(&sheet).unwrap().lookup(&colour_cell()) else { panic!("the colour cell is missing") };
    assert_eq!(stored, &Cell::automatic_colour());
}

#[test]
fn a_gradient_counts_as_the_middle_of_its_first_and_last_colour() {
    for dir in ["0", "3"] {
        assert_eq!(colour(automatic(gradient(dir, &["#646464", "#d8d8d8"]))).as_deref(), WHITE, "{dir}");
        assert_eq!(colour(automatic(gradient(dir, &["#646464", "#d9d9d9"]))).as_deref(), BLACK, "{dir}");
    }
    assert_eq!(colour(automatic(gradient("0", &["#646464", "#ffffff", "#ffffff", "#d8d8d8"]))).as_deref(), WHITE, "the stops between do not count");
}

#[test]
fn a_pattern_counts_as_the_middle_of_its_two_colours() {
    for (number, colours, want) in [
        ("2", ["#3d3d3d", "#ffffff"], WHITE),
        ("2", ["#3e3e3e", "#ffffff"], BLACK),
        ("9", ["#c8c8c8", "#747474"], WHITE),
        ("24", ["#c8c8c8", "#757575"], BLACK),
    ] {
        assert_eq!(colour(automatic(patterned(number, colours))).as_deref(), want, "pattern {number} of {colours:?}");
    }
}

/// What shows through an empty ground is the paper, so the ground counts as white and not as the colour of its cell.
#[test]
fn an_empty_ground_of_a_pattern_counts_as_white_paper() {
    let over_nothing = |fore: &str| colour(automatic(patterned("2", [fore, "#000000"]).cell("FillBkgndTrans", "1")));
    for (fore, want) in [("#336699", BLACK), ("#3d3d3d", WHITE), ("#3e3e3e", BLACK)] {
        assert_eq!(over_nothing(fore).as_deref(), want, "{fore}");
    }
}

#[test]
fn a_see_through_fill_is_mixed_with_white_whatever_lies_below() {
    let black = |trans: &str| automatic(plate(1, "#000000").cell("FillForegndTrans", trans));
    assert_eq!(colour(black("0.62")).as_deref(), WHITE);
    assert_eq!(colour(black("0.63")).as_deref(), BLACK);
    let over_black = one_page(vec![plate(2, "#000000"), black("0.63")]);
    assert_eq!(colour_at(&over_black, &[1]).as_deref(), BLACK);
    let hatched = automatic(patterned("2", ["#000000", "#000000"]).cell("FillForegndTrans", "0.63").cell("FillBkgndTrans", "0.63"));
    assert_eq!(colour(hatched).as_deref(), BLACK);
}

/// R47, item 2: no words are white on white paper.
#[test]
fn a_fill_that_is_not_drawn_does_not_count() {
    let connector = |rows| geometry_of(shape_at(1, 0.5, 0.5, 3.0, 2.0), rows).cell("FillForegnd", NAVY).cell("BeginX", "0.5").cell("EndX", "3.5");
    let straight = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 3.0), ("Y", 2.0)])];
    let route = vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 3.0), ("Y", 0.0)]), ("LineTo", vec![("X", 3.0), ("Y", 2.0)])];
    for (what, shape) in [
        ("no fill", plate(1, NAVY).cell("FillPattern", "0")),
        ("an open path", geom_flag(plate(1, NAVY), "NoFill", "1")),
        ("a path that is not shown", geom_flag(plate(1, NAVY), "NoShow", "1")),
        ("no outline at all", shape_at(1, 0.5, 0.5, 3.0, 2.0).cell("FillForegnd", NAVY)),
        ("a line", connector(straight)),
        ("a connector", geom_flag(connector(route), "NoFill", "1")),
    ] {
        assert_eq!(colour(automatic(shape)).as_deref(), BLACK, "{what}");
    }
    assert_eq!(colour(automatic(connector(rect_rows(3.0, 2.0)))).as_deref(), WHITE, "an arrow of a filled outline between two ends");
}

#[test]
fn a_shape_below_and_a_group_do_not_count() {
    let bare = |id| automatic(plate(id, CREAM).cell("FillPattern", "0"));
    let stacked = one_page(vec![plate(1, NAVY), bare(2)]);
    assert_eq!(colour_at(&stacked, &[1]).as_deref(), BLACK);
    let group = |member: ShapeBuilder| shape_at(1, 0.0, 0.0, 4.0, 4.0).group().cell("FillForegnd", NAVY).child(plate(2, NAVY)).child(member);
    assert_eq!(colour_at(&one_page(vec![group(bare(3))]), &[0, 1]).as_deref(), BLACK);
    assert_eq!(colour_at(&one_page(vec![group(automatic(plate(3, NAVY)))]), &[0, 1]).as_deref(), WHITE);
}

#[test]
fn the_background_of_the_text_block_is_the_ground_where_there_is_one() {
    let on = |ground: &str, trans: &str, fill: &str| colour(automatic(plate(1, fill)).cell("TextBkgnd", ground).cell("TextBkgndTrans", trans));
    assert_eq!(on(CREAM, "0", NAVY).as_deref(), BLACK);
    assert_eq!(on(NAVY, "0", CREAM).as_deref(), WHITE);
    assert_eq!(on(CREAM, "1", NAVY).as_deref(), WHITE, "one that nobody sees");
    assert_eq!(on("0", "0", NAVY).as_deref(), WHITE, "none");
}

#[test]
fn a_chosen_colour_is_left_alone_black_too() {
    for chosen in ["0", "#000000", "#ff0000"] {
        let shape = worded(plate(1, NAVY)).row_cell("Character", None, RowKey::Ix(0), "Color", chosen);
        assert_eq!(colour(shape).as_deref(), THE_CELLS, "{chosen}");
    }
}

/// The nearest cell decides: the mark of the root style counts for a shape whose rows and styles name no colour, and a colour nearer than it ends it.
#[test]
fn the_mark_counts_where_the_colour_is_found() {
    let marked_root = |shape: ShapeBuilder| -> Document {
        let root: DocBuilder = base().root(|root| root.set(colour_cell(), Cell::automatic_colour()));
        root.page(1, page(4.0, 4.0).shape(shape)).build()
    };
    assert_eq!(colour_at(&marked_root(worded(plate(1, NAVY))), &[0]).as_deref(), WHITE);
    let red = worded(plate(1, NAVY)).row_cell("Character", None, RowKey::Ix(0), "Color", "#ff0000");
    assert_eq!(colour_at(&marked_root(red), &[0]).as_deref(), THE_CELLS);
    assert_eq!(colour(worded(plate(1, NAVY))).as_deref(), THE_CELLS, "a root with no mark");
}

/// R47, item 3: one renderer draws the drawing before and after the change, as the window does.
#[test]
fn the_letters_follow_a_change_of_the_fill() {
    let mut doc = one_page(vec![automatic(plate(1, CREAM))]);
    let before = doc.clone();
    let mut renderer = untimed();
    let first = draw_with(&mut renderer, &doc);
    let edit = CellEdit::Value(Value::from_text(NAVY));
    doc.write_cell(&SheetRef::Shape(at(&[0])), &CellAddr::direct("FillForegnd"), edit, WriteOrigin::Drawing).unwrap();
    let dark = draw_with(&mut renderer, &doc);
    assert_eq!(dark.r.rgba_premul, draw(&one_page(vec![automatic(plate(1, NAVY))])).r.rgba_premul);
    assert_eq!(colour_at(&doc, &[0]).as_deref(), WHITE);
    assert_eq!(draw_with(&mut renderer, &before).r.rgba_premul, first.r.rgba_premul);
}
