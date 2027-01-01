//! The words typed on a part of a structure on a page with a theme have the colour that the theme gives, not the default that the call of the theme names: typed on a part, typed before
//! the theme is chosen, put by a command that makes parts, undone and done again, pasted from a page with no theme or another theme, and in the file opened again.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Value as Calc};
use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{THEMES, of};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::proof::proof_common::text_of;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

const FERNWOOD_WORDS: &str = "#1e2a20";

/// The parts of each kind of structure on page 1, made with no words.
struct Structures {
    frame: u32,
    lanes: Vec<u32>,
    phases: Vec<u32>,
    pool: Vec<u32>,
    container: u32,
    design: u32,
    callout: u32,
}

impl Structures {
    fn new(s: &mut Session) -> Structures {
        let flow = run(s, "swimlane.create", json!({"lanes": 2, "phases": 2, "x": 1.0, "y": 7.0, "length": 6.0, "label": "", "phase_label": ""}));
        let before: Vec<u32> = doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        drop_shape(s, "bpmn.pool", 12.0, 5.0);
        let pool = doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).filter(|id| !before.contains(id)).collect();
        let container = id_of(&run(s, "container.add", json!({"style": "strip", "x": 2.0, "y": 2.0})));
        let design = id_of(&run(s, "container.add", json!({"style": "marsh-header", "x": 5.5, "y": 2.0})));
        let callout = id_of(&run(s, "callout.insert", json!({"style": "text_line", "x": 9.0, "y": 2.0})));
        Structures {
            frame: number(&flow["frame"]),
            lanes: numbers(&flow["lanes"]),
            phases: numbers(&flow["phases"]),
            pool,
            container,
            design,
            callout,
        }
    }

    fn all(&self) -> Vec<u32> {
        let mut ids = vec![self.frame, self.container, self.design, self.callout];
        ids.extend(self.lanes.iter().chain(&self.phases).chain(&self.pool));
        ids
    }

    /// Words typed on every part that holds words: the lists of a pool hold none and take none.
    fn type_all(&self, s: &mut Session) {
        for id in self.all() {
            set_text(s, 1, id, "Order handling");
        }
    }
}

/// The places of every shape of the page `page`, the members of groups too.
fn every_shape(d: &Document, page: u32) -> Vec<ShapeRef> {
    let mut work: Vec<(Vec<u32>, &diacraft_doc::Shape)> =
        d.page(page).unwrap().shapes.iter().enumerate().map(|(n, shape)| (vec![u32::try_from(n).unwrap()], shape.as_ref())).collect();
    let mut all = Vec::new();
    while let Some((path, shape)) = work.pop() {
        all.push(ShapeRef { owner: Owner::Page(page), path: path.clone() });
        work.extend(shape.children.iter().enumerate().map(|(n, child)| {
            let mut path = path.clone();
            path.push(u32::try_from(n).unwrap());
            (path, child.as_ref())
        }));
    }
    all
}

/// Every colour of words that a call of the theme gives on the page `page` is the one that a recalculation of the drawing gives.
fn assert_words_are_worked_out(s: &Session, page: u32, what: &str) {
    let d = doc(s);
    let res = Resolver::new(d);
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let mut ev = Evaluator::new(d, &mut ctx);
    let colour = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    for at in every_shape(d, page) {
        let id = d.shape(&at).unwrap().id;
        let sheet = SheetRef::Shape(at);
        let Some(cell) = res.resolve(&sheet, &colour).and_then(|found| found.value.cell.cloned()) else { continue };
        let Some(held) = cell.value.as_ref().filter(|held| !held.is_themed()) else { continue };
        if !cell.formula.text().is_some_and(|text| text.contains("THEMEVAL")) {
            continue;
        }
        let Calc::Color(rgb) = ev.evaluate(&CellAddress::new(sheet, colour.clone())) else {
            panic!("{what}: the words of shape {id} come to no colour");
        };
        let worked = format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b);
        assert_eq!(held.text().to_ascii_lowercase(), worked, "{what}: the words of shape {id}, {}", cell.formula.text().unwrap());
    }
}

