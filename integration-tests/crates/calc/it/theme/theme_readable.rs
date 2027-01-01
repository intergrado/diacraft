//! The colour of words on a theme of DiaCraft's own: the lists' colour where it reads at 4.5 to 1 on what the words stand on, else the
//! first of the theme's dark colour, its light one, white and black that does. A theme with any other GUID answers with its lists' colour each time. Everything is composed in code.

use std::sync::Arc;

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, OperandMode, Rgb, Value, WordsCells, changes_between, commit_changed};
use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Owner, RowKey, ShapeRef, SheetRef, Theme, Value as Held, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::{ThemeXml, font_props, gradient, scheme_clr, solid};

const SCHEMES: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The GUID of a theme of another program, and one of the pattern of DiaCraft's own.
const ANOTHER: &str = "{11111111-2222-4333-8444-555555555555}";
const OURS: &str = "{D1AC4AF7-0000-4000-8000-000000000028}";

const DARK: &str = "#203040";
const WHITE: &str = "#ffffff";
const BLACK: &str = "#000000";

/// The cells of a fill that a shape of a theme leaves to it.
const FILL: [&str; 4] = ["FillPattern", "FillForegnd", "FillForegndTrans", "FillGradientEnabled"];

/// The composed theme with `dk1` `#203040`: the font entries 1 to 6 are white, `dk1`, the colour of the font cell, and white; the fills 1 to 6 are the colour, white, a gradient whose middle is
/// dark, one whose middle is pale, no fill, and the colour seen through by three quarters.
fn theme() -> ThemeXml {
    let ph = |mods: &[(&str, i32)]| scheme_clr("phClr", mods);
    let (white, dark) = (scheme_clr("lt1", &[]), scheme_clr("dk1", &[]));
    let mut x = ThemeXml::default();
    x.colours[0] = "203040";
    x.colours[1] = "ffffff";
    x.fonts = vec![
        font_props(0, &white),
        font_props(0, &dark),
        font_props(0, &ph(&[])),
        font_props(0, &white),
        font_props(0, &white),
        font_props(0, &white),
    ];
    x.connector_fonts = vec![font_props(0, &white); 3];
    x.fills = vec![
        solid(&ph(&[])),
        solid(&white),
        gradient(&[(0, ph(&[])), (100_000, ph(&[("shade", 50000)]))], 5_400_000),
        gradient(&[(0, white.clone()), (100_000, ph(&[("tint", 30000)]))], 5_400_000),
        "<a:noFill/>".to_owned(),
        solid(&ph(&[("alpha", 25000)])),
    ];
    x.fill_props = vec!["<vt:fillProps pattern=\"1\"/>".to_owned(); 6];
    x
}

fn words() -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")
}

/// [`theme`] with a light colour, `lt1`, that is no pure white, as a colour set has.
fn with_a_light_colour(guid: &str) -> Arc<Theme> {
    let mut x = theme();
    x.colours[1] = "f4efe3";
    x.part_with_guid(guid)
}

/// A shape of 2 by 1 inches on the theme, whose fill and words are the theme's: the font entry `font`, the fill entry `fill` and the fill colour accent 1, `#204060`.
fn shape(id: u32, font: &str, fill: &str) -> ShapeBuilder {
    let shape = SCHEMES.iter().fold(ShapeBuilder::new(id), |shape, cell| shape.cell(cell, "40"));
    let shape = FILL.iter().fold(shape, |shape, cell| shape.formula(cell, "THEMEVAL()", "Themed"));
    // The rows of two stops, as the style that a shape follows holds them.
    let shape = [0, 1].into_iter().fold(shape, |shape, ix| {
        ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"]
            .iter()
            .fold(shape, |shape, cell| shape.row_formula("FillGradient", None, RowKey::Ix(ix), cell, "THEMEVAL()", "Themed"))
    });
    shape
        .cell("Width", "2")
        .cell("Height", "1")
        .cell("QuickStyleFillColor", "2")
        .cell("QuickStyleFillMatrix", fill)
        .cell("QuickStyleFontMatrix", font)
        .cell("QuickStyleVariation", "0")
        .row_formula("Character", None, RowKey::Ix(0), "Color", "THEMEVAL()", "Themed")
}

/// A shape with a plain fill of its own.
fn filled(font: &str, colour: &str) -> ShapeBuilder {
    shape(1, font, "1").cell("FillForegnd", colour).cell("FillPattern", "1").cell("FillGradientEnabled", "0").cell("FillForegndTrans", "0")
}

/// A text block of `wide` by `high` inches whose lower left corner is at `x`, `y` of the shape's own frame.
fn block(shape: ShapeBuilder, x: f64, y: f64, wide: f64, high: f64) -> ShapeBuilder {
    let cells = [("TxtWidth", wide), ("TxtHeight", high), ("TxtPinX", x), ("TxtPinY", y), ("TxtLocPinX", 0.0), ("TxtLocPinY", 0.0)];
    cells.into_iter().fold(shape, |shape, (cell, value)| shape.cell(cell, &value.to_string()))
}

