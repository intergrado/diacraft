use std::collections::HashMap;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, Sheet, Value};

use super::super::super::tests::{number, sheet};
use super::*;
use crate::ext::fingerprint::{OutlineFp, name_fp};
use crate::ext::tier3::Natives;
use crate::index::{PageShapes, PageSource};
use crate::read::Affine;
use crate::write::elements::own::PageTurn;

/// The height of the page.
const HEIGHT: f64 = 10.0;

/// The points of a line that rises to its end and goes through its middle.
const BENT: [(f64, f64); 3] = [(0.0, 0.0), (0.5, 0.0), (1.0, 1.0)];

/// The line from (1, 1) to (5, 1) in a frame `width` inches wide and `height` high, whose outline goes through the points `points`, each as shares of the frame's width and inches over its lower side.
fn figure((width, height): (f64, f64), points: &[(f64, f64)]) -> Shape {
    let half = |side: f64| number(side / 2.0);
    let mut made = sheet(&[
        ("BeginX", number(1.0)),
        ("BeginY", number(1.0)),
        ("EndX", number(5.0)),
        ("EndY", number(1.0)),
        ("PinX", number(3.0)),
        ("PinY", number(1.0)),
        ("Width", number(width)),
        ("Height", number(height)),
        ("LocPinX", half(width)),
        ("LocPinY", half(height)),
        ("Angle", number(0.0)),
    ]);
    let mut section = Section::new("Geometry", Some(0));
    section.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_text("1")));
    for (at, (share, y)) in points.iter().enumerate() {
        let mut row = Row { row_type: Some(if at == 0 { "MoveTo" } else { "LineTo" }.into()), ..Row::default() };
        let x = Cell::read(Some(&format!("Width*{share}")), Some(&(width * share).to_string()), None, None, &mut 1_000);
        row.cells.insert(CellName::new("X"), x);
        row.cells.insert(CellName::new("Y"), number(*y));
        section.rows.push(Arc::new(row));
    }
    made.sections.push(Arc::new(section));
    let mut shape = Shape::new(1);
    shape.sheet = Arc::new(made);
    shape
}

fn node(shape: &Shape, home: Home) -> Node<'_> {
    Node {
        shape,
        ord: 1,
        id: shape.id,
        parent: None,
        home,
        outer: Affine::IDENTITY,
        outer_turn: PageTurn::NONE,
        own_turn: None,
        of_changed_master: false,
    }
}

/// The page of the file with the shape as an element that has the outline `kind`, or none.
fn file(kind: Option<OutlineKind>) -> PageShapes {
    let mut file = PageShapes::new(PageSource::Page(0));
    file.note(1, 1);
    if let Some(kind) = kind {
        let fp = name_fp(None);
        let outline = Some(OutlineFp { kind, whole: fp, path: fp, modifiers: fp, rest: fp });
        file.note_natives(1, Natives { outline, ..Natives::default() });
    }
    file
}

/// Whether `now` needs another element than the one the file has `was` as, in the place `home`.
fn asked((was, now): (&Shape, &Shape), home: Home, kind: Option<OutlineKind>) -> bool {
    let nodes = Nodes { doc: vec![node(now, home)], base: vec![node(was, home)], by_ord: HashMap::from([(1, 0)]) };
    needs_another(&nodes, &nodes.doc[0], (&InFile::as_read(&file(kind)), HEIGHT), &mut 0)
}

/// A polyline of the page is written again in its place, and a path that comes to draw lines only is another element.
#[test]
fn an_outline_of_the_page_needs_another_element_only_for_another_kind_of_outline() {
    let (was, now) = (figure((4.0, 1.0), &BENT), figure((7.0, 1.0), &BENT));
    assert!(!asked((&was, &now), Home::Page, Some(OutlineKind::Points)));
    assert!(asked((&was, &now), Home::Page, Some(OutlineKind::Path)));
    assert!(!asked((&was, &was), Home::Page, Some(OutlineKind::Path)), "the shape as it was");
    let gone = figure((7.0, 1.0), &[]);
    assert!(asked((&was, &gone), Home::Page, Some(OutlineKind::Points)), "a figure that no outline says");
}

/// An outline in a group is written again in its place too, unless it comes to need another kind of outline.
#[test]
fn an_outline_in_a_group_needs_another_element_only_for_another_kind_of_outline() {
    let (was, now) = (figure((4.0, 1.0), &BENT), figure((7.0, 1.0), &BENT));
    assert!(!asked((&was, &now), Home::File(9), Some(OutlineKind::Points)));
    assert!(asked((&was, &now), Home::File(9), Some(OutlineKind::Path)));
    let mut restyled = was.clone();
    Arc::make_mut(&mut restyled.sheet).cells.insert(CellName::new("LineWeight"), number(0.1));
    assert!(!asked((&was, &restyled), Home::File(9), Some(OutlineKind::Path)));
}

