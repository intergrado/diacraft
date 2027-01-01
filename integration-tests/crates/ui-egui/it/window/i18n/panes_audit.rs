//! The Format Shape and Size & Position panes in the pseudo language: every word they draw and every name a screen reader gets, in each of their states; the captions that
//! the pane's narrowest width wraps; a pattern chosen under another language's name; and a sentence that keeps its values in a language of another word order.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::theme::{STANDARD_COLOURS, colours};
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Pos2, Rect, Shape, pos2, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use super::audit::{Audit, escape, judged, painted, pseudo_window, words_of};
use crate::edit::text::editing::shape_ids;
use crate::support::{Rest, Window, click, drag, elements_named, fast_window, run_command};

/// Tall enough that a pane shows the whole of its longest tab, so that nothing of it is left undrawn.
const TALL: [f32; 2] = [1600.0, 3000.0];
/// Narrow, and tall enough for the Fill & Line tab at the pane's narrowest.
const NARROW_TALL: [f32; 2] = [720.0, 2200.0];
/// The least width of the dock of the panes.
const NARROWEST: f32 = 200.0;
/// The catalog of a language that names one pattern, and no other row.
const PATTERN_NAMES: &str = "\tSpeckle\tSprenkel\n";
/// Two sentences with values in a language that says them the other way round.
const TURNED: &str = "\tSize & Position - {name}\t{name} – Maße und Lage\n\tStop {n}: {percent}%\t{percent} % an Haltepunkt {n}\n";
/// A caption longer than its column in any pane, as another language's can be. The pseudo language only puts two marks round the English.
const LONG_CAPTION: &str = "\tBegin Arrow type\tArt der Pfeilspitze am Anfang der Linie\n";

