//! Every pane and window that shows what it read of a drawing, when another drawing comes to the front: it shows nothing of the first, and all of it again when the first is back. The list
//! of panes is the window's own ([`Pane::ALL`]), so a pane that has no row here fails the test.
//!
//! The first drawing says "Zebra" wherever it can: in the names of its page, its shape, its fields and its data, and in the texts typed for it. The other drawing is blank.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, Conflict, ConflictKind, DataSet, DataSetParts, DataSets, Key, Row};
use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::Pane;
use egui::Pos2;
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window_on, type_text};
use crate::host::clipboard_external::saved_drawing;
use crate::support::{Rest, Window, press, run_command};

const SIZE: [f32; 2] = [1400.0, 900.0];

const ROWS: &[Shows] = &[
    Shows { name: "size_position", area: Some("pane.size_position"), open: |w| pane(w, "size_position"), says: &["3.217"] },
    Shows { name: "format_shape", area: Some("pane.format_shape"), open: |w| pane(w, "format_shape"), says: &["7.25"] },
    Shows { name: "pan_zoom", area: Some("pane.pan_zoom"), open: zoomed_in_pan_and_zoom, says: &["137"] },
    Shows { name: "drawing_explorer", area: Some("pane.drawing_explorer"), open: |w| pane(w, "drawing_explorer"), says: &["Zebra page"] },
    Shows { name: "shape_data", area: Some("pane.shape_data"), open: |w| pane(w, "shape_data"), says: &["Zebra field", "Zebra value"] },
    Shows { name: "shape_data_sets", area: Some("pane.shape_data_sets"), open: |w| pane(w, "shape_data_sets"), says: &["Zebra set"] },
    Shows { name: "comments", area: Some("pane.comments"), open: a_comment_being_written, says: &["Zebra comment", "Zebra draft"] },
    Shows { name: "accessibility", area: Some("pane.accessibility"), open: |w| pane(w, "accessibility"), says: &["Zebra"] },
    Shows { name: "issues", area: Some("pane.issues"), open: a_checked_diagram, says: &["Loose connector"] },
    Shows { name: "compare", area: Some("pane.compare"), open: a_comparison, says: &["Zebra"] },
    Shows { name: "data_graphic_fields", area: Some("pane.data_graphic_fields"), open: |w| pane(w, "data_graphic_fields"), says: &["Zebra field"] },
    Shows { name: "external_data", area: Some("externaldata"), open: |w| external_data(w, "right"), says: &["Zebra parts", "Zebra bolt"] },
    Shows { name: "refresh_conflicts", area: Some("pane.refresh_conflicts"), open: |w| pane(w, "refresh_conflicts"), says: &["Zebra parts"] },
    Shows {
        name: "the External Data window below",
        area: Some("externaldata"),
        open: |w| external_data(w, "bottom"),
        says: &["Zebra parts", "Zebra bolt"],
    },
    Shows { name: "the ShapeSheet window", area: Some("sheet.area"), open: a_sheet, says: &["Zebra"] },
    Shows { name: "Find", area: None, open: |w| run_command(w, "window.find", json!({"what": "Zebra words"})), says: &["Zebra words"] },
    Shows {
        name: "the Shapes window",
        area: None,
        open: |w| run_command(w, "window.shapeFilter", json!({"query": "Zebra stripes"})),
        says: &["Zebra stripes"],
    },
];

/// The panes that show nothing of a drawing: what they show stays when another drawing comes to the front.
const OF_THE_WINDOW: [&str; 1] = ["help"];

/// The panes that close when another drawing comes to the front, because what they show ends then (`it/features/simulation.rs` and `it/panes/explorer/master_explorer.rs` hold them to that).
const END_WITH_THE_DRAWING: [&str; 2] = ["simulation", "master_explorer"];

/// Something that shows what it read of a drawing, or what was typed for it.
struct Shows {
    /// What it is: the word of a pane, or a name of ours for what is no pane.
    name: &'static str,
    /// The element it is drawn in; the whole window when it has none of its own.
    area: Option<&'static str>,
    /// Opens it on the drawing about zebras, whose shape is selected.
    open: fn(&mut Window),
    /// What it then says that no other drawing does.
    says: &'static [&'static str],
}

