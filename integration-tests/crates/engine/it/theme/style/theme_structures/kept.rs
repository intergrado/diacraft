//! What a person chose on a structure stays under a theme, and so does what its style says is filled.

use diacraft_engine::Session;
use serde_json::json;

use super::{BAR, INK, Page, RED, assert_themed, cell_number, of, paints_its_heading_alone, rule, shape};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

/// The heading's `FillPattern`: the question about the words stands outermost.
const WORDS_PATTERN: &str = concat!(
    "IF(LEN(SHAPETEXT(TheText))=0,0,",
    "IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(255,255,255)),",
    "IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(0,0,0)),1,0),1))"
);

/// The form that an earlier version wrote: the comparison of the colour stands outermost.
const OLD_PATTERN: &str = concat!(
    "IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(255,255,255)),",
    "IF(LEN(SHAPETEXT(TheText))=0,0,",
    "IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(0,0,0)),1,0)),1)"
);

/// The formula of the shape's `FillPattern`, when it has one.
fn pattern_formula(s: &Session, id: u32) -> Option<String> {
    shape(s, id).sheet.cell("FillPattern").and_then(|cell| cell.formula.text()).map(str::to_owned)
}

/// What the controls show of the shape's heading: its fill and its `FillPattern`.
fn heading(s: &mut Session, id: u32) -> (serde_json::Value, Option<f64>) {
    (of(s, id, "fill"), cell_number(s, id, "FillPattern"))
}

/// A colour chosen for a heading, an edge or a rule stays under each theme that follows, and the other parts take it. The colour that DiaCraft gives a heading is a person's too where one picked it.
#[test]
fn a_colour_that_a_person_chose_stays_and_the_rest_takes_the_theme() {
    let mut p = Page::new();
    let rule = rule(&p.s, p.cards[1]);
    run(&mut p.s, "shape.format", json!({"ids": [p.lanes[0], p.phases[0], rule], "fill": RED}));
    run(&mut p.s, "shape.format", json!({"ids": [p.container, p.cards[2]], "line": RED}));
    run(&mut p.s, "shape.format", json!({"ids": [p.lanes[1]], "fill": BAR}));
    run(&mut p.s, "shape.format", json!({"ids": [p.tinted], "line": INK}));
    for theme in ["tidepool", "cinderglow", "tidepool"] {
        run(&mut p.s, "theme.apply", json!({"theme": theme}));
        let edge = of(&mut p.s, p.beside[2], "line");
        for id in [p.lanes[0], p.phases[0]] {
            assert_eq!([of(&mut p.s, id, "fill"), of(&mut p.s, id, "line")], [json!(RED), edge.clone()], "{theme}: part {id}");
        }
        assert_eq!(of(&mut p.s, rule, "fill"), RED, "{theme}: the rule");
        assert_eq!([of(&mut p.s, p.container, "line"), of(&mut p.s, p.cards[2], "line")], [RED, RED], "{theme}: the edges");
        assert_eq!([of(&mut p.s, p.lanes[1], "fill"), of(&mut p.s, p.tinted, "line")], [BAR, INK], "{theme}: DiaCraft's own colours, picked");
        assert_eq!(of(&mut p.s, p.frame, "fill"), of(&mut p.s, p.beside[2], "fill"), "{theme}: the frame");
    }
    check_session(&p.s).unwrap();
}

/// A lane whose heading a person coloured keeps it when it moves and when a lane is put beside it, which has the theme's.
#[test]
fn a_lane_that_a_person_coloured_keeps_its_heading_when_it_moves_and_a_new_lane_has_the_themes() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "fernwood"}));
    run(&mut p.s, "shape.format", json!({"ids": [p.lanes[0]], "fill": RED}));
    run(&mut p.s, "swimlane.move", json!({"lane": p.lanes[0], "to": 1}));
    assert_eq!(of(&mut p.s, p.lanes[0], "fill"), RED);
    let new = crate::draw::shapes::edit::id_of(&run(&mut p.s, "swimlane.insert", json!({"lane": p.lanes[0]})));
    let beside = p.beside[2];
    for key in ["fill", "line", "color"] {
        assert_eq!(of(&mut p.s, new, key), of(&mut p.s, beside, key), "{key} of the new lane");
    }
    assert_eq!(of(&mut p.s, p.lanes[0], "fill"), RED);
}

