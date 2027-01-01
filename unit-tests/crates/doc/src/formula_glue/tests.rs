use super::*;

fn parsed(text: &str) -> Expr {
    diacraft_formula::parse(text).ast.unwrap()
}

/// A caller that keeps a budget asks for no more records than it can pay for and one (CodeRabbit s3-05 #2).
#[test]
fn a_page_makes_no_more_records_than_it_is_asked_for() {
    use crate::{Cell, CellName, Row, Section, Value};

    let pin = "LOCTOPAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1),Sheet.1!EventXFMod,EventXFMod)";
    let mut target = Shape::new(1);
    let mut section = Section::new("Connection", None);
    section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    Arc::make_mut(&mut target.sheet).sections.push(Arc::new(section));
    let mut page = Page::new(0, "Page");
    page.shapes.push(Arc::new(target));
    for id in 2..5 {
        let mut shape = Shape::new(id);
        for name in ["PinX", "PinY"] {
            Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::with_formula(pin, Some(Value::from_text("1"))));
        }
        page.shapes.push(Arc::new(shape));
    }
    let mut doc = Document::new_blank();
    doc.pages = crate::SharedVec::from_vec(vec![Arc::new(page)]);
    let Some(page) = doc.pages.get(0) else { panic!("no page") };
    let res = Resolver::new(&doc);
    for (most, made) in [(0, 0), (2, 2), (3, 3), (usize::MAX, 3)] {
        assert_eq!(derive_page_within(&res, page, most).len(), made, "asked for {most}");
    }
    assert_eq!(derive_page(&res, page).len(), 3);
}

/// A deleted-member marker is no shape (left out of every lookup by `ID`): one that holds the `ID` of the shape a glue names, and stands ahead
/// of it, does not stand in for that shape, and the glue to its row is a record.
#[test]
fn a_deleted_member_marker_with_the_id_a_glue_names_does_not_hide_the_shape() {
    use crate::{Cell, CellName, Row, Section, Value};

    let pin = "LOCTOPAR(PNT(Sheet.1!Connections.X1,Sheet.1!Connections.Y1),Sheet.1!EventXFMod,EventXFMod)";
    let marker = Shape { del: true, ..Shape::new(1) };
    let mut target = Shape::new(1);
    let mut section = Section::new("Connection", None);
    section.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
    Arc::make_mut(&mut target.sheet).sections.push(Arc::new(section));
    let mut glued = Shape::new(2);
    for name in ["PinX", "PinY"] {
        Arc::make_mut(&mut glued.sheet).cells.insert(CellName::new(name), Cell::with_formula(pin, Some(Value::from_text("1"))));
    }
    let mut page = Page::new(0, "Page");
    for shape in [marker, target, glued] {
        page.shapes.push(Arc::new(shape));
    }
    let mut doc = Document::new_blank();
    doc.pages = crate::SharedVec::from_vec(vec![Arc::new(page)]);
    let Some(page) = doc.pages.get(0) else { panic!("no page") };
    let res = Resolver::new(&doc);
    assert_eq!(res.find_shape(Owner::Page(0), 1).map(|at| at.path), Some(vec![1]), "a lookup by ID passes the marker over");
    assert_eq!(derive_page(&res, page).len(), 1, "the pin glued to shape 1's first point is a record");
}

#[test]
fn a_1d_end_names_the_shape_and_the_row() {
    let e = parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3))");
    assert_eq!(end_glue(&e), Some(Target { shape: 1, row: 3 }));
    assert_eq!(end_glue(&parsed("par(pnt(Sheet.12!Connections.X1, Sheet.12!Connections.Y1))")), Some(Target { shape: 12, row: 1 }));
}

#[test]
fn an_end_whose_two_coordinates_name_different_rows_or_shapes_is_no_glue() {
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y2))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.2!Connections.Y3))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.Y3,Sheet.1!Connections.X3))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X0,Sheet.1!Connections.Y0))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Width,Sheet.1!Height))")), None);
    assert_eq!(end_glue(&parsed("PAR(PNT(Sheet.1!Connections.X3,Sheet.1!Connections.Y3))+1 in")), None);
    assert_eq!(end_glue(&parsed("Sheet.1!PinX")), None);
}