fn drawing(shapes: impl IntoIterator<Item = ShapeBuilder>, guid: &str) -> Document {
    let page = shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape);
    let mut doc = DocBuilder::new().page(1, page).build();
    doc.themes.push(theme().part_with_guid(guid));
    doc
}

fn sheet(at: usize) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), u32::try_from(at).unwrap()))
}

fn context(operands: OperandMode) -> EvalCtx {
    EvalCtx::new(EvalOptions { operands, ..EvalOptions::default() }, Budget::default())
}

fn hex(value: &Value) -> String {
    match value {
        Value::Color(c) => format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b),
        other => format!("{other:?}"),
    }
}

/// The colour of the words of the shape numbered `at`: as a picture reads the cells and as a recalculation works them out, alone and kept by the look, which must all be one.
fn shown_at(doc: &Document, at: usize) -> String {
    let asked = CellAddress::new(sheet(at), words());
    let mut found: Vec<String> = Vec::new();
    for operands in [OperandMode::Cached, OperandMode::Live] {
        found.push(hex(&Evaluator::new(doc, &mut context(operands)).evaluate(&asked)));
        found.push(hex(&Evaluator::new(doc, &mut context(operands)).theme_answer(&asked).expect("the call alone")));
    }
    assert!(found.iter().all(|colour| *colour == found[0]), "read, kept, worked out, kept: {found:?}");
    found.swap_remove(0)
}

fn shown(shape: ShapeBuilder) -> String {
    shown_at(&drawing([shape], OURS), 0)
}

#[test]
fn words_that_do_not_read_on_a_plain_fill_take_the_dark_colour_then_white_then_black() {
    // The font entry, the fill, and the words on a theme of DiaCraft's and on any other.
    for (font, fill, ours, another) in [
        ("1", "#F0E0A0", DARK, WHITE),
        ("1", "#204060", WHITE, WHITE),
        ("1", "#808080", BLACK, WHITE),
        ("2", "#204060", WHITE, DARK),
        ("2", "#F0E0A0", DARK, DARK),
    ] {
        assert_eq!(shown(filled(font, fill)), ours, "entry {font} on {fill}");
        assert_eq!(shown_at(&drawing([filled(font, fill)], ANOTHER), 0), another, "entry {font} on {fill}, the theme of another program");
    }
    // The GUID is told in either letter case, and only by its beginning.
    for (guid, want) in [(OURS.to_ascii_lowercase(), DARK), (format!("x{OURS}"), WHITE), ("{D1AC4AF6-0000-4000-8000-000000000028}".to_owned(), WHITE)]
    {
        assert_eq!(shown_at(&drawing([filled("1", "#F0E0A0")], &guid), 0), want, "{guid}");
    }
}

/// The fourth entry of the lists is the colour of words on a dark fill, and pure white comes after it.
#[test]
fn the_light_colour_of_the_theme_comes_before_white() {
    let on = |shape: ShapeBuilder, guid: &str| {
        let mut doc = drawing([shape], guid);
        *doc.themes.get_mut(0).expect("the theme") = with_a_light_colour(guid);
        shown_at(&doc, 0)
    };
    assert_eq!(on(filled("2", "#204060"), OURS), "#f4efe3");
    assert_eq!(on(filled("2", "#F0E0A0"), OURS), DARK);
    assert_eq!(on(filled("2", "#757575"), OURS), WHITE, "a grey on which white reads and the light colour does not");
    assert_eq!(on(filled("2", "#808080"), OURS), BLACK);
    assert_eq!(on(filled("2", "#204060"), ANOTHER), DARK, "the theme of another program");
}

#[test]
fn the_words_go_by_the_fill_the_theme_gives() {
    // The ten stops that a shape of a theme leaves to it, as it leaves its fill: a gradient with no stops is the two colours of the fill.
    let themed_stops = |shape: ShapeBuilder| {
        let cells = ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"];
        let stops = (0..10).flat_map(|ix| cells.map(|cell| (ix, cell)));
        stops.fold(shape, |shape, (ix, cell)| shape.row_formula("FillGradient", None, RowKey::Ix(ix), cell, "THEMEVAL()", "Themed"))
    };
    // Fill 1 is `#204060`, 2 white, 3 a gradient of dark colours, 4 one of pale colours, 5 none, and 6 `#204060` seen through by three quarters, which is pale on the paper.
    for (font, fill, want) in
        [("1", "1", WHITE), ("2", "1", WHITE), ("1", "2", DARK), ("2", "3", WHITE), ("1", "4", DARK), ("1", "5", DARK), ("1", "6", DARK)]
    {
        assert_eq!(shown(themed_stops(shape(1, font, fill))), want, "entry {font} on fill {fill}");
    }
}

