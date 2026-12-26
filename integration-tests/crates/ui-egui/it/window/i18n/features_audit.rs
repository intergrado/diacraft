//! The dialogs and panes of the features in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`, so that a word drawn without its
//! marks was written outside the lookup: linked data, refreshing, data graphics, layout, comments, comparing and the employee file wizard. Each is judged by what its frame
//! holds that the frame without it does not. The words of the person (columns, values, names, comments, paths) and the names the engine's tables and sentences give stay as
//! they are. The titles of the panes are the panes' own, and the wizard's frame with its Back and Cancel is the file part's: their lists of words not yet looked up hold them.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::draw::data_graphic::bar_styles;
use diacraft_engine::draw::data_graphic::definition::{ItemType, default_details, detail_choices};
use diacraft_i18n::{Catalogs, install};
use egui::{Pos2, Rect, vec2};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use super::audit::{Audit, NARROW, WIDE, escape, judged, painted};
use crate::edit::text::editing::{edit_window, shape_ids, type_text};
use crate::features::data::link_data::wizard_open;
use crate::features::data::refresh_ui::{
    change_source_open, configure_open, matching_open, refresh_data_open, refresh_data_with_its_file, trust_open,
};
use crate::features::org::org_import::choose_table;
use crate::support::{Rest, TempDir, Window, press, run_command};

const SIZE: [f32; 2] = [1400.0, 900.0];

const COSTS: &str = "ID,Name,Cost\n1,Ann,12\n2,Bo,20\n3,Cy,7\n";

/// An employee file whose third record names a supervisor the file does not hold, so that the wizard ends in its question.
const STAFF: &str = "Identifier,Reports To,Name,Title,Team\nA,,Mina,Director,Design\nB,A,Jae,Manager,Print\nC,Z,Lou,Analyst,Print\n";

/// Words of the person in the tests' drawings and files (columns, values, names of sets, graphics, pages and authors, texts), the names of encodings and file types, and the
/// titles of panes.
const THEIRS: &[&str] = &[
    "ID",
    "Name",
    "Cost",
    "Ann",
    "Bo",
    "Cy",
    "Di",
    "Zed",
    "Key",
    "Owner",
    "Ada",
    "costs",
    // The set and the shape of a conflict, and the rows and columns of the file with what they hold.
    "costs: Rectangle",
    // What the engine says of the file that is gone.
    "costs.csv: there is no such file",
    "1.  1, Ann, 12",
    "2.  2, Bo, 20",
    "3.  3, Cy, 7",
    "ID  (1)",
    "Name  (Ann)",
    "Cost  (12)",
    "keys",
    "Plan",
    "Progress",
    "Sample",
    "Flow",
    "Page-1",
    "Start",
    "End",
    "Done",
    "question",
    "answer",
    "Identifier",
    "Reports To",
    "Title",
    "Team",
    "Mina",
    "Jae",
    "Lou",
    "Director",
    "Manager",
    "Analyst",
    "Design",
    "Print",
    "UTF-8",
    "UTF-16",
    "Windows-1252",
    "CSV",
    "TSV",
    "XLSX",
    "Comments",
    "Compare",
    "Refresh Conflicts",
];

/// The texts a frame painted, and where.
type Frame = Vec<(String, Pos2)>;

/// A box of the refresh of data: what it is called, how it is opened, and the button that closes it.
type RefreshBox = (&'static str, fn() -> Window, &'static str);

/// A box, by how it is opened, and its buttons.
type ButtonedBox = (fn() -> Window, &'static [&'static str]);

fn audit() -> Audit {
    let mut audit = Audit::new();
    audit.exempt.extend(THEIRS.iter().map(|s| (*s).to_owned()));
    audit
}

fn pseudo(w: &mut Window) {
    run_command(w, "window.displayLanguage", json!({"code": "pseudo"}));
}