/// The drawing about zebras: a rectangle with a field, a comment and a weight of its own, a set of Shape Data, and a data set with a conflict on the rectangle.
fn zebras() -> Session {
    let mut s = landscape_session();
    let mut run = |id: &str, params: Value| s.execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"));
    assert_eq!(run("shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.217, "y": 4.0}))["id"], 1);
    run("page.rename", json!({"id": 1, "name": "Zebra page"}));
    run("shape.rename", json!({"id": 1, "page": 1, "name": "Zebra shape"}));
    run("shape.set_text", json!({"id": 1, "text": "Zebra text"}));
    run("shape.format", json!({"ids": [1], "page": 1, "weight": 7.25}));
    run("shapedata.define", json!({"id": 1, "fields": [{"label": "Zebra field", "value": "Zebra value"}]}));
    run("shapedata.set_add", json!({"name": "Zebra set", "source": "shape", "shape": 1}));
    run("comment.add", json!({"text": "Zebra comment", "id": 1}));
    s.edit("test: a data set", |doc| {
        let set = DataSet::new(DataSetParts {
            id: 1,
            name: Arc::from("Zebra parts"),
            columns: vec![Column::new("Part", "_VisDM_Part")],
            rows: vec![Row { id: 1, values: vec![Some(Box::from("Zebra bolt"))].into_boxed_slice() }],
            key: Key::Columns(vec![Arc::from("Part")]),
            conflicts: vec![Conflict { row: 1, page: 1, shape: 1, kind: ConflictKind::RowDeleted }],
            ..DataSetParts::default()
        })
        .unwrap();
        doc.data_sets = Arc::new(DataSets::from_parts(vec![set], 2, Default::default()).unwrap());
        Ok(())
    })
    .unwrap();
    s
}

fn pane(w: &mut Window, word: &str) {
    run_command(w, "window.pane", json!({"pane": word, "shown": true}));
}

fn zoomed_in_pan_and_zoom(w: &mut Window) {
    pane(w, "pan_zoom");
    run_command(w, "view.zoom", json!({"percent": 137}));
}

fn a_comment_being_written(w: &mut Window) {
    pane(w, "comments");
    run_command(w, "window.newComment", json!({"id": 1}));
    type_text(w, "Zebra draft");
}

/// A connector with an end that is glued to nothing is an issue.
fn a_checked_diagram(w: &mut Window) {
    run_command(w, "connector.add", json!({"page": 1, "from": {"id": 1}, "to": {"x": 7.0, "y": 2.0}, "context": "tool"}));
    run_command(w, "window.checkDiagram", json!({}));
}

fn a_comparison(w: &mut Window) {
    let other = saved_drawing("every-pane");
    run_command(w, "window.compareDrawings", json!({"other": other}));
    std::fs::remove_file(other).unwrap();
}

fn external_data(w: &mut Window, dock: &str) {
    run_command(w, "window.externalData", json!({"shown": true, "dock": dock}));
}

fn a_sheet(w: &mut Window) {
    run_command(w, "window.shapesheet", json!({"of": "shape", "id": 1, "page": 1}));
}

/// Every text the last frame painted, and where.
fn painted(w: &Window) -> Vec<(String, Pos2)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Pos2)>) {
        match shape {
            egui::Shape::Text(t) => out.push((t.galley.text().to_owned(), t.pos)),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// The texts in the element `area`, or in the whole window. `None` when the element is not drawn.
fn texts_in(w: &Window, area: Option<&str>) -> Option<Vec<String>> {
    let rect = match area {
        Some(name) => Some(w.state().element(name)?.rect.expand(2.0)),
        None => None,
    };
    Some(painted(w).into_iter().filter(|(_, at)| rect.is_none_or(|rect| rect.contains(*at))).map(|(text, _)| text).collect())
}

/// What of `row.says` its area does not say, with what it says in its place.
fn unsaid(w: &Window, row: &Shows) -> Option<String> {
    let Some(texts) = texts_in(w, row.area) else { return Some("it is not drawn".to_owned()) };
    let missing: Vec<&str> = row.says.iter().copied().filter(|says| !texts.iter().any(|text| text.contains(says))).collect();
    (!missing.is_empty()).then(|| format!("it does not say {missing:?} but {texts:?}"))
}

/// What the window says of the zebras, on the screen and in its state. The list of the drawings names every drawing, so it is left out.
fn zebras_left(w: &Window, row: &Shows) -> Vec<String> {
    let mut state = w.state().window_state();
    state["drawings"] = Value::Null;
    let on_screen = painted(w).into_iter().map(|(text, _)| text).filter(|text| text.contains("Zebra"));
    let in_state =
        state.as_object().unwrap().iter().filter(|(_, value)| value.to_string().contains("Zebra")).map(|(key, _)| format!("the state's `{key}`"));
    let texts = texts_in(w, row.area).unwrap_or_default();
    let in_area = texts.into_iter().filter(|text| row.area.is_some() && row.says.iter().any(|says| text.contains(says)));
    on_screen.chain(in_state).chain(in_area).collect()
}

/// Puts a blank drawing in front of the one of `w` and the first one back, and says in `wrong` what `row` shows that it should not.
fn there_and_back(w: &mut Window, row: &Shows, wrong: &mut Vec<String>) {
    let name = row.name;
    if let Some(why) = unsaid(w, row) {
        wrong.push(format!("{name}, opened: {why}"));
        return;
    }
    let view = w.state().window_state()["views"]["active"].clone();
    w.state_mut().open_beside(landscape_session()).unwrap_or_else(|e| panic!("{name}: {e}"));
    // The first frame counts: what is wrong in it is what a person sees flash by.
    w.step();
    for (when, left) in [
        ("in the first frame", zebras_left(w, row)),
        ("at rest", {
            w.rest();
            zebras_left(w, row)
        }),
    ] {
        if !left.is_empty() {
            wrong.push(format!("{name}, the other drawing in front, {when}: {left:?}"));
        }
    }
    run_command(w, "window.showView", json!({"view": view}));
    if let Some(why) = unsaid(w, row) {
        wrong.push(format!("{name}, back again: {why}"));
    }
    if w.state().ui_panics() != 0 {
        wrong.push(format!("{name}: a panic was caught"));
    }
}

#[test]
fn nothing_read_of_one_drawing_shows_in_the_next() {
    let listed = |word: &str| ROWS.iter().any(|row| row.name == word) || OF_THE_WINDOW.contains(&word) || END_WITH_THE_DRAWING.contains(&word);
    let without: Vec<&str> = Pane::ALL.into_iter().map(Pane::word).filter(|word| !listed(word)).collect();
    assert!(without.is_empty(), "these panes have no row here: say what each shows of a drawing: {without:?}");
    let mut wrong = Vec::new();
    for row in ROWS {
        let mut w = edit_window_on(zebras(), SIZE);
        run_command(&mut w, "edit.select", json!({"ids": [1]}));
        (row.open)(&mut w);
        there_and_back(&mut w, row, &mut wrong);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The Help pane is the person's: the topic they read stays on when another drawing comes to the front.
#[test]
fn the_help_pane_stays_as_it_was() {
    let mut w = edit_window_on(zebras(), SIZE);
    run_command(&mut w, "window.help", json!({}));
    let before = texts_in(&w, Some("pane.help"));
    assert!(before.as_ref().is_some_and(|texts| texts.len() > 1), "{before:?}");
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
    assert_eq!(texts_in(&w, Some("pane.help")), before);
}

/// A name box closes when its drawing goes to the back, and the name goes to the drawing it was typed for.
#[test]
fn a_box_with_a_name_in_it_is_not_in_the_next_drawing() {
    let mut w = edit_window_on(landscape_session(), SIZE);
    let tab = w.state().element("page-tab.1").unwrap().rect.center();
    crate::features::org::org_families::right_click(&mut w, tab);
    press(&mut w, "page-menu.Rename");
    w.rest();
    type_text(&mut w, "Zebra page");
    assert!(w.state().element("page-tab.rename").is_some());
    let first = w.state().window_state()["views"]["active"].clone();
    w.state_mut().open_beside(landscape_session()).unwrap();
    w.rest();
    let name = |w: &Window| w.state().session().document().unwrap().pages.get(0).unwrap().name.to_string();
    assert!(w.state().element("page-tab.rename").is_none());
    assert_ne!(name(&w), "Zebra page", "the other drawing's first page has the same ID");
    run_command(&mut w, "window.showView", json!({"view": first}));
    assert_eq!(name(&w), "Zebra page");
    assert!(w.state().element("page-tab.rename").is_none(), "and the box does not come back");
}