/// A text the last frame painted: where it starts and ends, where its clip ends, how many lines it has and whether it was cut.
struct Painted {
    words: String,
    at: Pos2,
    right: f32,
    clip_right: f32,
    lines: usize,
    cut: bool,
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn page_of(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// Selects the shapes `ids`, and none for none.
fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

fn open(w: &mut Window, pane: &str) {
    run_command(w, "window.pane", json!({"pane": pane, "shown": true}));
}

/// The names of the swatches of the theme's colours on the page in front, which the engine gives, and the hexadecimal number behind the name of a standard colour.
fn palette_names(w: &Window) -> BTreeSet<String> {
    let doc = w.state().session().document().unwrap();
    let palette = colours(doc, page_of(w)).unwrap();
    let theme = palette.columns.iter().flat_map(|column| &column.swatches).chain(&palette.variants).map(|swatch| swatch.tooltip());
    let standard = STANDARD_COLOURS.iter().map(|(_, colour)| format!("({})", colour.hex()));
    theme.chain(standard).collect()
}

/// The id of what `command` made.
fn made(w: &mut Window, command: &str, params: Value) -> u32 {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    w.rest();
    u32::try_from(answer["id"].as_u64().unwrap_or_else(|| panic!("{command} made nothing"))).unwrap()
}

/// The pane `word` under its header: the header's words are the frame of every pane's, and are judged with it.
fn body(w: &Window, word: &str) -> Rect {
    let pane = rect_of(w, &format!("pane.{word}"));
    Rect::from_min_max(pos2(pane.left(), rect_of(w, &format!("pane.{word}.title")).bottom()), pane.max)
}

/// Every name, value and description a screen reader is given in `area`.
fn spoken(w: &Window, area: Rect) -> Vec<String> {
    let mut found = Vec::new();
    for node in w.query_all(By::new()) {
        let node = node.accesskit_node();
        let Some(b) = node.bounding_box() else { continue };
        // A row of a text is a part of its label, which says the whole of it.
        if node.role() == Role::TextRun {
            continue;
        }
        if area.contains(pos2(((b.x0 + b.x1) / 2.0) as f32, ((b.y0 + b.y1) / 2.0) as f32)) {
            found.extend([node.label(), node.value(), node.description()].into_iter().flatten());
        }
    }
    found
}

/// What the last frame painted in `area` and what a screen reader is given there.
fn words_in(w: &Window, area: Rect) -> Vec<String> {
    let mut words = words_of(painted(w).into_iter().filter(|(_, at)| area.contains(*at)).collect());
    words.extend(spoken(w, area));
    words
}

fn judge_pane(w: &Window, audit: &mut Audit, pane: &str, at: &str) {
    audit.judge(&words_in(w, body(w, pane)), at);
}

/// What is in `after` and was not in `before`, each as often as it is new.
fn added(before: &[String], after: Vec<String>) -> Vec<String> {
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

/// Opens the list, the gallery or the colours of the control `name`, judges what it adds to the window, and closes it.
fn judge_popup(w: &mut Window, audit: &mut Audit, name: &str) {
    let window = w.ctx.content_rect();
    let before = words_in(w, window);
    click_on(w, name);
    assert!(egui::Popup::is_any_open(&w.ctx), "{name} opens nothing");
    audit.judge(&added(&before, words_in(w, window)), name);
    escape(w);
    w.rest();
}

/// A number with its unit (`1/16 in`, `10 mm`, `6 pt`) is a measure, which stays as it is.
fn is_unit_value(word: &str) -> bool {
    let mut parts = word.split_whitespace();
    let (Some(number), Some(unit)) = (parts.next(), parts.next_back()) else { return false };
    matches!(unit, "pt" | "in" | "mm") && number.starts_with(|c: char| c.is_ascii_digit())
}

fn finished(mut audit: Audit) {
    audit.found.retain(|word, _| !is_unit_value(word));
    judged(audit);
}

#[test]
fn the_fill_and_line_tab_draws_no_word_outside_the_lookup() {
    let mut w = pseudo_window(TALL);
    open(&mut w, "format_shape");
    let mut audit = Audit::new();
    audit.exempt.extend(palette_names(&w));
    judge_pane(&w, &mut audit, "format_shape", "a solid fill and a solid line");
    for name in ["fill.colour", "line.colour", "line.compound", "line.cap", "line.dash", "line.begin_arrow", "line.begin_size", "line.end_arrow"] {
        judge_popup(&mut w, &mut audit, &format!("pane.format.{name}"));
    }
    for name in ["line.end_size", "line.rounding.presets"] {
        judge_popup(&mut w, &mut audit, &format!("pane.format.{name}"));
    }
    click_on(&mut w, "pane.format.line.none");
    judge_pane(&w, &mut audit, "format_shape", "no line: the quiet weight");
    click_on(&mut w, "pane.format.line.gradient");
    judge_pane(&w, &mut audit, "format_shape", "a gradient line");
    click_on(&mut w, "pane.format.fill.none");
    judge_pane(&w, &mut audit, "format_shape", "no fill");
    click_on(&mut w, "pane.format.fill.pattern");
    judge_pane(&w, &mut audit, "format_shape", "a pattern fill");
    judge_popup(&mut w, &mut audit, "pane.format.fill.background");
    click_on(&mut w, "pane.format.fill.gradient");
    judge_pane(&w, &mut audit, "format_shape", "a gradient fill");
    judge_popup(&mut w, &mut audit, "pane.format.fill.gradient.type");
    judge_popup(&mut w, &mut audit, "pane.format.fill.gradient.direction");
    for kind in ["radial", "rectangular", "path"] {
        run_command(&mut w, "format.gradient", json!({"kind": kind}));
        judge_pane(&w, &mut audit, "format_shape", kind);
        if kind != "path" {
            judge_popup(&mut w, &mut audit, "pane.format.fill.gradient.direction");
        }
    }
    finished(audit);
}

#[test]
fn shapes_that_differ_and_no_shape_are_told_in_the_lookup() {
    let mut w = pseudo_window(TALL);
    open(&mut w, "format_shape");
    let mut audit = Audit::new();
    let ids = shape_ids(&w);
    run_command(&mut w, "format.gradient", json!({"on": true}));
    run_command(&mut w, "format.gradient", json!({"target": "line", "on": true}));
    select(&mut w, &ids[..1]);
    run_command(&mut w, "format.gradient", json!({"angle": 33}));
    run_command(&mut w, "format.gradient", json!({"target": "line", "angle": 33}));
    judge_pane(&w, &mut audit, "format_shape", "an angle of no direction");
    select(&mut w, &ids);
    judge_pane(&w, &mut audit, "format_shape", "gradients that differ");
    select(&mut w, &ids[..1]);
    run_command(&mut w, "format.shape", json!({"fill": "none", "line": "none"}));
    select(&mut w, &ids);
    judge_pane(&w, &mut audit, "format_shape", "kinds that differ");
    select(&mut w, &[]);
    judge_pane(&w, &mut audit, "format_shape", "nothing selected");
    finished(audit);
}

#[test]
fn the_effects_tab_draws_no_word_outside_the_lookup() {
    let mut w = pseudo_window(TALL);
    for (command, params) in [
        ("format.gradient", json!({"on": true})),
        ("format.shadow", json!({"preset": "bottom"})),
        ("format.bevel", json!({"top": "round", "bottom": "angle", "material": "plastic", "lighting": "sunrise"})),
        ("format.rotation3d", json!({"x": 30})),
    ] {
        run_command(&mut w, command, params);
    }
    open(&mut w, "format_shape");
    run_command(&mut w, "format.options", json!({"tab": "Effects"}));
    for place in 1..6 {
        click_on(&mut w, &format!("pane.format.effects.{place}"));
        assert!(w.state().element(&format!("pane.format.effects.{place}.body")).is_some(), "section {place} is open");
    }
    let mut audit = Audit::new();
    audit.exempt.extend(palette_names(&w));
    judge_pane(&w, &mut audit, "format_shape", "every section open");
    for name in ["shadow.presets", "shadow.colour", "reflection.presets", "glow.presets", "glow.colour", "soft_edges.presets"] {
        judge_popup(&mut w, &mut audit, &format!("pane.format.{name}"));
    }
    for name in ["bevel.top.presets", "bevel.bottom.presets", "bevel.depth.colour", "bevel.contour.colour", "bevel.material", "bevel.lighting"] {
        judge_popup(&mut w, &mut audit, &format!("pane.format.{name}"));
    }
    judge_popup(&mut w, &mut audit, "pane.format.rotation.presets");
    run_command(&mut w, "format.shadow", json!({"on": false}));
    judge_pane(&w, &mut audit, "format_shape", "no shadow: the quiet fields");
    select(&mut w, &[]);
    judge_pane(&w, &mut audit, "format_shape", "nothing selected");
    finished(audit);
}

/// The pane's body and its title, which names the shape selected.
fn judge_size(w: &Window, audit: &mut Audit, at: &str) {
    judge_pane(w, audit, "size_position", at);
    audit.judge(&words_in(w, rect_of(w, "pane.size_position.title")), at);
}

#[test]
fn the_size_and_position_pane_draws_no_word_outside_the_lookup() {
    let mut w = pseudo_window(TALL);
    open(&mut w, "size_position");
    let mut audit = Audit::new();
    let (ids, page) = (shape_ids(&w), page_of(&w));
    judge_size(&w, &mut audit, "two shapes");
    select(&mut w, &ids[..1]);
    judge_size(&w, &mut audit, "one shape");
    select(&mut w, &[]);
    judge_size(&w, &mut audit, "nothing selected");
    let free = made(&mut w, "connector.add", json!({"page": page, "from": {"x": 1.0, "y": 5.0}, "to": {"x": 3.0, "y": 5.0}}));
    select(&mut w, &[free]);
    judge_size(&w, &mut audit, "a line");
    select(&mut w, &[free, ids[0]]);
    judge_size(&w, &mut audit, "a line and a shape");
    let half = made(&mut w, "connector.add", json!({"page": page, "from": {"id": ids[0]}, "to": {"x": 6.0, "y": 6.0}}));
    select(&mut w, &[half]);
    judge_size(&w, &mut audit, "a line glued at its begin");
    let both = made(&mut w, "connector.add", json!({"page": page, "from": {"id": ids[0]}, "to": {"id": ids[1]}}));
    select(&mut w, &[both]);
    judge_size(&w, &mut audit, "a line glued at both ends");
    let level = made(&mut w, "guide.add", json!({"page": page, "orientation": "horizontal", "at": 5.0}));
    run_command(&mut w, "window.explorerPick", json!({"id": level, "page": page}));
    judge_size(&w, &mut audit, "a guide");
    judge_popup(&mut w, &mut audit, "pane.size.orientation");
    run_command(&mut w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
    judge_size(&w, &mut audit, "guides and shapes");
    let upright = made(&mut w, "guide.add", json!({"page": page, "orientation": "vertical", "at": 5.0}));
    run_command(&mut w, "edit.selectByType", json!({"types": ["guide"]}));
    assert_eq!(w.state().selected_guide_ids(), [level, upright]);
    judge_size(&w, &mut audit, "two guides");
    finished(audit);
}

/// Chooses the pattern fill and then the pattern called `name` in a window of the language `code`, and answers the shape's `FillPattern`.
fn pattern_cell(code: &str, name: &str) -> Value {
    if code != "en" {
        install(Catalogs::from_owned(code, PATTERN_NAMES));
    }
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 1200.0]);
    w.rest();
    if code != "en" {
        run_command(&mut w, "window.displayLanguage", json!({"code": code}));
    }
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    let (id, page) = (shape_ids(&w)[0], page_of(&w));
    select(&mut w, &[id]);
    open(&mut w, "format_shape");
    click_on(&mut w, "pane.format.fill.pattern");
    let tile = w.query_by_label(name).map(|node| node.rect().center());
    click(&mut w, tile.unwrap_or_else(|| panic!("no pattern tile is named {name:?} in the language {code}")));
    w.rest();
    w.state_mut().execute("sheet.cell", &json!({"id": id, "page": page, "cell": "FillPattern"})).unwrap()
}

#[test]
fn a_pattern_chosen_in_another_language_writes_the_same_cell() {
    let english = pattern_cell("en", "Speckle");
    assert_eq!(english["value"].as_f64(), Some(9.0), "{english}");
    assert_eq!(pattern_cell("de", "Sprenkel"), english);
}

#[test]
fn a_sentence_with_values_keeps_them_in_another_language() {
    install(Catalogs::from_owned("de", TURNED));
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 1200.0]);
    w.rest();
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
    let id = shape_ids(&w)[0];
    select(&mut w, &[id]);
    run_command(&mut w, "format.gradient", json!({"on": true}));
    open(&mut w, "format_shape");
    let said = spoken(&w, body(&w, "format_shape"));
    assert!(said.iter().any(|t| t.ends_with(" % an Haltepunkt 1")), "the first stop's tip is not the language's: {said:?}");
    open(&mut w, "size_position");
    let title = words_in(&w, rect_of(&w, "pane.size_position.title"));
    assert!(title.iter().any(|t| t.ends_with(" – Maße und Lage")), "the title is not the language's: {title:?}");
}

