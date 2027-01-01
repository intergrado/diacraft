//! The Infographics family inside: its registration, the caps of what the finisher writes, the share each drawing reads, and the drag laws. The specs' own
//! numbers are checked through the commands in `integration-tests/crates/engine/it/stencil/families/infographics.rs`.

mod vectors;

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Owner, Shape, Style, Value};
use serde_json::json;

use super::STENCILS;
use super::pictogram::figures;
use crate::stencil::hooks::charts::share_at;
use crate::stencil::{MAX_ROWS, MAX_SECTIONS, MasterSpec, Units, ensure_master_in, find_master};
use vectors::VECTORS;

fn master(id: &str) -> &'static MasterSpec {
    find_master(id).unwrap_or_else(|| panic!("{id}"))
}

#[test]
fn the_family_holds_74_masters_in_four_stencils_in_the_order_of_the_specs() {
    let counts: Vec<(&str, usize)> = STENCILS.iter().map(|s| (s.id, s.masters().len())).collect();
    assert_eq!(counts, [("pictogram", 24), ("statistical-infographic", 18), ("step-infographic", 24), ("todo-list", 8)]);
    let ours: Vec<&str> = own_ids().collect();
    let spec: Vec<&str> = VECTORS.iter().map(|v| v.id).collect();
    assert_eq!(ours, spec, "DiaCraft's order is each spec's S-R6, which the vectors follow");
    for s in &STENCILS {
        assert_eq!(s.category(), "Infographics", "{}", s.id);
    }
}

#[test]
fn every_master_builds_within_the_caps_of_a_master() {
    for id in own_ids() {
        let spec = master(id);
        let mut doc = diacraft_doc::Document::new_blank();
        let at = ensure_master_in(&mut doc, spec, Units::Metric).unwrap_or_else(|e| panic!("{id}: {e}"));
        let shape = doc.master(at).and_then(|m| m.shapes.get(0)).unwrap_or_else(|| panic!("{id}: no shape"));
        let sections = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count()
            + shape.children.iter().map(|m| m.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count()).sum::<usize>();
        assert!(sections <= MAX_SECTIONS, "{id}: {sections} sections");
        let rows: usize = shape
            .children
            .iter()
            .flat_map(|m| m.sheet.sections.iter())
            .chain(shape.sheet.sections.iter())
            .filter(|s| s.name.as_str() == "Geometry")
            .map(|s| s.rows.len())
            .sum();
        assert!(rows <= MAX_ROWS, "{id}: {rows} rows");
        assert!(shape.children.len() <= 32, "{id}: {} members", shape.children.len());
    }
}

#[test]
fn a_pictogram_rows_ten_figures_and_a_star_rating_five() {
    assert_eq!(figures("pictogram.man"), 10);
    assert_eq!(figures("pictogram.star"), 5);
    assert_eq!(share_at(0.97, 3.25), 0.3);
    assert_eq!(share_at(-1.0, 3.25), 0.0);
    assert_eq!(share_at(9.0, 3.25), 1.0);
    assert_eq!(share_at(1.0, 0.0), 0.0);
}

/// The ids of the family's masters, in order.
pub(in crate::stencil) fn own_ids() -> impl Iterator<Item = &'static str> {
    STENCILS.iter().flat_map(|s| s.masters().iter()).map(|m| m.id)
}

