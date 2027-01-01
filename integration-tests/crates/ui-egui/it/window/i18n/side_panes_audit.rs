//! The other panes, and the titles and tabs of all of them, in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`, so that a word
//! painted or said without its marks was written outside the lookup. What stays as it is: the names of shapes, pages, layers, styles and masters, the values a person
//! typed, and the words of the engine's rules and checks.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::{Master, Section, Shape, ShapeList, Sheet, alt_text};
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DiacraftApp, Pane};
use egui::accesskit::Role;
use egui::{Key, Modifiers, Pos2, Rect, pos2, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use super::audit::{Audit, WIDE, escape, judged, new_texts, new_texts_at, painted, pseudo_window, right_click, words_of};
use crate::edit::text::editing::key;
use crate::files::fixture;
use crate::support::{Rest, TempDir, Window, elements_named, fast_window, move_to, press, run_command};

/// A window so narrow that the dock is at its narrowest, 200 points.
const SLIM: [f32; 2] = [440.0, 800.0];
/// The words of the fields' labels, values and items, which the drawing holds, and the two words of a boolean, which are formula values.
const FIELD_WORDS: [&str; 10] = ["Owner", "Qty", "Pick", "Done", "Tag", "Ann", "Red", "Green", "TRUE", "FALSE"];

/// The rect of the element called `name`, which is drawn.
fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The words painted inside `area`.
fn texts_in(w: &Window, area: Rect) -> Vec<String> {
    words_of(painted(w).into_iter().filter(|(_, at)| area.expand(1.0).contains(*at)).collect())
}

/// The names a screen reader is given by the controls whose middle is inside `area`.
fn names_in(w: &Window, area: Rect) -> Vec<String> {
    w.query_all(By::new().predicate(|node| node.bounding_box().is_some()))
        .filter(|node| area.expand(1.0).contains(node.rect().center()))
        .filter_map(|node| node.accesskit_node().label().map(|l| l.to_string()))
        .collect()
}

/// The names a screen reader is given by the controls that fill `rect`.
fn names_at(w: &Window, rect: Rect) -> Vec<String> {
    w.query_all(By::new().predicate(|node| node.bounding_box().is_some()))
        .filter(|node| node.rect().center().distance(rect.center()) < 1.0)
        .filter_map(|node| node.accesskit_node().label().map(|l| l.to_string()))
        .collect()
}

/// The names the drawing holds, which the window shows as they are.
fn document_names(w: &Window) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let Some(doc) = w.state().session().document() else { return names };
    for page in doc.pages.iter() {
        names.insert(page.name.to_string());
        for shape in page.shapes.iter() {
            names.insert(format!("Sheet.{}", shape.id));
            names.extend([&shape.name, &shape.name_u].into_iter().flatten().map(|n| n.to_string()));
        }
    }
    for style in doc.styles.iter() {
        names.insert(format!("Style.{}", style.id));
        names.extend([&style.name, &style.name_u].into_iter().flatten().map(|n| n.to_string()));
    }
    for master in doc.masters.iter() {
        names.insert(format!("Master.{}", master.id));
        names.extend([&master.name, &master.name_u].into_iter().flatten().map(|n| n.to_string()));
    }
    names
}

/// An audit that lets through the drawing's names and `more`.
fn audit_of(w: &Window, more: &[&str]) -> Audit {
    let mut audit = Audit::new();
    audit.exempt.extend(document_names(w));
    audit.exempt.extend(more.iter().map(|s| (*s).to_owned()));
    audit
}

/// Judges what the dock shows and says.
fn judge_dock(w: &Window, audit: &mut Audit, at: &str) {
    let dock = rect_of(w, "panes");
    audit.judge(&texts_in(w, dock), at);
    audit.judge(&names_in(w, dock), &format!("names, {at}"));
}

