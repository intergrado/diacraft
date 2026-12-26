use super::*;
use crate::{Cell, Row, ShapeList};

/// The numbers of a connector whose begin is at `x` px.
fn line(x: f64) -> Arc<FileLine> {
    let frame = [(0.0, 11.0), (1.0, 11.0), (0.0, 10.0)];
    let fixed = [None, Some((0.0, 0.5))];
    Arc::new(FileLine { begin: (x, 20.0), end: (200.0, 20.0), points: vec![(150.0, 20.0)], fixed, right_angles: true, frame })
}

/// A connector with the `ID` `id` and a route of one leg that ends at `x`.
fn connector(id: u32, x: f64) -> Shape {
    let mut section = Section::new("Geometry", Some(0));
    section.rows.push(Row::indexed(1, Some("MoveTo"), vec![("X", Cell::inches(0.0)), ("Y", Cell::inches(0.0))]));
    section.rows.push(Row::indexed(2, Some("LineTo"), vec![("X", Cell::inches(x)), ("Y", Cell::inches(0.0))]));
    let mut sheet = Sheet::default();
    sheet.cells.put("BeginX", Cell::inches(1.0));
    sheet.cells.put("LineWeight", Cell::inches(0.01));
    sheet.sections.push(Arc::new(section));
    Shape { sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// A drawing of one page that holds the connector 5 and a group with the connector 7 in it.
fn drawing() -> Document {
    let mut doc = Document::new_blank();
    let group = Shape { children: ShapeList::from_vec(vec![Arc::new(connector(7, 2.0))]), ..Shape::new(6) };
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.shapes = ShapeList::from_vec(vec![Arc::new(connector(5, 2.0)), Arc::new(group)]);
    doc
}

fn page_of(doc: &Document) -> u32 {
    doc.pages.get(0).unwrap().id
}

#[test]
fn a_line_is_found_by_its_page_and_shape_and_is_no_content() {
    let doc = drawing();
    let held = FileLines::of(&doc, [(0, 5, line(100.0)), (0, 7, line(110.0)), (0, 9, line(1.0)), (3, 5, line(2.0))]);
    let page = page_of(&doc);
    assert_eq!(held.line(page, &connector(5, 2.0)).map(|l| l.begin), Some((100.0, 20.0)));
    assert_eq!(held.line(page, &connector(7, 2.0)).map(|l| l.begin), Some((110.0, 20.0)), "in a group");
    assert_eq!(held.line(page, &connector(9, 2.0)), None, "a shape the drawing does not have");
    assert_eq!(held.line(page + 1, &connector(5, 2.0)), None, "another page");
    assert_eq!(held, FileLines::default(), "what a file says is not content");
    assert!(!held.is_empty() && FileLines::default().is_empty());
    assert!(FileLines::of(&doc, [(0, 9, line(1.0))]).is_empty(), "no connector to keep a line of");
}

#[test]
fn a_line_is_given_only_while_the_ends_and_the_route_are_as_they_were() {
    let doc = drawing();
    let held = FileLines::of(&doc, [(0, 5, line(100.0))]);
    let given = |shape: &Shape| held.line(page_of(&doc), shape).is_some();
    assert!(given(&connector(5, 2.0)));
    assert!(!given(&connector(5, 2.1)), "a row of the route");
    let with = |name: &str, cell: Cell| {
        let mut shape = connector(5, 2.0);
        Arc::make_mut(&mut shape.sheet).cells.put(name, cell);
        shape
    };
    assert!(given(&with("LineWeight", Cell::inches(0.05))), "a cell that says nothing of the route");
    for name in ROUTE_CELLS {
        assert!(!given(&with(name, Cell::inches(0.05))), "{name}");
    }
    let mut second = connector(5, 2.0);
    Arc::make_mut(&mut second.sheet).sections.push(Arc::new(Section::new("Geometry", Some(1))));
    assert!(!given(&second), "another section of the route");
}
