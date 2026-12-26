//! The Shapes window in the pseudo language: its heading and search box, the title rows and the gallery with their menus and tips, the minimised strip and the floating
//! window, the waits of the browser and the notices of stencil files. The names of stencils, shapes and folders stay English, and so do the reasons the engine gives.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::stencil::store::Why;
use diacraft_i18n::{Catalogs, install};
use diacraft_testkit::mxfile::{mxfile, plain_page};
use diacraft_ui_egui::{FilePicker, StencilFetch};
use egui::{Id, Popup, Rect, Shape, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use super::audit::{Audit, STATUS_BAR, WIDE, away, escape, frames, judged, names_in, new_texts, painted, pseudo_window, right_click, words_of};
use crate::edit::text::editing::{edit_window, edit_window_with};
use crate::host::stencil_fetch::{Fake, browser_window, in_the_browser};
use crate::stencils::stencil_files::reading::HeldReads;
use crate::stencils::stencil_files::write_one_master;
use crate::stencils::stencil_wait::card_says;
use crate::support::{Rest, TempDir, Window, click, drag, elements_named, move_to, press, run_command};

/// The engine's sentence about a file the server did not give.
const ARROWS_404: &str = "Arrow Shapes could not be loaded: the server answered 404.";

/// The master ids of the default Quick Shapes of Basic Shapes.
const BASIC_QUICK: [&str; 8] = ["rectangle", "square", "circle", "ellipse", "right_triangle", "triangle", "rotated_triangle", "pentagon"];

fn pseudo(w: &mut Window) {
    run_command(w, "window.displayLanguage", json!({"code": "pseudo"}));
}

/// The rect of the element called `name`, which is drawn.
fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

/// Rests the pointer on the element called `name`, long enough for a tip or a submenu.
fn hover(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    move_to(w, at);
    frames(w, 8);
}

/// Shows the stencil `id` in the Shapes window.
fn show(w: &mut Window, id: &str) {
    run_command(w, "window.stencil", json!({"stencil": id}));
    w.rest();
}

fn search(w: &mut Window, words: &str) {
    run_command(w, "shapes.search", json!({"text": words}));
    w.rest();
}

/// Exempts the names the answer of the query `id` holds.
fn names_of(w: &mut Window, id: &str, params: &Value, audit: &mut Audit) {
    let answer = w.state_mut().execute(id, params).unwrap_or_else(|e| panic!("{id}: {e}"));
    names_in(&answer, &mut audit.exempt);
}

/// The ids of the stencils `stencil.list` answers as open.
fn open_ids(list: &Value) -> Vec<String> {
    list["stencils"].as_array().into_iter().flatten().filter_map(|s| s["id"].as_str().map(str::to_owned)).collect()
}

/// The audit of a window, in which the names of the stencils, of their shapes and of the folders of More Shapes stay English. The engine lists an open stencil with no
/// folder, so the folders are read in a session that has none open.
fn audit_of(w: &mut Window) -> Audit {
    let mut audit = Audit::new();
    names_of(w, "stencil.list", &json!({}), &mut audit);
    let mut closed = Session::new();
    closed.execute("file.new", &json!({})).unwrap();
    for id in open_ids(&closed.execute("stencil.list", &json!({})).unwrap()) {
        closed.execute("stencil.close", &json!({"id": id})).unwrap();
    }
    names_in(&closed.execute("stencil.list", &json!({})).unwrap(), &mut audit.exempt);
    audit
}

/// Every name, description and hint a screen reader says of the nodes whose rect `keep` takes.
fn said(w: &Window, keep: impl Fn(Rect) -> bool) -> Vec<String> {
    w.query_all(By::new().predicate(|n| n.bounding_box().is_some()))
        .filter(|n| keep(n.rect()))
        .flat_map(|n| {
            let node = n.accesskit_node();
            let hint = node.placeholder().map(str::to_owned);
            [node.label(), node.description(), hint].into_iter().flatten()
        })
        .collect()
}

/// What a screen reader says of what stands above the status bar.
fn said_above(w: &Window) -> Vec<String> {
    let foot = w.ctx.content_rect().bottom() - STATUS_BAR;
    said(w, |r| r.center().y < foot)
}

/// What `after` holds more of than `before`.
fn new_of(before: &[String], after: Vec<String>) -> Vec<String> {
    let mut old: BTreeMap<&str, usize> = BTreeMap::new();
    before.iter().for_each(|t| *old.entry(t.as_str()).or_default() += 1);
    after
        .into_iter()
        .filter(|t| match old.get_mut(t.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// The texts painted inside `area`.
fn texts_in(w: &Window, area: Rect) -> Vec<String> {
    words_of(painted(w).into_iter().filter(|(_, at)| area.contains(*at)).collect())
}

/// Judges every word painted in the part of the Shapes window called `part`, and every word a screen reader says of what stands in it.
fn judge_part(audit: &mut Audit, w: &Window, part: &str, at: &str) {
    let area = rect_of(w, part).expand(1.0);
    audit.judge(&texts_in(w, area), at);
    audit.judge(&said(w, |r| area.contains_rect(r)), &format!("said, {at}"));
}

/// Judges what `open` brings up that was not there before, painted and said, and closes it with Escape.
fn judge_opened(w: &mut Window, audit: &mut Audit, at: &str, open: impl FnOnce(&mut Window)) {
    let (before, heard) = (painted(w), said_above(w));
    open(w);
    let shown = new_texts(w, &before);
    assert!(!shown.is_empty(), "{at} opened nothing");
    audit.judge(&shown, at);
    audit.judge(&new_of(&heard, said_above(w)), &format!("said, {at}"));
    escape(w);
    frames(w, 2);
}

/// Judges the right-click menu of the element called `name`.
fn judge_menu(w: &mut Window, audit: &mut Audit, name: &str) {
    judge_opened(w, audit, name, |w| {
        let at = rect_of(w, name).center();
        right_click(w, at);
    });
}

/// Rests the pointer on the element called `name` and judges the tip it shows.
fn judge_tip(w: &mut Window, audit: &mut Audit, name: &str) {
    let before = painted(w);
    hover(w, name);
    let shown = new_texts(w, &before);
    assert!(!shown.is_empty(), "no tip at {name}, at {:?} of the pane {:?}", rect_of(w, name), rect_of(w, "shapes.pane"));
    audit.judge(&shown, &format!("tip of {name}"));
    away(w);
}

/// Opens the pane's own menu, as Alt+Space does.
fn open_pane_menu(w: &mut Window) {
    Popup::open_id(&w.ctx, Id::unique("shapes_pane_menu"));
    frames(w, 3);
}

/// A browser window in the pseudo language whose Arrow Shapes has not come. Call it inside [`in_the_browser`].
fn waiting_for_arrows() -> (Arc<Fake>, Window) {
    let host = Arc::new(Fake::default());
    let mut w = browser_window(&host, [1280.0, 800.0]);
    pseudo(&mut w);
    run_command(&mut w, "stencil.open", json!({"id": "arrows"}));
    show(&mut w, "arrows");
    assert!(w.state().element("shapes.loading").is_some(), "the stencil is not on its way");
    (host, w)
}

/// Opens the detail of the template `id` on the File view's New page and chooses Create, as a person does.
fn create_from_template(w: &mut Window, id: &str) {
    run_command(w, "window.templateDetail", json!({"template": id}));
    press(w, "backstage.detail.create");
    frames(w, 3);
    assert!(w.state().is_gathering_stencils(), "the template {id} did not wait");
}

/// A draw.io diagram whose annotation is drawn with a stencil the page has to fetch.
fn annotation_file() -> Vec<u8> {
    let cell = "<mxCell id=\"a\" value=\"Check the totals\" style=\"shape=mxgraph.flowchart.annotation_1;align=left;html=1;\" vertex=\"1\" parent=\"1\">\
                <mxGeometry x=\"100\" y=\"100\" width=\"50\" height=\"100\" as=\"geometry\"/></mxCell>";
    mxfile(&[plain_page("Page-1", cell)]).into_bytes()
}

/// A dialog that chooses each of `files` in turn.
fn choosing(mut files: Vec<PathBuf>) -> FilePicker {
    files.reverse();
    let files = Mutex::new(files);
    Arc::new(move || files.lock().unwrap().pop())
}

/// Opens a stencil file as a person does: More Shapes, then Open Stencil.
fn open_a_file(w: &mut Window) {
    click_on(w, "shapes.more");
    click_on(w, "shapes.more.open");
}

/// Drags the pane's edge so that the pane is `width` points wide.
fn set_width(w: &mut Window, width: f32) {
    let pane = rect_of(w, "shapes.pane");
    let handle = rect_of(w, "shapes.resize").center();
    drag(w, handle, vec2(pane.left() + width - handle.x, 0.0));
    w.rest();
}

/// Each line of text the last frame drew: its words, where it stands, and whether it ends in an ellipsis.
fn drawn(w: &Window) -> Vec<(String, Rect, bool)> {
    fn walk(shape: &Shape, out: &mut Vec<(String, Rect, bool)>) {
        match shape {
            Shape::Text(t) => out.push((t.galley.job.text.clone(), t.galley.rect.translate(t.pos.to_vec2()), t.galley.elided)),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut out));
    out
}

/// The controls of the Shapes window lie between the pane's sides, and no line of its words runs past them.
fn nothing_past_the_sides(w: &Window) {
    let pane = rect_of(w, "shapes.pane");
    for e in w.state().elements().iter().filter(|e| e.name.starts_with("shapes.") && e.name != "shapes.resize") {
        let inside = e.rect.left() >= pane.left() - 1.0 && e.rect.right() <= pane.right() + 1.0;
        assert!(inside, "{} at {:?} is pushed past {pane:?}", e.name, e.rect);
    }
    for (words, at, _) in drawn(w) {
        if pane.contains(at.min) {
            assert!(at.right() <= pane.right() + 1.5, "{words:?} at {at:?} runs past {pane:?}");
        }
    }
}

#[test]
fn the_pane_with_its_stencils_draws_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    show(&mut w, "basic");
    let mut audit = audit_of(&mut w);
    judge_part(&mut audit, &w, "shapes.pane", "the pane");
    for name in ["shapes.collapse", "shapes.searchArrow", "shapes.search.button"] {
        judge_tip(&mut w, &mut audit, name);
    }
    // A short window, in which the lists scroll and their bars have names.
    w.set_size(vec2(1280.0, 520.0));
    w.rest();
    let bars = ["shapes.gallery.scrollbar", "shapes.titles.scrollbar"];
    assert!(bars.iter().any(|name| w.state().element(name).is_some()), "no list scrolls");
    judge_part(&mut audit, &w, "shapes.pane", "a short window");
    judged(audit);
}

#[test]
fn the_empty_gallery_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-shapes-empty");
    let file = dir.file("Nothing.diacraft-stencil");
    let path = file.to_str().unwrap();
    let mut blank = Session::new();
    blank.execute("file.new", &json!({})).unwrap();
    blank.execute("file.save_as", &json!({"path": path})).unwrap();

    let mut w = pseudo_window(WIDE);
    show(&mut w, "basic");
    let mut audit = audit_of(&mut w);
    audit.exempt.insert("qqzz".to_owned());
    run_command(&mut w, "window.shapeFilter", json!({"query": "qqzz"}));
    w.rest();
    assert!(w.state().element("shapes.empty").is_some(), "a shape answers the filter");
    judge_part(&mut audit, &w, "shapes.pane", "no matching shape");
    judge_tip(&mut w, &mut audit, "shapes.filter.clear");
    run_command(&mut w, "window.shapeFilter", json!({"query": ""}));

    // With no stencil left, the Quick Shapes title is the only one.
    let listed = w.state_mut().execute("stencil.list", &json!({})).unwrap();
    for id in open_ids(&listed) {
        run_command(&mut w, "shapes.closeStencil", json!({"id": id}));
    }
    w.rest();
    judge_part(&mut audit, &w, "shapes.pane", "no stencil open");

    // A stencil with no master: its hint, then nothing to filter, then nothing gathered in Quick Shapes.
    run_command(&mut w, "stencil.open", json!({"path": path}));
    show(&mut w, "file-1");
    names_of(&mut w, "stencil.list", &json!({}), &mut audit);
    assert!(w.state().element("shapes.quickHint").is_some(), "the empty stencil shows no hint");
    judge_part(&mut audit, &w, "shapes.pane", "an empty stencil");
    run_command(&mut w, "window.shapeFilter", json!({"query": "qqzz"}));
    w.rest();
    assert!(w.state().element("shapes.empty").is_some(), "the empty stencil has a shape");
    judge_part(&mut audit, &w, "shapes.pane", "an empty stencil, filtered");
    run_command(&mut w, "window.shapeFilter", json!({"query": ""}));
    show(&mut w, "quick");
    assert!(w.state().element("shapes.empty").is_some(), "Quick Shapes holds a shape");
    judge_part(&mut audit, &w, "shapes.pane", "no Quick Shapes");
    judged(audit);
}

#[test]
fn the_results_of_a_search_draw_no_word_outside_the_lookup() {
    // High enough for every result: a heading below the list's foot has no tip.
    let mut w = pseudo_window([1600.0, 3200.0]);
    let mut audit = audit_of(&mut w);
    audit.exempt.extend(["process", "server", "qqqqzz"].map(str::to_owned));
    for words in ["process", "server"] {
        names_of(&mut w, "stencil.search", &json!({"text": words}), &mut audit);
    }
    search(&mut w, "process");
    judge_part(&mut audit, &w, "shapes.pane", "the results");
    let headings: Vec<String> = elements_named(&w, "shapes.group.").into_iter().map(|(name, ..)| name).collect();
    let button = headings.iter().find(|name| name.ends_with(".open")).expect("a heading of a closed stencil").clone();
    let open =
        headings.iter().find(|name| !name.ends_with(".open") && !headings.contains(&format!("{name}.open"))).expect("a heading of an open stencil");
    judge_tip(&mut w, &mut audit, &button);
    judge_menu(&mut w, &mut audit, &button);
    judge_tip(&mut w, &mut audit, open);
    judge_tip(&mut w, &mut audit, "shapes.search.button");
    search(&mut w, "server");
    let more = elements_named(&w, "shapes.moreResults.").first().expect("a heading with More results").0.clone();
    judge_part(&mut audit, &w, "shapes.pane", "results with more to show");
    judge_tip(&mut w, &mut audit, &more);
    search(&mut w, "qqqqzz");
    judge_part(&mut audit, &w, "shapes.pane", "no results");
    judged(audit);
}

#[test]
fn the_menus_of_titles_tiles_and_the_pane_draw_no_word_outside_the_lookup() {
    let mut w = pseudo_window([1600.0, 2000.0]);
    show(&mut w, "basic");
    let mut audit = audit_of(&mut w);
    // A stencil's title, the Quick Shapes title, a tile of the Quick Shapes and one below the divider.
    for name in ["shapes.stencil.Basic Shapes", "shapes.stencil.Quick Shapes", "shapes.tile.Rectangle", "shapes.tile.Hexagon"] {
        judge_menu(&mut w, &mut audit, name);
    }
    // The tip of a command that is not made yet, and the Order submenu.
    let title = rect_of(&w, "shapes.stencil.Basic Shapes").center();
    right_click(&mut w, title);
    judge_tip(&mut w, &mut audit, "shapes.titleMenu.edit");
    judge_opened(&mut w, &mut audit, "the Order submenu", |w| hover(w, "shapes.titleMenu.order"));
    judge_opened(&mut w, &mut audit, "the pane's menu", open_pane_menu);
    judged(audit);
}

#[test]
fn the_flyout_of_more_shapes_draws_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    let mut audit = audit_of(&mut w);
    judge_opened(&mut w, &mut audit, "More Shapes", |w| click_on(w, "shapes.more"));
    click_on(&mut w, "shapes.more");
    judge_tip(&mut w, &mut audit, "shapes.moreMenu.myShapes");
    // A category that holds an open stencil says so, and lists its stencils.
    let category = elements_named(&w, "shapes.holdsOpen.").first().expect("a category with an open stencil").0.clone();
    judge_opened(&mut w, &mut audit, "a category", |w| hover(w, &category));
    judged(audit);
}

#[test]
fn the_strip_and_the_floating_window_draw_no_word_outside_the_lookup() {
    let mut w = pseudo_window(WIDE);
    let mut audit = audit_of(&mut w);
    audit.exempt.insert("server".to_owned());
    names_of(&mut w, "stencil.search", &json!({"text": "server"}), &mut audit);
    click_on(&mut w, "shapes.collapse");
    judge_part(&mut audit, &w, "shapes.strip", "the strip");
    judge_tip(&mut w, &mut audit, "shapes.expand");
    judge_tip(&mut w, &mut audit, "shapes.stripMore");
    judge_opened(&mut w, &mut audit, "the strip's menu", |w| click_on(w, "shapes.stripMore"));
    search(&mut w, "server");
    let heading = elements_named(&w, "shapes.expandShapes.").first().expect("a heading of the results").0.clone();
    judge_part(&mut audit, &w, "shapes.strip", "the results in the strip");
    judge_tip(&mut w, &mut audit, &heading);
    search(&mut w, "");
    click_on(&mut w, "shapes.expand");
    run_command(&mut w, "window.paneFloat", json!({"pane": "shapes", "floating": true}));
    w.rest();
    judge_part(&mut audit, &w, "shapes.pane", "floating");
    judge_opened(&mut w, &mut audit, "the floating pane's menu", open_pane_menu);
    judged(audit);
}

#[test]
fn a_stencil_on_its_way_or_failed_draws_no_word_outside_the_lookup() {
    in_the_browser(|| {
        let (host, mut w) = waiting_for_arrows();
        let mut audit = audit_of(&mut w);
        audit.exempt.insert(ARROWS_404.to_owned());
        judge_part(&mut audit, &w, "shapes.pane", "loading");
        host.answer("arrows", StencilFetch::Failed(Why::Server(404)));
        w.rest();
        assert!(w.state().element("shapes.failed").is_some(), "the stencil did not fail");
        judge_part(&mut audit, &w, "shapes.pane", "failed");
        judged(audit);
    });
}

#[test]
fn the_card_of_a_wait_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-shapes-card");
    let path = dir.file("notes.drawio");
    std::fs::write(&path, annotation_file()).unwrap();
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        pseudo(&mut w);
        let mut audit = audit_of(&mut w);
        audit.exempt.insert("notes.drawio".to_owned());
        create_from_template(&mut w, "block_diagram");
        audit.judge(&[w.state().gathering_words().unwrap_or_default()], "the card of a template");
        let cancel = rect_of(&w, "loading.cancel").expand(1.0);
        audit.judge(&texts_in(&w, cancel), "the card's button");
        audit.judge(&said(&w, |r| cancel.contains_rect(r)), "said, the card's button");
        judge_tip(&mut w, &mut audit, "loading.cancel");
        press(&mut w, "loading.cancel");
        frames(&mut w, 3);
        w.rest();

        // The open of a file that waits, and the notice of its Cancel. The command answers that the stencil is not loaded.
        let answer = w.state_mut().execute("file.open", &json!({"path": path.to_str().unwrap()}));
        assert!(answer.is_err(), "the file did not wait: {answer:?}");
        frames(&mut w, 3);
        audit.judge(&[w.state().gathering_words().unwrap_or_default()], "the card of a file");
        press(&mut w, "loading.cancel");
        frames(&mut w, 3);
        w.rest();
        let notice = w.state().notice().expect("a notice of the cancelled open").to_owned();
        audit.judge(&[notice], "the notice of a cancelled open");
        judged(audit);
    });
}