/// Rests the pointer on the element called `name`. → the words that appear.
fn tip_words(w: &mut Window, name: &str) -> Vec<String> {
    let before = painted(w);
    let at = rect_of(w, name).center();
    move_to(w, at);
    for _ in 0..8 {
        w.step();
    }
    let shown = new_texts(w, &before);
    let far = w.ctx.content_rect().right_bottom() - vec2(2.0, 2.0);
    move_to(w, far);
    w.step();
    w.step();
    shown
}

fn judge_tip(w: &mut Window, audit: &mut Audit, name: &str) {
    let shown = tip_words(w, name);
    audit.judge(&shown, &format!("tip of {name}"));
}

/// Judges the rows of the open menu whose names begin with `prefix`: the words painted in them since `before`, and their names.
fn judge_rows(w: &Window, audit: &mut Audit, before: &[(String, Pos2)], prefix: &str) {
    let rows = elements_named(w, prefix);
    assert!(!rows.is_empty(), "no menu row named {prefix}");
    let shown = new_texts_at(w, before);
    for (name, rect, _) in rows {
        let inside = words_of(shown.iter().filter(|(_, at)| rect.contains(*at)).cloned().collect());
        audit.judge(&inside, &name);
        audit.judge(&names_at(w, rect), &name);
    }
}

/// Opens the menu of the button called `name`, judges its rows that begin with `prefix`, and closes it.
fn judge_menu(w: &mut Window, audit: &mut Audit, name: &str, prefix: &str) {
    let before = painted(w);
    press(w, name);
    w.rest();
    judge_rows(w, audit, &before, prefix);
    escape(w);
    w.rest();
}

/// Right-clicks at `at`, judges the rows of the menu that begin with `prefix`, and closes it.
fn judge_context_menu(w: &mut Window, audit: &mut Audit, at: Pos2, prefix: &str) {
    let before = painted(w);
    right_click(w, at);
    w.rest();
    judge_rows(w, audit, &before, prefix);
    escape(w);
    w.rest();
}

/// Opens the drop-down of the element called `name`, judges what it shows that was not shown before, and closes it.
fn judge_list(w: &mut Window, audit: &mut Audit, name: &str) {
    let before = painted(w);
    press(w, name);
    w.rest();
    let shown = new_texts(w, &before);
    assert!(!shown.is_empty(), "{name} opened nothing");
    audit.judge(&shown, name);
    escape(w);
    w.rest();
}

/// The ids of the shapes of the first page.
fn shape_ids(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect()
}

fn open(w: &mut Window, pane: &str) {
    run_command(w, "window.pane", json!({"pane": pane, "shown": true}));
}

fn close(w: &mut Window, pane: &str) {
    run_command(w, "window.pane", json!({"pane": pane, "shown": false}));
}

// ------------------------------------------------------------------------------------------------------------------ titles, tabs and menus of every pane

#[test]
fn the_titles_tabs_buttons_and_menus_of_every_pane_are_looked_up() {
    let mut w = pseudo_window(WIDE);
    let mut audit = audit_of(&w, &[]);
    for pane in Pane::ALL {
        let word = pane.word();
        let other = if pane == Pane::Issues { Pane::PanZoom } else { Pane::Issues }.word();
        // The Master Explorer is open only while a master's window is in front.
        if word == "master_explorer" {
            let made = w.state_mut().execute("master.new", &json!({})).unwrap();
            run_command(&mut w, "master.edit", json!({"master": made["id"]}));
            audit.exempt.extend(document_names(&w));
        }
        run_command(&mut w, "window.paneDock", json!({"pane": other}));
        run_command(&mut w, "window.paneDock", json!({"pane": word}));
        for part in ["title", "menu", "close"] {
            let name = format!("pane.{word}.{part}");
            let area = rect_of(&w, &name);
            audit.judge(&texts_in(&w, area), &name);
            audit.judge(&names_at(&w, area), &name);
        }
        judge_tip(&mut w, &mut audit, &format!("pane.{word}.menu"));
        judge_tip(&mut w, &mut audit, &format!("pane.{word}.close"));
        // Two spaces: the rows that share and move are there.
        judge_menu(&mut w, &mut audit, &format!("pane.{word}.menu"), "pane.menu.");
        run_command(&mut w, "window.paneDock", json!({"pane": word, "with": other}));
        for tab in [word, other] {
            let name = format!("pane.tab.{tab}");
            let area = rect_of(&w, &name);
            audit.judge(&texts_in(&w, area), &name);
            audit.judge(&names_at(&w, area), &name);
        }
        if pane != Pane::Help {
            run_command(&mut w, "window.paneFloat", json!({"pane": word, "floating": true}));
            let area = rect_of(&w, &format!("pane.{word}"));
            audit.judge(&names_at(&w, area), &format!("the floating window of {word}"));
            judge_menu(&mut w, &mut audit, &format!("pane.{word}.menu"), "pane.menu.");
            run_command(&mut w, "window.paneFloat", json!({"pane": word, "floating": false}));
        }
        close(&mut w, word);
        close(&mut w, other);
    }
    judged(audit);
    run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "floating": true}));
    assert!(w.query_all_by_label("Shapes window").next().is_none(), "the floating Shapes window is named in the lookup");
}