/// Clicks the control `name` and lets the window come to rest.
fn activate(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// The file `name` in `dir` holding `text`, as the path a person would type.
fn written(dir: &TempDir, name: &str, text: &str) -> String {
    let path = dir.file(name);
    std::fs::write(&path, text).unwrap();
    path.to_str().unwrap().to_owned()
}

/// Whether `text` is a path, a file's name, a shape's name or the time of a refresh, which the person or the drawing gave.
fn theirs(text: &str) -> bool {
    let line = text.trim();
    let time = line.strip_suffix(" UTC").is_some_and(|time| time.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | ':' | ' ')));
    time || line.starts_with('/')
        || line.get(1..3) == Some(":\\")
        || [".csv", ".vsdx"].iter().any(|end| line.ends_with(end))
        || ["Rectangle.", "Sheet."].iter().any(|start| line.strip_prefix(start).is_some_and(|n| n.chars().all(|c| c.is_ascii_digit())))
}

/// Judges what `shown` holds beyond `closed`, the person's words left out. Something must be beyond it: a box that did not open, or did not close again, would be judged by
/// nothing.
fn judge(audit: &mut Audit, shown: &[(String, Pos2)], closed: &[(String, Pos2)], at: &str) {
    let mut old: BTreeMap<&str, usize> = BTreeMap::new();
    closed.iter().for_each(|(t, _)| *old.entry(t.as_str()).or_default() += 1);
    let new: Vec<String> = shown
        .iter()
        .filter(|(t, _)| match old.get_mut(t.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .map(|(t, _)| t.clone())
        .collect();
    assert!(!new.is_empty(), "{at}: nothing is drawn that was not drawn without it");
    let words: Vec<String> = new.into_iter().filter(|t| !theirs(t)).collect();
    audit.judge(&words, at);
}

fn judge_notice(audit: &mut Audit, w: &Window, at: &str) {
    if let Some(notice) = w.state().notice() {
        audit.judge(&[notice.to_owned()], &format!("notice, {at}"));
    }
}

/// `frame` without the texts drawn in the controls whose names start with `prefix`, whose words are the engine's.
fn without(w: &Window, frame: Frame, prefix: &str) -> Frame {
    let rects: Vec<Rect> = w.state().elements().iter().filter(|e| e.name.starts_with(prefix)).map(|e| e.rect.expand(1.0)).collect();
    frame.into_iter().filter(|(_, at)| !rects.iter().any(|r| r.contains(*at))).collect()
}

#[test]
fn the_data_selector_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-selector");
    let path = written(&dir, "costs.csv", COSTS);
    let mut w = edit_window(SIZE);
    pseudo(&mut w);
    let closed = painted(&w);
    let mut audit = audit();
    run_command(&mut w, "window.dataSelector", json!({}));
    judge(&mut audit, &painted(&w), &closed, "the source page");
    activate(&mut w, "data.selector.source.csv");
    activate(&mut w, "data.selector.next");
    judge(&mut audit, &painted(&w), &closed, "the file page with no file");
    activate(&mut w, "data.selector.file");
    type_text(&mut w, &path);
    judge(&mut audit, &painted(&w), &closed, "the file page");
    activate(&mut w, "data.selector.next");
    judge(&mut audit, &painted(&w), &closed, "the table page");
    activate(&mut w, "data.selector.next");
    judge(&mut audit, &painted(&w), &closed, "the columns and rows page");
    for name in ["data.selector.selectColumns", "data.selector.selectRows"] {
        activate(&mut w, name);
        judge(&mut audit, &painted(&w), &closed, name);
        escape(&mut w);
        w.rest();
    }
    activate(&mut w, "data.selector.next");
    judge(&mut audit, &painted(&w), &closed, "the key page");
    activate(&mut w, "data.selector.finish");
    judge_notice(&mut audit, &w, "after Finish");
    judged(audit);
}

#[test]
fn the_link_wizard_draws_no_word_outside_the_lookup() {
    let mut audit = audit();
    let mut w = wizard_open();
    pseudo(&mut w);
    let shapes = painted(&w);
    activate(&mut w, "linkdata.next");
    let pairs = painted(&w);
    activate(&mut w, "linkdata.cancel");
    let closed = painted(&w);
    judge(&mut audit, &shapes, &closed, "Link Data, the shapes");
    judge(&mut audit, &pairs, &closed, "Link Data, the columns");
    judged(audit);
}

#[test]
fn quick_import_and_its_outcome_draw_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-quick");
    let path = written(&dir, "costs.csv", COSTS);
    let mut w = edit_window(SIZE);
    pseudo(&mut w);
    let closed = painted(&w);
    let mut audit = audit();
    run_command(&mut w, "window.quickImport", json!({}));
    judge(&mut audit, &painted(&w), &closed, "Quick Import");
    activate(&mut w, "data.quick.file");
    type_text(&mut w, &path);
    activate(&mut w, "data.quick.done");
    judge(&mut audit, &painted(&w), &closed, "Quick Import, what it did");
    judge_notice(&mut audit, &w, "Quick Import");
    judged(audit);
}