fn painted_with_sizes(w: &Window) -> Vec<Painted> {
    fn read(shape: &Shape, clip: Rect, into: &mut Vec<Painted>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| read(s, clip, into)),
            Shape::Text(t) => into.push(Painted {
                words: t.galley.text().to_owned(),
                at: t.pos,
                right: t.visual_bounding_rect().right(),
                clip_right: clip.right(),
                lines: t.galley.rows.len(),
                cut: t.galley.elided,
            }),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        read(&clipped.shape, clipped.clip_rect, &mut found);
    }
    found
}

/// Drags the dock's left side to the right until the panes are at their least width.
fn narrowest(w: &mut Window) {
    let dock = rect_of(w, "panes");
    // The handle lies inside the dock: the side itself is the drawing area's. The drag goes past the least width, and not past the window: a pointer that has left it drags nothing.
    drag(w, pos2(dock.left() + 2.0, dock.center().y), vec2(dock.width() - 20.0, 0.0));
    w.rest();
    let width = rect_of(w, "panes").width();
    assert!(width <= NARROWEST + 1.0, "the panes are {width} points wide, not at their least");
}

/// Nothing of the pane `word` stands past its sides: no control, named `prefix` and more, and no word.
fn assert_fits(w: &Window, word: &str, prefix: &str) {
    let area = body(w, word);
    for (name, rect, _) in elements_named(w, prefix) {
        assert!(
            rect.left() >= area.left() - 0.5 && rect.right() <= area.right() + 0.5,
            "{name} is pushed out of the pane: {rect:?} is not in {area:?}"
        );
    }
    for text in painted_with_sizes(w) {
        // A value cut by its own box ends well before the pane does: what the pane's side cuts is lost.
        if area.contains(text.at) && text.clip_right >= area.right() - 8.0 {
            assert!(text.right <= area.right() + 0.5, "{:?} runs past the side of the pane {area:?}", text.words);
        }
    }
}

