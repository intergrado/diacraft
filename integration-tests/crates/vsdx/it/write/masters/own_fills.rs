//! The switch of a gradient that a save writes beside a fixed fill colour: on the shape of a master, on an instance whose own colour follows the theme, and on neither where a formula of a style sheet says
//! more than the theme's call. A shape that paints no fill is given none.

use diacraft_doc::{Cell, CellAddr, Document, Owner, SheetRef, Value};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use diacraft_vsdx::{WriteOptions, write_with};

use crate::read_ok;

const COLOUR: &str = "FillForegnd";
const SWITCH: &str = "FillGradientEnabled";
const PATTERN: &str = "FillPattern";

/// A drawing whose shapes follow a style that says `switch` of the gradient: a master with a fixed colour, an instance that has it, and `more` instances whose colour is the theme's.
fn drawing(switch: &str, more: u32) -> Document {
    let theme =
        StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0)).formula(COLOUR, "THEMEVAL()", "Themed").formula(SWITCH, switch, "Themed");
    let made =
        ShapeBuilder::new(5).links(Some(6), Some(6), Some(6)).cell("Width", "1").cell("Height", "1").formula(COLOUR, "RGB(160,16,32)", "#a01020");
    let page = (2..more + 2).fold(PageBuilder::new().shape(ShapeBuilder::new(1).master(1)), |page, id| {
        page.shape(ShapeBuilder::new(id).master(1).formula(COLOUR, "THEMEVAL()", "Themed"))
    });
    DocBuilder::new()
        .root(|root| root.cell(COLOUR, "#ffffff").cell(SWITCH, "0"))
        .style(6, theme)
        .master(1, MasterBuilder::new().name("Red").shape(made))
        .page(1, page)
        .build()
}

fn written(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save: {e}")).bytes
}

/// The switch of the first shape of `owner` with the number `id`: its formula and its value.
fn said(doc: &Document, owner: Owner, id: u32) -> Option<(Option<String>, String)> {
    let cell: &Cell = doc.shape(&doc.find_shape(owner, id).expect("the shape")).expect("the shape").sheet.cell(SWITCH)?;
    Some((cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|value| value.text().to_owned()).unwrap_or_default()))
}

fn of_the_master(doc: &Document) -> Option<(Option<String>, String)> {
    let master = doc.master(1).expect("the master");
    said(doc, Owner::Master(1), master.shapes.get(0).expect("its shape").id)
}

#[test]
fn the_master_says_the_switch_and_an_instance_that_follows_the_theme_goes_on_following_it() {
    let back = read_ok(&written(&drawing("THEMEVAL()", 1))).0;
    assert_eq!(of_the_master(&back), Some((None, "0".to_owned())));
    assert_eq!(said(&back, Owner::Page(1), 1), None, "an instance has it from there");
    assert_eq!(said(&back, Owner::Page(1), 2), Some((Some("THEMEVAL()".to_owned()), "Themed".to_owned())));
}

/// Gives the shape `id` of `owner` a cell of its own.
fn set(doc: &mut Document, owner: Owner, id: u32, name: &str, cell: Cell) {
    let at = SheetRef::Shape(doc.find_shape(owner, id).expect("the shape"));
    doc.counted_mut(&at).expect("its sheet").set_cell(&CellAddr::direct(name), cell).expect("room for the cell");
}

/// A master whose shape paints no fill holds what it held. An instance that paints none like its master says nothing, and one that turns the fill on says the switch itself.
#[test]
fn a_shape_that_paints_no_fill_is_given_no_switch() {
    let (page, off) = (Owner::Page(1), Some((None, "0".to_owned())));
    let mut doc = drawing("THEMEVAL()", 0);
    set(&mut doc, Owner::Master(1), 5, PATTERN, Cell::number(0.0));
    // A pattern that a formula works out to 0 may be another at any time.
    let by_a_formula = Cell::with_formula("IF(Width>5,1,0)", Some(Value::from_text("0")));
    for (what, own, says) in [
        ("its master's", None, None),
        ("its own", Some(Cell::number(0.0)), None),
        ("on", Some(Cell::number(1.0)), off.clone()),
        ("a formula", Some(by_a_formula), off),
    ] {
        let mut doc = doc.clone();
        if let Some(own) = own {
            set(&mut doc, page, 1, PATTERN, own);
        }
        let back = read_ok(&written(&doc)).0;
        assert_eq!((of_the_master(&back), said(&back, page, 1)), (None, says), "{what}");
    }
}

/// Blanks around the call of a style, as many as a file may hold, are written on no shape.
#[test]
fn an_instance_gets_the_call_and_not_the_blanks_around_it() {
    let padded = format!("{}THEMEVAL(){}", " ".repeat(20_000), " ".repeat(20_000));
    let (back, report) = read_ok(&written(&drawing(&padded, 100)));
    assert_eq!(of_the_master(&back), Some((None, "0".to_owned())));
    for id in 2..=101 {
        assert_eq!(said(&back, Owner::Page(1), id), Some((Some("THEMEVAL()".to_owned()), "Themed".to_owned())), "{id}");
    }
    assert!(report.stats.uncompressed_bytes < 1_000_000, "{} bytes", report.stats.uncompressed_bytes);
}

/// A formula of some length stands once, in its style, however many shapes follow it.
#[test]
fn a_long_formula_of_a_style_is_copied_on_no_shape() {
    let long = format!("IF(MAX({})=1,THEMEVAL(),0)", vec!["1"; 3_000].join(","));
    let bytes = [1, 401].map(|count| {
        let (back, report) = read_ok(&written(&drawing(&long, count)));
        assert_eq!(of_the_master(&back), None);
        assert!((1..=count + 1).all(|id| said(&back, Owner::Page(1), id).is_none()));
        report.stats.uncompressed_bytes
    });
    let more = bytes[1] - bytes[0];
    assert!(more < 400 * 1_000, "400 more shapes are {more} bytes");
}