#[test]
fn a_fill_of_the_shapes_own_is_what_its_words_stand_on() {
    let dark_gradient = |shape: ShapeBuilder| {
        [("#102030", "0"), ("#203050", "1")].into_iter().zip(0..).fold(shape.cell("FillGradientEnabled", "1"), |shape, ((colour, place), ix)| {
            shape.row_cell("FillGradient", None, RowKey::Ix(ix), "GradientStopColor", colour).row_cell(
                "FillGradient",
                None,
                RowKey::Ix(ix),
                "GradientStopPosition",
                place,
            )
        })
    };
    for (what, shape, want) in [
        ("no fill: the paper", shape(1, "1", "1").cell("FillPattern", "0"), DARK),
        ("a hatch asks for no step", filled("1", "#F0E0A0").cell("FillPattern", "5"), WHITE),
        ("a gradient of its own, by its middle", dark_gradient(shape(1, "2", "2")), WHITE),
        ("a pattern master asks for no step", filled("1", "#F0E0A0").cell("FillPattern", "254"), WHITE),
        (
            "a gradient by its number, from the first colour to the second",
            filled("1", "#F0E0A0").cell("FillPattern", "28").cell("FillBkgnd", "#ffffff"),
            DARK,
        ),
        (
            "a gradient by its number, half of whose second colour is dark",
            filled("2", "#404040").cell("FillPattern", "40").cell("FillBkgnd", "#101010"),
            WHITE,
        ),
        (
            "a gradient by its number that comes back to its second colour",
            filled("2", "#204060").cell("FillPattern", "29").cell("FillBkgnd", "#ffffff"),
            WHITE,
        ),
        ("a gradient by its number with no second colour, which is painted black", filled("2", "#404040").cell("FillPattern", "25"), WHITE),
        ("a number between two patterns", filled("1", "#F0E0A0").cell("FillPattern", "28.5").cell("FillBkgnd", "#ffffff"), WHITE),
        ("a gradient with no rows is its two colours", filled("1", "#F0E0A0").cell("FillBkgnd", "#FFFFFF").cell("FillGradientEnabled", "1"), DARK),
        ("a dark fill one sees through", filled("1", "#204060").cell("FillForegndTrans", "1"), DARK),
        ("a dark fill one half sees through", filled("2", "#101010").cell("FillForegndTrans", "0.8"), DARK),
        ("the theme's fill, seen through by the shape's own cell", shape(1, "1", "1").cell("FillForegndTrans", "0.9"), DARK),
        ("a number of the palette, white", filled("1", "1"), DARK),
        ("a fill that a formula gives", filled("1", "0").formula("FillForegnd", "RGB(240,224,160)", "#f0e0a0"), DARK),
        ("another cell's theme colour", filled("2", "0").formula("FillForegnd", "THEMEVAL(\"AccentColor\")", "Themed"), WHITE),
    ] {
        assert_eq!(shown(shape), want, "{what}");
    }
}

#[test]
fn a_text_block_beside_the_box_stands_on_the_paper() {
    let on = |x: f64, y: f64, wide: f64, high: f64| shown(block(filled("1", "#204060"), x, y, wide, high));
    for (where_, x, y) in [
        ("below", 0.0, -0.5),
        ("above", 0.0, 1.0),
        ("left of it", -2.0, 0.0),
        ("right of it", 2.0, 0.0),
        ("below, over the edge by a hair", 0.0, -0.4995),
    ] {
        assert_eq!(on(x, y, 2.0, 0.5), DARK, "{where_}");
    }
    for (where_, x, y) in [("on it", 0.0, 0.25), ("over its lower edge", 0.0, -0.25), ("over its right edge", 1.9, 0.0)] {
        assert_eq!(on(x, y, 2.0, 0.5), WHITE, "{where_}");
    }
    // The cells a shape leaves out are worked out from those it has: a block pinned at its own middle, half an inch below the shape.
    let pinned = filled("1", "#204060").cell("TxtHeight", "0.5").formula("TxtPinY", "-TxtHeight*0.5-0.25", "-0.5").formula(
        "TxtLocPinY",
        "TxtHeight*0.5",
        "0.25",
    );
    assert_eq!(shown(pinned), DARK);
    // A hatch gives the words on it no step; words beside it are on the paper like any other.
    assert_eq!(shown(block(filled("1", "#204060").cell("FillPattern", "5"), 0.0, -0.5, 2.0, 0.5)), DARK);
}

/// The shape with a `Geometry` section for each pair of `NoFill` and `NoShow`.
fn drawn(shape: ShapeBuilder, sections: &[(&str, &str)]) -> ShapeBuilder {
    (0..).zip(sections).fold(shape, |shape, (ix, (no_fill, no_show))| {
        [("NoFill", no_fill), ("NoShow", no_show)]
            .into_iter()
            .fold(shape, |shape, (cell, value)| shape.set(CellAddr::in_section("Geometry", Some(ix), cell), Cell::constant(Held::from_text(value))))
    })
}

