use diacraft_doc::{Connect, Connects, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use super::*;

/// A page with shape 1, 2 by 1 in with its lower left corner at the page's, that holds the connection points `rows`, or no such section for `None`.
fn page_with(rows: Option<Vec<Row>>) -> Document {
    let mut shape = Shape::new(1);
    let mut sheet = Sheet::default();
    for (name, value) in [("PinX", 1.0), ("PinY", 0.5), ("LocPinX", 1.0), ("LocPinY", 0.5), ("Width", 2.0), ("Height", 1.0)] {
        sheet.cells.insert(CellName::new(name), length(value));
    }
    if let Some(rows) = rows {
        let mut section = Section::new(ELEMENT, None);
        section.rows = rows.into_iter().map(Arc::new).collect();
        sheet.sections.push(Arc::new(section));
    }
    shape.sheet = Arc::new(sheet);
    let mut doc = Document::new_blank();
    crate::draw::page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    doc
}

/// The point a share `x` of the width along the top.
fn on_top(x: f64) -> AutoPoint {
    AutoPoint {
        x: Cell::with_formula(&format!("Width*{x}"), Some(Value::from_number(2.0 * x).unwrap())).with_unit("IN"),
        y: Cell::with_formula("Height*1", Some(Value::from_text("1"))).with_unit("IN"),
        into: (0.0, -1.0),
    }
}

/// A point that a person made in the middle of the bottom, by its number or its name.
fn own_point(ix: Option<u32>, name: Option<&str>) -> Row {
    let mut row = Row { ix, name: name.map(Arc::from), ..Row::default() };
    row.cells.insert(CellName::new("X"), length(1.0));
    row.cells.insert(CellName::new("Y"), length(0.0));
    row
}

fn rows(doc: &Document) -> Vec<Row> {
    let at = require_shape(doc, 1, 1).unwrap();
    doc.shape(&at)
        .unwrap()
        .sheet
        .section(&SectionKey::new(ELEMENT, None))
        .map_or_else(Vec::new, |section| section.rows.iter().map(|row| (**row).clone()).collect())
}

/// The page with an end of shape 9 glued to each of the points `numbers` of shape 1, by `Connect` rows alone.
fn holding(doc: &Document, numbers: &[u32]) -> Document {
    let mut doc = doc.clone();
    let row = |number: &u32| Connect {
        from_sheet: 9 + number,
        from_cell: Some(Arc::from("EndX")),
        from_part: Some(12),
        to_sheet: 1,
        to_cell: Some(Arc::from(format!("Connections.X{}", number + 1))),
        to_part: Some(100 + number),
        raw: diacraft_doc::RawAttrs::new(),
        ext: Default::default(),
        derived: false,
    };
    crate::draw::page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(numbers.iter().map(row).collect());
    doc
}

#[test]
fn the_first_point_of_a_shape_makes_the_section_and_says_that_glue_made_it() {
    let mut doc = page_with(None);
    assert_eq!(on_top(0.25).come(&mut doc, 1, 1, (0.5, 1.0)).unwrap(), 0);
    let [row]: [Row; 1] = rows(&doc).try_into().unwrap();
    let said = |name: &str| {
        let cell = row.cells.get(&CellName::new(name)).unwrap_or_else(|| panic!("no cell {name}"));
        (cell.formula.text().map(str::to_owned), cell.value.as_ref().and_then(Value::number))
    };
    assert_eq!(row.ix, Some(0));
    assert_eq!(said("X"), (Some("Width*0.25".to_owned()), Some(0.5)));
    assert_eq!(said("Y"), (Some("Height*1".to_owned()), Some(1.0)));
    assert_eq!((said("DirX"), said("DirY")), ((None, Some(0.0)), (None, Some(-1.0))), "plain numbers");
    assert_eq!(said(MADE_BY), (None, Some(1.0)));
    assert!(!row.cells.contains_key(&CellName::new("Type")), "the third cell is blank");
    assert!(is_made_by_glue(&row));
}

#[test]
fn a_second_end_at_the_same_place_takes_the_same_point_and_one_beside_it_makes_the_next() {
    let mut doc = page_with(Some(vec![own_point(Some(0), None)]));
    assert_eq!(on_top(0.25).come(&mut doc, 1, 1, (0.5, 1.0)).unwrap(), 1);
    assert_eq!(on_top(0.25).come(&mut doc, 1, 1, (0.5, 1.0)).unwrap(), 1);
    assert_eq!(on_top(0.3).come(&mut doc, 1, 1, (0.6, 1.0)).unwrap(), 2);
    assert_eq!(on_top(0.5).come(&mut doc, 1, 1, (1.0, 0.0)).unwrap(), 0, "a point that a person made at the place is taken as it is");
    assert_eq!(rows(&doc).iter().map(is_made_by_glue).collect::<Vec<_>>(), [false, true, true]);
}

#[test]
fn a_point_beside_named_ones_takes_a_name_and_goes_by_its_place() {
    let mut doc = page_with(Some(vec![own_point(None, Some("Row_1")), own_point(None, Some("low"))]));
    let made = on_top(0.25).come(&mut doc, 1, 1, (0.5, 1.0)).unwrap();
    assert_eq!((made, rows(&doc).last().unwrap().name.as_deref()), (2, Some("Row_2")));
    let (held, mut free) = (holding(&doc, &[2]), holding(&doc, &[]));
    leave(&mut free, &held);
    assert_eq!(
        rows(&free).iter().map(|row| row.name.as_deref().map(str::to_owned)).collect::<Vec<_>>(),
        [Some("Row_1".to_owned()), Some("low".to_owned())]
    );
}

#[test]
fn only_a_point_that_glue_made_and_that_lost_its_last_end_goes() {
    let mut doc = page_with(Some(vec![own_point(Some(0), None)]));
    for x in [0.25, 0.75, 1.0] {
        on_top(x).come(&mut doc, 1, 1, (2.0 * x, 1.0)).unwrap();
    }
    let before = holding(&doc, &[0, 1, 3]);
    // The ends on the person's point and on the first of glue's leave, the one on the last stays, and nothing ever held the one between them.
    let mut after = holding(&doc, &[3]);
    leave(&mut after, &before);
    let left: Vec<(Option<u32>, bool)> = rows(&after).iter().map(|row| (row.ix, is_made_by_glue(row))).collect();
    assert_eq!(left, [(Some(0), false), (Some(1), true), (Some(2), true)]);
    let glue: Vec<(Option<u32>, Option<&str>)> = after.page(1).unwrap().connects.iter().map(|c| (c.to_part, c.to_cell.as_deref())).collect();
    assert_eq!(glue, [(Some(102), Some("Connections.X3"))], "the end that stays goes with its point to the next number down");
}

#[test]
fn an_edit_that_leaves_the_glue_as_it_was_takes_nothing() {
    let mut doc = page_with(None);
    on_top(0.25).come(&mut doc, 1, 1, (0.5, 1.0)).unwrap();
    let before = holding(&doc, &[0]);
    let mut after = before.clone();
    leave(&mut after, &before);
    assert_eq!(rows(&after).len(), 1);
    let mut never = holding(&doc, &[]);
    leave(&mut never, &doc);
    assert_eq!(rows(&never).len(), 1, "a point that nothing held before the edit is no edit's to take");
}

/// A slanted guide of width 0 through (4, 5) in, as DiaCraft makes one: its frame has no size, so a place along it is a plain length from its pin.
fn page_with_a_guide() -> Document {
    let mut guide = Shape { kind: ShapeType::Guide, ..Shape::new(1) };
    let mut sheet = Sheet::default();
    for (name, value) in
        [("PinX", 4.0), ("PinY", 5.0), ("LocPinX", 0.0), ("LocPinY", 0.0), ("Width", 0.0), ("Height", 0.0), ("Angle", std::f64::consts::FRAC_PI_6)]
    {
        sheet.cells.insert(CellName::new(name), length(value));
    }
    guide.sheet = Arc::new(sheet);
    let mut doc = Document::new_blank();
    crate::draw::page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec(vec![Arc::new(guide)]);
    doc
}

#[test]
fn a_point_on_a_guide_of_no_width_goes_with_its_last_end_too() {
    let mut doc = page_with_a_guide();
    let along = || AutoPoint { x: length(2.0), y: Cell::with_formula("Height*0", Some(Value::from_text("0"))).with_unit("IN"), into: (0.0, 0.0) };
    let place = (4.0 + 2.0 * std::f64::consts::FRAC_PI_6.cos(), 6.0);
    assert_eq!(along().come(&mut doc, 1, 1, place).unwrap(), 0);
    assert_eq!(along().come(&mut doc, 1, 1, place).unwrap(), 0, "the second end takes the point of the first");
    let mut two = holding(&doc, &[0]);
    let second = Connect { from_sheet: 20, ..two.page(1).unwrap().connects.iter().next().unwrap().clone() };
    crate::draw::page_mut(&mut two, 1).unwrap().connects.push(second);
    let mut one = holding(&doc, &[0]);
    leave(&mut one, &two);
    assert_eq!(rows(&one).len(), 1, "one end holds it still");
    let mut none = holding(&doc, &[]);
    leave(&mut none, &one);
    assert_eq!(rows(&none).len(), 0);
}

#[test]
fn a_point_that_a_formula_names_by_its_number_its_name_or_no_number_stays() {
    for (row, said) in [(None, "Connections.X1"), (None, "Connections.X"), (Some("low"), "Connections.ROW_1.X")] {
        let mut doc = page_with(row.map(|name| vec![own_point(None, Some(name))]));
        let made = on_top(0.25).come(&mut doc, 1, 1, (0.5, 1.0)).unwrap();
        let mut reader = Shape::new(2);
        let mut sheet = Sheet::default();
        sheet.cells.insert(CellName::new("PinX"), Cell::with_formula(&format!("Sheet.1!{said}"), Some(Value::from_text("0"))));
        reader.sheet = Arc::new(sheet);
        crate::draw::page_mut(&mut doc, 1).unwrap().push_shape(Arc::new(reader));
        let before = holding(&doc, &[made]);
        let mut after = holding(&doc, &[]);
        leave(&mut after, &before);
        assert_eq!(rows(&after).len(), rows(&before).len(), "{said} names the point");
    }
}