#[test]
fn the_strip_of_the_external_data_window_is_looked_up() {
    let mut w = pseudo_window(WIDE);
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    let mut audit = audit_of(&w, &[]);
    for name in ["externaldata.title", "externaldata.menu", "externaldata.close"] {
        let area = rect_of(&w, name);
        audit.judge(&texts_in(&w, area), name);
        audit.judge(&names_at(&w, area), name);
    }
    judge_tip(&mut w, &mut audit, "externaldata.menu");
    judge_tip(&mut w, &mut audit, "externaldata.close");
    judged(audit);
}

// ------------------------------------------------------------------------------------------------------------------------------------------ Shape Data

/// A window with two rectangles: the first holds a field of each kind of editor, the second none.
fn fields_window(size: [f32; 2]) -> (Window, [u32; 2]) {
    let mut w = pseudo_window(size);
    let ids = shape_ids(&w);
    let ids = [ids[0], ids[1]];
    let fields = json!([
        {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"},
        {"label": "Qty", "name": "Qty", "type": "number", "value": 2},
        {"label": "Pick", "name": "Pick", "type": "fixed_list", "format": "Red;Green"},
        {"label": "Done", "name": "Done", "type": "boolean"},
        {"label": "Tag", "name": "Tag", "type": "variable_list", "format": "Red;Green"},
    ]);
    run_command(&mut w, "shapedata.define", json!({"id": ids[0], "fields": fields}));
    (w, ids)
}

#[test]
fn the_shape_data_window_is_looked_up_with_fields_and_without() {
    let (mut w, [first, second]) = fields_window(WIDE);
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    open(&mut w, "shape_data");
    assert!(w.state().element("pane.data.Tag").is_some(), "the fields are listed");
    let mut audit = audit_of(&w, &FIELD_WORDS);
    judge_dock(&w, &mut audit, "fields");
    for combo in ["pane.data.Pick", "pane.data.Done", "pane.data.Tag"] {
        judge_list(&mut w, &mut audit, combo);
    }
    // The menu of the room under the fields.
    let below = rect_of(&w, "pane.shape_data.define").center() + vec2(0.0, 40.0);
    judge_context_menu(&mut w, &mut audit, below, "pane.shape_data.menu.");
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    judge_dock(&w, &mut audit, "two shapes");
    run_command(&mut w, "edit.select", json!({"ids": [second]}));
    judge_dock(&w, &mut audit, "a shape with no field");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    judge_dock(&w, &mut audit, "the page");
    judged(audit);
}

#[test]
fn the_shape_data_window_of_guides_is_looked_up() {
    let mut w = pseudo_window(WIDE);
    let point = w.state_mut().execute("guide.add", &json!({"page": 1, "x": 2.0, "y": 6.0})).unwrap_or_else(|e| panic!("guide.add: {e}"));
    let point = u32::try_from(point["id"].as_u64().unwrap()).unwrap();
    run_command(&mut w, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 8.0}));
    open(&mut w, "shape_data");
    let mut audit = audit_of(&w, &[]);
    run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
    judge_dock(&w, &mut audit, "two guides");
    run_command(&mut w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
    judge_dock(&w, &mut audit, "shapes and guides");
    run_command(&mut w, "window.explorerPick", json!({"id": point, "page": 1}));
    assert_eq!(w.state().selected_guide_ids(), [point], "the guide point is selected");
    judge_dock(&w, &mut audit, "a guide point");
    judged(audit);
}

