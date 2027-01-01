//! The External Data window, the Shape Data Sets pane and the Data Graphic Fields pane in the pseudo language, which writes every text it looks up between `⟦` and
//! `⟧`, so that a word drawn without its marks was written outside the lookup. The words a screen reader says are judged with the words painted. The names of data
//! sets, columns, rows, shape data fields and sets are the drawing's own, and those of calendars and languages the engine's.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::data_units::{DURATION_UNITS, NUMBER_UNITS};
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, NewDataSet, Source, SourceKind};
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect, Shape, pos2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use super::audit::{Audit, escape, frames, judged, new_texts, painted, right_click, words_of};
use crate::edit::text::editing::{at, hold, key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, button, click, elements_named, move_to, run_command, stepped_window};

/// The window the External Data window is audited in.
const SIZE: [f32; 2] = [1400.0, 1000.0];
/// A window as narrow as a right-hand dock of the least width takes.
const NARROWEST: [f32; 2] = [440.0, 900.0];
/// The width of the strip of the window below the drawing, whose title and buttons another part draws.
const STRIP: f32 = 24.0;

/// A catalog of a few words of these panes: a widget name, a count, two row menu entries (one far longer than its menu), a header menu row and the sort words.
const CATALOG: &str = "\tWidth of {name}\tBreite von {name}\n\
    @plural\tLinked to {n} shape|Linked to {n} shapes\tMit {n} Shape verknüpft|Mit {n} Shapes verknüpft\n\
    ribbon\tSelect All\tAlle Zeilen dieser sehr langen Datentabelle ganz und gar vollständig auswählen\n\
    ribbon\tData Graphic Fields\tDatengrafikfelder\n\
    \tArrange by\tSortieren nach\n\
    \tOriginal Order\tUrsprüngliche Reihenfolge\n\
    \tDock at Right\tRechts neben dem Zeichenblatt der Zeichnung andocken\n\
    \tShape data sets in document\tFormdatensätze im Dokument\n\
    \tAdd...\tHinzufügen...\n";

// ---- the drawing -------------------------------------------------------------------------------------------------------------------------

fn cells(texts: &[&str]) -> Vec<Option<Box<str>>> {
    texts.iter().map(|t| (!t.is_empty()).then(|| Box::from(*t))).collect()
}

fn column(name: &str, kind: ColumnType) -> Column {
    Column::new(name, format!("_VisDM_{name}")).of_type(kind)
}

fn table(name: &str, columns: Vec<Column>, rows: Vec<Vec<Option<Box<str>>>>) -> NewDataSet {
    NewDataSet { name: name.to_owned(), source: None, columns, rows, key: RowKey::RowOrder, time_refreshed: None }
}

/// Parts, read from a text file: the text column Part, the number column Qty and three rows.
fn parts() -> NewDataSet {
    let source = Source {
        kind: SourceKind::Csv,
        path: Arc::from("/home/ada/data/parts.csv"),
        selection: None,
        named_range: false,
        headers: true,
        delimiter: Some(','),
        encoding: None,
        columns_kept: None,
        rows_left_out: Vec::new(),
    };
    let columns = vec![column("Part", ColumnType::String), column("Qty", ColumnType::Number)];
    let rows = vec![cells(&["Bolt", "12"]), cells(&["Nut", "40"]), cells(&["Washer", "7"])];
    NewDataSet { source: Some(source), time_refreshed: Some(Arc::from("2026-12-11T08:30:00")), ..table("Parts", columns, rows) }
}

/// A second data set, read from no file.
fn bins() -> NewDataSet {
    table("Bins", vec![column("Bin", ColumnType::String)], vec![cells(&["North"])])
}

fn drawing(sets: Vec<NewDataSet>) -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    for new in sets {
        s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap();
    }
    s
}