/// The theme's fill is dark and its words white: on a shape whose sections paint no fill they would be lost on the paper.
#[test]
fn a_shape_whose_sections_paint_no_fill_has_none_whatever_its_cells_say() {
    type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);
    let cases: [Case<'_>; 7] = [
        ("one section with no fill", &[("1", "0")], DARK),
        ("each section with no fill", &[("1", "0"), ("1", "0")], DARK),
        ("a filled section that is not shown beside one with no fill", &[("0", "1"), ("1", "0")], DARK),
        ("one section filled and one not", &[("0", "0"), ("1", "0")], WHITE),
        ("one section not filled and one filled", &[("1", "0"), ("0", "0")], WHITE),
        ("a filled section", &[("0", "0")], WHITE),
        ("no section to say", &[], WHITE),
    ];
    for (what, sections, want) in cases {
        assert_eq!(shown(drawn(shape(1, "1", "1"), sections)), want, "{what}, the theme's dark fill");
        assert_eq!(shown(drawn(filled("2", "#102030"), sections)), want, "{what}, a dark fill of its own");
    }
    // The flag may be a formula.
    let flag = CellAddr::in_section("Geometry", Some(0), "NoFill");
    let by_formula = drawn(shape(1, "1", "1"), &[("0", "0")]).set(flag, Cell::with_formula("Width>1", Some(Held::from_text("1"))));
    assert_eq!(shown(by_formula), DARK);
    // The words of a group lie on its members: its own cells speak for their fills.
    let group = drawn(shape(1, "1", "1"), &[("1", "0")]).group().child(drawn(shape(2, "1", "1"), &[("0", "0")]));
    assert_eq!(shown(group), WHITE);
}

/// The letters of a shape that is smaller than they are reach past its fill: they would be lost on the paper if they went by it.
#[test]
fn a_fill_smaller_than_its_letters_is_no_ground() {
    let sized = |wide: &str, high: &str| {
        filled("1", "#204060").cell("Width", wide).cell("Height", high).row_cell("Character", None, RowKey::Ix(0), "Size", "0.1111")
    };
    for (wide, high, want) in [("0.2", "0.2", WHITE), ("0.1", "0.2", DARK), ("2", "0.05", DARK), ("0.1111", "0.1111", WHITE)] {
        assert_eq!(shown(sized(wide, high)), want, "{wide} by {high} inches, letters of 8 points");
    }
}

/// The block of most shapes is pinned by its middle to the middle of the box, which the formulas tell. Another place is worked out, and a formula that only looks like it is another place.
#[test]
fn a_text_block_is_placed_by_its_formulas() {
    let placed = |pin: &str, value: &str| {
        let half = filled("1", "#204060").cell("TxtWidth", "2").cell("TxtHeight", "0.5").formula("TxtLocPinY", "TxtHeight*0.5", "0.25").formula(
            "TxtLocPinX",
            "TxtWidth*0.5",
            "1",
        );
        shown(half.formula("TxtPinX", "Width*0.5", "1").formula("TxtPinY", pin, value))
    };
    assert_eq!(placed("Height*0.5", "0.5"), WHITE);
    assert_eq!(placed("Height*0.625", "0.625"), WHITE);
    assert_eq!(placed("Height*-0.25", "-0.25"), DARK);
    assert_eq!(placed("Height*0.5-1", "-0.5"), DARK);
}

#[test]
fn a_connectors_words_stand_on_the_paper_whatever_its_cells_say() {
    let line = |shape: ShapeBuilder| shape.cell("BeginX", "0").cell("BeginY", "0").cell("EndX", "2").cell("EndY", "0").cell("QuickStyleType", "0");
    assert_eq!(shown(line(filled("1", "#204060"))), DARK);
    // An arrow that is a figure and no connector stands on its fill.
    assert_eq!(shown(line(filled("1", "#204060")).cell("QuickStyleType", "2")), WHITE);
}