/// What stands at the left of the pane `word`: its captions.
fn captions(w: &Window, word: &str) -> Vec<Painted> {
    let area = body(w, word);
    painted_with_sizes(w).into_iter().filter(|t| area.contains(t.at) && t.at.x < area.left() + 40.0).collect()
}

#[test]
fn a_pane_fits_its_words_in_the_pseudo_language() {
    let mut w = pseudo_window(NARROW_TALL);
    open(&mut w, "format_shape");
    narrowest(&mut w);
    let words: Vec<String> = captions(&w, "format_shape").into_iter().map(|t| t.words).collect();
    assert!(words.iter().any(|t| t.starts_with("⟦Begin Arrow type")), "the captions are not looked up: {words:?}");
    assert_fits(&w, "format_shape", "pane.format.");
    install(Catalogs::from_owned("de", LONG_CAPTION));
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    let long = captions(&w, "format_shape").into_iter().find(|t| t.words.starts_with("Art der Pfeilspitze"));
    let long = long.unwrap_or_else(|| panic!("the long caption is not drawn"));
    assert!(long.lines > 1 || long.cut, "the long caption is neither wrapped nor cut");
    assert_fits(&w, "format_shape", "pane.format.");
    run_command(&mut w, "window.displayLanguage", json!({"code": "pseudo"}));
    open(&mut w, "size_position");
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": false}));
    let ids = shape_ids(&w);
    select(&mut w, &ids[..1]);
    let said = words_in(&w, body(&w, "size_position"));
    assert!(said.iter().any(|t| t == "⟦Width⟧"), "the captions are not looked up: {said:?}");
    assert_fits(&w, "size_position", "pane.size.");
}