/// The handle on the right edge of a to-do list stands where it is let go, and the left edge stays. Catches the width taken without a move of the pin, which moves each edge by
/// half of the drag.
#[test]
fn a_task_lists_handle_ends_where_it_is_let_go_and_the_left_edge_stays() {
    let mut s = crate::Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    let dropped = s.execute("shape.drop", &json!({"master": "todo-list.task-list", "page": 1, "x": 3.0, "y": 5.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    let edges = |s: &crate::Session| {
        let corners = crate::draw::shape_corners(s.document().unwrap(), 1, id).unwrap();
        (corners[0].0, corners[1].0)
    };
    let (left, right) = edges(&s);
    s.execute("shape.move_control", &json!({"id": id, "page": 1, "row": "Resize", "dx": 1.0, "dy": 0.0})).unwrap();
    let now = edges(&s);
    assert!((now.0 - left).abs() < 1e-6 && (now.1 - right - 1.0).abs() < 1e-6, "edges {now:?}, and {left} and {} were asked", right + 1.0);
}

/// A new US drawing with a task list in it, and the list's id.
fn task_list() -> (crate::Session, u32) {
    let mut s = crate::Session::new();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    let dropped = s.execute("shape.drop", &json!({"master": "todo-list.task-list", "page": 1, "x": 3.0, "y": 5.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    (s, id)
}

/// A lock holds a task list against its handle too: a move lock keeps the pin, so the list grows about it, and a width lock keeps the list as it is and says so. Catches a handle that
/// moves a pin past its lock, or sizes a list locked against sizing.
#[test]
fn a_task_lists_handle_keeps_what_the_lists_locks_keep() {
    let cells = |s: &crate::Session, id: u32| {
        let frame = crate::draw::shape_frame(s.document().unwrap(), 1, id).unwrap();
        (frame.pin_x, frame.width)
    };
    let drag = |id: u32| json!({"id": id, "page": 1, "row": "Resize", "dx": 1.0, "dy": 0.0});

    let (mut s, id) = task_list();
    s.execute("shape.protect", &json!({"ids": [id], "page": 1, "locks": {"move_x": true}})).unwrap();
    let before = cells(&s, id);
    s.execute("shape.move_control", &drag(id)).unwrap();
    let now = cells(&s, id);
    assert!((now.0 - before.0).abs() < 1e-6 && (now.1 - before.1 - 1.0).abs() < 1e-6, "pin and width {now:?}, and were {before:?}");

    let (mut s, id) = task_list();
    s.execute("shape.protect", &json!({"ids": [id], "page": 1, "locks": {"width": true}})).unwrap();
    let before = cells(&s, id);
    let refused = s.execute("shape.move_control", &drag(id)).expect_err("a list locked against sizing is not sized");
    assert!(refused.to_string().contains("LockWidth"), "{refused}");
    let now = cells(&s, id);
    assert!((now.0 - before.0).abs() < 1e-6 && (now.1 - before.1).abs() < 1e-6, "pin and width {now:?}, and were {before:?}");
}

/// The tasks of a list are placed from its left edge, so a drag of the list's handle that leaves that edge leaves each task where it is in the list. Catches a resize that moves the
/// list's left edge out from under its tasks.
#[test]
fn a_task_list_made_wider_keeps_each_task_as_far_from_its_left_edge() {
    let (mut s, id) = task_list();
    let offsets = |s: &crate::Session| {
        let doc = s.document().unwrap();
        let left = |of: u32| crate::draw::shape_corners(doc, 1, of).unwrap()[0].0;
        doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|task| *task != id).map(|task| left(task) - left(id)).collect::<Vec<_>>()
    };
    let before = offsets(&s);
    assert_eq!(before.len(), 7, "the list makes three done tasks and four to do");
    s.execute("shape.move_control", &json!({"id": id, "page": 1, "row": "Resize", "dx": 1.0, "dy": 0.0})).unwrap();
    let after = offsets(&s);
    assert!(before.iter().zip(&after).all(|(was, now)| (was - now).abs() < 1e-6), "from the left edge: {before:?} before, {after:?} after");
}

/// Change Bullet Style reads the styles of the drawing and the shapes of the page a few times, however many members the list names: not once for each. Catches a resolver and a search of the page
/// made for each member, which costs members times the styles and shapes.
#[test]
fn a_change_of_bullet_style_reads_the_drawing_a_few_times_however_many_members_the_list_names() {
    const MEMBERS: u32 = 500;
    const STYLES: u32 = 1_000;
    let (mut s, id) = task_list();
    s.edit_always("Set up", |doc| {
        for k in 1..=STYLES {
            doc.add_style(Style { id: 1_000 + k, ..Style::default() }).unwrap();
        }
        // The members are shapes of the page, so that each one named can be found and read.
        let page = crate::draw::page_mut(doc, 1).unwrap();
        page.edit_shapes(|list| {
            for k in 1..=MEMBERS {
                list.push(Arc::new(Shape::new(10_000 + k)));
            }
        });
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let shape = crate::draw::shape_mut(doc, 1, &at.path).unwrap();
        let mut ties = crate::draw::ties::Ties::of_shape(shape).unwrap();
        for k in 1..=MEMBERS {
            ties.add(crate::draw::ties::LIST_MEMBERS, 10_000 + k);
        }
        let cell = Cell::with_formula(&ties.print(), Some(Value::from_text("0")));
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Relationships"), cell);
        Ok(())
    })
    .unwrap();
    diacraft_doc::work::reset();
    s.execute("shape.run_action", &json!({"id": id, "page": 1, "row": "ChangeBulletStyle"})).unwrap();
    let reads = diacraft_doc::work::list_reads();
    let linear = 45 * u64::from(MEMBERS + STYLES);
    assert!(reads <= linear, "a list of {MEMBERS} members in a drawing of {STYLES} styles cost {reads} list elements, more than {linear}");
}