#[test]
fn the_refresh_boxes_draw_no_word_outside_the_lookup() {
    let mut audit = audit();
    let boxes: [RefreshBox; 3] = [
        ("Configure Refresh", configure_open, "configure.cancel"),
        ("the warning before Change Data Source", change_source_open, "change_source.cancel"),
        ("the question before a file is read", trust_open, "refresh_trust.cancel"),
    ];
    for (at, open, close) in boxes {
        let mut w = open();
        pseudo(&mut w);
        if at == "Configure Refresh" {
            // The box reads the values of the data set as it opens, in the words of the language that the window has then.
            activate(&mut w, close);
            run_command(&mut w, "window.configureRefresh", json!({}));
        }
        let shown = painted(&w);
        activate(&mut w, close);
        judge(&mut audit, &shown, &painted(&w), at);
    }
    // Refresh Data before and after a refresh, whose Progress column then says how it went.
    let (mut w, dir) = refresh_data_with_its_file();
    pseudo(&mut w);
    let before = painted(&w);
    activate(&mut w, "refreshdata.refresh_all");
    let after = painted(&w);
    judge_notice(&mut audit, &w, "Refresh All");
    // The file is gone: a box over the list says so, and the list then says how it went.
    drop(dir);
    activate(&mut w, "refreshdata.refresh_all");
    let gone = painted(&w);
    activate(&mut w, "refresh_error.skip");
    let skipped = painted(&w);
    activate(&mut w, "refreshdata.close");
    let closed = painted(&w);
    judge(&mut audit, &before, &closed, "Refresh Data");
    judge(&mut audit, &after, &closed, "Refresh Data after a refresh");
    judge(&mut audit, &gone, &skipped, "a file that cannot be read");
    judge(&mut audit, &skipped, &closed, "Refresh Data after a file that cannot be read");
    judged(audit);
}

#[test]
fn a_refresh_with_a_conflict_draws_no_word_outside_the_lookup() {
    let mut audit = audit();
    let mut w = matching_open();
    pseudo(&mut w);
    let asked = painted(&w);
    activate(&mut w, "selectrow.cancel");
    let pane = painted(&w);
    run_command(&mut w, "window.pane", json!({"pane": "refresh_conflicts", "shown": false}));
    let bare = painted(&w);
    judge(&mut audit, &asked, &pane, "Select Matching Row");
    judge(&mut audit, &pane, &bare, "the Refresh Conflicts pane");
    judged(audit);
}

/// Two joined rectangles, both selected.
fn joined() -> Window {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "connector.add", json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}}));
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w
}

#[test]
fn the_layout_boxes_draw_no_word_outside_the_lookup() {
    let mut audit = audit();
    for command in ["window.relayoutOptions", "window.spacingOptions"] {
        let mut w = joined();
        pseudo(&mut w);
        let closed = painted(&w);
        run_command(&mut w, command, json!({}));
        judge(&mut audit, &painted(&w), &closed, command);
    }
    judged(audit);
}