/// A rectangle dropped on page 1 with its middle at (`x`, `y`), and its id.
fn dropped(s: &mut Session, x: f64, y: f64) -> u32 {
    let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// Parts and Bins, with the first row of Parts linked to one shape and the second to two.
fn linked_drawing() -> Session {
    let mut s = drawing(vec![parts(), bins()]);
    let a = dropped(&mut s, 2.0, 6.0);
    let b = dropped(&mut s, 5.0, 6.0);
    let c = dropped(&mut s, 8.0, 6.0);
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": [a]})).unwrap();
    s.execute("data.link", &json!({"set": 1, "row": 2, "shapes": [b, c]})).unwrap();
    s
}

// ---- the window --------------------------------------------------------------------------------------------------------------------------

/// A window on `session` of `size`, in the language `code`.
fn window_in(session: Session, size: [f32; 2], code: &str) -> Window {
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = stepped_window(app, size, 0.25);
    frames(&mut w, 3);
    run_command(&mut w, "window.displayLanguage", json!({"code": code}));
    w
}

/// A window on `session` in the pseudo language, with the External Data window open below the drawing.
fn data_window(session: Session) -> Window {
    let mut w = window_in(session, SIZE, "pseudo");
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w
}

/// Exempt: the names of the drawing, the file's path and the tip of a dialog's Help button, which another part draws.
fn data_audit() -> Audit {
    let mut audit = Audit::new();
    let own = ["Parts", "Bins", "Part", "Qty", "Bin", "Bolt", "Nut", "Washer", "North", "/home/ada/data/parts.csv"];
    // The tab of the page is the drawing's own as well. It lies under the menu of the window below the drawing.
    let other = ["Help (F1)", "Page-1"];
    audit.exempt.extend(own.into_iter().chain(other).map(str::to_owned));
    audit
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The rectangle around every control whose name begins with `prefix`.
fn around(w: &Window, prefix: &str) -> Rect {
    let found = elements_named(w, prefix);
    assert!(!found.is_empty(), "no control named {prefix}");
    found.iter().fold(Rect::NOTHING, |all, (_, rect, _)| all.union(*rect))
}

fn click_on(w: &mut Window, name: &str) {
    let to = rect_of(w, name).center();
    click(w, to);
    w.rest();
}

/// Puts `text` in the box `name` in place of what it holds.
fn type_into(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    if text.is_empty() {
        key(w, Key::Backspace, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

/// The pointer out of the way, over the page.
fn rest_the_pointer(w: &mut Window) {
    let width = w.ctx.content_rect().width();
    move_to(w, pos2(width / 2.0, 300.0));
    frames(w, 3);
}

/// The body of the External Data window: where the grid and tabs are.
fn data_body(w: &Window) -> Rect {
    let whole = rect_of(w, "externaldata");
    let below = w.state().window_state()["externalData"]["dock"] == "bottom";
    Rect::from_min_max(pos2(whole.left() + if below { STRIP } else { 0.0 }, whole.top()), whole.max)
}

/// The body of the pane `word` at the right: under its header, whose title and buttons another part draws.
fn pane_body(w: &Window, word: &str) -> Rect {
    let whole = rect_of(w, &format!("pane.{word}"));
    let head = rect_of(w, &format!("pane.{word}.close")).bottom() + 4.0;
    Rect::from_min_max(pos2(whole.left(), head), whole.max)
}

/// What a screen reader says of the controls inside `area`: their names and values, a name of several values in its parts.
fn spoken_in(w: &Window, area: Rect) -> Vec<String> {
    w.root()
        .children_recursive()
        // A node of no place on the screen, as a group of others is, has no box. A row of a text is a part of its label, which says the whole of it.
        .filter(|node| node.accesskit_node().role() != Role::TextRun)
        .filter(|node| node.accesskit_node().bounding_box().is_some() && area.contains(node.rect().center()))
        .flat_map(|node| {
            let node = node.accesskit_node();
            [node.label(), node.value()]
        })
        .flatten()
        .flat_map(|said| said.split(", ").map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

/// The words painted inside `area`.
fn painted_in(w: &Window, area: Rect) -> Vec<String> {
    words_of(painted(w).into_iter().filter(|(_, at)| area.contains(*at)).collect())
}

/// Whether a screen reader is told `words` by a control.
fn says(w: &Window, words: &str) -> bool {
    w.query_all_by_label(words).next().is_some()
}

/// Judges the words painted and said inside `area`, seen `at`.
fn judge_area(audit: &mut Audit, w: &Window, area: Rect, at: &str) {
    audit.judge(&painted_in(w, area), at);
    audit.judge(&spoken_in(w, area), &format!("said, {at}"));
}

/// Judges what has been painted since `before`, which is something.
fn judge_new(audit: &mut Audit, w: &Window, before: &[(String, egui::Pos2)], at: &str) -> Vec<String> {
    let shown = new_texts(w, before);
    assert!(!shown.is_empty(), "nothing new: {at}");
    audit.judge(&shown, at);
    shown
}

/// Rests the pointer on the control `name` and judges the tip.
fn judge_tip(w: &mut Window, audit: &mut Audit, name: &str) -> Vec<String> {
    let before = painted(w);
    let over = rect_of(w, name).center();
    move_to(w, over);
    frames(w, 8);
    let tip = judge_new(audit, w, &before, &format!("tip of {name}"));
    rest_the_pointer(w);
    tip
}

/// Judges the notice of the status bar, which is shown.
fn judge_notice(audit: &mut Audit, w: &Window, at: &str) {
    let notice = w.state().notice().unwrap_or_else(|| panic!("no notice: {at}")).to_owned();
    audit.judge(&[notice], &format!("notice, {at}"));
}

// ---- the External Data window ------------------------------------------------------------------------------------------------------------

/// A drawing with no data set: the one button, and the menu of the title strip.
#[test]
fn the_external_data_window_with_no_data_set_draws_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    let mut w = data_window(diacraft_testkit::fixtures::landscape_session());
    let body = data_body(&w);
    judge_area(&mut audit, &w, body, "no data set");
    let before = painted(&w);
    click_on(&mut w, "externaldata.menu");
    judge_new(&mut audit, &w, &before, "the header menu");
    let menu = around(&w, "externaldata.menu.");
    audit.judge(&spoken_in(&w, menu), "said, the header menu");
    judged(audit);
}

/// The grid of a linked table: its headings, lines, tabs and link tips, with the names a screen reader says.
#[test]
fn the_grid_and_its_tips_draw_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    let mut w = data_window(linked_drawing());
    let body = data_body(&w);
    judge_area(&mut audit, &w, body, "the grid");
    for said in ["⟦Width of Part⟧", "Parts: ⟦3 rows⟧"] {
        assert!(says(&w, said), "{said} is said");
    }
    for name in ["externaldata.link.1", "externaldata.link.2"] {
        judge_tip(&mut w, &mut audit, name);
    }
    judged(audit);
}

/// The row menu with its Arrange by and Data Source lists, and why Link Data is greyed with no shape on the page.
#[test]
fn the_row_menu_and_its_lists_draw_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    let mut w = data_window(drawing(vec![parts(), bins()]));
    let before = painted(&w);
    let line = rect_of(&w, "externaldata.line.1").center();
    right_click(&mut w, line);
    w.rest();
    let shown = judge_new(&mut audit, &w, &before, "the row menu");
    assert!(shown.contains(&"⟦Help⟧".to_owned()), "Help is looked up: {shown:?}");
    let menu = around(&w, "externaldata.rowmenu.");
    audit.judge(&spoken_in(&w, menu), "said, the row menu");
    for (opener, list) in [("arrange_by", "externaldata.rowmenu.arrange."), ("data_source", "externaldata.rowmenu.source.")] {
        let before = painted(&w);
        click_on(&mut w, &format!("externaldata.rowmenu.{opener}"));
        judge_new(&mut audit, &w, &before, opener);
        let under = around(&w, list);
        audit.judge(&spoken_in(&w, under), &format!("said, {opener}"));
    }
    escape(&mut w);
    rest_the_pointer(&mut w);
    right_click(&mut w, line);
    w.rest();
    let tip = judge_tip(&mut w, &mut audit, "externaldata.rowmenu.link_data");
    assert!(tip.iter().any(|t| t.contains("needs a data set")), "the reason is shown: {tip:?}");
    judged(audit);
}

/// More... at the foot of a Linked Shapes list that holds more shapes than it lists.
#[test]
fn the_end_of_a_long_list_of_linked_shapes_is_looked_up() {
    let mut s = drawing(vec![parts()]);
    let shapes: Vec<u32> = (0..65).map(|n| dropped(&mut s, 1.0 + f64::from(n % 8), 1.0 + f64::from(n / 8))).collect();
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": shapes})).unwrap();
    let mut w = data_window(s);
    let line = rect_of(&w, "externaldata.line.1").center();
    right_click(&mut w, line);
    w.rest();
    click_on(&mut w, "externaldata.rowmenu.linked_shapes");
    assert!(says(&w, "⟦More...⟧"), "More... is looked up");
}

/// The name typed in a tab: the box's name, why a name is refused over the box, and why it is kept out in the status bar.
#[test]
fn renaming_a_data_set_in_its_tab_draws_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    let mut w = data_window(drawing(vec![parts(), bins()]));
    let open = |w: &mut Window| {
        let line = rect_of(w, "externaldata.line.1").center();
        right_click(w, line);
        w.rest();
        click_on(w, "externaldata.rowmenu.data_source");
        click_on(w, "externaldata.rowmenu.source.rename");
    };
    open(&mut w);
    assert!(says(&w, "⟦Data source name⟧"), "the box's name is looked up");
    for taken in ["Bins", ""] {
        let before = painted(&w);
        type_into(&mut w, "externaldata.rename.name", taken);
        key(&mut w, Key::Enter, Modifiers::NONE);
        frames(&mut w, 3);
        assert!(w.state().element("externaldata.rename.error").is_some(), "{taken:?} is refused");
        judge_new(&mut audit, &w, &before, "why the name is refused");
    }
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    open(&mut w);
    type_into(&mut w, "externaldata.rename.name", "Bins");
    let elsewhere = pos2(w.ctx.content_rect().width() / 2.0, 300.0);
    click(&mut w, elsewhere);
    w.rest();
    judge_notice(&mut audit, &w, "a taken name, the box left");
    judged(audit);
}

/// Source Properties of a data set read from a file, of one read from none, and why its name is refused.
#[test]
fn source_properties_draw_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    audit.exempt.insert("Help".to_owned());
    let mut w = data_window(drawing(vec![parts(), bins()]));
    let before = painted(&w);
    run_command(&mut w, "window.sourceProperties", json!({"set": 1}));
    judge_new(&mut audit, &w, &before, "Source Properties");
    let card = around(&w, "externaldata.source.");
    audit.judge(&spoken_in(&w, card), "said, Source Properties");
    assert!(says(&w, "⟦Source display name⟧"), "the name box is named in the language");
    let before = painted(&w);
    type_into(&mut w, "externaldata.source.name", "Bins");
    click_on(&mut w, "externaldata.source.ok");
    assert!(w.state().element("externaldata.source.error").is_some(), "the taken name is refused");
    judge_new(&mut audit, &w, &before, "why the name is refused");
    click_on(&mut w, "externaldata.source.cancel");
    let before = painted(&w);
    run_command(&mut w, "window.sourceProperties", json!({"set": 2}));
    judge_new(&mut audit, &w, &before, "Source Properties of no source");
    judged(audit);
}

/// Types and Units for the number column, with each type chosen in turn and the lists of the live boxes open.
#[test]
fn types_and_units_draw_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    audit.exempt.insert("Help".to_owned());
    // The names of units are the engine's words.
    audit.exempt.extend(NUMBER_UNITS.iter().chain(DURATION_UNITS.iter()).map(|unit| unit.name.to_owned()));
    let mut w = data_window(drawing(vec![parts()]));
    run_command(&mut w, "window.columnSettings", json!({"set": 1}));
    click_on(&mut w, "columns.line.1");
    let before = painted(&w);
    click_on(&mut w, "columns.type");
    let shown = judge_new(&mut audit, &w, &before, "Types and Units");
    assert!(shown.iter().any(|t| t.contains("Column: Qty")), "the column is named: {shown:?}");
    let types = |w: &Window| w.state().window_state()["externalData"]["columnSettings"]["typesAndUnits"].clone();
    for kind in ["number", "duration", "currency", "date", "string", "boolean"] {
        let before = painted(&w);
        click_on(&mut w, "types.type");
        judge_new(&mut audit, &w, &before, "the Type list");
        click_on(&mut w, &format!("types.type.{kind}"));
        // The calendar's name is the engine's, as is the name of its box, which another part draws.
        if kind == "date" {
            audit.exempt.insert(types(&w)["calendar"].as_str().expect("the calendar shown").to_owned());
        }
        let around_boxes = around(&w, "types.");
        let said: Vec<String> = spoken_in(&w, around_boxes).into_iter().filter(|t| t != "Calendar").collect();
        audit.judge(&said, &format!("said, {kind}"));
        audit.judge(&words_of(painted(&w).into_iter().filter(|(_, at)| around_boxes.contains(*at)).collect()), kind);
        for (list, when) in [("types.units", "number"), ("types.duration", "duration")] {
            if kind == when {
                let before = painted(&w);
                click_on(&mut w, list);
                judge_new(&mut audit, &w, &before, list);
                escape(&mut w);
            }
        }
    }
    judged(audit);
}

/// The window at the right of the drawing.
#[test]
fn the_window_at_the_right_draws_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    let mut w = data_window(linked_drawing());
    run_command(&mut w, "window.externalData", json!({"dock": "right"}));
    let body = data_body(&w);
    judge_area(&mut audit, &w, body, "the window at the right");
    judged(audit);
}

