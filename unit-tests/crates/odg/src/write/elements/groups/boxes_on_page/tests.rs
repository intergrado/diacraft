use std::sync::Arc;

use diacraft_doc::{CellName, Owner, Row, Section, ShapeRef, ShapeType};

use super::super::tests::number;
use super::*;
use crate::write::changes::compare::Anchor;
use crate::write::elements::own::PageTurn;

/// The line from (1, 1) to (5, 1) whose figure goes `up` inches over the middle of it.
fn figure(id: u32, up: f64) -> Shape {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let frame = [("PinX", 3.0), ("PinY", 1.0), ("Width", 4.0), ("Height", 0.0), ("LocPinX", 2.0), ("LocPinY", 0.0), ("Angle", 0.0)];
    for (name, value) in frame.into_iter().chain([("BeginX", 1.0), ("BeginY", 1.0), ("EndX", 5.0), ("EndY", 1.0)]) {
        sheet.cells.insert(CellName::new(name), number(value));
    }
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoFill"), number(1.0));
    for (at, (x, y)) in [(0.0, 0.0), (2.0, up), (4.0, 0.0)].into_iter().enumerate() {
        let mut row = Row { row_type: Some(if at == 0 { "MoveTo" } else { "LineTo" }.into()), ..Row::default() };
        for (name, value) in [("X", x), ("Y", y)] {
            row.cells.insert(CellName::new(name), number(value));
        }
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
    shape
}

fn new(shape: Shape, parent: Option<usize>, outer: Affine) -> NewShape {
    let at = ShapeRef::top(Owner::Page(0), 0);
    NewShape { shape: Arc::new(shape), after: Anchor::First, parent, in_group: None, outer, outer_turn: PageTurn::NONE, at, object: None }
}

/// The group 9 around the line `line`, its frame's corner at (10, 0) of the page, the line one of the file (`held`) or a new one.
fn grouped(line: Shape, held: bool) -> Vec<NewShape> {
    let mut group = Shape::new(9);
    group.kind = ShapeType::Group;
    group.children.push(Arc::new(line.clone()));
    for (name, value) in [("PinX", 10.0), ("PinY", 0.0), ("Width", 5.0), ("Height", 3.0), ("LocPinX", 0.0), ("LocPinY", 0.0)] {
        Arc::make_mut(&mut group.sheet).cells.insert(CellName::new(name), number(value));
    }
    let mut news = vec![new(group, None, Affine::IDENTITY)];
    if !held {
        news.push(new(line, Some(0), Affine { e: 10.0, ..Affine::IDENTITY }));
    }
    news
}

fn boxed(news: &[NewShape], glued: &[u32]) -> Span {
    let glued = glued.iter().copied().collect();
    boxes_on_page(news, (&GroupFigures::default(), &HiddenText::default()), (0, &glued), &mut 0).expect("the boxes")[0]
}

/// A figure along a line counts in its group's box by the outline it is written as, a new shape and one of the file alike, and by its two ends where it is glued: a connector is drawn between them.
#[test]
fn a_figure_is_as_large_as_its_outline_in_the_box_of_its_group() {
    for held in [false, true] {
        let news = grouped(figure(1, 2.0), held);
        assert_eq!(boxed(&news, &[]), Span::Box((11.0, 1.0, 15.0, 3.0)), "held {held}");
        assert_eq!(boxed(&news, &[1]), Span::Box((11.0, 1.0, 15.0, 1.0)), "held {held}, glued");
        assert_eq!(boxed(&grouped(figure(1, 0.0), held), &[]), Span::Box((11.0, 1.0, 15.0, 1.0)), "held {held}, flat: a line");
    }
}