/// The colour of the words of each of the shapes `ids`.
fn words_of(s: &mut Session, ids: &[u32]) -> Vec<Json> {
    ids.iter().map(|id| of(s, *id, "color")).collect()
}

/// Saved in each format and opened again the words of `ids` have the colours they had.
fn assert_opened_again(s: &mut Session, ids: &[u32], what: &str) {
    let was = words_of(s, ids);
    let dir = Dir::new();
    for name in ["words.vsdx", "words.diacraft", "words.odg"] {
        run(s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(name)}));
        assert_eq!(words_of(&mut back, ids), was, "{what}: {name} opened again");
    }
}

fn number(of: &Json) -> u32 {
    u32::try_from(of.as_u64().unwrap()).unwrap()
}

fn numbers(of: &Json) -> Vec<u32> {
    of.as_array().unwrap().iter().map(number).collect()
}

fn set_text(s: &mut Session, page: u32, id: u32, text: &str) {
    run(s, "shape.set_text", json!({"page": page, "id": id, "text": text}));
}

#[test]
fn the_title_typed_on_the_flowchart_of_the_template_has_the_words_of_the_theme() {
    let mut s = blank_session();
    run(&mut s, "file.new", json!({"template": "cross_functional_flowchart"}));
    set_text(&mut s, 1, 1, "Order handling");
    assert_eq!(of(&mut s, 1, "color"), FERNWOOD_WORDS);
    assert_words_are_worked_out(&s, 1, "the template");
    check_session(&s).unwrap();
}

#[test]
fn the_title_typed_on_a_new_flowchart_under_a_theme_has_the_words_of_the_theme() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    let flow = run(&mut s, "swimlane.create", json!({"lanes": 2, "phases": 1}));
    let frame = number(&flow["frame"]);
    set_text(&mut s, 1, frame, "Order handling");
    assert_eq!(of(&mut s, frame, "color"), FERNWOOD_WORDS);
    assert_words_are_worked_out(&s, 1, "a new flowchart");
    check_session(&s).unwrap();
}

/// Every theme variant: words typed on parts that had none under the theme, then saved and opened.
fn words_typed_under(theme: &str) {
    for variant in 0..4 {
        let what = format!("{theme} variant {variant}");
        let mut s = blank_session();
        run(&mut s, "theme.apply", json!({"theme": theme, "variant": variant}));
        let parts = Structures::new(&mut s);
        parts.type_all(&mut s);
        assert_words_are_worked_out(&s, 1, &what);
        assert_opened_again(&mut s, &parts.all(), &what);
        check_session(&s).unwrap();
    }
}

#[test]
fn words_typed_under_tidepool_have_its_colours() {
    words_typed_under(THEMES[0]);
}

#[test]
fn words_typed_under_fernwood_have_its_colours() {
    words_typed_under(THEMES[1]);
}

#[test]
fn words_typed_under_cinderglow_have_its_colours() {
    words_typed_under(THEMES[2]);
}

#[test]
fn words_typed_under_inkstone_have_its_colours() {
    words_typed_under(THEMES[3]);
}

#[test]
fn words_typed_under_plumline_have_its_colours() {
    words_typed_under(THEMES[4]);
}

/// Words typed before a theme is chosen, then under one, then under another.
#[test]
fn words_typed_before_a_theme_take_the_colours_of_each_theme_chosen() {
    let mut s = blank_session();
    let parts = Structures::new(&mut s);
    parts.type_all(&mut s);
    for theme in THEMES {
        run(&mut s, "theme.apply", json!({"theme": theme}));
        assert_words_are_worked_out(&s, 1, theme);
        set_text(&mut s, 1, parts.frame, theme);
        assert_words_are_worked_out(&s, 1, theme);
    }
}