/// A block arrow is drawn along a line and is a thing: its words stand on its body, whichever lists answer for it. A line that is filled all the same has nothing under its words, and neither has a body
/// that is not shown.
#[test]
fn the_words_of_a_shape_along_a_line_stand_on_its_body() {
    let along = |shape: ShapeBuilder| shape.cell("BeginX", "0").cell("BeginY", "0").cell("EndX", "2").cell("EndY", "0").cell("QuickStyleType", "0");
    let path = |shape: ShapeBuilder, places: &[(&str, &str)]| {
        (1..).zip(places).fold(drawn(shape, &[("0", "0")]), |shape, (ix, (x, y))| {
            let (row, kind) = (RowKey::Ix(ix), if ix == 1 { "MoveTo" } else { "LineTo" });
            shape.row_type("Geometry", Some(0), row.clone(), kind).row_cell("Geometry", Some(0), row.clone(), "X", x).row_cell(
                "Geometry",
                Some(0),
                row,
                "Y",
                y,
            )
        })
    };
    let (arrow, open) = ([("0", "0"), ("2", "0.5"), ("0", "1"), ("0", "0")], [("0", "0"), ("1", "1"), ("2", "0")]);
    assert_eq!(shown(path(along(filled("1", "#204060")), &arrow)), WHITE, "white reads on the dark body");
    assert_eq!(shown(path(along(filled("1", "#F0E0A0")), &arrow)), DARK, "and the dark colour on a pale one");
    assert_eq!(shown(path(along(filled("1", "#204060")), &open)), DARK, "a line has the paper under its words");
    assert_eq!(shown(path(along(filled("1", "#204060").cell("FillPattern", "0")), &arrow)), DARK, "an open outline too");
    for flag in ["NoFill", "NoShow"] {
        let unseen =
            path(along(filled("1", "#204060")), &arrow).set(CellAddr::in_section("Geometry", Some(0), flag), Cell::constant(Held::from_text("1")));
        assert_eq!(shown(unseen), DARK, "{flag}");
    }
    // Most have no height of their own: the body stands out from the line on both sides.
    let flat = |shape: ShapeBuilder| along(shape).cell("Height", "0").row_cell("Character", None, RowKey::Ix(0), "Size", "0.1111");
    let (wide, thin) = ([("0", "-0.2"), ("2", "0"), ("0", "0.2"), ("0", "-0.2")], [("0", "-0.02"), ("2", "0"), ("0", "0.02"), ("0", "-0.02")]);
    assert_eq!(shown(path(flat(filled("1", "#204060")), &wide)), WHITE, "a body wider than the letters");
    assert_eq!(shown(path(flat(filled("1", "#204060")), &thin)), DARK, "a body thinner than they are");
    assert_eq!(shown(path(block(flat(filled("1", "#204060")), 0.0, 0.3, 2.0, 0.2), &wide)), DARK, "a text block above the body");
    // An arrow for which the lists of shapes answer is judged by its body too, and not by its box of no height.
    let figure = |shape: ShapeBuilder| flat(shape).cell("QuickStyleType", "2");
    assert_eq!(shown(path(figure(filled("1", "#204060")), &wide)), WHITE, "a figure and no connector");
    assert_eq!(shown(path(figure(filled("1", "#204060")), &thin)), DARK, "one that is thinner than the letters");
    let round = drawn(along(filled("1", "#204060")), &[("0", "0")]).row_type("Geometry", Some(0), RowKey::Ix(1), "Ellipse");
    let round = [("X", "1"), ("Y", "0.5"), ("A", "2"), ("B", "0.5"), ("C", "1"), ("D", "1")]
        .into_iter()
        .fold(round, |shape, (cell, value)| shape.row_cell("Geometry", Some(0), RowKey::Ix(1), cell, value));
    assert_eq!(shown(round), WHITE, "an ellipse is closed");
}

#[test]
fn a_colour_the_shape_holds_asks_no_theme() {
    let own = filled("1", "#F0E0A0").row_cell("Character", None, RowKey::Ix(1), "Color", "#fafafa");
    let doc = drawing([own], OURS);
    let at = CellAddress::new(sheet(0), CellAddr::in_row("Character", None, RowKey::Ix(1), "Color"));
    let mut ctx = context(OperandMode::Cached);
    let mut evaluator = Evaluator::new(&doc, &mut ctx);
    assert_eq!(evaluator.theme_answer(&at), None, "the cell calls no theme");
    assert_eq!(hex(&evaluator.evaluate(&at)), "#fafafa");
    assert_eq!(shown_at(&doc, 0), DARK, "the run beside it follows the theme");
}

/// Shapes of a few looks whose fills and text blocks differ within a look.
fn looks_with_fills_of_their_own() -> Vec<ShapeBuilder> {
    let mut shapes = Vec::new();
    let mut id = 0;
    for font in ["0", "1", "2", "3", "101", "9"] {
        for fill in ["0", "1", "2", "3", "4", "5", "6", "102", "9"] {
            for own in 0..10 {
                id += 1;
                let shape = shape(id, font, fill).cell("QuickStyleFontColor", "2");
                shapes.push(match own {
                    0 => shape,
                    1 => shape.cell("FillForegnd", "#F0E0A0"),
                    2 => shape.cell("FillForegnd", "#101010").cell("FillGradientEnabled", "0"),
                    3 => shape.cell("FillPattern", "0"),
                    4 => shape.cell("FillPattern", "7"),
                    5 => block(shape, 0.0, -0.5, 2.0, 0.5),
                    6 => shape.cell("FillForegndTrans", "0.75"),
                    7 => shape.cell("BeginX", "0").cell("EndX", "1"),
                    8 => drawn(shape.cell("FillForegnd", "#101010"), &[("1", "0")]),
                    _ => shape.cell("FillGradientEnabled", "1").row_cell("FillGradient", None, RowKey::Ix(0), "GradientStopColor", "#101010"),
                });
            }
        }
    }
    shapes
}

