//! The tests of the Business visual stencils: the inventory and the units (SV1, SV2 of each spec), every master's M20 vectors, the Business Model Canvas left out, the data-driven bar
//! graphs and pie chart, the topic commands, the marks that ride on a shape and the notes' colour. Every test drives the public commands.

mod vectors;

use std::collections::BTreeMap;

use diacraft_calc::Budget;
use diacraft_doc::{CellAddr, CellName, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value, json};
use vectors::VECTORS;

use crate::Session;
use crate::measure::use_bundled_fonts;

const MM_PER_INCH: f64 = 25.4;
const PICTURE_PPI: f64 = 200.0;
/// Where a test drops a shape: its centre, in page inches.
const AT: (f64, f64) = (4.0, 5.0);

/// The stencils in the order the family lists them, with how many masters each lists.
const STENCILS: [(&str, &str, usize); 9] = [
    ("brainstorming", "Brainstorming Shapes", 5),
    ("legend", "Legend Shapes", 24),
    ("business-frameworks", "Business Frameworks", 10),
    ("sticky-notes", "Sticky Notes", 12),
    ("charting", "Charting Shapes", 40),
    ("marketing", "Marketing Diagrams", 30),
    ("cycle", "Cycle Diagram Shapes", 20),
    ("matrix", "Matrix Diagram Shapes", 15),
    ("pyramid", "Pyramid Shapes", 11),
];

/// A master's vector that DiaCraft does not meet, with the reason (each is a named difference, not a slip).
const DIFFERENCES: [(&str, &str); 3] = [
    // Right-Angle, Straight and Curved Connector and Reset Connector are the window's connector rows: no Actions row of a routed connector holds them.
    ("brainstorming.dynamic-connector", "menu"),
    ("brainstorming.association-line", "menu"),
    ("marketing.dynamic-connector", "menu"),
];

/// One master's vectors, from its M20 lines and its stencil's order table.
pub(super) struct Vector {
    pub stencil: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    /// The reference's universal name: the import key.
    pub reference: &'static str,
    pub size_mm: Option<(f64, f64)>,
    pub line_mm: Option<f64>,
    pub points: Option<usize>,
    pub first_point: Option<(f64, f64)>,
    /// The Shape Data rows by label (or by name where a row has no label), with whether each is hidden.
    pub data: &'static [(&'static str, bool)],
    pub menu: &'static [&'static str],
    /// Text size in points and the horizontal and vertical alignment codes.
    pub text: Option<(f64, u8, u8)>,
    pub handles: Option<usize>,
    pub layer: Option<&'static str>,
}

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A new drawing in `units` ("us" or "metric").
fn drawing(units: &str) -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"units": units}));
    s
}

fn drop_at(s: &mut Session, master: &str, (x, y): (f64, f64)) -> u32 {
    let answer = run(s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": y}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// The cell of a shape on page 1 as a number, held or inherited, in the model's own unit (inches, radians).
fn held(s: &Session, id: u32, cell: &CellAddr) -> Option<f64> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), cell)?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

fn cell(s: &Session, id: u32, name: &str) -> f64 {
    held(s, id, &CellAddr::direct(name)).unwrap_or(f64::NAN)
}

/// The shape that holds the words of `id`: itself, or the last member of a group whose typing goes to a member.
fn holder(s: &Session, id: u32) -> u32 {
    if held(s, id, &CellAddr::direct("IsTextEditTarget")) != Some(0.0) {
        return id;
    }
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    doc.shape(&at).and_then(|shape| shape.children.iter().next_back().map(|m| m.id)).unwrap_or(id)
}

/// The members of a group, by the name its master gives each, with their ids: an instance's member holds no name of its own.
fn members(s: &Session, id: u32) -> Vec<(String, u32)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let shape = doc.shape(&at).unwrap();
    let master = shape.master.and_then(|m| doc.master(m)).unwrap();
    let names: Vec<String> = master.shapes.iter().next().unwrap().children.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect();
    names.into_iter().zip(shape.children.iter().map(|m| m.id)).collect()
}

/// The labels of the shape's own menu items, in order.
fn menu(s: &mut Session, id: u32) -> Vec<String> {
    let items = run(s, "shape.actions", json!({"id": id, "page": 1}));
    items["items"].as_array().unwrap().iter().map(|i| i["label"].as_str().unwrap().to_owned()).collect()
}

/// Checks the size of the dropped shape `id` against the millimetres `v` records.
fn check_size(s: &Session, id: u32, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if let Some((mw, mh)) = v.size_mm {
        let (gw, gh) = (cell(s, id, "Width") * MM_PER_INCH, cell(s, id, "Height") * MM_PER_INCH);
        if !gw.is_finite() || !gh.is_finite() || (gw - mw).abs() > 0.001 || (gh - mh).abs() > 0.001 {
            say("size mm", json!([gw, gh]), json!([mw, mh]));
        }
    }
}

/// Checks the length of the dropped line `id` against the millimetres `v` records.
fn check_length(s: &Session, id: u32, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if let Some(mm) = v.line_mm {
        let long = (cell(s, id, "EndX") - cell(s, id, "BeginX")).hypot(cell(s, id, "EndY") - cell(s, id, "BeginY")) * MM_PER_INCH;
        if !long.is_finite() || (long - mm).abs() > 0.01 {
            say("length mm", json!(long), json!(mm));
        }
    }
}

/// Checks the connection points of the dropped shape `id`, their count and first place, against `v`.
fn check_points(s: &Session, id: u32, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if let Some(count) = v.points {
        let points = crate::draw::connection_points(s.document().unwrap(), 1, id);
        if points.len() != count {
            say("connection points", json!(points.len()), json!(count));
        }
        if let (Some((fx, fy)), Some(first)) = (v.first_point, points.first()) {
            let (w, h) = (cell(s, id, "Width"), cell(s, id, "Height"));
            let (x0, y0) = (AT.0 - w / 2.0, AT.1 - h / 2.0);
            let got = ((first.x - x0) / w, (first.y - y0) / h);
            if (got.0 - fx).abs() > 0.0015 || (got.1 - fy).abs() > 0.0015 {
                say("first point", json!([got.0, got.1]), json!([fx, fy]));
            }
        }
    }
}