// ---------------------------------------------------------------------------------------------------------------------------------------------- Issues

/// A Basic Flowchart with shapes whose connectors are not all glued, so that a check lists issues with fixes. → the window.
fn flowchart() -> Window {
    let mut w = pseudo_window(WIDE);
    run_command(&mut w, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let page = w.state().session().document().unwrap().first_foreground_page().expect("a page").id;
    let drop = |w: &mut Window, master: &str, x: f64, y: f64| {
        let params = json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": y});
        let made = w.state_mut().execute("shape.drop", &params).unwrap_or_else(|e| panic!("shape.drop {master}: {e}"));
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let start = drop(&mut w, "Start/End", 2.0, 6.0);
    let process = drop(&mut w, "Process", 2.0, 4.0);
    drop(&mut w, "Start/End", 7.0, 6.0);
    run_command(&mut w, "connector.add", json!({"page": page, "from": {"id": start}, "to": {"id": process}, "context": "tool"}));
    run_command(&mut w, "connector.add", json!({"page": page, "from": {"id": process}, "to": {"x": 5.0, "y": 1.0}, "context": "tool"}));
    w
}

/// The issues the drawing holds, and the words of the engine's rules, which the pane shows as they are.
fn rule_words(w: &mut Window) -> (Vec<Value>, BTreeSet<String>) {
    let answer = w.state_mut().execute("process.issues", &json!({})).unwrap();
    let issues = answer["issues"].as_array().unwrap().clone();
    let mut words = BTreeSet::new();
    for issue in &issues {
        let text = |key: &str| issue[key].as_str().unwrap_or_default().to_owned();
        words.extend([text("description"), text("category"), text("note"), format!("{} ({})", text("description"), text("note"))]);
    }
    (issues, words)
}

#[test]
fn the_issues_pane_is_looked_up_with_issues() {
    let mut w = flowchart();
    run_command(&mut w, "window.checkDiagram", json!({}));
    let (issues, words) = rule_words(&mut w);
    let fixable = issues.iter().find(|i| i["fix"].is_object()).and_then(|i| i["id"].as_u64()).expect("an issue with a fix");
    let mut audit = audit_of(&w, &[]);
    audit.exempt.extend(words);
    judge_dock(&w, &mut audit, "the list");
    press(&mut w, &format!("issues.row.{fixable}"));
    w.rest();
    assert!(w.state().element("issues.fix").is_some(), "the row selected has its fix");
    judge_dock(&w, &mut audit, "a row selected");
    let row = rect_of(&w, &format!("issues.row.{fixable}")).center();
    judge_context_menu(&mut w, &mut audit, row, "issues.menu.");
    // An ignored issue, listed: its column and the other menu rows.
    run_command(&mut w, "process.ignore_issue", json!({"issue": fixable}));
    run_command(&mut w, "process.show_ignored", json!({"on": true}));
    judge_dock(&w, &mut audit, "ignored issues shown");
    let row = rect_of(&w, &format!("issues.row.{fixable}")).center();
    judge_context_menu(&mut w, &mut audit, row, "issues.menu.");
    judged(audit);
}

#[test]
fn the_issues_pane_and_the_box_of_no_issue_are_looked_up() {
    let mut w = pseudo_window(WIDE);
    // A blank drawing, which breaks no rule.
    run_command(&mut w, "file.new", json!({}));
    open(&mut w, "issues");
    let mut audit = audit_of(&w, &[]);
    judge_dock(&w, &mut audit, "not checked yet");
    let before = painted(&w);
    run_command(&mut w, "window.checkDiagram", json!({}));
    assert!(w.state().element("issues.none.ok").is_some(), "the box has OK");
    audit.judge(&new_texts(&w, &before), "the box of no issue");
    let ok = rect_of(&w, "issues.none.ok");
    audit.judge(&names_at(&w, ok), "issues.none.ok");
    press(&mut w, "issues.none.ok");
    w.rest();
    judge_dock(&w, &mut audit, "checked, no issue");
    judged(audit);
}

// ----------------------------------------------------------------------------------------------------------------------------------------- Accessibility

/// The words of the engine's check, alone and as the pane joins them: the rules' titles and advice, the items' names and the messages.
fn check_words(w: &mut Window) -> BTreeSet<String> {
    let answer = w.state_mut().execute("review.check_accessibility", &json!({})).unwrap();
    let pages: Vec<(u64, String)> = w.state().session().document().unwrap().pages.iter().map(|p| (u64::from(p.id), p.name.to_string())).collect();
    let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_owned();
    let mut words = BTreeSet::new();
    for rule in answer["rules"].as_array().unwrap() {
        words.extend([text(rule, "title"), text(rule, "advice"), format!("{} ({})", text(rule, "title"), rule["count"])]);
    }
    for finding in answer["findings"].as_array().unwrap() {
        let name = text(finding, "name");
        let page = pages.iter().find(|p| Some(p.0) == finding["page"].as_u64()).map(|p| p.1.clone()).unwrap_or_default();
        words.extend([format!("{name} ({page})"), name, text(finding, "message")]);
    }
    words.extend(answer["notes"].as_array().into_iter().flatten().filter_map(|n| n.as_str().map(str::to_owned)));
    words
}

#[test]
fn the_accessibility_pane_is_looked_up_with_findings_and_without() {
    let mut w = pseudo_window(WIDE);
    let ids = shape_ids(&w);
    let links = json!([{"address": "https://example.com"}]);
    run_command(&mut w, "hyperlink.add", json!({"ids": [ids[0]], "page": 1, "links": links}));
    open(&mut w, "accessibility");
    let words = check_words(&mut w);
    let mut audit = audit_of(&w, &[]);
    audit.exempt.extend(words);
    judge_dock(&w, &mut audit, "the findings");
    let items: Vec<String> = elements_named(&w, "accessibility.item.").into_iter().map(|e| e.0).collect();
    assert!(items.len() >= 4, "findings of the shapes and of the page: {items:?}");
    for item in &items {
        press(&mut w, item);
        w.rest();
        judge_dock(&w, &mut audit, item);
    }
    // Nothing left to find.
    run_command(&mut w, "hyperlink.set", json!({"id": ids[0], "links": []}));
    for id in ids {
        run_command(&mut w, "shape.alt_text", json!({"id": id, "title": "Box", "description": "A box"}));
    }
    run_command(&mut w, "page.alt_text", json!({"page": 1, "title": "Boxes"}));
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Overview"}));
    let state = w.state().window_state()["accessibility"].clone();
    assert_eq!((state["errors"].as_u64(), state["warnings"].as_u64()), (Some(0), Some(0)), "{state}");
    audit.exempt.insert("Overview".to_owned());
    judge_dock(&w, &mut audit, "no finding");
    judged(audit);
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ Alt Text

/// Judges what the Alt Text tab shows and says below the tabs of the pane, which are not this part's.
fn judge_alt(w: &Window, audit: &mut Audit, at: &str) {
    let dock = rect_of(w, "panes");
    let top = rect_of(w, "pane.format.tab.alt_text").bottom() + 1.0;
    let area = Rect::from_min_max(pos2(dock.left(), top), dock.max);
    audit.judge(&texts_in(w, area), at);
    audit.judge(&names_in(w, area), &format!("names, {at}"));
}

#[test]
fn the_alt_text_tab_is_looked_up_in_every_state() {
    let mut w = pseudo_window(WIDE);
    let [first, second] = [shape_ids(&w)[0], shape_ids(&w)[1]];
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    run_command(&mut w, "format.options", json!({"tab": "Alt Text"}));
    let long = "d".repeat(300);
    let cut = "d".repeat(255);
    let guard = "GUARD(\"Long note\")";
    let mut audit = audit_of(&w, &["Pump", "Tank", "Long note", guard, &cut]);
    judge_alt(&w, &mut audit, "one shape");
    run_command(&mut w, "shape.alt_text", json!({"id": first, "title": "Pump", "description": long}));
    judge_alt(&w, &mut audit, "a long text");
    run_command(&mut w, "sheet.set_cell", json!({"id": first, "page": 1, "cell": "User.visAltDescription.Value", "formula": guard}));
    judge_alt(&w, &mut audit, "a protected text");
    run_command(&mut w, "shape.alt_text", json!({"id": second, "title": "Tank"}));
    run_command(&mut w, "edit.select", json!({"ids": [first, second]}));
    judge_alt(&w, &mut audit, "two shapes that differ");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    judge_alt(&w, &mut audit, "nothing selected");
    // More shapes than one step writes to.
    for n in 0..255 {
        let params = json!({"master": "rectangle", "page": 1, "x": 1.0 + f64::from(n % 8), "y": 5.0});
        w.state_mut().execute("shape.drop", &params).unwrap_or_else(|e| panic!("shape.drop: {e}"));
    }
    run_command(&mut w, "edit.selectAll", json!({}));
    judge_alt(&w, &mut audit, "too many shapes");
    judged(audit);
}

/// A drawing whose master 7 has the title "Valve" and the description "Handle", with one instance of it selected and the Alt Text tab open, in the pseudo language.
fn instance_window() -> (Window, u32) {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session
        .edit("test: a master with alt text", |d| {
            let mut section = Section::new("User", None);
            section.rows.push(Arc::new(alt_text::standard_row(alt_text::TITLE_ROW, "Valve")));
            section.rows.push(Arc::new(alt_text::standard_row(alt_text::DESCRIPTION_ROW, "Handle")));
            let mut shape = Shape::new(1);
            Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
            let master = Master {
                id: 7,
                name: Some(Arc::from("Valve")),
                shapes: ShapeList::from_vec(vec![Arc::new(shape)]),
                sheet: Arc::new(Sheet::default()),
                ..Master::default()
            };
            d.add_master(master).unwrap();
            Ok(())
        })
        .unwrap();
    let dropped = session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap();
    let id = u32::try_from(dropped["id"].as_u64().unwrap()).unwrap();
    session
        .edit("test: an instance", |d| {
            let found = d.find_shape(diacraft_engine::doc::Owner::Page(1), id).unwrap();
            let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
            let shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(found.path[0]).unwrap()).unwrap());
            shape.master = Some(7);
            Arc::make_mut(&mut shape.sheet).sections.retain(|s| s.name.as_str() != "User");
            Ok(())
        })
        .unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "window.displayLanguage", json!({"code": "pseudo"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    run_command(&mut w, "format.options", json!({"tab": "Alt Text"}));
    (w, id)
}

#[test]
fn the_alt_text_tab_is_looked_up_for_texts_of_a_master() {
    let (mut w, id) = instance_window();
    let mut audit = audit_of(&w, &["Valve", "Handle", "Mine"]);
    judge_alt(&w, &mut audit, "inherited");
    run_command(&mut w, "shape.alt_text", json!({"id": id, "title": "Mine", "description": "Mine"}));
    assert!(w.state().element("pane.alttext.title.inherit").is_some(), "the master's text can be taken back");
    judge_alt(&w, &mut audit, "texts of its own over the master's");
    judged(audit);
}

// ------------------------------------------------------------------------------------------------------------------------------------- Drawing Explorer

#[test]
fn the_drawing_explorer_is_looked_up_with_every_folder_open() {
    let mut w = pseudo_window(WIDE);
    run_command(&mut w, "page.add", json!({"background": true, "name": "Backdrop"}));
    run_command(&mut w, "layer.add", json!({"page": 1, "name": "Held"}));
    open(&mut w, "drawing_explorer");
    for params in [
        json!({"branch": "page", "page": 1, "open": true}),
        json!({"branch": "shapes", "page": 1, "open": true}),
        json!({"branch": "layers", "page": 1, "open": true}),
        json!({"branch": "styles", "open": true}),
        json!({"branch": "masters", "open": true}),
    ] {
        run_command(&mut w, "window.explorerBranch", params);
    }
    let mut audit = audit_of(&w, &["Held", "Backdrop"]);
    judge_dock(&w, &mut audit, "the tree");
    let page = rect_of(&w, "explorer.page.1").center();
    judge_context_menu(&mut w, &mut audit, page, "explorer.menu.");
    run_command(&mut w, "window.explorerRename", json!({"of": "page", "id": 1}));
    judge_dock(&w, &mut audit, "the name box");
    key(&mut w, Key::Escape, Modifiers::NONE);
    // F2 on a folder says why there is no name box.
    press(&mut w, "explorer.shapes.1");
    w.rest();
    key(&mut w, Key::F2, Modifiers::NONE);
    w.rest();
    let notice = w.state().notice().map(str::to_owned).expect("F2 on a folder says something");
    audit.judge(&[notice], "F2 on a folder");
    judged(audit);
}

// ------------------------------------------------------------------------------------------------------------------------------------------- Pan & Zoom

#[test]
fn pan_and_zoom_is_looked_up() {
    let mut w = pseudo_window(WIDE);
    open(&mut w, "pan_zoom");
    let mut audit = audit_of(&w, &[]);
    judge_dock(&w, &mut audit, "the pane");
    let slider = rect_of(&w, "pane.pan_zoom.slider").center();
    let value = w
        .query_all(By::new().role(Role::Slider))
        .find(|node| node.rect().center().distance(slider) < 1.0)
        .and_then(|node| node.accesskit_node().value().map(|v| v.to_string()))
        .expect("the slider has a value");
    audit.judge(&[value], "the slider's value");
    judge_tip(&mut w, &mut audit, "pane.pan_zoom.slider");
    judged(audit);
}

#[test]
fn the_note_under_a_picture_of_outlines_is_looked_up() {
    let dir = TempDir::new("i18n-thumb");
    let path = fixture::write(dir.path(), "big.vsdx", &fixture::detailed_vsdx(3_000, 100));
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    run_command(&mut w, "window.displayLanguage", json!({"code": "pseudo"}));
    let all: Vec<u32> = (1..=3_000).collect();
    w.state_mut().select(&all);
    open(&mut w, "pan_zoom");
    let mut audit = audit_of(&w, &[]);
    let note = rect_of(&w, "pane.pan_zoom.note");
    let said = texts_in(&w, note);
    assert!(!said.is_empty(), "the note is painted");
    audit.judge(&said, "the note");
    judged(audit);
}

// -------------------------------------------------------------------------------------------------------------------------------------- no drawing open

#[test]
fn a_pane_left_open_with_no_drawing_says_so_in_the_lookup() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), WIDE);
    w.rest();
    run_command(&mut w, "window.displayLanguage", json!({"code": "pseudo"}));
    for pane in ["drawing_explorer", "pan_zoom", "issues", "accessibility"] {
        open(&mut w, pane);
    }
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Close");
    w.rest();
    run_command(&mut w, "window.backstage", json!({"page": "close"}));
    assert!(w.state().session().document().is_none(), "no drawing is open");
    let mut audit = Audit::new();
    judge_dock(&w, &mut audit, "no drawing");
    judged(audit);
}