/// What one evaluator keeps from sheet to sheet is what each sheet works out alone.
#[test]
fn an_answer_kept_for_a_look_is_never_that_of_a_shape_with_another_fill_or_text_block() {
    let count = looks_with_fills_of_their_own().len();
    for guid in [OURS, ANOTHER] {
        let doc = drawing(looks_with_fills_of_their_own(), guid);
        for operands in [OperandMode::Cached, OperandMode::Live] {
            let mut kept_in = context(operands);
            let mut keeper = Evaluator::new(&doc, &mut kept_in);
            for round in 0..2 {
                for at in 0..count {
                    let asked = CellAddress::new(sheet(at), words());
                    let want = Evaluator::new(&doc, &mut context(operands)).evaluate(&asked);
                    assert_eq!(keeper.theme_answer(&asked), Some(want), "round {round}, shape {at}, {operands:?}, {guid}");
                }
            }
        }
    }
}

/// A fill may take the colour of the words, and the words go by the fill. Neither is worked out from an answer of the other that was cut short, whichever is asked first.
#[test]
fn a_fill_that_follows_the_words_is_no_loop() {
    let taken = |formula: &str| filled("1", "0").formula("FillForegnd", formula, "#000000");
    for (formula, fill, colour) in [
        // The lists' white, a little darker: the words cannot be white on it. The fill then takes the colour the words have.
        ("BLEND(Char.Color,RGB(0,0,0),0.1)", "#1d2b3a", DARK),
        // The colour of words by name, on the very cell the words stand on.
        ("THEMEVAL(\"TextColor\")", DARK, DARK),
    ] {
        let doc = drawing([taken(formula)], OURS);
        let [color, filling] = [words(), CellAddr::direct("FillForegnd")].map(|cell| CellAddress::new(sheet(0), cell));
        for first in [&color, &filling] {
            let mut ctx = context(OperandMode::Live);
            let mut evaluator = Evaluator::new(&doc, &mut ctx);
            evaluator.evaluate(first);
            assert_eq!(hex(&evaluator.evaluate(&color)), colour, "{formula}");
            assert_eq!(hex(&evaluator.evaluate(&filling)), fill, "{formula}");
            assert_eq!(ctx.stats.cycles, 0, "{formula}");
        }
    }
}

/// `doc` with the cell `name` of its one shape given another value, and recalculated as an edit is.
fn edited(doc: &Document, name: &str, value: &str) -> Document {
    edited_at(doc, CellAddr::direct(name), value)
}

fn edited_at(doc: &Document, addr: CellAddr, value: &str) -> Document {
    let mut after = doc.clone();
    let write = CellWrite { addr, edit: CellEdit::Value(Held::from_text(value)), origin: WriteOrigin::Automation };
    after.write_batch(vec![(sheet(0), write)]).unwrap();
    let changes = changes_between(doc, &after, 1);
    let report = commit_changed(&mut after, &Budget::default(), EvalOptions::default(), 1, &changes);
    assert!(!report.budget_exhausted, "{report:?}");
    after
}

fn saved(doc: &Document) -> String {
    let resolver = diacraft_doc::Resolver::new(doc);
    resolver.resolve(&sheet(0), &words()).unwrap().value.cell.unwrap().value.as_ref().unwrap().text().to_ascii_lowercase()
}

/// A colour that was saved beside the call is worked out again when the fill or the text block changes, on a theme of DiaCraft's alone: in any other drawing the edit writes nothing there.
#[test]
fn an_edit_of_the_fill_or_the_text_block_works_out_the_colour_saved_beside_the_call() {
    for call in ["THEMEVAL()", "THEMEVAL(\"TextColor\",RGB(1,2,3))"] {
        let held = |fill: &str, colour: &str| filled("1", fill).row_formula("Character", None, RowKey::Ix(0), "Color", call, colour);
        let ours = drawing([held("#204060", WHITE)], OURS);
        let pale = edited(&ours, "FillForegnd", "#F0E0A0");
        assert_eq!(saved(&pale), DARK, "{call}: a pale fill");
        assert_eq!(saved(&edited(&pale, "FillForegnd", "#204060")), WHITE, "{call}: and the dark one again");
        let placed = drawing([block(held("#204060", WHITE), 0.0, 0.25, 2.0, 0.5)], OURS);
        let beside = edited(&placed, "TxtPinY", "-0.5");
        assert_eq!(saved(&beside), DARK, "{call}: the block below the shape");
        assert_eq!(saved(&edited(&beside, "TxtPinY", "0.25")), WHITE, "{call}: and on it again");
        let outlined = drawing([drawn(held("#204060", WHITE), &[("0", "0")])], OURS);
        let hollow = edited_at(&outlined, CellAddr::in_section("Geometry", Some(0), "NoFill"), "1");
        assert_eq!(saved(&hollow), DARK, "{call}: the section paints no fill");
        // The colour another program saved stays, though its lists give white.
        let another = drawing([held("#204060", "#123456")], ANOTHER);
        assert_eq!(saved(&edited(&another, "FillForegnd", "#F0E0A0")), "#123456", "{call}: the theme of another program");
    }
}

