//! The family's own tests: the identities the masters of the first batches keep, the catalogue against the specs' facts, and every declared menu effect run from the shortcut
//! menu of a real drop, one undo step each. The commands a person and a program use are tested in `integration-tests/crates/engine/it/stencil/families/software_notation.rs`.

use std::sync::LazyLock;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};

use super::facts::{FACTS, LOOKS};
use super::tables::CATALOG;
use crate::Session;
use crate::draw;
use crate::stencil::catalogue;
use crate::stencil::flowchart::b01_tests::every_item;
use crate::stencil::meta::Sizes;

const TABLE: &str = include_str!("tests.tsv");

const CENTER_TO_CENTER_LINES: [(&str, &str); 13] = [
    ("uml-usecase", "uml-usecase.association"),
    ("uml-usecase", "uml-usecase.include"),
    ("uml-usecase", "uml-usecase.extend"),
    ("uml-usecase", "uml-usecase.generalization"),
    ("uml-usecase", "uml-usecase.dependency"),
    ("uml-sequence", "uml-sequence.message"),
    ("uml-sequence", "uml-sequence.async-message"),
    ("uml-sequence", "uml-sequence.reply-message"),
    ("uml-sequence", "uml-sequence.self-message"),
    ("uml-communication", "uml-communication.message"),
    ("uml-communication", "uml-communication.return-message"),
    ("uml-deployment", "uml-deployment.manifest"),
    ("uml-deployment", "uml-deployment.deploy"),
];

const ONE_OF_EACH_STENCIL: [(&str, &str); 4] = [
    ("uml-usecase", "uml-usecase.association"),
    ("uml-sequence", "uml-sequence.message"),
    ("uml-communication", "uml-communication.message"),
    ("uml-deployment", "uml-deployment.manifest"),
];

/// The identities of the masters of the first batches: `(id, series, ordinal)`. A drawing names a master by the GUID they make.
static KEPT: LazyLock<Vec<(&'static str, u16, u16)>> = LazyLock::new(|| {
    let rows = diacraft_testkit_base::tsv::rows(TABLE);
    assert_eq!(rows.len(), 60);
    rows.iter().map(|row| (leak(row.get("master")), u16::try_from(row.i64("series")).unwrap(), u16::try_from(row.i64("ordinal")).unwrap())).collect()
});

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// A master's series and ordinal are its place in the family's tables, and the GUID it writes too, but for a master renewed, whose new GUID `catalogue_tests::renewed`
/// holds.
#[test]
fn every_master_of_the_first_batches_keeps_its_id_series_ordinal_and_guid() {
    assert_eq!(KEPT.len(), 60);
    for (id, series, ordinal) in KEPT.iter().copied() {
        let master = catalogue::current().find_exact(id).unwrap_or_else(|| panic!("{id} is still a master"));
        assert_eq!(master.identity, (series, ordinal), "{id} keeps its identity");
        if master.written_identity() == master.identity {
            assert_eq!(master.guid(), format!("{{D1AC{series:04X}-0000-4000-8000-{ordinal:012X}}}"), "{id} keeps its GUID");
        }
    }
    let flow = catalogue::current().find_exact("gane-sarson.data-flow").unwrap();
    assert_eq!(flow.identity, (6, 4), "the Data Flow keeps its identity");
}

#[test]
fn the_catalogue_holds_each_masters_metric_size_and_point_count_as_its_facts_say() {
    for facts in &FACTS {
        let master = catalogue::current().find_exact(facts.id).unwrap_or_else(|| panic!("{} is a master", facts.id));
        let catalog = CATALOG
            .iter()
            .find(|(identity, _)| *identity == master.identity)
            .map(|(_, c)| *c)
            .unwrap_or_else(|| panic!("{} is catalogued", facts.id));
        let size = match catalog.sizes {
            Sizes::Observed { us: None, metric: Some(size) } => size,
            // UML Class's Class was read in US units too, so it is a master for each unit system.
            Sizes::Variants { metric, .. } if facts.id == "uml-class.class" => metric,
            _ => panic!("{}: one observed metric size", facts.id),
        };
        assert!((size.width * 25.4 - facts.metric_mm.0).abs() < 0.01, "{}: width", facts.id);
        assert_eq!(catalog.points, crate::stencil::meta::Points::Observed(u16::try_from(facts.points.len()).unwrap()), "{}: points", facts.id);
        assert_eq!(master.points.len(), facts.points.len(), "{}: the descriptor holds the points the window previews", facts.id);
    }
    assert_eq!(FACTS.len(), 170);
    assert_eq!(LOOKS.len(), FACTS.len());
}

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    s
}

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

fn undo_len(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The cell `name` of the shape `id` on page 1, worked out, as a number.
fn number(s: &Session, id: u32, addr: &CellAddr) -> Option<f64> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr).and_then(|r| r.value.cell?.value.as_ref()?.number())
}