/// The note beside the pointer while rows are dragged, and why a data set that never replaces keeps its link.
#[test]
fn dragging_rows_draws_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    let mut s = drawing(vec![parts()]);
    let shape = dropped(&mut s, 4.0, 5.0);
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": [shape]})).unwrap();
    s.execute("data.set", &json!({"set": 1, "replace_links": "never"})).unwrap();
    let mut w = data_window(s);
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let on_shape = at(&w, 4.0, 5.0);
    let on_page = at(&w, 7.0, 5.0);
    let line = |w: &Window, row: u32| rect_of(w, &format!("externaldata.line.{row}")).center();
    // Holds the rows from the line of `row` over `to`, judges the note, and lets go back over the window.
    let drag = |w: &mut Window, audit: &mut Audit, row: u32, to: egui::Pos2, at: &str| {
        let from = line(w, row);
        let before = painted(w);
        move_to(w, from);
        button(w, from, true);
        for step in 1..=5 {
            move_to(w, from + (to - from) * (step as f32 / 5.0));
        }
        w.step();
        judge_new(audit, w, &before, at);
        move_to(w, from);
        button(w, from, false);
        w.rest();
    };
    drag(&mut w, &mut audit, 2, on_shape, "over a shape");
    drag(&mut w, &mut audit, 2, on_page, "over the page");
    let from = line(&w, 1);
    click(&mut w, from);
    hold(&mut w, Modifiers::SHIFT);
    let last = line(&w, 3);
    click(&mut w, last);
    hold(&mut w, Modifiers::NONE);
    w.rest();
    drag(&mut w, &mut audit, 2, on_page, "over the page with three rows");
    let from = line(&w, 2);
    click(&mut w, from);
    move_to(&mut w, from);
    button(&mut w, from, true);
    for step in 1..=5 {
        move_to(&mut w, from + (on_shape - from) * (step as f32 / 5.0));
    }
    button(&mut w, on_shape, false);
    w.rest();
    judge_notice(&mut audit, &w, "a data set that never replaces");
    judged(audit);
}