// ------------------------------------------------------------------------------------------------------------------------------------ the narrowest dock

/// Every control whose name begins with one of `prefixes` lies inside the dock, from side to side.
fn inside_the_dock(w: &Window, prefixes: &[&str]) {
    let dock = rect_of(w, "panes");
    for prefix in prefixes {
        let found = elements_named(w, prefix);
        assert!(!found.is_empty(), "no control named {prefix}");
        for (name, rect, _) in found {
            assert!(rect.left() >= dock.left() - 0.5 && rect.right() <= dock.right() + 0.5, "{name} at {rect:?} is outside the dock {dock:?}");
        }
    }
}

/// The words painted in the element `name` are looked up and cut with an ellipsis, and the pointer on it shows them whole.
fn cut_with_a_tip(w: &mut Window, name: &str, begins: &str) {
    let area = rect_of(w, name);
    let shown = texts_in(w, area);
    assert!(shown.iter().any(|t| t.starts_with(begins) && t.ends_with('\u{2026}')), "{name} is cut: {shown:?}");
    let said = tip_words(w, name);
    assert!(said.iter().any(|t| t.starts_with(begins) && t.ends_with('⟧')), "{name}'s tip is whole: {said:?}");
}

#[test]
fn at_the_narrowest_dock_titles_and_tabs_are_cut_with_tips_and_no_control_is_pushed_out() {
    let (mut w, [first, _]) = fields_window(SLIM);
    run_command(&mut w, "edit.select", json!({"ids": [first]}));
    open(&mut w, "shape_data");
    let dock = rect_of(&w, "panes");
    assert!((dock.width() - 200.0).abs() < 2.0, "the dock is at its narrowest: {dock:?}");
    inside_the_dock(&w, &["pane.data.", "pane.shape_data."]);
    cut_with_a_tip(&mut w, "pane.shape_data.title", "⟦Shape Data");
    run_command(&mut w, "window.paneDock", json!({"pane": "accessibility", "with": "shape_data"}));
    cut_with_a_tip(&mut w, "pane.tab.accessibility", "⟦");
    inside_the_dock(&w, &["accessibility.", "pane.tab."]);
    press(&mut w, "accessibility.item.0");
    w.rest();
    inside_the_dock(&w, &["accessibility.fix"]);
    run_command(&mut w, "format.options", json!({"tab": "Alt Text"}));
    inside_the_dock(&w, &["pane.alttext."]);
}