/// A colour given to a lane of a pool fills the lane whole, as it did before a theme coloured its heading, and one given to a phase fills its heading. Both show with the theme, with none, and once
/// the lane is laid out again. Catches a colour that goes away with the theme, for the headings are open with none.
#[test]
fn a_colour_given_to_a_lane_of_a_pool_fills_it_whole_with_a_theme_and_with_none() {
    let mut p = Page::new();
    let (lane, phase) = (p.pool[2], p.phases[0]);
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(paints_its_heading_alone(&p.s, lane), "a theme fills the heading alone");
    run(&mut p.s, "shape.format", json!({"ids": [lane, phase], "fill": RED}));
    let shown = |p: &mut Page, what: &str| {
        for id in [lane, phase] {
            assert_eq!((of(&mut p.s, id, "fill"), cell_number(&p.s, id, "FillPattern")), (json!(RED), Some(1.0)), "{what}: {id}");
        }
        assert!(!paints_its_heading_alone(&p.s, lane), "{what}: the lane is filled whole");
        assert!(paints_its_heading_alone(&p.s, p.lanes[0]), "{what}: a lane of a flowchart fills its heading alone");
    };
    shown(&mut p, "under the theme");
    run(&mut p.s, "swimlane.resize", json!({"id": lane, "size": 1.75}));
    shown(&mut p, "laid out again");
    run(&mut p.s, "theme.apply", json!({"theme": "none"}));
    shown(&mut p, "with no theme");
    run(&mut p.s, "theme.apply", json!({"theme": "fernwood"}));
    shown(&mut p, "under the next theme");
    check_session(&p.s).unwrap();
}

/// The heading of a pool's lane with no name stays open under a theme, and takes the theme's fill the moment it has one. Its `FillPattern` asks about the words first, and a colour given to the heading without a name shows and stays when the lane gets the name.
#[test]
fn the_heading_of_a_lane_with_no_name_in_a_pool_stays_open() {
    let mut p = Page::new();
    let [pool, _, lane] = p.pool;
    let name = |s: &mut Session, text: &str| run(s, "shape.set_text", json!({"id": lane, "text": text}));
    let fills = |s: &mut Session| [pool, lane].map(|id| of(s, id, "fill"));
    assert_eq!(pattern_formula(&p.s, lane).as_deref(), Some(WORDS_PATTERN), "the formula of today");
    name(&mut p.s, "");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "no theme, no name");
    name(&mut p.s, "Shop");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "no theme, a name");
    name(&mut p.s, "");
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let theme = of(&mut p.s, p.beside[0], "fill");
    assert_eq!(fills(&mut p.s), [theme.clone(), json!("none")], "no name");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "no name: FillPattern 0");
    name(&mut p.s, "Shop");
    assert_eq!(fills(&mut p.s), [theme.clone(), theme.clone()], "a name");
    assert_eq!(heading(&mut p.s, lane), (theme.clone(), Some(1.0)), "a name: FillPattern 1");
    run(&mut p.s, "edit.undo", json!({}));
    assert_eq!(fills(&mut p.s), [theme.clone(), json!("none")], "taken back");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "name gone: FillPattern 0");
    let new = crate::draw::shapes::edit::id_of(&run(&mut p.s, "swimlane.insert", json!({"lane": lane, "label": "Sales"})));
    assert_eq!([of(&mut p.s, new, "fill"), of(&mut p.s, lane, "fill")], [theme.clone(), json!("none")], "a named lane beside it");
    run(&mut p.s, "shape.format", json!({"ids": [lane], "fill": RED}));
    assert_eq!((of(&mut p.s, lane, "fill"), paints_its_heading_alone(&p.s, lane)), (json!(RED), false), "a colour of its own");
    assert_eq!(heading(&mut p.s, lane), (json!(RED), Some(1.0)), "a colour writes a plain 1");
    name(&mut p.s, "Shop");
    assert_eq!(heading(&mut p.s, lane), (json!(RED), Some(1.0)), "the colour stays when the lane gets a name");
}