// ---- the Shape Data Sets pane ------------------------------------------------------------------------------------------------------------

/// Two shape data sets made of two shapes' fields.
fn sets_drawing() -> Session {
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let a = dropped(&mut s, 2.0, 5.0);
    let fields = json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]);
    s.execute("shapedata.define", &json!({"id": a, "fields": fields})).unwrap();
    s.execute("shapedata.set_add", &json!({"name": "Asset", "source": "shape", "shape": a})).unwrap();
    s.execute("shapedata.set_add", &json!({"name": "Other"})).unwrap();
    s
}

/// A window of `size` in the pseudo language with the pane `word` open.
fn pane_window(session: Session, size: [f32; 2], word: &str) -> Window {
    let mut w = window_in(session, size, "pseudo");
    run_command(&mut w, "window.pane", json!({"pane": word, "shown": true}));
    w
}

fn sets_audit() -> Audit {
    let mut audit = Audit::new();
    audit.exempt.extend(["Asset", "Other", "Owner"].map(str::to_owned));
    audit
}

#[test]
fn the_shape_data_sets_pane_with_no_set_draws_no_word_outside_the_lookup() {
    let mut audit = sets_audit();
    let mut w = pane_window(diacraft_testkit::fixtures::landscape_session(), SIZE, "shape_data_sets");
    let body = pane_body(&w, "shape_data_sets");
    judge_area(&mut audit, &w, body, "no set");
    let tip = judge_tip(&mut w, &mut audit, "pane.sets.to_stencil");
    assert!(tip.iter().any(|t| t.contains("cannot edit")), "the reason is shown: {tip:?}");
    judged(audit);
}

