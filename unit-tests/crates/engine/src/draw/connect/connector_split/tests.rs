use super::*;

#[test]
fn a_point_is_within_a_box_with_its_sides_and_a_box_of_no_area_holds_nothing() {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    assert!(within(&square, (1.0, 1.0)));
    assert!(!within(&square, (3.0, 1.0)));
    assert!(within(&square, (2.0, 1.0)), "on a side counts");
    assert!(within(&square, (2.0 + ON_SIDE / 2.0, 1.0)), "and a hair beyond it");
    assert!(!within(&square, (2.0 + 1.0e-3, 1.0)), "a thousandth beyond is outside");
    assert!(within(&square, (0.0, 0.0)), "a corner counts");
    // Round the other way, the same.
    let back = [(0.0, 2.0), (2.0, 2.0), (2.0, 0.0), (0.0, 0.0)];
    assert!(within(&back, (1.0, 1.0)));
    assert!(within(&back, (2.0, 1.0)));
    assert!(!within(&back, (3.0, 1.0)));
    let flat = [(0.0, 0.0), (2.0, 0.0), (2.0, 0.0), (0.0, 0.0)];
    assert!(!within(&flat, (1.0, 0.0)));
    assert!(!within(&square, (f64::NAN, 1.0)));
}

#[test]
fn the_distance_to_a_segment_is_to_its_nearest_point_and_a_point_segment_is_a_point() {
    assert!((distance((1.0, 1.0), (0.0, 0.0), (2.0, 0.0)) - 1.0).abs() < 1e-12);
    assert!((distance((3.0, 0.0), (0.0, 0.0), (2.0, 0.0)) - 1.0).abs() < 1e-12);
    assert!((distance((0.0, 1.0), (0.0, 0.0), (0.0, 0.0)) - 1.0).abs() < 1e-12);
}

#[test]
fn a_route_read_with_no_path_charges_the_rows_it_read_for_the_chord_it_falls_back_to() {
    use diacraft_doc::RowKey;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let shape = ShapeBuilder::new(1)
        .cell("BeginX", "0")
        .cell("BeginY", "0")
        .cell("EndX", "10")
        .cell("EndY", "0")
        .cell("Width", "10")
        .cell("Height", "0")
        .cell("PinX", "0")
        .cell("PinY", "0")
        .row_type("Geometry", Some(0), RowKey::Ix(1), "MoveTo")
        .row_cell("Geometry", Some(0), RowKey::Ix(1), "X", "0")
        .row_cell("Geometry", Some(0), RowKey::Ix(1), "Y", "0");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let reader = Reader::new(&doc);
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), 1).unwrap();
    let (points, cost) = path_within(&reader, &SheetRef::Shape(at), ((0.0, 0.0), (10.0, 0.0)), 16).unwrap();
    assert_eq!(points, vec![(0.0, 0.0), (10.0, 0.0)], "the chord");
    assert_eq!(cost, 1, "the one Geometry row the route read is charged, not 0");
}