/// A rectangle, selected, with a field of shape data, and the data graphic `Plan` that draws it as a data bar.
fn with_a_graphic(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    let field = json!({"label": "Progress", "name": "Progress", "type": "number", "value": "40"});
    run_command(&mut w, "shapedata.define", json!({"id": ids[0], "fields": [field]}));
    run_command(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
    w
}

/// The values an item's details start with that a person types, such as a format of numbers. They stay as they are.
fn typed_values() -> BTreeSet<String> {
    let mut words = BTreeSet::new();
    for kind in ItemType::ALL {
        for style in kind.styles() {
            let typed = default_details(kind, style).into_iter().filter(|(name, _)| detail_choices(kind, name).is_empty());
            words.extend(typed.map(|(_, value)| value.to_owned()).filter(|value| value != bar_styles::NOT_USED));
        }
    }
    words
}

#[test]
fn edit_data_graphic_and_its_item_box_draw_no_word_outside_the_lookup() {
    let mut w = with_a_graphic(SIZE);
    let mut audit = audit();
    audit.exempt.extend(typed_values());
    pseudo(&mut w);
    let closed = painted(&w);
    run_command(&mut w, "window.editDataGraphic", json!({"name": "Plan"}));
    judge(&mut audit, &painted(&w), &closed, "Edit Data Graphic");
    activate(&mut w, "dgedit.row.0");
    activate(&mut w, "dgedit.edit_item");
    judge(&mut audit, &painted(&w), &closed, "Edit Item of a data bar");
    activate(&mut w, "dgitem.cancel");
    activate(&mut w, "dgedit.new_item");
    for kind in ItemType::ALL {
        activate(&mut w, "dgitem.type");
        judge(&mut audit, &painted(&w), &closed, "the list Displayed as");
        activate(&mut w, &format!("dgitem.type.{}", kind.word()));
        judge(&mut audit, &painted(&w), &closed, &format!("New Item, {}", kind.word()));
    }
    judged(audit);
}

#[test]
fn the_small_boxes_of_data_graphics_draw_no_word_outside_the_lookup() {
    let mut audit = audit();
    let mut w = with_a_graphic(SIZE);
    pseudo(&mut w);
    let closed = painted(&w);
    run_command(&mut w, "window.renameDataGraphic", json!({"name": "Plan"}));
    judge(&mut audit, &painted(&w), &closed, "Rename Data Graphic");
    activate(&mut w, "dgrename.cancel");
    let ids = shape_ids(&w);
    run_command(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [ids[0]]}));
    let applied = painted(&w);
    run_command(&mut w, "window.deleteDataGraphic", json!({"name": "Plan"}));
    judge(&mut audit, &painted(&w), &applied, "the question before a data graphic is deleted");
    judged(audit);
}

#[test]
fn the_galleries_of_data_graphics_and_containers_draw_no_word_outside_the_lookup() {
    let mut audit = audit();
    for (tab, button) in [("Data", "ribbon.Data.DataGraphicsGallery"), ("Insert", "ribbon.Insert.ContainerGallery")] {
        // Wide, so that no group of the tab is folded into a button.
        let mut w = with_a_graphic(WIDE);
        run_command(&mut w, "window.tab", json!({"tab": tab}));
        pseudo(&mut w);
        let closed = painted(&w);
        activate(&mut w, button);
        judge(&mut audit, &painted(&w), &closed, button);
    }
    judged(audit);
}

#[test]
fn the_comments_pane_draws_no_word_outside_the_lookup() {
    let mut audit = audit();
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "comment.author", json!({"name": "Ada", "initials": "A"}));
    run_command(&mut w, "comment.add", json!({"id": ids[0], "text": "question"}));
    run_command(&mut w, "comment.reply", json!({"comment": 1, "text": "answer"}));
    pseudo(&mut w);
    let closed = painted(&w);
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
    judge(&mut audit, &painted(&w), &closed, "the Comments pane");
    activate(&mut w, "comments.filter");
    judge(&mut audit, &painted(&w), &closed, "the filter of the Comments pane");
    judged(audit);
}

#[test]
fn comparing_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-compare");
    let mut audit = audit();
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    run_command(&mut w, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 5.0, "y": 2.0}));
    let ids = shape_ids(&w);
    let other = dir.file("a.vsdx").to_str().unwrap().to_owned();
    run_command(&mut w, "file.save_as", json!({"path": other}));
    run_command(&mut w, "shape.move", json!({"ids": [ids[0]], "dx": 1.0, "dy": 0.0, "page": 1}));
    run_command(&mut w, "shape.drop", json!({"master": "triangle", "page": 1, "x": 5.0, "y": 5.0}));
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Flow"}));
    pseudo(&mut w);
    let closed = painted(&w);
    run_command(&mut w, "window.compareDrawings", json!({}));
    judge(&mut audit, &painted(&w), &closed, "Compare Drawings");
    activate(&mut w, "compare.cancel");
    run_command(&mut w, "window.compareDrawings", json!({"other": other}));
    let compared = painted(&w);
    // A line of the list is a sentence of the engine's about one difference.
    let compared = without(&w, compared, "compare.item.");
    judge(&mut audit, &compared, &closed, "the Compare pane");
    judge_notice(&mut audit, &w, "after comparing");
    judged(audit);
}