/// The pane with two sets: ticked with no shape selected, so that the hint shows, and a name being typed.
#[test]
fn the_shape_data_sets_pane_with_sets_draws_no_word_outside_the_lookup() {
    let mut audit = sets_audit();
    let mut w = pane_window(sets_drawing(), SIZE, "shape_data_sets");
    click_on(&mut w, "pane.sets.tick.0");
    let body = pane_body(&w, "shape_data_sets");
    judge_area(&mut audit, &w, body, "a set ticked");
    assert!(painted_in(&w, body).iter().any(|t| t.contains("Select shapes")), "the hint shows");
    click_on(&mut w, "pane.sets.rename");
    assert!(says(&w, "⟦Shape data set name⟧"), "the box is named in the language");
    judge_area(&mut audit, &w, body, "a name typed");
    judged(audit);
}

// ---- the Data Graphic Fields pane --------------------------------------------------------------------------------------------------------

/// Parts with its first row linked to one shape, and Shape Data on another.
fn fields_drawing() -> Session {
    let mut s = drawing(vec![parts()]);
    let a = dropped(&mut s, 2.0, 5.0);
    let b = dropped(&mut s, 5.0, 5.0);
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": [a]})).unwrap();
    let fields = json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]);
    s.execute("shapedata.define", &json!({"id": b, "fields": fields})).unwrap();
    s
}