#[test]
fn a_drop_far_from_connectors_that_share_a_route_reads_the_rows_of_the_route_once() {
    use std::sync::Arc;

    use diacraft_doc::{Cell, CellName, Cells, Connect, Connects, Row, Section, Shape, Value};
    use serde_json::json;

    const ROWS: u32 = 200;
    const COPIES: u32 = 30;
    let mut s = crate::Session::new();
    let run = |s: &mut crate::Session, id: &str, params: serde_json::Value| {
        let _legacy = params["master"].as_str().is_some().then(crate::stencil::synthetic::legacy::install);
        s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
    };
    run(&mut s, "file.new", json!({}));
    let drop = |x: f64, y: f64| json!({"master": "legacy.rectangle", "page": 1, "x": x, "y": y});
    let made = |v: serde_json::Value| u32::try_from(v["id"].as_u64().unwrap()).unwrap();
    let a = made(run(&mut s, "shape.drop", drop(3.0, 4.0)));
    let b = made(run(&mut s, "shape.drop", drop(9.0, 4.0)));
    let c = made(run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    // The connector's copies, all holding one section of rows along a line at y = 4, far from where the next shape is dropped.
    s.edit("a crowd of connectors", |doc| {
        let page = doc.pages.get_mut(0).map(Arc::make_mut).unwrap();
        let mut original = page.shapes.iter().find(|x| x.id == c).map(|x| Shape::clone(x)).unwrap();
        let sheet = Arc::make_mut(&mut original.sheet);
        let at = sheet.sections.iter().position(|x| x.name.as_str() == "Geometry" && x.ix == Some(0)).unwrap();
        let mut section = Section::clone(&sheet.sections[at]);
        section.rows = (0..ROWS)
            .map(|k| {
                let mut cells = Cells::new();
                cells.insert(CellName::new("X"), Cell::constant(Value::from_text(&(5.0 * f64::from(k) / f64::from(ROWS - 1)).to_string())));
                cells.insert(CellName::new("Y"), Cell::constant(Value::from_text("0")));
                let kind = if k == 0 { "MoveTo" } else { "LineTo" };
                Arc::new(Row { ix: Some(k + 1), row_type: Some(Arc::from(kind)), cells, ..Row::default() })
            })
            .collect();
        sheet.sections[at] = Arc::new(section);
        let glue: Vec<Connect> = page.connects.iter().filter(|x| x.from_sheet == c).cloned().collect();
        let mut connects: Vec<Connect> = page.connects.iter().filter(|x| x.from_sheet != c).cloned().collect();
        let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().filter(|x| x.id != c).cloned().collect();
        for id in c..c + COPIES {
            shapes.push(Arc::new(Shape { id, ..original.clone() }));
            connects.extend(glue.iter().map(|x| Connect { from_sheet: id, ..x.clone() }));
        }
        page.shapes = shapes.into_iter().collect();
        page.connects = Connects::from_vec(connects);
        Ok(())
    })
    .unwrap();
    crate::tally::draw::reset();
    run(&mut s, "shape.drop", drop(6.0, 9.0));
    assert_eq!(crate::tally::draw::split_route_rows_read(), u64::from(ROWS), "the {COPIES} connectors share one route of {ROWS} rows");
}

/// Whether a connector from (1, 1) to (5, 1) whose rows are `segs`, in its own frame, draws that straight line.
fn straight_with(segs: &[crate::draw::rows::Seg]) -> bool {
    use crate::draw::connectors::{End, attach_connector_above, write_route};
    let mut doc = Document::new_blank();
    let id = attach_connector_above(&mut doc, 1, &End::Point { x: 1.0, y: 1.0 }, &End::Point { x: 5.0, y: 1.0 }, 0).unwrap().id;
    write_route(&mut doc, 1, &[0], crate::draw::rows::rows(segs, false), &None).unwrap();
    runs_straight(&doc, 1, id, (1.0, 1.0), (5.0, 1.0))
}

/// The jump over two lines close together is longer than one, and higher by half its length: it is a jump and no bend.
#[test]
fn a_long_jump_keeps_a_straight_line_straight() {
    use crate::draw::rows::Seg;
    let between = |jump: Seg| [Seg::Move((0.0, 0.0)), Seg::Line((2.0, 0.0)), jump, Seg::Line((4.0, 0.0))];
    assert!(straight_with(&between(Seg::Arc { to: (2.2, 0.0), bow: -0.1 })), "a long arc");
    assert!(straight_with(&between(Seg::Poly { to: (2.2, 0.0), via: vec![(2.0, 0.1), (2.2, 0.1)] })), "a long square");
    assert!(straight_with(&between(Seg::Poly { to: (2.2, 0.0), via: vec![(2.1, 0.1)] })), "long two sides");
    assert!(
        !straight_with(&[Seg::Move((0.0, 0.0)), Seg::Line((2.0, 0.0)), Seg::Arc { to: (3.0, 1.0), bow: -0.7 }]),
        "half a circle that turns off the leg"
    );
    assert!(!straight_with(&between(Seg::Arc { to: (2.2, 0.0), bow: -0.2 })), "an arc higher than a jump is");
    assert!(!straight_with(&between(Seg::Poly { to: (2.2, 0.0), via: vec![(2.1, 0.4)] })), "a polyline higher than a jump is");
}