#[test]
fn the_employee_file_wizard_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-org");
    let mut audit = audit();
    // The wizard's frame and the template's name are the file part's. A column is offered by its number and the file's heading.
    audit.exempt.extend(["Back", "Cancel", "Organization Chart Wizard"].map(str::to_owned));
    audit.exempt.extend(["Identifier", "Reports To", "Name", "Title", "Team"].iter().enumerate().map(|(n, c)| format!("{} \u{b7} {c}", n + 1)));
    let (mut w, _) = choose_table(&dir, "staff.csv", STAFF, true);
    pseudo(&mut w);
    let mut pages = vec![("the table page", painted(&w))];
    activate(&mut w, "wizard.back");
    pages.push(("the file page", painted(&w)));
    activate(&mut w, "wizard.finish");
    activate(&mut w, "wizard.finish");
    pages.push(("the columns page", painted(&w)));
    activate(&mut w, "wizard.finish");
    pages.push(("the pages page", painted(&w)));
    activate(&mut w, "wizard.finish");
    pages.push(("the question about missing supervisors", painted(&w)));
    activate(&mut w, "wizard.cancel");
    let closed = painted(&w);
    for (at, shown) in pages {
        judge(&mut audit, &shown, &closed, at);
    }
    judged(audit);
}

/// Fails when a control of `names` is not drawn, is outside the window or lies over another of them.
fn inside_and_apart(w: &Window, names: &[&str], at: &str) {
    let screen = w.ctx.content_rect();
    let found: Vec<(&str, Rect)> = names.iter().filter_map(|n| w.state().element(n).map(|e| (*n, e.rect))).collect();
    assert_eq!(found.len(), names.len(), "{at}: every one of {names:?} is drawn: {found:?}");
    for (name, rect) in &found {
        assert!(screen.contains_rect(*rect), "{at}: {name} at {rect:?} is outside {screen:?}");
        for (other, there) in &found {
            let over = rect.intersect(*there);
            assert!(name == other || over.width() <= 0.5 || over.height() <= 0.5, "{at}: {name} lies over {other}: {over:?}");
        }
    }
}

#[test]
fn the_wizards_fit_their_words_in_the_pseudo_language() {
    let dir = TempDir::new("i18n-narrow");
    let path = written(&dir, "costs.csv", COSTS);
    let selector = ["data.selector.back", "data.selector.next", "data.selector.finish", "data.selector.cancel"];
    let mut w = edit_window(NARROW);
    pseudo(&mut w);
    run_command(&mut w, "window.dataSelector", json!({}));
    inside_and_apart(&w, &selector, "the source page");
    activate(&mut w, "data.selector.source.csv");
    activate(&mut w, "data.selector.next");
    activate(&mut w, "data.selector.file");
    type_text(&mut w, &path);
    for page in ["the file page", "the table page", "the columns and rows page"] {
        inside_and_apart(&w, &selector, page);
        activate(&mut w, "data.selector.next");
    }
    inside_and_apart(&w, &selector, "the key page");

    let link = ["linkdata.back", "linkdata.next", "linkdata.finish", "linkdata.cancel"];
    let mut w = wizard_open();
    w.set_size(vec2(NARROW[0], NARROW[1]));
    w.rest();
    pseudo(&mut w);
    inside_and_apart(&w, &link, "Link Data, the shapes");
    activate(&mut w, "linkdata.next");
    inside_and_apart(&w, &link, "Link Data, the columns");

    let wizard = ["wizard.back", "wizard.cancel", "wizard.finish"];
    let (mut w, _) = choose_table(&dir, "staff.csv", STAFF, true);
    w.set_size(vec2(NARROW[0], NARROW[1]));
    w.rest();
    pseudo(&mut w);
    for page in ["the table page", "the columns page", "the pages page"] {
        inside_and_apart(&w, &wizard, page);
        activate(&mut w, "wizard.finish");
    }
    inside_and_apart(&w, &wizard, "the question about missing supervisors");
}