#[test]
fn the_data_graphic_fields_pane_with_no_field_draws_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    let w = pane_window(diacraft_testkit::fixtures::landscape_session(), SIZE, "data_graphic_fields");
    let body = pane_body(&w, "data_graphic_fields");
    judge_area(&mut audit, &w, body, "no field");
    judged(audit);
}

#[test]
fn the_data_graphic_fields_pane_with_fields_draws_no_word_outside_the_lookup() {
    let mut audit = data_audit();
    audit.exempt.insert("Owner".to_owned());
    let mut w = pane_window(fields_drawing(), SIZE, "data_graphic_fields");
    let body = pane_body(&w, "data_graphic_fields");
    judge_area(&mut audit, &w, body, "fields of a data set and of Shape Data");
    judge_tip(&mut w, &mut audit, "pane.data_graphic_fields.set.1.tick.Part");
    judge_tip(&mut w, &mut audit, "pane.data_graphic_fields.set.1.field.Part");
    judge_tip(&mut w, &mut audit, "pane.data_graphic_fields.tick.Owner");
    judged(audit);
}

/// One field more than the pane lists is told as one, in a form of its own.
#[test]
fn one_field_not_listed_is_told_as_one() {
    let wide = |name: &str, columns: usize| {
        table(name, (0..columns).map(|n| column(&format!("q{n}"), ColumnType::String)).collect(), vec![vec![None; columns]])
    };
    let w = pane_window(drawing(vec![wide("Big", 256), wide("More", 256), wide("Tail", 1)]), SIZE, "data_graphic_fields");
    let said = w.root().children_recursive().filter_map(|node| node.accesskit_node().value()).collect::<Vec<_>>();
    assert!(said.iter().any(|t| t.starts_with('⟦') && t.contains("1 more field is not listed.")), "one field: {said:?}");
}

// ---- another language and the narrowest width --------------------------------------------------------------------------------------------

/// The painted texts that equal `text`: how many of them.
fn painted_times(w: &Window, text: &str) -> usize {
    painted(w).iter().filter(|(t, _)| t == text).count()
}

/// Where the painted text `text` ends on the right.
fn right_end(w: &Window, text: &str) -> f32 {
    fn open(shape: &Shape, text: &str) -> Option<f32> {
        match shape {
            Shape::Vec(inner) => inner.iter().find_map(|s| open(s, text)),
            Shape::Text(t) if t.galley.text() == text => Some(t.pos.x + t.galley.size().x),
            _ => None,
        }
    }
    w.output().shapes.iter().find_map(|clipped| open(&clipped.shape, text)).unwrap_or_else(|| panic!("{text} is not painted"))
}