#[test]
fn the_rows_and_notices_of_stencil_files_draw_no_word_outside_the_lookup() {
    let dir = TempDir::new("i18n-shapes-files");
    let cells = r#"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    // One file is read while sixteen wait, so the eighteenth is refused.
    let names: Vec<String> = (1..=18).map(|n| format!("Mine{n}.vssx")).collect();
    let files = names.iter().map(|name| write_one_master(&dir, name, "Box", cells)).collect();
    let held = HeldReads::default();
    let (chooser, runner) = (choosing(files), held.runner());
    let mut w = edit_window_with(WIDE, |app| app.with_stencil_picker(chooser).with_stencil_reads_run_by(runner));
    pseudo(&mut w);
    let mut audit = audit_of(&mut w);
    audit.exempt.extend(names);
    open_a_file(&mut w);
    assert!(w.state().element("shapes.reading.Mine1.vssx").is_some(), "no row says a file is read");
    judge_part(&mut audit, &w, "shapes.pane", "a file being read");
    judge_menu(&mut w, &mut audit, "shapes.reading.Mine1.vssx");
    for _ in 1..18 {
        open_a_file(&mut w);
    }
    let notice = w.state().notice().expect("the eighteenth file is refused").to_owned();
    audit.judge(&[notice], "the notice of too many files");

    // A file that is no stencil.
    let bad = dir.file("Bad.vssx");
    std::fs::write(&bad, b"not a stencil").unwrap();
    let mut w = edit_window_with(WIDE, |app| app.with_stencil_picker(choosing(vec![bad])));
    pseudo(&mut w);
    open_a_file(&mut w);
    let notice = w.state().notice().expect("the file is refused").to_owned();
    audit.judge(&[notice], "the notice of a file that did not open");
    judged(audit);
}