#[test]
fn a_budget_that_runs_out_on_the_way_gives_an_error_and_no_other_colour() {
    let doc = drawing([block(filled("1", "#204060"), 0.0, -0.5, 2.0, 0.5)], OURS);
    let asked = CellAddress::new(sheet(0), words());
    let mut answered = false;
    for steps in 0..600 {
        for kept in [false, true] {
            let mut ctx = EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(steps));
            let mut evaluator = Evaluator::new(&doc, &mut ctx);
            let got = if kept { evaluator.theme_answer(&asked).unwrap() } else { evaluator.evaluate(&asked) };
            assert!(hex(&got) == DARK || matches!(got, Value::Error(_)), "{steps} steps, kept {kept}: {got:?}");
            assert!(!evaluator.exhausted() || matches!(got, Value::Error(_)), "{steps} steps, kept {kept}: {got:?} of a run cut short");
            answered |= hex(&got) == DARK;
        }
    }
    assert!(answered, "600 steps are enough for one answer");
}

/// The lists of DiaCraft's own themes: the colour of the font cell twice, the dark colour, the light one, black and the light one again, and for connectors the colour of the font cell three times.
fn like_ours(light: &str, black: String) -> ThemeXml {
    let (ph, dark, light_words) = (scheme_clr("phClr", &[]), scheme_clr("dk1", &[]), scheme_clr("lt1", &[]));
    let mut x = theme();
    x.colours[1] = light.to_owned().leak();
    x.fonts = [&ph, &ph, &dark, &light_words, &black, &light_words].map(|colour| font_props(0, colour)).to_vec();
    x.connector_fonts = vec![font_props(0, &ph); 3];
    x
}

fn black() -> String {
    scheme_clr("dk1", &[("shade", 0)])
}

/// The cells that the first shape needs, whose words are shown in `shown` or as its cell says.
fn cells_of(shape: ShapeBuilder, theme: &ThemeXml, guid: &str, shown: Option<Rgb>) -> Option<WordsCells> {
    let mut doc = drawing([shape], guid);
    *doc.themes.get_mut(0).expect("the theme") = theme.part_with_guid(guid);
    let mut ctx = context(OperandMode::Cached);
    let mut evaluator = Evaluator::new(&doc, &mut ctx);
    let found = evaluator.words_cells(&sheet(0), shown);
    assert_eq!(evaluator.words_cells(&sheet(0), shown), found, "kept for the look");
    found
}

/// An ellipse along a line, for which the lists of connectors answer.
fn round_arrow(shape: ShapeBuilder) -> ShapeBuilder {
    let along = shape.cell("BeginX", "0").cell("BeginY", "0").cell("EndX", "2").cell("EndY", "0").cell("QuickStyleType", "0");
    let round = drawn(along, &[("0", "0")]).row_type("Geometry", Some(0), RowKey::Ix(1), "Ellipse");
    [("X", "1"), ("Y", "0.5"), ("A", "2"), ("B", "0.5"), ("C", "1"), ("D", "1")]
        .into_iter()
        .fold(round, |shape, (cell, value)| shape.row_cell("Geometry", Some(0), RowKey::Ix(1), cell, value))
}

#[test]
fn the_cells_name_the_entry_whose_colour_the_words_are_shown_in() {
    let entry = |entry: u32| Some(WordsCells { entry, colour: None, variation: None });
    let stepped = |font: &str, fill: &str, variation: &str| filled(font, fill).cell("QuickStyleVariation", variation);
    let plain = like_ours("ffffff", black());
    for (what, shape, want) in [
        ("the dark colour on a dark fill", filled("3", "#204060"), entry(4)),
        ("the dark colour on a grey", filled("3", "#808080"), entry(5)),
        ("white on a pale fill", filled("4", "#F0E0A0"), entry(3)),
        ("the dark colour where it reads", filled("3", "#F0E0A0"), None),
        ("white where it reads", filled("4", "#204060"), None),
        ("a bit of the variation that is not for words", stepped("3", "#204060", "12"), entry(4)),
        ("the bit for words, which steps white", stepped("3", "#204060", "6"), Some(WordsCells { entry: 4, colour: None, variation: Some(4) })),
        ("the bit for words, which leaves black", stepped("3", "#808080", "6"), entry(5)),
    ] {
        assert_eq!(cells_of(shape, &plain, OURS, None), want, "{what}");
    }
    assert_eq!(cells_of(filled("3", "#204060"), &plain, ANOTHER, None), None, "the theme of another program");
    assert_eq!(cells_of(filled("3", "#F0E0A0"), &plain, OURS, Some(Rgb { r: 255, g: 255, b: 255 })), entry(4), "words that stand on something else");
    let sayable = Some(WordsCells { entry: 4, colour: None, variation: Some(4) }).into_iter().flat_map(WordsCells::cells).collect::<Vec<_>>();
    assert_eq!(sayable, [("QuickStyleFontMatrix", 4), ("QuickStyleVariation", 4)]);
}