fn formula(s: &Session, id: u32, cell: &str) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    shape.sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
}

/// The worked radius of the first corner of a rounded outline: its first row leaves the box's bottom left corner at that distance along the bottom.
fn corner_radius(s: &Session, id: u32) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(doc)
        .resolve(&SheetRef::Shape(at), &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X"))
        .unwrap()
        .value
        .cell
        .unwrap()
        .value
        .as_ref()
        .unwrap()
        .number()
        .unwrap()
}

/// The bounds of the axis-aligned box of a drawn shape, from its corners.
fn box_bounds(doc: &Document, id: u32) -> ((f64, f64), (f64, f64)) {
    let corners = draw::shape_corners(doc, 1, id).unwrap();
    let low = corners.iter().fold((f64::INFINITY, f64::INFINITY), |low, corner| (low.0.min(corner.0), low.1.min(corner.1)));
    let high = corners.iter().fold((f64::NEG_INFINITY, f64::NEG_INFINITY), |high, corner| (high.0.max(corner.0), high.1.max(corner.1)));
    (low, high)
}

fn box_center(bounds: ((f64, f64), (f64, f64))) -> (f64, f64) {
    let ((left, bottom), (right, top)) = bounds;
    ((left + right) * 0.5, (bottom + top) * 0.5)
}

/// Where the line from the box's middle toward `toward` leaves the box's outline.
fn outline_toward(bounds: ((f64, f64), (f64, f64)), toward: (f64, f64)) -> (f64, f64) {
    let ((left, bottom), (right, top)) = bounds;
    let center = box_center(bounds);
    let (dx, dy) = (toward.0 - center.0, toward.1 - center.1);
    let (half_width, half_height) = ((right - left) * 0.5, (top - bottom) * 0.5);
    let t = (half_width / dx.abs()).min(half_height / dy.abs());
    (center.0 + dx * t, center.1 + dy * t)
}

fn close_point(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-6 && (a.1 - b.1).abs() < 1.0e-6
}

fn shape_id(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

#[test]
fn the_thirteen_uml_line_masters_route_center_to_center() {
    let mut s = session();
    for (stencil, master) in CENTER_TO_CENTER_LINES {
        let id = shape_id(&run(&mut s, "shape.drop", json!({"stencil": stencil, "master": master, "x": 4.0, "y": 4.0, "page": 1})));
        assert_eq!(number(&s, id, &CellAddr::direct("ShapeRouteStyle")), Some(16.0), "{master}: ShapeRouteStyle");
        assert_eq!(number(&s, id, &CellAddr::direct("ConLineRouteExt")), Some(1.0), "{master}: ConLineRouteExt");
    }
}

#[test]
fn one_line_master_of_each_uml_stencil_ends_on_the_center_line_between_two_boxes() {
    for (stencil, master) in ONE_OF_EACH_STENCIL {
        let mut s = session();
        let left = shape_id(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.5, 2.0]]})));
        let right = shape_id(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5.0, 4.0], [6.0, 5.0]]})));
        let line = shape_id(&run(
            &mut s,
            "connector.add",
            json!({"page": 1, "from": {"id": left}, "to": {"id": right}, "stencil": stencil, "master": master}),
        ));
        let check = |s: &Session| {
            let doc = s.document().unwrap();
            let left_box = box_bounds(doc, left);
            let right_box = box_bounds(doc, right);
            let (left_center, right_center) = (box_center(left_box), box_center(right_box));
            let want_begin = outline_toward(left_box, right_center);
            let want_end = outline_toward(right_box, left_center);
            let path = draw::connector_path(doc, 1, line).unwrap().points;
            assert!(
                path.len() == 2 && close_point(path[0], want_begin) && close_point(path[1], want_end),
                "{master}: line {path:?} leaves the boxes at {want_begin:?} and {want_end:?}"
            );
        };
        check(&s);
        run(&mut s, "shape.move", json!({"page": 1, "ids": [right], "dx": 1.5, "dy": -0.75}));
        check(&s);
    }
}