#[test]
fn the_shapes_window_follows_a_real_catalog() {
    let rows = "ribbon\tShapes\tFormen\n\tMore Shapes\tWeitere Formen\n\tSearch shapes\tFormen suchen\n\tQuick Shapes\tSchnellformen\n";
    install(Catalogs::from_owned("de", rows));
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    w.rest();
    let shown = texts_in(&w, rect_of(&w, "shapes.pane").expand(1.0));
    for word in ["Formen", "Weitere Formen", "Schnellformen", "Formen suchen", "Basic Shapes"] {
        assert!(shown.iter().any(|t| t == word), "{word} is not drawn: {shown:?}");
    }
    assert!(w.query_all_by_label("Formen suchen").next().is_some(), "the box is not named in the language");
}

#[test]
fn the_card_counts_in_the_plural_of_the_language() {
    let rows = "@plural\tLoading {n} stencil for {what}…|Loading {n} stencils for {what}…\t{n} Schablone für {what} lädt…|{n} Schablonen für {what} laden…\n";
    install(Catalogs::from_owned("de", rows));
    in_the_browser(|| {
        let host = Arc::new(Fake::default());
        let mut w = browser_window(&host, [1280.0, 800.0]);
        run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
        create_from_template(&mut w, "block_diagram");
        card_says(&w, "2 Schablonen für Block Diagram laden…");
    });
}