#[test]
fn a_pin_glue_is_the_bare_loctopar_or_the_picked_coordinate_with_offsets() {
    let bare = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.10!EventXFMod,EventXFMod)");
    assert_eq!(pin_glue(&bare, "PNTX"), Some(Target { shape: 10, row: 2 }));
    let offset = parsed("PNTX(LOCTOPAR(PNT(Sheet.10!Connections.X3,Sheet.10!Connections.Y3),Sheet.10!EventXFMod,EventXFMod))+0.5 in");
    assert_eq!(pin_glue(&offset, "PNTX"), Some(Target { shape: 10, row: 3 }));
    assert_eq!(pin_glue(&offset, "PNTY"), None, "PinY picks the y");
    let two = parsed("PNTY(LOCTOPAR(PNT(Sheet.10!Connections.X3,Sheet.10!Connections.Y3),Sheet.10!EventXFMod,EventXFMod))-1 in+2 mm");
    assert_eq!(pin_glue(&two, "PNTY"), Some(Target { shape: 10, row: 3 }));
    let bare_plus = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.10!EventXFMod,EventXFMod)+1 in");
    assert_eq!(pin_glue(&bare_plus, "PNTX"), None);
    let other_frame = parsed("LOCTOPAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2),Sheet.11!EventXFMod,EventXFMod)");
    assert_eq!(pin_glue(&other_frame, "PNTX"), None);
    assert_eq!(pin_glue(&parsed("Sheet.10!PinX+1 in"), "PNTX"), None);
}

#[test]
fn an_angle_is_tied_only_when_it_is_read_in_the_targets_frame() {
    assert!(angle_in_frame_of(&parsed("ANGLETOPAR(0 deg,Sheet.10!EventXFMod,EventXFMod)"), 10));
    assert!(!angle_in_frame_of(&parsed("ANGLETOPAR(0 deg,Sheet.11!EventXFMod,EventXFMod)"), 10));
    assert!(!angle_in_frame_of(&parsed("0 deg"), 10));
}

/// What is said of one end is what an open of the page makes a record of, for each end asked about and in the order asked.
#[test]
fn an_end_is_on_the_point_that_an_open_of_the_page_makes_a_record_of() {
    use crate::{Cell, CellName, Row, Section};

    let glue = |to: u32, row: u32| format!("PAR(PNT(Sheet.{to}!Connections.X{row},Sheet.{to}!Connections.Y{row}))");
    let mut target = Shape::new(1);
    let mut section = Section::new("Connection", None);
    for ix in 0..2 {
        section.rows.push(Arc::new(Row { ix: Some(ix), ..Row::default() }));
    }
    Arc::make_mut(&mut target.sheet).sections.push(Arc::new(section));
    let mut line = Shape::new(2);
    // The begin is on the second point; the end names a row that the shape has not.
    for (names, text) in [(["BeginX", "BeginY"], glue(1, 2)), (["EndX", "EndY"], glue(1, 3))] {
        for name in names {
            Arc::make_mut(&mut line.sheet).cells.insert(CellName::new(name), Cell::with_formula(&text, None));
        }
    }
    // A line on itself, and one on a shape that the page has not.
    let mut other = Shape::new(3);
    for (names, text) in [(["BeginX", "BeginY"], glue(3, 1)), (["EndX", "EndY"], glue(9, 1))] {
        for name in names {
            Arc::make_mut(&mut other.sheet).cells.insert(CellName::new(name), Cell::with_formula(&text, None));
        }
    }
    let mut page = Page::new(0, "Page");
    for shape in [&target, &line, &other] {
        page.shapes.push(Arc::new(shape.clone()));
    }
    let mut doc = Document::new_blank();
    doc.pages = crate::SharedVec::from_vec(vec![Arc::new(page)]);
    let Some(page) = doc.pages.get(0) else { panic!("no page") };
    let res = Resolver::new(&doc);
    let ends = [(&line, false), (&line, true), (&other, true), (&other, false)];
    assert_eq!(ends_on_points(&res, page, &ends), [None, Some((1, 101)), None, None]);
    let records: Vec<_> = derive_page(&res, page).into_iter().map(|row| (row.from_sheet, row.from_part, row.to_sheet, row.to_part)).collect();
    assert_eq!(records, [(2, Some(FROM_BEGIN), 1, Some(101))]);
    assert_eq!(ends_on_points(&res, page, &[(&other, false)]), [None], "no formula names a shape of the page");
}
