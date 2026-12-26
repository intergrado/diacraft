//! Which groups a theme reaches, and the kind of structure that each other group is a part of, by the masters of the stencils and by the rows that a file may hold.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Sheet, Value};

use super::*;
use crate::stencil::{ensure_master, find_any};

/// What the first shape of the built-in master `id` is a part of, and whether a theme reaches it.
fn of_master(id: &str) -> (Option<Structure>, bool) {
    let mut doc = Document::new_blank();
    let master = ensure_master(&mut doc, find_any(id).unwrap_or_else(|| panic!("no master {id}"))).unwrap();
    let at = ShapeRef { owner: Owner::Master(master), path: vec![0] };
    let shape = doc.shape(&at).unwrap();
    assert_eq!(shape.kind, ShapeType::Group, "{id} is a group");
    let worked = Worked::new(&doc);
    (structure_of(&worked, &at), is_reached(&worked, &at, shape))
}

/// A page with one group of the number 1 that draws a box and holds these `User` rows.
fn with_rows(rows: &[(&str, &str)]) -> Document {
    let text = |text: &str| Cell::constant(Value::from_text(text));
    let mut user = Section::new("User", None);
    for (name, value) in rows {
        let row = (*Row::indexed(0, None, vec![("Value", text(value))])).clone();
        user.rows.push(Arc::new(Row { ix: None, name: Some(Arc::from(*name)), ..row }));
    }
    let mut figure = Section::new("Geometry", Some(0));
    for (ix, (kind, x)) in (1..).zip([("MoveTo", "0"), ("LineTo", "1")]) {
        figure.rows.push(Row::indexed(ix, Some(kind), vec![("X", text(x)), ("Y", text(x))]));
    }
    let mut sheet = Sheet { sections: vec![Arc::new(user), Arc::new(figure)], ..Sheet::default() };
    sheet.cells.insert(CellName::new("FillPattern"), text("1"));
    let mut doc = Document::new_blank();
    let page = doc.first_foreground_page().unwrap().id;
    let group = Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), ..Shape::new(1) };
    crate::draw::page_mut(&mut doc, page).unwrap().push_shape(Arc::new(group));
    doc
}

fn of_rows(rows: &[(&str, &str)]) -> (Option<Structure>, bool) {
    let doc = with_rows(rows);
    let at = ShapeRef { owner: Owner::Page(doc.first_foreground_page().unwrap().id), path: vec![0] };
    let (worked, shape) = (Worked::new(&doc), doc.shape(&at).unwrap());
    (structure_of(&worked, &at), is_reached(&worked, &at, shape))
}

#[test]
fn a_cube_and_each_ribbon_are_parts_of_no_structure_and_a_theme_reaches_them() {
    for id in ["cube", "decorative.ribbon", "decorative.down-ribbon", "decorative.curved-up-ribbon", "decorative.curved-down-ribbon"] {
        assert_eq!(of_master(id), (None, true), "{id}");
    }
}

#[test]
fn a_card_and_a_uml_class_are_told_by_their_masters_and_are_left_alone() {
    for (id, kind) in [("orgchart.position", Structure::Card), ("uml-class.class", Structure::AsksForItself)] {
        assert_eq!(of_master(id), (Some(kind), false), "{id}");
    }
}

/// The band that holds the portrait of a position is a group with a figure of its own and says nothing of a structure: it is a part of the card, and holds the calls of the theme itself.
#[test]
fn a_group_in_a_card_is_a_part_of_the_card() {
    let mut doc = Document::new_blank();
    let master = ensure_master(&mut doc, find_any("orgchart.position").unwrap()).unwrap();
    let members = &doc.master(master).unwrap().shapes.get(0).unwrap().children;
    let places: Vec<usize> = members.iter().enumerate().filter(|(_, member)| member.kind == ShapeType::Group).map(|(place, _)| place).collect();
    assert!(!places.is_empty(), "the card holds a group");
    let worked = Worked::new(&doc);
    for place in places {
        let at = ShapeRef { owner: Owner::Master(master), path: vec![0, u32::try_from(place).unwrap()] };
        assert!(draws_own_figure(&worked, &at), "the group draws a figure of its own");
        assert_eq!((structure_of(&worked, &at), is_reached(&worked, &at, doc.shape(&at).unwrap())), (Some(Structure::AsksForItself), false));
    }
}

/// The rows are those that DiaCraft's own parts and the files of another program hold. The narrower kind goes before the wider one.
#[test]
fn each_kind_of_structure_is_told_by_its_rows_and_is_left_alone() {
    let structure = |kind, categories| [("msvStructureType", kind), ("msvShapeCategories", categories)];
    for (rows, kind) in [
        (structure("Container", ""), Structure::Container),
        (structure("container", "NonCFF"), Structure::Container),
        (structure("List", ""), Structure::List),
        (structure("Callout", ""), Structure::Callout),
        (structure("Heading", ""), Structure::Other),
        (structure("Container", "CFF Container;Pool"), Structure::Pool),
        (structure("Container", "CFF Container;DoNotContain"), Structure::Frame),
        (structure("Container", "Swimlane;DoNotContain"), Structure::Lane),
        (structure("Container", "Swimlane;Lane;DoNotContain"), Structure::Lane),
        (structure("Container", "Phase;DoNotContain"), Structure::Phase),
        (structure("List", "CFF List;DoNotContain"), Structure::LaneList),
    ] {
        assert_eq!(of_rows(&rows), (Some(kind), false), "{rows:?}");
    }
}

/// A row that is there and says 0 or nothing makes no structure, and neither do categories alone, which any shape may have.
#[test]
fn an_empty_type_a_zero_and_categories_alone_are_no_structure() {
    for rows in [&[][..], &[("msvStructureType", "")], &[("msvStructureType", "0")], &[("msvShapeCategories", "Swimlane")]] {
        assert_eq!(of_rows(rows), (None, true), "{rows:?}");
    }
}