#[test]
fn at_its_narrowest_the_pane_cuts_long_words_with_a_tip_and_pushes_nothing_out() {
    let mut w = pseudo_window(WIDE);
    show(&mut w, "basic");
    // With its Quick Shapes removed, the stencil shows the hint above the divider.
    for master in BASIC_QUICK {
        run_command(&mut w, "stencil.remove_quick", json!({"stencil": "basic", "master": master}));
    }
    w.rest();
    set_width(&mut w, 120.0);
    let width = rect_of(&w, "shapes.pane").width();
    assert!((width - 120.0).abs() <= 0.6, "the pane is {width} wide");
    let cut = [("shapes.title", "⟦Shapes⟧"), ("shapes.filter", "⟦Search shapes⟧"), ("shapes.quickHint", "⟦Drop Quick Shapes here⟧")];
    for (element, words) in cut {
        assert!(drawn(&w).iter().any(|(t, _, elided)| t == words && *elided), "{words} is not drawn cut: {:?}", drawn(&w));
        let before = painted(&w);
        hover(&mut w, element);
        let shown = new_texts(&w, &before);
        assert!(shown.iter().any(|t| t.contains(words)), "no tip of {element} holds {words}: {shown:?}");
        away(&mut w);
    }
    nothing_past_the_sides(&w);
}

#[test]
fn a_failed_stencil_in_the_narrowest_pane_keeps_try_again_and_close_inside() {
    in_the_browser(|| {
        let (host, mut w) = waiting_for_arrows();
        host.answer("arrows", StencilFetch::Failed(Why::Server(404)));
        w.rest();
        set_width(&mut w, 120.0);
        for words in ["⟦Try Again⟧", "⟦Close⟧"] {
            assert!(drawn(&w).iter().any(|(t, ..)| t == words), "{words} is not drawn: {:?}", drawn(&w));
        }
        nothing_past_the_sides(&w);
    });
}
