//! Which parts of a figure meet, on masters made of rectangles, under the identities of a built-in master, a UML master and a master of another program.

mod sweep;

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Master, Row, Section, Shape, ShapeType, Sheet, Value};

use super::*;
use crate::stencil::{Units, find_any, length};

/// The `Theme` style of the drawings here.
const THEME: u32 = 5;

/// A `Geometry` section that draws a closed rectangle, with these flags set.
fn rect(ix: u32, (x0, y0, x1, y1): (f64, f64, f64, f64), flags: &[&str]) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(ix));
    for flag in flags {
        section.cells.insert(CellName::new(flag), Cell::constant(Value::from_text("1")));
    }
    for (i, (kind, x, y)) in
        [("MoveTo", x0, y0), ("LineTo", x1, y0), ("LineTo", x1, y1), ("LineTo", x0, y1), ("LineTo", x0, y0)].into_iter().enumerate()
    {
        section.rows.push(Row::indexed(u32::try_from(i).unwrap() + 1, Some(kind), vec![("X", length(x)), ("Y", length(y))]));
    }
    Arc::new(section)
}

/// A shape that draws `sections`, its lower left corner at `at`, linked to the root.
fn shape(id: u32, at: (f64, f64), sections: Vec<Arc<Section>>) -> Shape {
    let mut sheet = Sheet { sections, links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for (name, value) in [("PinX", at.0), ("PinY", at.1), ("Width", 1.0), ("Height", 1.0), ("LocPinX", 0.0), ("LocPinY", 0.0)] {
        sheet.cells.insert(CellName::new(name), length(value));
    }
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

fn group(id: u32, members: Vec<Shape>, sections: Vec<Arc<Section>>) -> Shape {
    let mut group = Shape { kind: ShapeType::Group, ..shape(id, (0.0, 0.0), sections) };
    for member in members {
        group.children.push(Arc::new(member));
    }
    group
}

/// A drawing of one master, 7, that holds `top` and has the identity `base`.
fn drawing(base: &str, top: Shape) -> Document {
    let mut doc = Document::empty();
    let mut master = Master { id: 7, ..Master::default() };
    master.raw.push("BaseID", base);
    master.shapes.push(Arc::new(top));
    doc.masters.push(Arc::new(master));
    doc
}

fn guid(id: &str) -> String {
    find_any(id).expect("a built-in master").guid_for(Units::Us)
}

fn figure(base: &str, top: Shape) -> Figure {
    Figure::of(&drawing(base, top), 7, THEME, &mut WorkLeft::new())
}

/// The parts of a built-in figure that the master is to square.
fn parts(top: Shape) -> Vec<Vec<u32>> {
    figure(&guid("rectangle"), top).through_master.into_iter().collect()
}

fn unit() -> Vec<Arc<Section>> {
    vec![rect(0, (0.0, 0.0, 1.0, 1.0), &[])]
}

fn with_rounding(mut shape: Shape, inches: f64) -> Shape {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Rounding"), length(inches));
    shape
}

#[test]
fn two_members_side_by_side_meet_and_two_apart_do_not() {
    let side_by_side = group(1, vec![shape(2, (0.0, 0.0), unit()), shape(3, (1.0, 0.0), unit())], Vec::new());
    assert_eq!(parts(side_by_side), [vec![0, 0], vec![0, 1]]);
    let apart = group(1, vec![shape(2, (0.0, 0.0), unit()), shape(3, (1.5, 0.0), unit())], Vec::new());
    assert!(parts(apart).is_empty());
}

#[test]
fn a_member_that_meets_no_other_keeps_its_corners() {
    let three = vec![shape(2, (0.0, 0.0), unit()), shape(3, (1.0, 0.0), unit()), shape(4, (4.0, 0.0), unit())];
    assert_eq!(parts(group(1, three, Vec::new())), [vec![0, 0], vec![0, 1]]);
}

#[test]
fn one_shape_of_two_paths_meets_itself_and_one_of_a_single_path_does_not() {
    let package = shape(1, (0.0, 0.0), vec![rect(0, (0.0, 0.0, 3.0, 2.0), &[]), rect(1, (0.0, 2.0, 1.0, 2.5), &[])]);
    assert_eq!(parts(package), [vec![0]]);
    assert!(parts(shape(1, (0.0, 0.0), unit())).is_empty());
}

#[test]
fn one_outline_that_is_filled_by_one_path_and_drawn_by_another_is_one_part() {
    let twice = shape(1, (0.0, 0.0), vec![rect(0, (0.0, 0.0, 3.0, 2.0), &["NoLine"]), rect(1, (0.0, 0.0, 3.0, 2.0), &["NoFill"])]);
    assert!(parts(twice).is_empty());
    // The second one is not rounded by the theme: the two outlines part at the corners.
    let own = with_rounding(shape(3, (0.0, 0.0), unit()), 0.25);
    assert_eq!(parts(group(1, vec![shape(2, (0.0, 0.0), unit()), own], Vec::new())), [vec![0, 0]]);
}

/// The outline over a body and the body are one outline drawn twice. Where the outline's shape is squared for marks of its own that meet each other, far from any corner of the body, the body takes the
/// 0 too: a round body would leave the corners of the outline open.
#[test]
fn an_outline_that_is_squared_for_its_own_marks_squares_the_body_under_it() {
    let body = || shape(2, (0.0, 0.0), unit());
    let frame = || rect(0, (0.0, 0.0, 1.0, 1.0), &["NoFill"]);
    let marks = [rect(1, (0.3, 0.4, 0.5, 0.6), &["NoFill"]), rect(2, (0.5, 0.4, 0.7, 0.6), &["NoFill"])];
    let marked = || shape(3, (0.0, 0.0), std::iter::once(frame()).chain(marks.iter().cloned()).collect());
    let both = [vec![0, 0], vec![0, 1]];
    assert_eq!(parts(group(1, vec![body(), marked()], Vec::new())), both);
    let held = figure(&guid("rectangle"), group(1, vec![body(), marked()], Vec::new()));
    assert_eq!(held.by_instance.into_iter().collect::<Vec<_>>(), both, "and an instance that links the style itself");
    // With no marks that meet, both are rounded alike.
    assert!(parts(group(1, vec![body(), shape(3, (0.0, 0.0), vec![frame()])], Vec::new())).is_empty());
}

/// Every part of a master that stays sharp is squared, whatever it meets and draws.
#[test]
fn every_part_of_a_master_that_stays_sharp_is_squared() {
    let title_block = || guid("title-blocks.revision-large");
    let line = || {
        let mut line = Section::new("Geometry", Some(0));
        line.rows.push(Row::indexed(1, Some("MoveTo"), vec![("X", length(0.0)), ("Y", length(0.0))]));
        line.rows.push(Row::indexed(2, Some("LineTo"), vec![("X", length(1.0)), ("Y", length(0.0))]));
        vec![Arc::new(line)]
    };
    let apart = || group(1, vec![shape(2, (0.0, 0.0), unit()), shape(3, (5.0, 0.0), unit()), shape(4, (9.0, 0.0), line())], Vec::new());
    assert!(parts(apart()).is_empty(), "no part meets another");
    let sharp = figure(&title_block(), apart());
    let all = vec![vec![0, 0], vec![0, 1], vec![0, 2]];
    assert_eq!(sharp.through_master.into_iter().collect::<Vec<_>>(), all);
    assert_eq!(sharp.by_instance.into_iter().collect::<Vec<_>>(), all);
    // A path that a menu may show is squared too, and a rounding of its own stays.
    let hidden = shape(1, (0.0, 0.0), vec![rect(0, (0.0, 0.0, 1.0, 1.0), &["NoShow"])]);
    assert_eq!(figure(&title_block(), hidden).through_master.len(), 1);
    assert!(figure(&title_block(), with_rounding(shape(1, (0.0, 0.0), unit()), 0.25)).through_master.is_empty());
}

/// The steps that `left` still holds, which it takes.
fn take_all(left: &mut WorkLeft) -> usize {
    let mut taken = 0;
    for steps in [1_000_000, 1_000, 1] {
        while left.charge(steps).is_some() {
            taken += steps;
        }
    }
    taken
}

/// A row of parts, each a twin of the next, of which the last alone is cut by another part.
fn row_of_twins(count: u32) -> (Vec<Part>, Vec<Gap>) {
    let parts = (0..count).map(|at| Part { path: vec![0, at], group: false, follows: true, may_follow: true, shade: false }).collect();
    let last = usize::try_from(count).unwrap() - 1;
    let mut gaps: Vec<Gap> = (0..last).map(|at| Gap { cut: at, beside: at + 1, twins: true }).collect();
    gaps.push(Gap { cut: last, beside: last, twins: false });
    (parts, gaps)
}

#[test]
fn a_long_row_of_twins_is_squared_from_end_to_end_with_one_look_at_each() {
    let (parts, gaps) = row_of_twins(2_000);
    let mut left = WorkLeft::new();
    let figure = Figure::of_gaps(&parts, &gaps, &mut left).expect("within what is measured");
    assert_eq!((figure.through_master.len(), figure.by_instance.len()), (2_000, 2_000));
    let spent = take_all(&mut WorkLeft::new()) - take_all(&mut left);
    assert!((2_000..20_000).contains(&spent), "{spent} steps for 2,000 parts");
}

#[test]
fn twins_are_not_followed_once_the_command_has_spent_its_work() {
    let (parts, gaps) = row_of_twins(3);
    let mut left = WorkLeft::new();
    take_all(&mut left);
    assert!(Figure::of_gaps(&parts, &gaps, &mut left).is_none());
}

/// A line that a figure draws as an area, filled with the color of its line, has two edges and one radius would round both: the band swells at its corners. The bodies of a figure stand apart.
#[test]
fn a_line_that_is_drawn_as_a_filled_band_keeps_its_corners() {
    let frame = |width: f64, flags: &[&str], fill: Option<&str>| {
        let inside = (width, width, 3.0 - width, 2.0 - width);
        let mut made = shape(1, (0.0, 0.0), vec![rect(0, (0.0, 0.0, 3.0, 2.0), flags), rect(1, inside, flags)]);
        if let Some(formula) = fill {
            Arc::make_mut(&mut made.sheet).cells.insert(CellName::new("FillForegnd"), Cell::with_formula(formula, None));
        }
        made
    };
    for ink in ["LineColor", "Sheet.5!LineColor"] {
        assert_eq!(parts(frame(0.06, &["NoLine"], Some(ink))), [vec![0]], "{ink}");
        assert!(parts(frame(0.2, &["NoLine"], Some(ink))).is_empty(), "{ink}: a frame wider than any line");
        assert!(parts(frame(0.06, &[], Some(ink))).is_empty(), "{ink}: two outlines that a line draws");
    }
    for body in [None, Some("RGB(176,57,46)"), Some("Sheet.5!FillForegnd")] {
        assert!(parts(frame(0.06, &["NoLine"], body)).is_empty(), "{body:?}: a body and no line");
    }
    // Two shapes are two figures, however near they stand.
    let edge = |id: u32, at: f64| {
        let mut made = shape(id, (at, 0.0), vec![rect(0, (0.0, 0.0, 1.0, 1.0), &["NoLine"])]);
        Arc::make_mut(&mut made.sheet).cells.insert(CellName::new("FillForegnd"), Cell::with_formula("LineColor", None));
        made
    };
    assert!(parts(group(1, vec![edge(2, 0.0), edge(3, 1.05)], Vec::new())).is_empty());
}

#[test]
fn a_part_that_holds_a_rounding_of_its_own_is_left_as_it_is() {
    let own = with_rounding(shape(2, (0.0, 0.0), unit()), 0.25);
    assert_eq!(parts(group(1, vec![own, shape(3, (1.0, 0.0), unit())], Vec::new())), [vec![0, 1]]);
}

#[test]
fn a_part_that_links_a_style_of_its_own_is_left_as_it_is() {
    let mut styled = shape(2, (0.0, 0.0), unit());
    Arc::make_mut(&mut styled.sheet).links.line = Some(3);
    assert_eq!(parts(group(1, vec![styled, shape(3, (1.0, 0.0), unit())], Vec::new())), [vec![0, 1]]);
}

#[test]
fn a_hidden_path_and_one_that_paints_nothing_are_no_parts() {
    for flags in [&["NoShow"][..], &["NoFill", "NoLine"]] {
        let hidden = shape(1, (0.0, 0.0), vec![rect(0, (0.0, 0.0, 3.0, 2.0), &[]), rect(1, (0.0, 2.0, 1.0, 2.5), flags)]);
        assert!(parts(hidden).is_empty(), "{flags:?}");
    }
}

/// A theme reaches a group for the figure it draws itself, so the group is a part as its members are. A container is left alone: its figure is one only where an instance follows
/// the theme itself.
#[test]
fn a_member_that_meets_the_figure_of_its_group_is_squared_with_it_and_a_container_only_where_it_follows_the_theme_itself() {
    let made = |structure: &[&str]| {
        let mut made = group(1, vec![shape(2, (1.0, 0.0), unit())], unit());
        let sheet = Arc::make_mut(&mut made.sheet);
        sheet.cells.insert(CellName::new("FillPattern"), Cell::constant(Value::from_text("1")));
        for kind in structure {
            let mut user = Section::new("User", None);
            let row = (*Row::indexed(0, None, vec![("Value", Cell::constant(Value::from_text(kind)))])).clone();
            user.rows.push(Arc::new(Row { ix: None, name: Some("msvStructureType".into()), ..row }));
            sheet.sections.push(Arc::new(user));
        }
        made
    };
    for (structure, through_master) in [(&[][..], vec![vec![0], vec![0, 0]]), (&["Container"][..], vec![vec![0, 0]])] {
        let figure = figure(&guid("rectangle"), made(structure));
        assert_eq!(figure.through_master.into_iter().collect::<Vec<_>>(), through_master, "{structure:?}");
        assert_eq!(figure.by_instance.into_iter().collect::<Vec<_>>(), [vec![0], vec![0, 0]], "{structure:?}");
    }
}

/// A member whose fill is a formula of the fill of its group is a shade of it, at any depth, and one that reads another shape's fill is none. A theme reaches a group that draws nothing for the fill
/// that its members read, so its shades are the same, but a member with its very fill is the figure and no shade.
#[test]
fn a_member_that_reads_the_fill_of_a_group_that_a_theme_reaches_is_a_shade() {
    let of = |id: u32, fill: &str| {
        let mut member = shape(id, (0.0, 0.0), unit());
        Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("FillForegnd"), Cell::with_formula(fill, None));
        member
    };
    let made = |sections| {
        let inner = group(4, vec![of(5, "GUARD(SHADE(Sheet.1!FillForegnd,20))")], Vec::new());
        let same = of(7, "Sheet.1!FillForegnd");
        let members = vec![of(2, "GUARD(TINT(Sheet.1!FillForegnd,-25))"), of(3, "Sheet.2!FillForegnd"), inner, of(6, "RGB(1,2,3)"), same];
        let mut made = group(1, members, sections);
        Arc::make_mut(&mut made.sheet).cells.insert(CellName::new("FillPattern"), Cell::constant(Value::from_text("1")));
        made
    };
    let shades = |sections| figure(&guid("rectangle"), made(sections)).shades.into_iter().collect::<Vec<_>>();
    assert_eq!(shades(unit()), [vec![0, 0], vec![0, 2, 0], vec![0, 4]], "the group draws a figure");
    assert_eq!(shades(Vec::new()), [vec![0, 0], vec![0, 2, 0]], "the group draws nothing");
}

#[test]
fn an_instance_that_links_the_style_itself_needs_the_zero_that_its_master_holds() {
    let zero = |id, at| with_rounding(shape(id, (at, 0.0), unit()), 0.0);
    let figure = figure(&guid("rectangle"), group(1, vec![zero(2, 0.0), zero(3, 1.0)], Vec::new()));
    assert!(figure.through_master.is_empty(), "the master holds it already");
    assert_eq!(figure.by_instance.into_iter().collect::<Vec<_>>(), [vec![0, 0], vec![0, 1]]);
}

#[test]
fn only_a_built_in_master_is_measured_by_any_identity_it_ever_wrote() {
    let made = || group(1, vec![shape(2, (0.0, 0.0), unit()), shape(3, (1.0, 0.0), unit())], Vec::new());
    crate::theme::reset_follow_work();
    assert!(figure("{12345678-0000-4000-8000-000000000001}", made()).through_master.is_empty(), "a master of another program");
    assert_eq!(crate::theme::follow_work().figures_measured, 0, "it is not measured");
    // The identity that `bpmn.lane` wrote in 0.3.0 (`stencil/former_identities.tsv`).
    assert_eq!(figure("{D1AC000F-0000-4000-8000-000000000022}", made()).through_master.len(), 2);
    assert_eq!(crate::theme::follow_work().figures_measured, 1);
}

#[test]
fn the_notation_of_a_uml_master_squares_parts_that_touch_anywhere() {
    // A lifeline: its line hangs from the middle of its head.
    let lifeline = || {
        let mut line = Section::new("Geometry", Some(1));
        line.rows.push(Row::indexed(1, Some("MoveTo"), vec![("X", length(1.0)), ("Y", length(0.0))]));
        line.rows.push(Row::indexed(2, Some("LineTo"), vec![("X", length(1.0)), ("Y", length(-2.0))]));
        shape(1, (0.0, 0.0), vec![rect(0, (0.0, 0.0, 2.0, 1.0), &[]), Arc::new(line)])
    };
    assert!(parts(lifeline()).is_empty(), "the corners of the head are free");
    assert_eq!(figure(&guid("uml-class.note"), lifeline()).through_master.len(), 1);
    assert!(figure(&guid("uml-class.note"), shape(1, (0.0, 0.0), unit())).through_master.is_empty(), "one closed outline follows the theme");
}

#[test]
fn a_scaled_master_is_measured_at_its_size_on_paper() {
    // Two boxes 100 by 100 in at 1 to 48, and a line that stands 4 in from a corner: a twelfth of an inch on paper.
    let boxes = || {
        let mut post = Section::new("Geometry", Some(1));
        post.rows.push(Row::indexed(1, Some("MoveTo"), vec![("X", length(4.0)), ("Y", length(100.0))]));
        post.rows.push(Row::indexed(2, Some("LineTo"), vec![("X", length(4.0)), ("Y", length(150.0))]));
        shape(1, (0.0, 0.0), vec![rect(0, (0.0, 0.0, 100.0, 100.0), &[]), Arc::new(post)])
    };
    assert!(parts(boxes()).is_empty(), "at 1:1 the line stands clear of the corner");
    let mut doc = drawing(&guid("rectangle"), boxes());
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let page = Arc::make_mut(&mut master.sheet);
    page.cells.insert(CellName::new("PageScale"), length(1.0));
    page.cells.insert(CellName::new("DrawingScale"), length(48.0));
    let figure = Figure::of(&doc, 7, THEME, &mut WorkLeft::new());
    assert_eq!(figure.through_master.into_iter().collect::<Vec<_>>(), [vec![0]]);
}

#[test]
fn a_figure_of_more_paths_than_a_command_measures_is_left_as_it_is() {
    // One section more than a frame draws of a shape.
    let sections = (0..1_025).map(|ix| rect(ix, (0.0, 0.0, 1.0, 1.0), &[])).collect();
    let figure = figure(&guid("rectangle"), shape(1, (0.0, 0.0), sections));
    assert!(figure.through_master.is_empty() && figure.by_instance.is_empty());
}