/// Checks the Shape Data rows of the dropped shape `id` against the labels and hidden flags of `v`.
fn check_data(s: &mut Session, id: u32, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if !v.data.is_empty() {
        let fields = run(s, "shapedata.list", json!({"id": id, "page": 1, "hidden": true}));
        let got: Vec<(String, bool)> = fields["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let label = f["label"].as_str().unwrap_or("");
                let name = if label.is_empty() { f["row"].as_str().or_else(|| f["name"].as_str()).unwrap_or("") } else { label };
                (name.to_owned(), f["hidden"].as_bool().or_else(|| f["invisible"].as_bool()).unwrap_or(false))
            })
            .collect();
        let want: Vec<(String, bool)> = v.data.iter().map(|(l, h)| ((*l).to_owned(), *h)).collect();
        if got != want {
            say("shape data", json!(got), json!(want));
        }
    }
}

/// Checks the shortcut-menu items of the dropped shape `id` against the labels of `v`.
fn check_menu(s: &mut Session, id: u32, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if !v.menu.is_empty() {
        let got = menu(s, id);
        if got != v.menu {
            say("menu", json!(got), json!(v.menu));
        }
    }
}

/// Checks the text size and alignment of the dropped shape `id` against `v`.
fn check_text(s: &Session, id: u32, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if let Some((pt, across, down)) = v.text {
        let words = holder(s, id);
        let size = held(s, words, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")).map(|inches| inches * 72.0);
        if size.is_none_or(|got| (got - pt).abs() > 0.01) {
            say("text size pt", json!(size), json!(pt));
        }
        let horizontal = held(s, words, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")).unwrap_or(1.0);
        let vertical = held(s, words, &CellAddr::direct("VerticalAlign")).unwrap_or(1.0);
        if (horizontal - f64::from(across)).abs() > 0.5 || (vertical - f64::from(down)).abs() > 0.5 {
            say("alignment", json!([horizontal, vertical]), json!([across, down]));
        }
    }
}

/// Checks the control handles of the dropped shape `id` against the count `v` records.
fn check_handles(s: &mut Session, id: u32, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if let Some(count) = v.handles {
        let controls = run(s, "shape.controls", json!({"id": id, "page": 1}));
        let got = controls["handles"].as_array().map_or(0, Vec::len);
        if got != count {
            say("control handles", json!(got), json!(count));
        }
    }
}

/// Checks the layer the dropped shape `id` lies on against the layer `v` records.
fn check_layer(s: &mut Session, v: &Vector, say: &mut impl FnMut(&str, Value, Value)) {
    if let Some(layer) = v.layer {
        let layers = run(s, "layer.list", json!({"page": 1}));
        let on = layers.to_string();
        if !on.contains(layer) {
            say("layer", json!(on), json!(layer));
        }
    }
}

/// What differs between a drop of the master and its vectors, in words.
fn differences(v: &Vector) -> Vec<String> {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, v.id, AT);
    let mut wrong = Vec::new();
    let skip = |what: &str| DIFFERENCES.iter().any(|(m, w)| *m == v.id && *w == what);
    let mut say = |what: &str, got: Value, want: Value| {
        if !skip(what) {
            wrong.push(format!("{}: {what}: got {got}, expected {want}", v.id));
        }
    };
    check_size(&s, id, v, &mut say);
    check_length(&s, id, v, &mut say);
    check_points(&s, id, v, &mut say);
    check_data(&mut s, id, v, &mut say);
    check_menu(&mut s, id, v, &mut say);
    check_text(&s, id, v, &mut say);
    check_handles(&mut s, id, v, &mut say);
    check_layer(&mut s, v, &mut say);
    wrong
}

#[test]
fn every_master_drops_as_its_vectors_say_on_a_metric_page() {
    let wrong: Vec<String> = VECTORS.iter().flat_map(differences).collect();
    assert!(wrong.is_empty(), "{} differences:\n{}", wrong.len(), wrong.join("\n"));
}

/// The masters a stencil lists, in order: id and name.
fn listing(s: &mut Session, stencil: &str) -> Vec<(String, String)> {
    run(s, "stencil.open", json!({"id": stencil}));
    let answer = run(s, "stencil.list", json!({}));
    let found = answer["stencils"].as_array().unwrap().iter().find(|e| e["id"] == stencil).unwrap_or_else(|| panic!("{stencil} is not listed"));
    found["masters"].as_array().unwrap().iter().map(|m| (m["id"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned())).collect()
}

#[test]
fn sv1_each_stencil_lists_its_specs_masters_in_order_under_its_folder_and_shows_them_all() {
    let mut want: BTreeMap<&str, Vec<(String, String)>> = BTreeMap::new();
    for v in &VECTORS {
        want.entry(v.stencil).or_default().push((v.id.to_owned(), v.name.to_owned()));
    }
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for (stencil, title, count) in STENCILS {
        let listed = listing(&mut s, stencil);
        if listed.len() != count || Some(&listed) != want.get(stencil) {
            wrong.push(format!("{stencil}: {listed:?}"));
        }
        let spec = crate::stencil::builtin_stencil(stencil).unwrap();
        assert_eq!(spec.name, title);
        let folder =
            if ["brainstorming", "legend", "business-frameworks", "sticky-notes"].contains(&stencil) { "brainstorming" } else { "charts-graphs" };
        assert_eq!(spec.folder.id, folder, "{stencil}'s folder");
        assert_eq!(spec.category(), "Business", "{stencil}'s category");
        assert_eq!(spec.shown_masters(), count, "{stencil}: no master is hidden");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv1_a_search_finds_each_master_by_its_name_and_its_import_key_and_the_key_maps_to_it() {
    let mut s = drawing("metric");
    let mut wrong = Vec::new();
    for v in &VECTORS {
        for key in [v.name, v.reference] {
            let found = run(&mut s, "stencil.search", json!({"text": key}));
            if !found.to_string().contains(v.id) {
                wrong.push(format!("{}: a search for {key:?} misses it", v.id));
            }
        }
        let by_key = crate::stencil::find_master_in(crate::stencil::builtin_stencil(v.stencil).unwrap(), v.reference).map(|m| m.id);
        if by_key != Some(v.id) {
            wrong.push(format!("{}: the import key {:?} maps to {by_key:?}", v.id, v.reference));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn sv2_a_us_drawing_drops_the_masters_of_a_recorded_us_size_at_it_and_every_other_at_its_metric_size() {
    let us: BTreeMap<&str, (f64, f64)> =
        [("brainstorming.main-topic", (2.0, 1.0)), ("brainstorming.topic", (1.25, 0.5)), ("charting.grid", (10.0, 2.0))].into_iter().collect();
    let mut wrong = Vec::new();
    for v in VECTORS.iter().filter(|v| v.size_mm.is_some()) {
        let mut s = drawing("us");
        let id = drop_at(&mut s, v.id, AT);
        // The size read on a US page (held by the drop size table) wins.
        let metric = v.size_mm.map(|(w, h)| (w / MM_PER_INCH, h / MM_PER_INCH)).unwrap();
        let want = crate::stencil::model::us_sizes::box_of(v.id, metric.1).or(us.get(v.id).copied()).unwrap_or(metric);
        let got = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        if (got.0 - want.0).abs() > 1e-6 || (got.1 - want.1).abs() > 1e-6 {
            wrong.push(format!("{}: {got:?} for {want:?}", v.id));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_business_model_canvas_is_in_no_listing_search_or_drop_and_its_name_maps_to_nothing() {
    let mut s = drawing("metric");
    let listed = listing(&mut s, "business-frameworks");
    assert!(!listed.iter().any(|(id, name)| id.contains("canvas") || name.contains("Canvas")), "{listed:?}");
    let found = run(&mut s, "stencil.search", json!({"text": "Business Model Canvas"}));
    assert!(!found["results"].to_string().to_lowercase().contains("canvas"), "{found}");
    for key in ["business-frameworks.business-model-canvas", "Business Model Canvas"] {
        assert!(crate::stencil::find_master(key).is_none(), "{key} names a master");
        assert!(s.execute("shape.drop", &json!({"master": key, "page": 1, "x": 4.0, "y": 5.0})).is_err(), "{key} drops");
    }
}

#[test]
fn a_master_of_each_stencil_saves_to_vsdx_and_odg_and_reopens_with_its_size() {
    let dir = std::env::temp_dir().join(format!("biz-visual-formats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut wrong = Vec::new();
    for master in [
        "brainstorming.main-topic",
        "legend.done",
        "business-frameworks.pestle-analysis",
        "sticky-notes.yellow",
        "charting.pie-chart",
        "charting.bar-graph-1",
        "marketing.circle-spoke-diagram",
        "cycle.target-segments",
        "matrix.swot-1",
        "pyramid.basic-pyramid",
    ] {
        let Some(spec) = crate::stencil::find_master(master) else { continue };
        for format in ["vsdx", "odg"] {
            let mut s = drawing("metric");
            let id = drop_at(&mut s, spec.id, AT);
            let size = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            let path = dir.join(format!("drawing.{format}"));
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut again = Session::new();
            run(&mut again, "file.open", json!({"path": path}));
            let first = again.document().unwrap().pages.get(0).and_then(|p| p.shapes.iter().next().map(|sh| sh.id)).unwrap();
            let back = (cell(&again, first, "Width"), cell(&again, first, "Height"));
            if (back.0 - size.0).abs() > 1e-6 || (back.1 - size.1).abs() > 1e-6 {
                wrong.push(format!("{master} as {format}: {size:?} reads back {back:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_master_saves_and_reopens_in_the_native_format_with_its_size_and_one_undo_step_a_drop() {
    let dir = std::env::temp_dir().join(format!("biz-visual-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut wrong = Vec::new();
    for v in &VECTORS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, v.id, AT);
        assert_eq!(s.history().unwrap().undo_len(), 1, "{}: a drop is one step", v.id);
        let size = (cell(&s, id, "Width"), cell(&s, id, "Height"));
        let path = dir.join("drawing.diacraft");
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({"path": path}));
        let back = (cell(&again, id, "Width"), cell(&again, id, "Height"));
        if (back.0 - size.0).abs() > 1e-9 || (back.1 - size.1).abs() > 1e-9 {
            wrong.push(format!("{}: {size:?} reads back {back:?}", v.id));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The ids of the members of the group `id` whose figure shows: its first `Geometry` section is not hidden.
fn shown(s: &Session, id: u32, prefix: &str) -> Vec<String> {
    members(s, id)
        .into_iter()
        .filter(|(name, _)| name.starts_with(prefix))
        .filter(|(_, member)| held(s, *member, &CellAddr::in_section("Geometry", Some(0), "NoShow")) != Some(1.0))
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn cht_r6_a_new_number_of_bars_redraws_the_bar_graph_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "charting.bar-graph-1", AT);
    assert_eq!(shown(&s, id, "Bar ").len(), 10, "ten bars on a drop");
    let width = cell(&s, id, "Width");
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "NumBars", "value": "4"}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "one step");
    assert_eq!(shown(&s, id, "Bar ").len(), 4, "four bars");
    assert!((cell(&s, id, "Width") - width * 0.4).abs() < 1e-6, "the graph is as wide as its bars");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, id, "Bar ").len(), 10, "the undo gives the ten back");
}

#[test]
fn cht_r6_a_bars_value_sets_its_height_in_the_3_d_bar_graph() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "charting.3-d-bar-graph", AT);
    let bar = members(&s, id).into_iter().find(|(n, _)| n == "Bar 2").unwrap().1;
    let before = cell(&s, bar, "Height");
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Bar2", "value": "4"}));
    assert!((cell(&s, bar, "Height") - before * 2.0).abs() < 1e-6, "a value of 4 of 5 is twice 2 of 5: {} against {before}", cell(&s, bar, "Height"));
    run(&mut s, "edit.undo", json!({}));
    assert!((cell(&s, bar, "Height") - before).abs() < 1e-9);
}

#[test]
fn cht_r7_a_slice_share_and_the_number_of_slices_redraw_the_pie_in_one_undo_step() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "charting.pie-chart", AT);
    assert_eq!(shown(&s, id, "Slice ").len(), 10);
    let turn = |s: &Session, n: usize| held(s, id, &CellAddr::in_row("User", None, RowKey::name(&format!("Turn{n}")), "Value")).unwrap();
    assert!((turn(&s, 1) - 0.1).abs() < 1e-9, "ten equal slices");
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Pie1", "value": "100"}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    // 100 of 190: the first slice ends past the half of the turn.
    assert!((turn(&s, 1) - 100.0 / 190.0).abs() < 1e-9, "{}", turn(&s, 1));
    run(&mut s, "shapedata.set", json!({"id": id, "page": 1, "row": "Slices", "value": "3"}));
    assert_eq!(shown(&s, id, "Slice ").len(), 3);
    assert!((turn(&s, 3) - 1.0).abs() < 1e-9, "three slices make the whole turn");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&s, id, "Slice ").len(), 10);
    assert!((turn(&s, 1) - 0.1).abs() < 1e-9);
}

#[test]
fn bst_r8_add_subtopic_and_add_peer_topic_drop_a_topic_joined_to_the_parent_in_one_step_each() {
    let mut s = drawing("metric");
    let main = drop_at(&mut s, "brainstorming.main-topic", AT);
    let shapes = |s: &Session| s.document().unwrap().page(1).unwrap().shapes.len();
    let before = shapes(&s);
    let steps = s.history().unwrap().undo_len();
    let row = |s: &mut Session, id: u32, label: &str| {
        let items = run(s, "shape.actions", json!({"id": id, "page": 1}));
        items["items"].as_array().unwrap().iter().find(|i| i["label"] == label).unwrap()["row"].as_str().unwrap().to_owned()
    };
    let sub = row(&mut s, main, "Add Subtopic");
    run(&mut s, "shape.run_action", json!({"id": main, "page": 1, "row": sub}));
    assert_eq!(shapes(&s), before + 2, "a topic and its connector");
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    let topic = s
        .document()
        .unwrap()
        .page(1)
        .unwrap()
        .shapes
        .iter()
        .map(|sh| sh.id)
        .filter(|i| *i != main)
        .find(|i| crate::stencil::builtin_of_shape(s.document().unwrap(), 1, *i).is_some_and(|m| m.id == "brainstorming.topic"))
        .unwrap();
    assert!(cell(&s, topic, "PinY") < cell(&s, main, "PinY"), "the subtopic is below");
    let peer = row(&mut s, topic, "Add Peer Topic");
    run(&mut s, "shape.run_action", json!({"id": topic, "page": 1, "row": peer}));
    assert_eq!(shapes(&s), before + 4);
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shapes(&s), before);
    // A topic with no parent has no peer to add: refused in words, and nothing changes.
    let lone = drop_at(&mut s, "brainstorming.topic", (1.0, 1.0));
    let (document, steps) = (s.document().unwrap().clone(), s.history().unwrap().undo_len());
    let refused = s.execute("shape.run_action", &json!({"id": lone, "page": 1, "row": peer}));
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(s.history().unwrap().undo_len(), steps);
    assert!(*s.document().unwrap() == document, "a refused command changes nothing");
}

#[test]
fn bst_r8_change_topic_shape_steps_through_the_topics_outlines() {
    let mut s = drawing("metric");
    let topic = drop_at(&mut s, "brainstorming.topic", AT);
    let look = |s: &Session| held(s, topic, &CellAddr::in_row("User", None, RowKey::name("shapelook"), "Value"));
    assert_eq!(look(&s), Some(5.0), "a topic starts with the Line");
    let items = run(&mut s, "shape.actions", json!({"id": topic, "page": 1}));
    let row = items["items"].as_array().unwrap().iter().find(|i| i["label"] == "Change Topic Shape...").unwrap()["row"].as_str().unwrap().to_owned();
    for want in [6.0, 7.0, 1.0, 2.0] {
        run(&mut s, "shape.run_action", json!({"id": topic, "page": 1, "row": row}));
        assert_eq!(look(&s), Some(want));
    }
}

#[test]
fn lgd_r7_a_marks_handle_let_go_on_a_connection_point_makes_the_mark_ride_on_that_shape() {
    let mut s = drawing("us");
    let topic = drop_at(&mut s, "brainstorming.main-topic", (4.0, 5.0));
    let mark = drop_at(&mut s, "legend.star", (1.0, 1.0));
    // The main topic's first point is at the middle of its left side: (3, 5) on the page.
    let corner = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
    run(&mut s, "shape.move_control", json!({"id": mark, "page": 1, "row": 0, "dx": 3.0 - corner.0, "dy": 5.0 - corner.1}));
    let placed = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
    assert!((placed.0 - 3.0).abs() < 1e-6 && (placed.1 - 5.0).abs() < 1e-6, "{placed:?}");
    run(&mut s, "shape.move", json!({"ids": [topic], "page": 1, "dx": 1.0, "dy": 0.5}));
    let rode = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
    assert!((rode.0 - 4.0).abs() < 1e-6 && (rode.1 - 5.5).abs() < 1e-6, "the mark rides with the topic: {rode:?}");
}

/// A mark let go on a connection point of a shape inside a group rides on that shape too: the point moves with the group. Catches a look at the page's top shapes only.
#[test]
fn a_mark_let_go_on_a_point_of_a_shape_inside_a_group_moves_with_the_group() {
    let mut s = drawing("us");
    let topic = drop_at(&mut s, "brainstorming.main-topic", (4.0, 5.0));
    let other = drop_at(&mut s, "rectangle", (8.0, 8.0));
    let group = run(&mut s, "shape.group", json!({"ids": [topic, other], "page": 1}))["id"].as_u64().unwrap();
    let mark = drop_at(&mut s, "legend.star", (1.0, 1.0));
    let corner = |s: &Session| (cell(s, mark, "PinX") - cell(s, mark, "LocPinX"), cell(s, mark, "PinY") - cell(s, mark, "LocPinY"));
    // The main topic's first point is at the middle of its left side: (3, 5) on the page.
    let at = corner(&s);
    run(&mut s, "shape.move_control", json!({"id": mark, "page": 1, "row": 0, "dx": 3.0 - at.0, "dy": 5.0 - at.1}));
    run(&mut s, "shape.move", json!({"ids": [group], "page": 1, "dx": 1.0, "dy": 0.5}));
    let rode = corner(&s);
    assert!((rode.0 - 4.0).abs() < 1e-6 && (rode.1 - 5.5).abs() < 1e-6, "the mark rides with the group: {rode:?}");
}

/// The point a mark rides on is where the page shows it, on a shape that is turned or flipped too. Catches a pin written from the point's place in the other shape's frame with that shape's turn
/// and flips left out.
#[test]
fn a_mark_let_go_on_a_connection_point_of_a_turned_or_flipped_shape_lands_on_that_point() {
    let mut wrong = Vec::new();
    // The main topic is 2 in by 1 in about (4, 5). Its first point, the middle of its left side, stands below it after a quarter turn and at its right after a flip.
    let cases = [("shape.rotate", "angle", json!(90.0), (4.0, 4.0)), ("shape.flip", "axis", json!("horizontal"), (5.0, 5.0))];
    for (command, name, value, point) in cases {
        let mut s = drawing("us");
        let topic = drop_at(&mut s, "brainstorming.main-topic", (4.0, 5.0));
        let mark = drop_at(&mut s, "legend.star", (1.0, 1.0));
        run(&mut s, command, json!({"ids": [topic], "page": 1, name: value}));
        let there = s.document().map(|doc| crate::draw::connection_points(doc, 1, topic)).unwrap();
        assert!(there.iter().any(|p| (p.x - point.0).hypot(p.y - point.1) < 1e-6), "{command}: a point at {point:?} of {there:?}");
        run(&mut s, "shape.move_control", json!({"id": mark, "page": 1, "row": 0, "x": point.0, "y": point.1}));
        let placed = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
        if (placed.0 - point.0).hypot(placed.1 - point.1) > 1e-6 {
            wrong.push(format!("{command}: the mark is at {placed:?}, not on the point {point:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A mark dragged on a page of many shapes reads the points of each where it stands in the page's list: the page is not searched again for each.
#[test]
fn a_mark_dragged_over_a_page_of_shapes_searches_the_page_for_none_of_them() {
    let mut s = drawing("us");
    let mark = drop_at(&mut s, "legend.star", (1.0, 1.0));
    for k in 0..12 {
        drop_at(&mut s, "brainstorming.main-topic", (4.0, 1.0 + 0.5 * f64::from(k)));
    }
    let spec = crate::stencil::find_master("legend.star").unwrap();
    let doc = s.document().unwrap();
    crate::tally::draw::reset();
    let writes = spec.control_drag_writes(doc, 1, mark, "Row_1", (0.0, 1.0));
    let finds = crate::tally::draw::finds();
    assert!(writes.is_none(), "the drag ends near no point: {writes:?}");
    assert!(finds <= 1, "{finds} searches of the page of 13 shapes");
}

/// The formula a shape on page 1 holds of its own in a cell, if any.
fn own_formula(s: &Session, id: u32, name: &str) -> Option<String> {
    let doc = s.document()?;
    let at = doc.find_shape(Owner::Page(1), id)?;
    match &doc.shape(&at)?.sheet.cell(name)?.formula {
        diacraft_doc::FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

#[test]
fn restore_default_color_gives_a_recoloured_note_its_own_colour_back_in_one_step() {
    let mut s = drawing("metric");
    let note = drop_at(&mut s, "sticky-notes.blue", AT);
    let paper = members(&s, note).into_iter().find(|(n, _)| n == "Paper").unwrap().1;
    run(&mut s, "sheet.set_cell", json!({"id": paper, "page": 1, "cell": "FillForegnd", "formula": "RGB(10,20,30)"}));
    assert_eq!(own_formula(&s, paper, "FillForegnd").as_deref(), Some("RGB(10,20,30)"));
    let items = run(&mut s, "shape.actions", json!({"id": note, "page": 1}));
    let row = items["items"].as_array().unwrap().iter().find(|i| i["label"] == "Restore Default Color").unwrap()["row"].as_str().unwrap().to_owned();
    let steps = s.history().unwrap().undo_len();
    run(&mut s, "shape.run_action", json!({"id": note, "page": 1, "row": row}));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(own_formula(&s, paper, "FillForegnd"), Some(format!("Sheet.{note}!User.Color")), "the paper reads the note's own colour again");
}

#[test]
fn a_selected_band_of_a_pyramid_moves_its_words_by_its_own_handle() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "pyramid.basic-pyramid", AT);
    let band = members(&s, id).into_iter().find(|(n, _)| n == "Band 1").unwrap().1;
    let before = (cell(&s, band, "TxtPinX"), cell(&s, band, "TxtPinY"));
    run(&mut s, "shape.move_control", json!({"id": band, "page": 1, "row": 0, "dx": 0.25, "dy": 0.1}));
    let after = (cell(&s, band, "TxtPinX"), cell(&s, band, "TxtPinY"));
    assert!((after.0 - before.0 - 0.25).abs() < 1e-6 && (after.1 - before.1 - 0.1).abs() < 1e-6, "{before:?} to {after:?}");
}

/// Each arrow's text block has no side margins, so that a five-letter word fits on one line at the drop size.
#[test]
fn each_arrow_of_circular_arrows_has_no_side_margins() {
    let mut s = drawing("metric");
    let group = drop_at(&mut s, "marketing.circular-arrows", AT);
    let count = held(&s, group, &CellAddr::in_row("User", None, RowKey::name("Count"), "Value"));
    assert_eq!(count, Some(3.0), "a drop holds the default three arrows");
    let arrows: Vec<(String, u32)> = members(&s, group).into_iter().filter(|(name, _)| name.starts_with("Circle ")).collect();
    assert_eq!(arrows.len(), 6, "the master draws six arrows");
    for (name, id) in arrows {
        assert_eq!(cell(&s, id, "LeftMargin"), 0.0, "{name}: the left margin");
        assert_eq!(cell(&s, id, "RightMargin"), 0.0, "{name}: the right margin");
    }
}

/// The arrows of Circular arrows go round the circle at every count the row offers: as many show as the count says, and they start `360 / count` degrees apart.
#[test]
fn circular_arrows_are_spaced_round_the_circle_at_every_count() {
    for count in [3_u32, 4, 5] {
        let mut s = drawing("metric");
        let group = drop_at(&mut s, "marketing.circular-arrows", AT);
        run(&mut s, "shapedata.set", json!({"id": group, "row": "subtype", "value": count.to_string()}));
        // Where each arrow that shows starts: the angle, round the middle of its box, of the first point of each section it draws.
        let mut starts: Vec<f64> = Vec::new();
        // The arrows are the members named for a circle; the other member holds the words and draws nothing.
        for (_, id) in members(&s, group).into_iter().filter(|(name, _)| name.starts_with("Circle ")) {
            let (width, height) = (cell(&s, id, "Width"), cell(&s, id, "Height"));
            let sections = {
                let doc = s.document().unwrap();
                let at = doc.find_shape(Owner::Page(1), id).unwrap();
                Resolver::new(doc).effective_sections(&SheetRef::Shape(at), "Geometry").unwrap_or_default()
            };
            for key in sections {
                let hidden = CellAddr { section: Some(key.clone()), row: None, cell: CellName::new("NoShow") };
                if held(&s, id, &hidden).is_some_and(|v| v != 0.0) {
                    continue;
                }
                let point =
                    |name: &str| held(&s, id, &CellAddr { section: Some(key.clone()), row: Some(RowKey::Ix(1)), cell: CellName::new(name) }).unwrap();
                let (x, y) = (point("X") / width - 0.5, point("Y") / height - 0.5);
                starts.push(y.atan2(x).to_degrees().rem_euclid(360.0));
            }
        }
        starts.sort_by(f64::total_cmp);
        assert_eq!(starts.len(), count as usize, "{count} arrows show: they start at {starts:?}");
        let step = 360.0 / f64::from(count);
        for (k, start) in starts.iter().enumerate() {
            let next = starts.get(k + 1).copied().unwrap_or_else(|| starts[0] + 360.0);
            assert!((next - start - step).abs() < 0.5, "{count} arrows start {step} degrees apart: {starts:?}");
        }
    }
}

/// The ids of the first `count` arrows of the group, the ones that show.
fn arrows_in_use(s: &Session, group: u32, count: u32) -> Vec<u32> {
    members(s, group).into_iter().filter(|(name, _)| name.starts_with("Circle ")).take(count as usize).map(|(_, id)| id).collect()
}

/// Where the arrow `id` starts: the angle of the first point of the figure it shows, round the middle of the box, anticlockwise from the x axis (the angle on the ellipse of a box that is no square).
fn arrow_start(s: &Session, id: u32) -> f64 {
    let (width, height) = (cell(s, id, "Width"), cell(s, id, "Height"));
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let sections = Resolver::new(doc).effective_sections(&SheetRef::Shape(at), "Geometry").unwrap_or_default();
    let shown = sections
        .into_iter()
        .find(|key| held(s, id, &CellAddr { section: Some(key.clone()), row: None, cell: CellName::new("NoShow") }).is_none_or(|v| v == 0.0))
        .expect("an arrow in use shows a figure");
    let point = |name: &str| held(s, id, &CellAddr { section: Some(shown.clone()), row: Some(RowKey::Ix(1)), cell: CellName::new(name) }).unwrap();
    (point("Y") / height - 0.5).atan2(point("X") / width - 0.5)
}

/// The corners of the text block of the arrow `id`, in the group's box.
fn block_corners(s: &Session, id: u32) -> [(f64, f64); 4] {
    let [pin_x, pin_y, width, height, at_x, at_y, angle] =
        ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"].map(|name| cell(s, id, name));
    let (sin, cos) = angle.sin_cos();
    [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)].map(|(x, y)| {
        let (x, y) = (x - at_x, y - at_y);
        (pin_x + cos * x - sin * y, pin_y + sin * x + cos * y)
    })
}

/// Whether two boxes of four corners share any room: no side of either has all the corners of the other beyond it.
fn overlap(a: &[(f64, f64); 4], b: &[(f64, f64); 4]) -> bool {
    [a, b].into_iter().all(|of| {
        (0..4).all(|k| {
            let (from, to) = (of[k], of[(k + 1) % 4]);
            let across = (from.1 - to.1, to.0 - from.0);
            let span = |corners: &[(f64, f64); 4]| {
                corners.iter().map(|c| c.0 * across.0 + c.1 * across.1).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)))
            };
            let (one, two) = (span(a), span(b));
            one.1 > two.0 + 1e-9 && two.1 > one.0 + 1e-9
        })
    })
}

/// The angle, in radians above -pi / 2 and up to pi / 2, of the line along the tangent of the ellipse of the box at the angle `at` on it.
fn along_the_ellipse(width: f64, height: f64, at: f64) -> f64 {
    let angle = (height * at.cos()).atan2(-width * at.sin());
    let half_turn = std::f64::consts::PI;
    if angle > half_turn / 2.0 {
        angle - half_turn
    } else if angle <= -half_turn / 2.0 {
        angle + half_turn
    } else {
        angle
    }
}

/// The angle of the middle of the band of an arrow that starts at `start`, of `count` arrows: the band runs 0.8 of its step, clockwise.
fn band_middle(start: f64, count: u32) -> f64 {
    start - 0.4 * std::f64::consts::TAU / f64::from(count)
}

/// Words on an arrow of Circular arrows run along it at every count of the row, on a square box and on one that is not: each block is turned to the tangent of the ellipse at the middle of
/// its arrow's band, and never past a quarter turn, so that no word stands on its head.
#[test]
fn the_words_of_each_arrow_run_along_it_and_none_stands_on_its_head() {
    for (count, wide) in [(3_u32, 1.0), (4, 1.0), (5, 1.0), (3, 2.0), (5, 0.5)] {
        let mut s = drawing("metric");
        let group = drop_at(&mut s, "marketing.circular-arrows", AT);
        run(&mut s, "shapedata.set", json!({"id": group, "row": "subtype", "value": count.to_string()}));
        let side = cell(&s, group, "Width");
        run(&mut s, "shape.resize", json!({"id": group, "x": AT.0, "y": AT.1, "width": side * wide, "height": side}));
        for (k, id) in arrows_in_use(&s, group, count).into_iter().enumerate() {
            let want = along_the_ellipse(cell(&s, id, "Width"), cell(&s, id, "Height"), band_middle(arrow_start(&s, id), count));
            let turned = cell(&s, id, "TxtAngle");
            let what = format!(
                "arrow {} of {count}, {wide} times as wide as high: {} deg, and its band runs at {} deg",
                k + 1,
                turned.to_degrees(),
                want.to_degrees()
            );
            assert!((turned - want).abs() < 1.0_f64.to_radians(), "{what}");
            assert!(turned > -std::f64::consts::FRAC_PI_2 && turned <= std::f64::consts::FRAC_PI_2, "{what}");
        }
    }
}

/// Each block stays on the ring's band with all four corners, is no wider than its arrow, and no two overlap, at every count of the row.
#[test]
fn the_word_blocks_of_the_arrows_stay_on_the_band_and_clear_of_each_other() {
    for count in 3_u32..=5 {
        let mut s = drawing("metric");
        let group = drop_at(&mut s, "marketing.circular-arrows", AT);
        run(&mut s, "shapedata.set", json!({"id": group, "row": "subtype", "value": count.to_string()}));
        let (width, height) = (cell(&s, group, "Width"), cell(&s, group, "Height"));
        let blocks: Vec<[(f64, f64); 4]> = arrows_in_use(&s, group, count).into_iter().map(|id| block_corners(&s, id)).collect();
        assert_eq!(blocks.len(), count as usize, "{count} arrows show");
        for (k, id) in arrows_in_use(&s, group, count).into_iter().enumerate() {
            for (x, y) in blocks[k] {
                let out = (x / width - 0.5).hypot(y / height - 0.5);
                assert!(
                    (0.275 - 1e-6..=0.45 + 1e-6).contains(&out),
                    "arrow {} of {count}: a corner stands {out} of the box from the middle, off the band",
                    k + 1
                );
            }
            // The arrow from its start to the tip of its head, on the middle of its band: the tip is 10 degrees past the band's 0.8 of a step.
            let start = arrow_start(&s, id);
            let tip = start - 0.8 * std::f64::consts::TAU / f64::from(count) - 10.0_f64.to_radians();
            let on_middle = |at: f64| (width * (0.5 + 0.3625 * at.cos()), height * (0.5 + 0.3625 * at.sin()));
            let (from, to) = (on_middle(start), on_middle(tip));
            let long = (from.0 - to.0).hypot(from.1 - to.1);
            assert!(cell(&s, id, "TxtWidth") <= long + 1e-6, "arrow {} of {count}: its block is wider than the arrow", k + 1);
            for other in &blocks[k + 1..] {
                assert!(!overlap(&blocks[k], other), "arrow {} of {count}: its block overlaps another", k + 1);
            }
        }
    }
}

/// A five-letter word, the widest of those typed in the tests of the ring, stays on one line on each of the three arrows of a drop.
#[test]
fn a_five_letter_word_holds_on_one_line_on_each_arrow_of_a_drop() {
    use_bundled_fonts();
    let mut s = drawing("metric");
    let group = drop_at(&mut s, "marketing.circular-arrows", AT);
    for id in arrows_in_use(&s, group, 3) {
        run(&mut s, "shape.set_text", json!({"id": id, "page": 1, "text": "GAMMA"}));
        let doc = s.document().unwrap();
        let at = doc.find_shape(Owner::Page(1), id).unwrap();
        let done = diacraft_calc::evaluate_text_with(
            doc,
            &SheetRef::Shape(at),
            None,
            "TEXTWIDTH(TheText)",
            &crate::measure::eval_options(),
            &Budget::default(),
        );
        let diacraft_calc::EvalResult::Value(diacraft_calc::Value::Number(word)) = done.result else {
            panic!("TEXTWIDTH on arrow {id}: {:?}", done.result)
        };
        let word = word.stored;
        let block = cell(&s, id, "TxtWidth");
        assert!(word <= block, "GAMMA is {word} in wide, and its block {block} in");
    }
}

/// The page drawn at [`PICTURE_PPI`] pixels to the inch, without its paper.
fn picture(s: &Session) -> diacraft_render::Rendered {
    let doc = s.document().unwrap();
    let view = diacraft_render::View::fit_page(doc, 1, PICTURE_PPI).unwrap();
    let mut renderer = diacraft_render::Renderer::new();
    renderer.set_paper(None);
    renderer.render(doc, 1, &view)
}

/// The word typed on the second of five arrows is drawn there and along the arrow: the pixels it changes lie about the block's pin, on a line that runs as the tangent does.
#[test]
fn a_word_typed_on_the_second_of_five_arrows_is_drawn_along_it() {
    use_bundled_fonts();
    let mut s = drawing("metric");
    let group = drop_at(&mut s, "marketing.circular-arrows", AT);
    run(&mut s, "shapedata.set", json!({"id": group, "row": "subtype", "value": "5"}));
    let arrow = arrows_in_use(&s, group, 5)[1];
    let want = along_the_ellipse(cell(&s, arrow, "Width"), cell(&s, arrow, "Height"), band_middle(arrow_start(&s, arrow), 5));
    let pin = (
        cell(&s, group, "PinX") - cell(&s, group, "LocPinX") + cell(&s, arrow, "TxtPinX"),
        cell(&s, group, "PinY") - cell(&s, group, "LocPinY") + cell(&s, arrow, "TxtPinY"),
    );
    let before = picture(&s);
    run(&mut s, "shape.set_text", json!({"id": arrow, "page": 1, "text": "BETA"}));
    let after = picture(&s);
    assert_eq!((before.width, before.height), (after.width, after.height));
    let (width, height) = (after.width as usize, f64::from(after.height));
    // The places, in page inches, of the pixels the word changed.
    let drawn: Vec<(f64, f64)> = before
        .rgba_premul
        .as_chunks::<4>()
        .0
        .iter()
        .zip(after.rgba_premul.as_chunks::<4>().0.iter())
        .enumerate()
        .filter(|(_, (b, a))| b.iter().zip(*a).any(|(b, a)| b.abs_diff(*a) > 60))
        .map(|(n, _)| {
            #[expect(clippy::cast_precision_loss, reason = "a pixel of a page")]
            let (col, row) = ((n % width) as f64, (n / width) as f64);
            ((col + 0.5) / PICTURE_PPI, (height - row - 0.5) / PICTURE_PPI)
        })
        .collect();
    assert!(drawn.len() > 100, "the word is drawn: {} pixels", drawn.len());
    #[expect(clippy::cast_precision_loss, reason = "a few thousand pixels")]
    let count = drawn.len() as f64;
    let middle = drawn.iter().fold((0.0, 0.0), |sum, p| (sum.0 + p.0 / count, sum.1 + p.1 / count));
    assert!((middle.0 - pin.0).hypot(middle.1 - pin.1) < 0.06, "the word stands at {middle:?}, and its block is pinned at {pin:?}");
    let (mut across, mut up, mut both) = (0.0, 0.0, 0.0);
    for p in &drawn {
        let (x, y) = (p.0 - middle.0, p.1 - middle.1);
        across += x * x;
        up += y * y;
        both += x * y;
    }
    let runs = 0.5 * (2.0 * both).atan2(across - up);
    let apart = (runs - want).abs();
    let apart = apart.min(std::f64::consts::PI - apart);
    assert!(apart < 8.0_f64.to_radians(), "the word runs at {} deg, and its arrow at {} deg", runs.to_degrees(), want.to_degrees());
}

/// Add Subtopic leaves the same room under the topic on paper at every drawing scale of the page. Catches the gap and the topic's size taken in paper inches on a page whose shapes are
/// measured in drawing units, which puts the subtopic on top of its parent.
#[test]
fn a_subtopic_added_on_a_scaled_page_stands_below_its_topic_as_far_as_on_an_unscaled_one() {
    let gap = |scale: f64| {
        let mut s = drawing("us");
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "in", "drawing": scale, "drawing_unit": "in"}));
        let topic = drop_at(&mut s, "brainstorming.main-topic", AT);
        run(&mut s, "shape.run_action", json!({"id": topic, "page": 1, "row": "Row_1"}));
        let doc = s.document().unwrap();
        let line = |id: u32| crate::draw::connector_info(doc, 1, id).begin.is_some();
        let made = doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).find(|id| *id != topic && !line(*id)).unwrap();
        let (above, below) = (crate::draw::shape_frame(doc, 1, topic).unwrap(), crate::draw::shape_frame(doc, 1, made).unwrap());
        (above.y - (below.y + below.height)) / scale
    };
    let (plain, scaled) = (gap(1.0), gap(50.0));
    assert!((plain - 0.5).abs() < 1e-6, "0.5 in of room at 1:1: {plain}");
    assert!((scaled - plain).abs() < 1e-6, "{scaled} in of room on paper at 1:50, and {plain} in at 1:1");
}

/// A mark rides on a point within a tenth of an inch on paper of where its handle is let go, at every drawing scale of the page. Catches the reach taken in the drawing's own unit, which on a scaled
/// page is a small part of the same length on paper.
#[test]
fn a_mark_let_go_within_a_tenth_of_an_inch_on_paper_of_a_point_rides_on_it_on_a_scaled_page() {
    let scale = 50.0;
    for (off, rides) in [(0.05, true), (0.2, false)] {
        let mut s = drawing("us");
        run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "paper_unit": "in", "drawing": scale, "drawing_unit": "in"}));
        let topic = drop_at(&mut s, "brainstorming.main-topic", AT);
        let mark = drop_at(&mut s, "legend.star", (1.0, 1.0));
        let there = s.document().map(|doc| crate::draw::connection_points(doc, 1, topic)).unwrap();
        let point = (there[0].x, there[0].y);
        run(&mut s, "shape.move_control", json!({"id": mark, "page": 1, "row": 0, "x": point.0 / scale + off, "y": point.1 / scale}));
        let placed = (cell(&s, mark, "PinX") - cell(&s, mark, "LocPinX"), cell(&s, mark, "PinY") - cell(&s, mark, "LocPinY"));
        let on = (placed.0 - point.0).hypot(placed.1 - point.1) < 1e-6;
        assert_eq!(on, rides, "{off} in off the point on paper: the mark is at {placed:?}, and the point is at {point:?}");
    }
}
