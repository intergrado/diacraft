//! Letters of the automatic colour: black or white by the ground they are drawn on, which is worked out when they are drawn. The shape is 3 by 2 inches over the lower left of
//! the page, with one word in its middle, and its `Color` holds the mark of an automatic colour unless a test says otherwise.

use diacraft_color::Rgba;
use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, RowKey, ShapeRef, SheetRef, Value, WriteOrigin};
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

/// How many pixels of the picture of `doc` are `colour`, or as good as.
fn pixels_of(doc: &Document, colour: Rgba) -> usize {
    let near = |a: u8, b: u8| a.abs_diff(b) <= 3;
    draw(doc).r.rgba_premul.as_chunks::<4>().0.iter().filter(|p| near(p[0], colour.r) && near(p[1], colour.g) && near(p[2], colour.b)).count()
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
        pixels_of(&with, colour).saturating_sub(pixels_of(&without, colour))
    };
    assert!(letters(NAVY, Rgba::WHITE) > 50, "white letters on navy: {}", letters(NAVY, Rgba::WHITE));
    assert_eq!(letters(NAVY, Rgba::BLACK), 0);
    assert!(letters(CREAM, Rgba::BLACK) > 50, "black letters on cream: {}", letters(CREAM, Rgba::BLACK));
    assert_eq!(letters(CREAM, Rgba::WHITE), 0);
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