/// The line that a file of DiaCraft 0.3.0 has for a figure in a group is written as the figure once anything of the member is another, and stays while nothing is but the corner its group measures it from.
#[test]
fn a_figure_that_a_group_has_as_a_line_needs_another_element_when_it_is_edited() {
    let was = figure((4.0, 1.0), &BENT);
    let changed = |cell: &str, value: f64| {
        let mut shape = was.clone();
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(cell), number(value));
        shape
    };
    for (cell, value) in [("LineWeight", 0.1), ("EndX", 6.0), ("PinX", 3.5), ("Angle", 0.5)] {
        assert!(asked((&was, &changed(cell, value)), Home::File(9), None), "{cell}");
    }
    let again = Shape { sheet: Arc::new((*was.sheet).clone()), ..was.clone() };
    assert!(!asked((&was, &again), Home::File(9), None), "the member as it was");
    // The group's corner went an inch to the left: the member is an inch farther from it, and where it was on the page.
    let mut measured = changed("PinX", 4.0);
    for (cell, value) in [("BeginX", 2.0), ("EndX", 6.0)] {
        Arc::make_mut(&mut measured.sheet).cells.insert(CellName::new(cell), number(value));
    }
    let moved = Node { outer: Affine { e: -1.0, ..Affine::IDENTITY }, ..node(&measured, Home::File(9)) };
    let nodes = Nodes { doc: vec![moved], base: vec![node(&was, Home::File(9))], by_ord: HashMap::from([(1, 0)]) };
    assert!(!needs_another(&nodes, &nodes.doc[0], (&InFile::as_read(&file(None)), HEIGHT), &mut 0));
}

/// A line of the page that an edit of its rows makes a figure is written as the outline of it, wherever its ends are by then, and so it is not where its end alone was dragged or where nothing but a line is drawn.
#[test]
fn a_line_needs_another_element_when_an_edit_makes_a_figure_of_it() {
    let straight = [(0.0, 0.0), (1.0, 0.0)];
    let (was, now) = (figure((4.0, 0.0), &straight), figure((4.0, 0.0), &BENT));
    assert!(asked((&was, &now), Home::Page, None));
    assert!(asked((&was, &now), Home::File(9), None), "in a group too");
    // The end goes to (6, 2): of the line alone, which stays one, and of the figure, which was bent first.
    let width = 5.0_f64.hypot(1.0);
    let dragged = |mut shape: Shape| {
        let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
        for (cell, value) in [("EndX", 6.0), ("EndY", 2.0), ("PinX", 3.5), ("PinY", 1.5), ("Angle", 1.0_f64.atan2(5.0))] {
            cells.insert(CellName::new(cell), number(value));
        }
        shape
    };
    assert!(!asked((&was, &dragged(figure((width, 0.0), &straight))), Home::Page, None), "the end alone");
    assert!(asked((&was, &dragged(figure((width, 0.0), &BENT))), Home::Page, None), "the end of a bent line");
    assert!(!asked((&was, &figure((7.0, 0.0), &straight)), Home::Page, None), "a level line has no box");
    let mut routed = was.clone();
    Arc::make_mut(&mut routed.sheet).cells.insert(CellName::new("ShapeRouteStyle"), number(1.0));
    assert!(!asked((&routed, &now), Home::Page, None), "a connector");
}

/// A shape with no ends is no matter of this.
#[test]
fn a_shape_with_no_ends_keeps_its_element() {
    let ends = ["BeginX", "BeginY", "EndX", "EndY"];
    let without = |mut shape: Shape| {
        let sheet: &mut Sheet = Arc::make_mut(&mut shape.sheet);
        ends.iter().for_each(|name| drop(sheet.cells.remove(*name)));
        shape
    };
    let (was, now) = (without(figure((4.0, 1.0), &BENT)), without(figure((7.0, 1.0), &BENT)));
    assert!(!asked((&was, &now), Home::Page, Some(OutlineKind::Path)));
}

#[test]
fn an_outline_is_one_while_its_points_its_curves_and_its_area_are() {
    let outline = |segs: Vec<Seg>, filled: bool| Outline { segs, filled };
    let (start, end) = (Seg::Move((0.0, 0.0)), (4.0, 2.0));
    let line = || outline(vec![start, Seg::Line(end)], false);
    assert!(is_one_outline(&line(), &line()) && is_one_outline(&line(), &outline(vec![start, Seg::Line((4.0 + 1e-10, 2.0))], false)));
    let curve = |c: f64| outline(vec![start, Seg::Curve((c, 0.0), (3.0, 2.0), end)], false);
    assert!(is_one_outline(&curve(1.0), &curve(1.0)));
    for other in
        [outline(vec![start, Seg::Line((4.0, 2.1))], false), outline(vec![start], false), outline(vec![start, Seg::Line(end)], true), curve(1.0)]
    {
        assert!(!is_one_outline(&line(), &other), "{other:?}");
    }
    assert!(!is_one_outline(&curve(1.0), &curve(1.5)));
}