#[test]
fn a_colour_that_no_entry_gives_has_no_cells() {
    let set = like_ours("f4efe3", black());
    assert_eq!(cells_of(filled("3", "#204060"), &set, OURS, None), Some(WordsCells { entry: 4, colour: None, variation: None }), "the light colour");
    let entry = |entry: u32| Some(WordsCells { entry, colour: None, variation: None });
    assert_eq!(
        cells_of(filled("3", "#757575"), &set, OURS, None),
        entry(4),
        "pure white is the light colour there, which is better than the dark one"
    );
    assert_eq!(cells_of(filled("3", "#757575"), &like_ours("203050", black()), OURS, None), None, "a light colour that is dark is no better");
    let white = Some(Rgb { r: 255, g: 255, b: 255 });
    assert_eq!(cells_of(filled("3", "#757575"), &set, OURS, white), None, "words of a group, whose fill is not what they stand on");
    let older = like_ours("ffffff", scheme_clr("lt1", &[]));
    assert_eq!(cells_of(filled("3", "#808080"), &older, OURS, None), None, "black, in a list with none");
    assert_eq!(cells_of(filled("3", "#204060"), &older, OURS, None), Some(WordsCells { entry: 4, colour: None, variation: None }));
}

#[test]
fn a_thing_along_a_line_names_the_number_of_the_colour() {
    let plain = like_ours("ffffff", black());
    let of = |colour: u32| Some(WordsCells { entry: 1, colour: Some(colour), variation: None });
    let own = |number: &str, fill: &str| filled("1", fill).cell("QuickStyleFontColor", number);
    for (what, shape, want) in [
        ("a dark body", round_arrow(own("0", "#204060")), of(1)),
        ("a pale body under light words", round_arrow(own("1", "#F0E0A0")), of(0)),
        ("a pale body", round_arrow(own("0", "#F0E0A0")), None),
        ("a grey, on which black alone reads", round_arrow(own("0", "#808080")), None),
        ("a line, on the paper", own("0", "#204060").cell("BeginX", "0").cell("EndX", "2"), None),
    ] {
        assert_eq!(cells_of(shape, &plain, OURS, None), want, "{what}");
    }
    assert_eq!(cells_of(round_arrow(own("0", "#204060")), &like_ours("f4efe3", black()), OURS, None), of(1), "the light colour of a set");
}

/// The cells are left out where they would change the picture: the fill of the shape takes the colour of its words, by a formula of any length, or its letters take the style of the entry.
#[test]
fn a_shape_whose_picture_goes_by_the_entry_has_no_cells() {
    let plain = like_ours("ffffff", black());
    let entry = |entry: u32| Some(WordsCells { entry, colour: None, variation: None });
    let filled_by = |formula: &str| filled("3", "0").formula("FillForegnd", formula, "#204060");
    assert_eq!(cells_of(filled_by("RGB(32,64,96)"), &plain, OURS, None), entry(4), "a formula that asks no theme");
    assert_eq!(cells_of(filled_by("THEMEVAL(\"AccentColor\")"), &plain, OURS, None), entry(4), "one that asks for another colour");
    for formula in ["THEMEVAL(\"TextColor\")", "BLEND(Char.Color,RGB(0,0,0),0.1)"] {
        assert_eq!(cells_of(filled_by(formula), &plain, OURS, None), None, "{formula}");
    }
    let mut bold = like_ours("ffffff", black());
    bold.fonts[5] = font_props(1, &scheme_clr("lt1", &[]));
    let letters = |shape: ShapeBuilder| shape.row_formula("Character", None, RowKey::Ix(0), "Style", "THEMEVAL()", "Themed");
    assert_eq!(cells_of(filled("6", "#F0E0A0"), &bold, OURS, None), entry(3), "the letters have a style of their own");
    assert_eq!(cells_of(letters(filled("6", "#F0E0A0")), &bold, OURS, None), None, "the letters are bold by the entry");
    assert_eq!(cells_of(letters(filled("3", "#204060")), &bold, OURS, None), entry(4), "an entry of the same style");
}
