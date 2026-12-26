use std::sync::Arc;

use super::*;
use crate::draw::connectors::{End, attach_connector_above, write_route};
use crate::draw::rows::{Seg, rows};
use diacraft_doc::Shape;

/// A level connector from (1, 2) to (5, 2) and an upright one from (3, 1) to (3, 5), which cross at (3, 2), their routes written with no jump. → their `ID`s.
fn crossing() -> (Document, u32, u32) {
    let mut doc = Document::new_blank();
    let mut line = |from: (f64, f64), to: (f64, f64)| {
        attach_connector_above(&mut doc, 1, &End::Point { x: from.0, y: from.1 }, &End::Point { x: to.0, y: to.1 }, 0).unwrap().id
    };
    let (level, upright) = (line((1.0, 2.0), (5.0, 2.0)), line((3.0, 1.0), (3.0, 5.0)));
    for (place, from, to) in [(0, (1.0, 2.0), (5.0, 2.0)), (1, (3.0, 1.0), (3.0, 5.0))] {
        let pose = Reader::new(&doc).pose(&SheetRef::Shape(at(place)));
        write_route(&mut doc, 1, &[place], rows(&[Seg::Move(pose.down(from)), Seg::Line(pose.down(to))], false), &None).unwrap();
    }
    (doc, level, upright)
}

fn at(place: u32) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: vec![place] }
}

fn kinds(doc: &Document, place: u32) -> Vec<String> {
    let shape = doc.shape(&at(place)).unwrap();
    let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    section.rows.iter().map(|row| row.row_type.as_deref().unwrap_or_default().to_owned()).collect()
}

#[test]
fn a_connector_that_came_where_another_crosses_it_is_given_its_jump_and_so_is_the_other() {
    for named in [0, 1] {
        let (mut doc, level, upright) = crossing();
        assert_eq!([kinds(&doc, 0).len(), kinds(&doc, 1).len()], [2, 2]);
        refresh_arrived(&mut doc, 1, &[[level, upright][named]]).unwrap();
        assert_eq!(kinds(&doc, 0), ["MoveTo", "LineTo", "ArcTo", "LineTo"], "the level one jumps, whichever came");
        assert_eq!(kinds(&doc, 1).len(), 2);
        let made = doc.clone();
        crate::tally::draw::reset();
        refresh_regrouped(&mut doc, 1, &[level, upright]).unwrap();
        assert_eq!(crate::tally::draw::jump_routes_written(), 0, "a second look writes nothing");
        assert!(doc == made);
    }
}

/// A connector of a file whose path is a polyline that goes round, or bends in an arc, is not laid straight for a jump.
#[test]
fn a_path_that_is_more_than_legs_and_jumps_keeps_its_rows() {
    let (mut doc, level, upright) = crossing();
    let round = [Seg::Move((0.0, 0.0)), Seg::Poly { to: (4.0, 0.0), via: vec![(0.0, 1.0), (4.0, 1.0)] }];
    write_route(&mut doc, 1, &[0], rows(&round, false), &None).unwrap();
    let before = doc.clone();
    refresh_regrouped(&mut doc, 1, &[level, upright]).unwrap();
    assert!(doc == before);
}

/// Shapes with no connector among them cost a look each: no pose is read and no pair of legs is tested, though the page holds connectors that cross.
#[test]
fn shapes_with_no_connector_among_them_read_no_route() {
    let (mut doc, _, _) = crossing();
    let ids: Vec<u32> = (100..1_100).collect();
    let page = doc.pages.get(0).cloned().unwrap();
    let mut page = diacraft_doc::Page::clone(&page);
    for id in &ids {
        page.shapes.push(Arc::new(Shape::new(*id)));
    }
    doc.pages = std::iter::once(Arc::new(page)).collect();
    let before = doc.clone();
    crate::tally::draw::reset();
    refresh_arrived(&mut doc, 1, &ids).unwrap();
    assert_eq!((crate::tally::draw::poses_read(), crate::tally::draw::pairs_tested()), (0, 0));
    assert!(doc == before);
}

#[test]
fn the_shapes_named_are_found_on_the_page_and_in_its_groups() {
    let mut page = diacraft_doc::Page::new(1, "P");
    let group = Shape { children: std::iter::once(Arc::new(Shape::new(3))).collect(), ..Shape::new(2) };
    page.shapes = [Shape::new(1), group, Shape::new(4)].into_iter().map(Arc::new).collect();
    let mut doc = Document::empty();
    doc.pages.push(Arc::new(page));
    let found = |ids: &[u32]| {
        let mut paths: Vec<Vec<u32>> = places(&doc, 1, ids).unwrap().into_iter().map(|at| at.path).collect();
        paths.sort_unstable();
        paths
    };
    assert_eq!(found(&[4, 1]), [vec![0], vec![2]]);
    assert_eq!(found(&[3, 4]), [vec![1, 0], vec![2]]);
    assert_eq!(found(&[9]), Vec::<Vec<u32>>::new());
    assert_eq!(found(&[]), Vec::<Vec<u32>>::new());
}