/// `w` made narrow, then put in the pseudo language.
fn narrowed(mut w: Window) -> Window {
    w.set_size(vec2(NARROW[0], NARROW[1]));
    w.rest();
    pseudo(&mut w);
    w
}

#[test]
fn the_dialogs_fit_their_words_in_the_pseudo_language() {
    let boxes: [ButtonedBox; 6] = [
        (configure_open, &["configure.ok", "configure.cancel"]),
        (change_source_open, &["change_source.ok", "change_source.cancel"]),
        (trust_open, &["refresh_trust.read", "refresh_trust.cancel"]),
        (matching_open, &["selectrow.ok", "selectrow.cancel"]),
        (refresh_data_open, &["refreshdata.refresh", "refreshdata.refresh_all", "refreshdata.stop", "refreshdata.configure", "refreshdata.close"]),
        (wizard_open, &["linkdata.back", "linkdata.next", "linkdata.finish", "linkdata.cancel"]),
    ];
    for (open, buttons) in boxes {
        let w = narrowed(open());
        inside_and_apart(&w, buttons, buttons[0]);
    }
    let commands: [(&str, &[&str]); 4] = [
        ("window.quickImport", &["data.quick.done", "data.quick.cancel"]),
        ("window.compareDrawings", &["compare.ok", "compare.cancel"]),
        ("window.relayoutOptions", &["relayout.ok", "relayout.cancel", "relayout.apply"]),
        ("window.spacingOptions", &["spacing.ok", "spacing.cancel"]),
    ];
    for (command, buttons) in commands {
        let mut w = narrowed(joined());
        run_command(&mut w, command, json!({}));
        inside_and_apart(&w, buttons, command);
    }
    let mut w = narrowed(with_a_graphic(SIZE));
    run_command(&mut w, "window.renameDataGraphic", json!({"name": "Plan"}));
    inside_and_apart(&w, &["dgrename.ok", "dgrename.cancel"], "Rename Data Graphic");
    activate(&mut w, "dgrename.cancel");
    run_command(&mut w, "window.editDataGraphic", json!({"name": "Plan"}));
    inside_and_apart(&w, &["dgedit.apply", "dgedit.ok", "dgedit.cancel"], "Edit Data Graphic");
    activate(&mut w, "dgedit.new_item");
    inside_and_apart(&w, &["dgitem.ok", "dgitem.cancel"], "New Item");
}

/// The delimiter is chosen by its value, not by its words: in a language whose words differ, the same choice reads the same table.
#[test]
fn a_separator_chosen_in_another_language_reads_the_same_table() {
    let rows = "\tDelimiter:\tTrennzeichen:\n\tComma\tKomma\n\tSemicolon\tStrichpunkt\n\tTab\tTabulator\n";
    install(Catalogs::from_owned("de", rows));
    let dir = TempDir::new("i18n-delimiter");
    let path = written(&dir, "pairs.csv", "a;b\n1;2\n");
    let mut w = edit_window(SIZE);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    run_command(&mut w, "window.dataSelector", json!({}));
    activate(&mut w, "data.selector.source.csv");
    activate(&mut w, "data.selector.next");
    activate(&mut w, "data.selector.file");
    type_text(&mut w, &path);
    activate(&mut w, "data.selector.next");
    assert!(painted(&w).iter().any(|(text, _)| text == "Trennzeichen:"), "the label is translated: {:?}", painted(&w));
    w.get_by_label("Strichpunkt");
    let headings = |w: &Window| w.state().window_state()["dataSelector"]["headings"].clone();
    assert_eq!(headings(&w), json!(["a", "b"]));
    activate(&mut w, "data.selector.delimiter.comma");
    assert_eq!(headings(&w), json!(["a;b"]));
    activate(&mut w, "data.selector.delimiter.semicolon");
    assert_eq!(headings(&w), json!(["a", "b"]));
    activate(&mut w, "data.selector.finish");
    let sets = w.state_mut().execute("data.sets", &json!({})).unwrap();
    assert_eq!(sets["sets"][0]["source"]["delimiter"], json!(";"), "{sets}");
}