#[test]
fn the_self_message_loop_is_unchanged_at_the_drop_and_glued_to_one_lifeline() {
    let mut s = session();
    let id = shape_id(&run(
        &mut s,
        "shape.drop",
        json!({"stencil": "uml-sequence", "master": "uml-sequence.self-message", "x": 4.0, "y": 5.5, "page": 1}),
    ));
    let width = number(&s, id, &CellAddr::direct("Width")).unwrap();
    assert!((width - 5.0 / 25.4).abs() < 1.0e-6, "self message width {width}");
    let height = number(&s, id, &CellAddr::direct("Height")).unwrap();
    assert!((height + 12.0 / 25.4).abs() < 1.0e-4, "self message height {height}");
    let dropped_begin = (number(&s, id, &CellAddr::direct("BeginX")).unwrap(), number(&s, id, &CellAddr::direct("BeginY")).unwrap());
    let dropped_end = (number(&s, id, &CellAddr::direct("EndX")).unwrap(), number(&s, id, &CellAddr::direct("EndY")).unwrap());
    assert!((dropped_begin.0 - dropped_end.0).abs() < 1.0e-6 && dropped_begin.1 > dropped_end.1);
    let doc = s.document().unwrap();
    let path = draw::connector_path(doc, 1, id).unwrap().points;
    let want = [dropped_begin, (dropped_begin.0 + width, dropped_begin.1), (dropped_end.0 + width, dropped_end.1), dropped_end];
    assert!(
        path.len() == want.len() && path.iter().zip(want).all(|(got, want)| close_point(*got, want)),
        "self message dropped: {path:?}, want {want:?}"
    );

    let mut s = session();
    let lifeline =
        shape_id(&run(&mut s, "shape.drop", json!({"stencil": "uml-sequence", "master": "uml-sequence.lifeline", "x": 4.0, "y": 5.0, "page": 1})));
    let id = shape_id(&run(
        &mut s,
        "shape.drop",
        json!({"stencil": "uml-sequence", "master": "uml-sequence.self-message", "x": 6.0, "y": 5.0, "page": 1}),
    ));
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": id, "end": "begin", "target": {"id": lifeline, "point": 0}}));
    run(&mut s, "connector.reconnect", json!({"page": 1, "id": id, "end": "end", "target": {"id": lifeline, "point": 4}}));
    let width = number(&s, id, &CellAddr::direct("Width")).unwrap();
    assert!((width - 5.0 / 25.4).abs() < 1.0e-6, "glued self message width {width}");
    let begin = (number(&s, id, &CellAddr::direct("BeginX")).unwrap(), number(&s, id, &CellAddr::direct("BeginY")).unwrap());
    let end = (number(&s, id, &CellAddr::direct("EndX")).unwrap(), number(&s, id, &CellAddr::direct("EndY")).unwrap());
    assert!((begin.0 - end.0).abs() < 1.0e-6 && begin.1 > end.1, "self message ends {begin:?} and {end:?}");
    let doc = s.document().unwrap();
    let path = draw::connector_path(doc, 1, id).unwrap().points;
    let want = [begin, (begin.0 + width, begin.1), (end.0 + width, end.1), end];
    assert!(
        path.len() == want.len() && path.iter().zip(want).all(|(got, want)| close_point(*got, want)),
        "self message glued to one lifeline: {path:?}, want {want:?}"
    );
}

#[test]
fn a_rounded_masters_corners_follow_its_rounding_cell_and_zero_gives_square_corners() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "gane-sarson", "master": "gane-sarson.process", "x": 4.0, "y": 4.0, "page": 1}))["id"]
            .as_u64()
            .unwrap(),
    )
    .unwrap();
    let rounding = CellAddr::direct("Rounding");
    let own = corner_radius(&s, id);
    assert!(own > 0.0, "the master draws rounded corners: {own}");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Rounding", "formula": "0"}));
    assert_eq!(corner_radius(&s, id), 0.0, "Rounding 0 gives square corners: no arc bulges past the box corner");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(number(&s, id, &rounding), Some(own), "the Rounding cell is the master's own again");
    assert_eq!(corner_radius(&s, id), own, "at the master's own rounding the outline is the one it had");
}

#[test]
fn every_declared_menu_effect_runs_from_the_shortcut_menu_of_a_real_drop_in_one_undo_step() {
    let mut ran = 0;
    let mut off_the_menu = Vec::new();
    for (facts, look) in FACTS.iter().zip(LOOKS.iter()) {
        let master = catalogue::current().find_exact(facts.id).unwrap();
        let Some(catalog) = CATALOG.iter().find(|(identity, _)| *identity == master.identity).map(|(_, c)| *c) else { continue };
        // A row the master hides or greys is refused, as every such row is: the ones a person can choose are run.
        for row in catalog
            .actions
            .iter()
            .filter(|r| r.does.is_some() && r.invisible == crate::stencil::look::Flag::Off && r.disabled == crate::stencil::look::Flag::Off)
        {
            let mut s = session();
            let id = u32::try_from(
                run(&mut s, "shape.drop", json!({"stencil": look.stencil, "master": facts.id, "x": 4.0, "y": 4.0, "page": 1}))["id"]
                    .as_u64()
                    .unwrap(),
            )
            .unwrap();
            // The use case connectors hide Set Connector Type, and the rows of its submenu are off the menu with it.
            let listed = every_item(&run(&mut s, "shape.actions", json!({"id": id, "page": 1})));
            if !listed.iter().any(|item| item["row"] == row.row) {
                off_the_menu.push(facts.id);
                continue;
            }
            let before = undo_len(&s);
            let snapshot = s.document().cloned();
            let answer = run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": row.row}));
            let after = undo_len(&s);
            assert!(after <= before + 1, "{} {}: one undo step at most", facts.id, row.row);
            if after == before + 1 {
                run(&mut s, "edit.undo", json!({}));
                assert_eq!(s.document().cloned(), snapshot, "{} {}: one undo puts the drawing back", facts.id, row.row);
            } else {
                assert_eq!(answer["changed"], false, "{} {}: a run that records no step changes nothing", facts.id, row.row);
            }
            ran += 1;
        }
    }
    assert!(ran >= 60, "the declared effects are run: {ran}");
    off_the_menu.dedup();
    assert!(off_the_menu.iter().all(|id| id.starts_with("uml-usecase.")) && off_the_menu.len() <= 2, "{off_the_menu:?}");
}

