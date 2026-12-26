//! The widths of the words that a file keeps on one line, as the open of it works them out.

use diacraft_doc::{Cell, CellAddr, Document, Text};

use super::*;

const LONG: &str = "Words that are a good deal longer than two inches";

/// A shape 2 in wide with the words `text` and the block `width`, whose value is the shape's own width.
fn shape(id: u32, text: &str, width: &str) -> Shape {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let formula = |text: &str, value: f64| Cell::with_formula(text, Some(Value::number9(value))).with_unit("MM");
    for (name, cell) in
        [("Width", Cell::inches(2.0)), ("Height", Cell::inches(1.0)), ("TxtWidth", formula(width, 2.0)), ("TxtLocPinX", formula("TxtWidth*1", 2.0))]
    {
        sheet.set_cell(&CellAddr::direct(name), cell).unwrap();
    }
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() }));
    shape
}

fn drawing(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::new_blank();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    shapes.into_iter().for_each(|shape| page.shapes.push(Arc::new(shape)));
    doc
}

fn value(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap()
}

/// The widths of the blocks of a drawing with `shapes`, worked out.
fn widths(shapes: Vec<Shape>) -> Vec<f64> {
    let mut doc = drawing(shapes);
    work_out(&mut doc);
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| value(shape, "TxtWidth")).collect()
}

#[test]
fn a_block_is_as_wide_as_its_words_or_as_its_area() {
    let blocks = [("Al", WORDS), ("Al", "MAX(Width,TEXTWIDTH(TheText))"), ("Al", "MIN(Width,TEXTWIDTH(TheText))"), (LONG, WORDS)];
    let wide = [(LONG, "MAX(Width,TEXTWIDTH(TheText))"), (LONG, "MIN(Width,TEXTWIDTH(TheText))"), (LONG, "TEXTWIDTH(TheText)*0.5")];
    let got = widths(blocks.iter().chain(&wide).zip(1..).map(|((text, width), id)| shape(id, text, width)).collect());
    let (short, long) = (got[0], got[3]);
    assert!(short > 0.0 && short < 1.0 && long > 2.5, "{short} and {long}");
    assert_eq!((got[1], got[2]), (2.0, short));
    assert_eq!((got[4], got[5]), (long, 2.0));
    assert!((got[6] - long / 2.0).abs() < 1e-6, "any other formula is worked out as it stands");
}

#[test]
fn the_pin_inside_follows_and_formulas_and_units_stay() {
    let mut doc = drawing(vec![shape(1, LONG, WORDS)]);
    work_out(&mut doc);
    let read = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!(value(read, "TxtLocPinX"), value(read, "TxtWidth"));
    for (name, formula) in [("TxtWidth", WORDS), ("TxtLocPinX", "TxtWidth*1")] {
        let cell = read.sheet.cell(name).unwrap();
        assert_eq!((cell.formula.text(), cell.unit.as_deref()), (Some(formula), Some("MM")), "{name}");
    }
    assert_eq!(value(read, "Width"), 2.0);
}

#[test]
fn a_member_of_a_group_is_worked_out_too() {
    let mut group = Shape::new(9);
    group.children.push(Arc::new(shape(1, LONG, WORDS)));
    let mut doc = drawing(vec![group]);
    work_out(&mut doc);
    let group = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(value(group.children.get(0).unwrap(), "TxtWidth") > 2.5);
}

#[test]
fn a_page_with_no_such_block_is_the_same_allocation() {
    let mut plain = shape(1, LONG, "Width*1");
    plain.children = diacraft_doc::ShapeList::new();
    let mut doc = drawing(vec![plain]);
    let before = Arc::clone(doc.pages.get(0).unwrap());
    work_out(&mut doc);
    assert!(Arc::ptr_eq(&before, doc.pages.get(0).unwrap()));
}

#[test]
fn equal_words_set_alike_are_measured_once() {
    let mut measured = Measured::default();
    let mut times = 0;
    let shapes: Vec<Shape> = (1..=5000).map(|id| shape(id, ["One", "Two", "Three"][id as usize % 3], WORDS)).collect();
    for shape in &shapes {
        measured.width_of(shape, || {
            times += 1;
            Some(1.0)
        });
    }
    assert_eq!(times, 3);
}

#[test]
fn words_set_in_another_way_are_measured_apart() {
    let with = |id, name: &str, cell: Cell| {
        let mut shape = shape(id, "One", WORDS);
        Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct(name), cell).unwrap();
        shape
    };
    let mut linked = shape(3, "One", WORDS);
    Arc::make_mut(&mut linked.sheet).links.text = Some(4);
    let mut bold = shape(4, "One", WORDS);
    let row = CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Style");
    Arc::make_mut(&mut bold.sheet).set_cell(&row, Cell::number(1.0)).unwrap();
    let shapes = [shape(1, "One", WORDS), with(2, "LeftMargin", Cell::inches(0.5)), linked, bold];
    let mut measured = Measured::default();
    let mut times = 0;
    for shape in &shapes {
        measured.width_of(shape, || {
            times += 1;
            Some(1.0)
        });
    }
    assert_eq!(times, 4);
}

#[test]
fn words_that_a_field_a_master_or_a_formula_makes_are_not_shared() {
    let mut field = shape(1, "One", WORDS);
    field.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from("One") }], ..Text::default() }));
    let mut of_master = shape(2, "One", WORDS);
    of_master.master = Some(5);
    let mut by_formula = shape(3, "One", WORDS);
    let margin = Cell::with_formula("Width*0.1", Some(Value::number9(0.2)));
    Arc::make_mut(&mut by_formula.sheet).set_cell(&CellAddr::direct("LeftMargin"), margin).unwrap();
    assert_eq!([key_of(&field), key_of(&of_master), key_of(&by_formula)], [None, None, None]);
    assert!(key_of(&shape(4, "One", WORDS)).is_some());
}