// ---------------------------------------------------------------------------------------------------------------------------------- a real catalog

/// What the live region of the panes says.
fn said(w: &Window) -> Vec<String> {
    w.query_all(By::new().role(Role::Status))
        .filter(|node| node.accesskit_node().author_id() == Some("window.panes"))
        .filter_map(|node| node.accesskit_node().label().map(|l| l.to_string()))
        .collect()
}

#[test]
fn a_catalogs_words_are_the_explorers_and_the_news_of_the_panes() {
    let rows = concat!(
        "ribbon\tDrawing Explorer\tZeichnungs-Explorer\n",
        "\tForeground Pages\tVordergrundseiten\n",
        "ribbon\tShapes\tFormen\n",
        "\t{pane} pane open\tBereich {pane} offen\n",
    );
    install(Catalogs::from_owned("de", rows));
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    open(&mut w, "drawing_explorer");
    run_command(&mut w, "window.explorerBranch", json!({"branch": "page", "page": 1, "open": true}));
    assert!(words_of(painted(&w)).iter().any(|t| t == "Foreground Pages (1)"), "English first");
    // The tree is on the screen as the language is chosen: its captions change with it.
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    let shown = words_of(painted(&w));
    for words in ["Zeichnungs-Explorer", "Vordergrundseiten (1)", "Formen"] {
        assert!(shown.iter().any(|t| t == words), "{words}: {shown:?}");
    }
    close(&mut w, "drawing_explorer");
    open(&mut w, "drawing_explorer");
    assert_eq!(said(&w), ["Bereich Zeichnungs-Explorer offen"]);
}