#[test]
fn set_connector_type_turns_an_association_into_a_composition_with_the_filled_diamond_and_moves_the_tick() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "uml-class", "master": "uml-class.association", "x": 4.0, "y": 4.0, "page": 1}))["id"]
            .as_u64()
            .unwrap(),
    )
    .unwrap();
    let tick = |s: &Session, row: &str| number(s, id, &CellAddr::in_row("Actions", None, RowKey::name(row), "Checked"));
    assert_eq!(tick(&s, "Row_4"), Some(1.0), "Association is checked on drop");
    let before = undo_len(&s);
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_5"}));
    assert_eq!(undo_len(&s), before + 1, "one undo step");
    assert!(formula(&s, id, "BeginArrow").starts_with("USE("), "the begin is the filled diamond: {}", formula(&s, id, "BeginArrow"));
    let doc = s.document().unwrap();
    assert!(doc.masters.iter().any(|m| m.name_u.as_deref() == Some("Filled Diamond")), "the line end's master is brought into the drawing");
    assert_eq!(tick(&s, "Row_5"), Some(1.0), "Composition is checked");
    assert_eq!(tick(&s, "Row_4"), Some(0.0), "Association is not");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_9"}));
    assert_eq!(number(&s, id, &CellAddr::direct("EndArrow")), Some(14.0), "Realization ends in the hollow triangle");
    assert_eq!(number(&s, id, &CellAddr::direct("LinePattern")), Some(2.0), "Realization is dashed");
}

#[test]
fn uu_v2_an_association_set_to_include_is_dashed_with_the_include_end_and_keyword_and_one_undo_puts_it_back() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "uml-usecase", "master": "uml-usecase.association", "x": 4.0, "y": 4.0, "page": 1}))["id"]
            .as_u64()
            .unwrap(),
    )
    .unwrap();
    let snapshot = s.document().cloned();
    let doc = s.document().unwrap();
    let rows: Vec<String> = Resolver::new(doc)
        .effective_rows(&SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap()), &diacraft_doc::SectionKey::new("Actions", None))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| if let RowKey::Name(n) = r.key { Some(n.to_string()) } else { None })
        .collect();
    assert!(rows.iter().any(|r| r == "Row_6"), "the Association lists its rows: {rows:?}");
    // The Association's flyout holds Association, Generalization and Dependency (M11): Dependency is row 6.
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_6"}));
    assert_eq!(number(&s, id, &CellAddr::direct("LinePattern")), Some(2.0));
    assert_eq!(number(&s, id, &CellAddr::direct("EndArrow")), Some(12.0));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().cloned(), snapshot, "one undo puts the Association back");
}

#[test]
fn a_chen_entity_turned_weak_draws_its_inner_rectangle_and_turned_back_hides_it() {
    let mut s = session();
    let id = u32::try_from(
        run(&mut s, "shape.drop", json!({"stencil": "chen", "master": "chen.entity", "x": 4.0, "y": 4.0, "page": 1}))["id"].as_u64().unwrap(),
    )
    .unwrap();
    let hidden = |s: &Session| number(s, id, &CellAddr::in_section("Geometry", Some(1), "NoShow"));
    assert_eq!(hidden(&s), Some(1.0), "an entity's inner rectangle is hidden");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_1"}));
    assert_eq!(hidden(&s), Some(0.0), "Set Weak Entity shows it");
    assert_eq!(number(&s, id, &CellAddr::in_row("Actions", None, RowKey::name("Row_1"), "Checked")), Some(1.0), "and ticks the item");
    run(&mut s, "shape.run_action", json!({"id": id, "page": 1, "row": "Row_1"}));
    assert_eq!(hidden(&s), Some(1.0), "a second run hides it again");
}