/// Saved in each format and opened again, the heading of a pool's lane without a name is open under a theme and filled once named. In the `.vsdx`, with a colour of its own in its fill and no words, the formula comes to 0.
#[test]
fn the_heading_of_a_lane_with_no_name_is_the_same_in_each_file() {
    let mut p = Page::new();
    let [_, _, lane] = p.pool;
    let name = |s: &mut Session, text: &str| run(s, "shape.set_text", json!({"id": lane, "text": text}));
    name(&mut p.s, "");
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let theme = of(&mut p.s, p.beside[0], "fill");
    let dir = Dir::new();
    for file in ["open.vsdx", "open.odg", "open.diacraft"] {
        run(&mut p.s, "file.save_as", json!({"path": dir.path(file)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(file)}));
        assert_eq!(heading(&mut back, lane), (json!("none"), Some(0.0)), "{file}: no name");
        name(&mut back, "Shop");
        assert_eq!(heading(&mut back, lane), (theme.clone(), Some(1.0)), "{file}: a name");
        name(&mut back, "");
        assert_eq!(heading(&mut back, lane), (json!("none"), Some(0.0)), "{file}: name gone");
        run(&mut back, "theme.apply", json!({"theme": "none"}));
        name(&mut back, "Shop");
        assert_eq!(heading(&mut back, lane), (json!("none"), Some(0.0)), "{file}: no theme, a name");
        name(&mut back, "");
        assert_eq!(heading(&mut back, lane), (json!("none"), Some(0.0)), "{file}: no theme, no name");
        if file == "open.vsdx" {
            run(&mut back, "theme.apply", json!({"theme": "tidepool"}));
            run(&mut back, "sheet.set_cell", json!({"id": lane, "page": 1, "cell": "FillForegnd", "formula": "RGB(255,0,0)"}));
            assert_eq!(cell_number(&back, lane, "FillPattern"), Some(0.0), "{file}: a colour of its own and no words");
        }
    }
}

/// A drawing that holds the older form of the heading's formula, where the colour comparison stands outermost, still does all of this.
#[test]
fn a_lane_whose_heading_holds_the_older_pattern_formula_still_behaves_as_today() {
    let mut p = Page::new();
    let [_, _, lane] = p.pool;
    let name = |s: &mut Session, text: &str| run(s, "shape.set_text", json!({"id": lane, "text": text}));
    let older = |s: &mut Session| {
        run(s, "sheet.set_cell", json!({"id": lane, "page": 1, "cell": "FillPattern", "formula": OLD_PATTERN}));
    };
    name(&mut p.s, "");
    older(&mut p.s);
    assert_eq!(pattern_formula(&p.s, lane).as_deref(), Some(OLD_PATTERN), "the older form");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "no theme, no name");
    name(&mut p.s, "Shop");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "no theme, a name");
    name(&mut p.s, "");
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    let theme = of(&mut p.s, p.beside[0], "fill");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "no name");
    name(&mut p.s, "Shop");
    assert_eq!(heading(&mut p.s, lane), (theme.clone(), Some(1.0)), "a name");
    name(&mut p.s, "");
    assert_eq!(heading(&mut p.s, lane), (json!("none"), Some(0.0)), "name gone");
    let dir = Dir::new();
    for file in ["older.vsdx", "older.odg", "older.diacraft"] {
        run(&mut p.s, "file.save_as", json!({"path": dir.path(file)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(file)}));
        assert_eq!(pattern_formula(&back, lane).as_deref(), Some(OLD_PATTERN), "{file}: the older form kept");
        assert_eq!(heading(&mut back, lane), (json!("none"), Some(0.0)), "{file}: no name");
        name(&mut back, "Shop");
        assert_eq!(heading(&mut back, lane), (theme.clone(), Some(1.0)), "{file}: a name");
        name(&mut back, "");
        assert_eq!(heading(&mut back, lane), (json!("none"), Some(0.0)), "{file}: name gone");
    }
    run(&mut p.s, "shape.format", json!({"ids": [lane], "fill": RED}));
    assert_eq!(heading(&mut p.s, lane), (json!(RED), Some(1.0)), "a red fill without a name");
    name(&mut p.s, "Shop");
    assert_eq!(heading(&mut p.s, lane), (json!(RED), Some(1.0)), "the red fill stays when the lane gets a name");
    older(&mut p.s);
    run(&mut p.s, "shape.format", json!({"ids": [lane], "fill": RED}));
    assert_eq!(pattern_formula(&p.s, lane), None, "the older form is known and replaced by a plain 1");
}