/// A range typed as the window types it, `swimlane.insert` and `swimlane.insert_phase` with labels, undo and redo.
#[test]
fn a_part_made_or_typed_by_a_command_has_the_words_of_the_theme_after_undo_and_redo_too() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    let flow = run(&mut s, "swimlane.create", json!({"lanes": 1, "phases": 1, "labels": ["Sales"], "label": "", "phase_label": ""}));
    let frame = number(&flow["frame"]);
    run(&mut s, "swimlane.insert", json!({"label": "Support"}));
    run(&mut s, "swimlane.insert_phase", json!({"label": "Second"}));
    assert_words_are_worked_out(&s, 1, "parts inserted");
    run(&mut s, "shape.set_text", json!({"page": 1, "id": frame, "edits": [{"start": 0, "end": 0, "text": "Order handling"}]}));
    assert_eq!(of(&mut s, frame, "color"), FERNWOOD_WORDS);
    assert_words_are_worked_out(&s, 1, "typed as a range");
    run(&mut s, "edit.undo", json!({}));
    assert_words_are_worked_out(&s, 1, "undone");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(of(&mut s, frame, "color"), FERNWOOD_WORDS);
    assert_words_are_worked_out(&s, 1, "done again");
    check_session(&s).unwrap();
}

/// A flowchart with a title, copied from a page with a theme to a page with another theme or with none, has that page's words, and its frame the fill and the line of a flowchart made there. One made with no
/// theme reads no theme, as a paste keeps what the source had.
#[test]
fn a_pasted_flowchart_has_the_words_of_the_theme_of_the_page_it_is_pasted_on() {
    for (source, target, words) in [("tidepool", "fernwood", FERNWOOD_WORDS), ("tidepool", "none", "#ffffff"), ("none", "fernwood", "#ffffff")] {
        let what = format!("{source} pasted on {target}");
        let mut s = blank_session();
        run(&mut s, "theme.apply", json!({"theme": source}));
        let flow = run(&mut s, "swimlane.create", json!({"lanes": 2, "phases": 1}));
        set_text(&mut s, 1, number(&flow["frame"]), "Order handling");
        run(&mut s, "edit.copy", json!({}));
        let page = number(&run(&mut s, "page.add", json!({}))["id"]);
        run(&mut s, "theme.apply", json!({"theme": target, "page": page}));
        let pasted = numbers(&run(&mut s, "edit.paste", json!({"page": page}))["ids"]);
        let title = pasted.into_iter().find(|id| text_of(&s, page, *id) == "Order handling").unwrap();
        if source != "none" {
            let made = number(&run(&mut s, "swimlane.create", json!({"page": page, "lanes": 1, "x": 1.0, "y": 3.0}))["frame"]);
            let shown = run(&mut s, "shape.formatting", json!({"page": page, "ids": [title, made]}));
            for key in ["fill", "line"] {
                assert_eq!(shown["shapes"][0][key], shown["shapes"][1][key], "{what}: the {key} of the frame");
            }
        }
        assert_words_are_worked_out(&s, page, &what);
        let color = run(&mut s, "shape.formatting", json!({"page": page, "ids": [title]}))["shapes"][0]["color"].clone();
        assert_eq!(color, words, "{what}");
        check_session(&s).unwrap();
    }
}

/// With no theme the words on a filled bar stay white, and a colour given by hand stays under a theme.
#[test]
fn words_stay_white_with_no_theme_and_a_colour_given_by_hand_stays() {
    let mut s = blank_session();
    let flow = run(&mut s, "swimlane.create", json!({"lanes": 1}));
    let frame = number(&flow["frame"]);
    set_text(&mut s, 1, frame, "Order handling");
    assert_eq!(of(&mut s, frame, "color"), "#ffffff");

    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    let flow = run(&mut s, "swimlane.create", json!({"lanes": 1}));
    let frame = number(&flow["frame"]);
    set_text(&mut s, 1, frame, "Order handling");
    run(&mut s, "text.format", json!({"ids": [frame], "color": "#ff0000"}));
    set_text(&mut s, 1, frame, "Orders");
    assert_eq!(of(&mut s, frame, "color"), "#ff0000");
    check_session(&s).unwrap();
}