/// A real catalog: a widget name, a count, the row menu (a long entry is told whole in a tip), sorting by a column in a window whose sort words are translated, and a header
/// menu wide enough for its words.
#[test]
fn a_catalog_words_the_external_data_window() {
    install(Catalogs::from_owned("de", CATALOG));
    let mut w = window_in(linked_drawing(), SIZE, "de");
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    assert!(says(&w, "Breite von Part"), "the edge of a heading is named");
    let before = painted(&w);
    let over = rect_of(&w, "externaldata.link.2").center();
    move_to(&mut w, over);
    frames(&mut w, 8);
    assert!(new_texts(&w, &before).iter().any(|t| t == "Mit 2 Shapes verknüpft"), "the tip counts");
    rest_the_pointer(&mut w);
    let line = rect_of(&w, "externaldata.line.1").center();
    right_click(&mut w, line);
    w.rest();
    let long = "Alle Zeilen dieser sehr langen Datentabelle ganz und gar vollständig auswählen";
    assert_eq!(painted_times(&w, long), 1, "the row says it");
    let entry = rect_of(&w, "externaldata.rowmenu.select_all").center();
    move_to(&mut w, entry);
    frames(&mut w, 8);
    assert_eq!(painted_times(&w, long), 2, "and its tip says it whole, since it is cut");
    rest_the_pointer(&mut w);
    assert_eq!(painted_times(&w, "Datengrafikfelder"), 1, "the word of the ribbon");
    click_on(&mut w, "externaldata.rowmenu.arrange_by");
    assert_eq!(painted_times(&w, "Ursprüngliche Reihenfolge"), 1);
    click_on(&mut w, "externaldata.rowmenu.arrange.1");
    let sort = |w: &Window| w.state().window_state()["externalData"]["sort"].clone();
    assert_eq!(sort(&w), json!({"column": "Qty", "ascending": true}));
    right_click(&mut w, line);
    w.rest();
    click_on(&mut w, "externaldata.rowmenu.arrange_by");
    click_on(&mut w, "externaldata.rowmenu.arrange.original");
    assert!(sort(&w).is_null(), "Original Order by its translated name");
    click_on(&mut w, "externaldata.menu");
    let dock = "Rechts neben dem Zeichenblatt der Zeichnung andocken";
    let row = rect_of(&w, "externaldata.menu.right");
    assert!(right_end(&w, dock) <= row.right() + 0.5, "the header menu is as wide as its words");
}

/// A real catalog words the Shape Data Sets pane.
#[test]
fn a_catalog_words_the_shape_data_sets_pane() {
    install(Catalogs::from_owned("de", CATALOG));
    let mut w = window_in(sets_drawing(), SIZE, "de");
    run_command(&mut w, "window.pane", json!({"pane": "shape_data_sets", "shown": true}));
    let body = pane_body(&w, "shape_data_sets");
    let shown = painted_in(&w, body);
    for word in ["Formdatensätze im Dokument", "Hinzufügen..."] {
        assert!(shown.iter().any(|t| t == word), "{word}: {shown:?}");
    }
}

/// At the least width of the right-hand dock, the captions of the pseudo language wrap or are cut, and no control of either pane or of the two dialogs is pushed out.
#[test]
fn no_control_is_pushed_out_at_the_least_width() {
    let inside = |w: &Window, prefix: &str, room: Rect| {
        let found = elements_named(w, prefix);
        assert!(!found.is_empty(), "no control named {prefix}");
        for (name, rect, _) in found {
            assert!(rect.left() >= room.left() - 0.5 && rect.right() <= room.right() + 0.5, "{name} at {rect:?} is outside {room:?}");
        }
    };
    let marked = |w: &Window, word: &str| assert!(painted(w).iter().any(|(t, _)| t == word), "{word} is painted");
    let mut w = pane_window(sets_drawing(), NARROWEST, "shape_data_sets");
    click_on(&mut w, "pane.sets.tick.0");
    let pane = rect_of(&w, "pane.shape_data_sets");
    assert!(pane.width() <= 210.0, "the dock is at its least: {pane:?}");
    for word in ["⟦Shapes selected in drawing⟧", "⟦Remove existing data sets⟧"] {
        marked(&w, word);
    }
    inside(&w, "pane.sets.", pane);
    let w = pane_window(fields_drawing(), NARROWEST, "data_graphic_fields");
    marked(&w, "⟦Choose column fields to apply data graphics⟧");
    inside(&w, "pane.data_graphic_fields.", rect_of(&w, "pane.data_graphic_fields"));
    // The dialogs are opened in the wide window, and the window is then made narrow.
    let mut w = data_window(drawing(vec![parts()]));
    run_command(&mut w, "window.columnSettings", json!({"set": 1}));
    click_on(&mut w, "columns.line.1");
    click_on(&mut w, "columns.type");
    w.set_size(egui::vec2(NARROWEST[0], NARROWEST[1]));
    frames(&mut w, 3);
    marked(&w, "⟦Measurement units⟧");
    inside(&w, "types.", w.ctx.content_rect());
    click_on(&mut w, "types.cancel");
    run_command(&mut w, "window.columnSettings", json!({"close": true}));
    run_command(&mut w, "window.sourceProperties", json!({"set": 1}));
    marked(&w, "⟦Source display name⟧");
    inside(&w, "externaldata.source.", w.ctx.content_rect());
}