/// A style with a fill fills the lanes' bodies in its own colour under a theme, and one without leaves them open. The headings and the edges are the theme's with both.
#[test]
fn the_style_of_a_flowchart_goes_on_deciding_whether_the_bodies_are_filled() {
    let mut p = Page::new();
    run(&mut p.s, "theme.apply", json!({"theme": "cinderglow"}));
    for (style, inside) in
        [("fill-1", "#7098aa"), ("no-fill-2", "none"), ("side-fill-3", "#7098aa"), ("side-no-fill-1", "none"), ("no-fill-1", "none")]
    {
        run(&mut p.s, "swimlane.style", json!({"id": p.frame, "style": style}));
        for list in p.lists {
            assert_eq!(of(&mut p.s, list, "fill"), inside, "{style}: the inside");
        }
        let beside = p.beside[2];
        for id in [p.frame, p.lanes[0], p.lanes[1]] {
            for key in ["fill", "line"] {
                assert_eq!(of(&mut p.s, id, key), of(&mut p.s, beside, key), "{style}: {key} of {id}");
            }
        }
    }
    assert_themed(&mut p, "the first style again");
}

/// A decorative design of a container and of a callout keeps its own inks, and so do a look whose whole card is coloured and a control of a program's window.
#[test]
fn a_design_with_inks_of_its_own_and_a_control_of_a_window_are_left_as_they_are() {
    let mut s = blank_session();
    run(&mut s, "container.add", json!({"style": "marsh-header", "heading": "Design", "x": 2.0, "y": 8.0}));
    run(&mut s, "callout.insert", json!({"style": "tern_whisper", "x": 6.0, "y": 8.0}));
    crate::draw::shapes::edit::drop_shape(&mut s, "ui-controls.list-box", 9.0, 8.0);
    crate::draw::shapes::edit::drop_shape(&mut s, "orgchart-compact.manager", 2.0, 4.0);
    let page = |s: &mut diacraft_engine::Session| -> Vec<serde_json::Value> {
        let mut ids = Vec::new();
        let mut work: Vec<&diacraft_doc::Shape> = super::doc(s).page(1).unwrap().shapes.iter().map(|shape| &**shape).collect();
        while let Some(shape) = work.pop() {
            ids.push(shape.id);
            work.extend(shape.children.iter().map(|child| &**child));
        }
        ids.sort_unstable();
        ids.into_iter().flat_map(|id| ["fill", "line"].map(|key| of(s, id, key))).collect()
    };
    let before = page(&mut s);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(page(&mut s), before);
}

/// A UML class asks the theme for its own words and its header, and its body stays light grey: the rule of the structures changes nothing of it.
#[test]
fn a_uml_class_keeps_its_light_grey_body_and_takes_the_theme_for_its_header() {
    let mut p = Page::new();
    let class = crate::draw::shapes::edit::drop_shape(&mut p.s, "uml-class.class", 4.0, 1.5);
    let [body, header] = [0, 1].map(|n| shape(&p.s, class).children.iter().nth(n).unwrap().id);
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(of(&mut p.s, body, "fill"), "#f2f2f2");
    let beside = p.beside[0];
    assert_eq!(of(&mut p.s, header, "fill"), of(&mut p.s, beside, "fill"));
}
