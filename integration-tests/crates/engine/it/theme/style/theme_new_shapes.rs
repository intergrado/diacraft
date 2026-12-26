//! Apply Theme to New Shapes: the person's setting `theme.apply_to_new_shapes`, which is not part of a drawing, and what every
//! command that makes a shape does while it is off. The drawings are made in code.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_calc::{Budget, EvalResult, Value as Calc};
use diacraft_doc::{Cell, CellAddr, CellName, Links, Owner, Resolver, Row, RowKey, Section, SectionKey, Shape, Sheet, SheetRef};
use diacraft_engine::external::Kind;
use diacraft_engine::startup_wizard::{Prepared, Progress};
use diacraft_engine::{ClipboardOffer, EngineError, Received, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::io::clipboard::external_command::read_of;
use crate::io::clipboard::external_paste::png_bytes;
use crate::{blank_session, check_session, run, snapshot};

const MAKERS: &[Maker] = &[
    Maker { name: "drop", setup: &[], command: "shape.drop", params: r#"{"master":"rectangle","page":1,"x":3,"y":4}"#, receive: None },
    Maker { name: "text box", setup: &[], command: "text.box", params: r#"{"page":1,"x":3,"y":4,"text":"Hi"}"#, receive: None },
    Maker { name: "drawn", setup: &[], command: "shape.draw", params: r#"{"page":1,"tool":"rectangle","points":[[2,2],[4,3]]}"#, receive: None },
    Maker {
        name: "connector",
        setup: &[("shape.drop", r#"{"master":"rectangle","page":1,"x":2,"y":6}"#), ("shape.drop", r#"{"master":"rectangle","page":1,"x":6,"y":6}"#)],
        command: "connector.add",
        params: r#"{"from":{"id":1},"to":{"id":2}}"#,
        receive: None,
    },
    Maker {
        name: "callout",
        setup: &[("shape.drop", r#"{"master":"rectangle","page":1,"x":3,"y":4}"#)],
        command: "callout.insert",
        params: r#"{"ids":[1],"style":"speech_box"}"#,
        receive: None,
    },
    Maker { name: "container", setup: &[], command: "container.add", params: r#"{"x":4,"y":4}"#, receive: None },
    Maker { name: "swimlanes", setup: &[], command: "swimlane.create", params: r#"{"x":1,"y":8,"lanes":2,"phases":2}"#, receive: None },
    Maker {
        name: "lane added",
        setup: &[("swimlane.create", r#"{"x":1,"y":8,"lanes":2,"phases":2}"#)],
        command: "swimlane.insert",
        params: r#"{"lane":3}"#,
        receive: None,
    },
    Maker {
        name: "autoconnect of a master",
        setup: &[("shape.drop", r#"{"master":"rectangle","page":1,"x":2,"y":6}"#)],
        command: "connector.autoconnect",
        params: r#"{"from":1,"direction":"right","master":"ellipse"}"#,
        receive: None,
    },
    Maker { name: "legacy drop", setup: &[], command: "shape.drop", params: r#"{"master":"legacy.rectangle","page":1,"x":3,"y":4}"#, receive: None },
    Maker {
        name: "planting key",
        setup: &[],
        command: "shape.drop",
        params: r#"{"master":"garden-planning.planting-key","page":1,"x":3,"y":4}"#,
        receive: None,
    },
    Maker {
        name: "link of a position to its manager",
        setup: &[
            ("shape.drop", r#"{"master":"orgchart.executive","page":1,"x":3,"y":8}"#),
            ("shape.drop", r#"{"master":"orgchart.position","page":1,"x":7,"y":2}"#),
        ],
        command: "orgchart.link",
        params: r#"{"id":"$last","manager":"$first"}"#,
        receive: None,
    },
    Maker {
        name: "gantt chart given more tasks",
        setup: GANTT_WHILE_OFF,
        command: "gantt.chart",
        params: r#"{"id":"$last","tasks":8}"#,
        receive: None,
    },
    Maker { name: "gantt task added", setup: GANTT_WHILE_OFF, command: "gantt.task", params: r#"{"action":"new","ids":["$last"]}"#, receive: None },
    Maker {
        name: "gantt task added from the menu",
        setup: GANTT_WHILE_OFF,
        command: "shape.run_action",
        params: r#"{"id":"$last","row":"NewTask"}"#,
        receive: None,
    },
    Maker {
        name: "timeline given other dates",
        setup: &[("theme.apply_to_new_shapes", r#"{"on":false}"#), ("shape.drop", r#"{"master":"timeline.block-timeline","page":1,"x":5,"y":4}"#)],
        command: "timeline.configure",
        params: r#"{"id":"$last","start":"2031-01-01","finish":"2032-01-01"}"#,
        receive: None,
    },
    Maker {
        name: "dimension of a wall",
        setup: &[("shape.drop", r#"{"master":"walls-shell-structure.wall","page":1,"x":4,"y":4}"#)],
        command: "shape.run_action",
        params: r#"{"id":"$last","row":"AddaDimension"}"#,
        receive: None,
    },
    Maker {
        name: "shape report placed",
        setup: &[("shape.drop", r#"{"master":"rectangle","page":1,"x":3,"y":4}"#)],
        command: "report.run",
        params: r#"{"report":"inventory","place":true}"#,
        receive: None,
    },
    Maker {
        name: "data graphic legend",
        setup: LEGEND_SETUP,
        command: "data_graphic.legend",
        params: r#"{"direction":"horizontal"}"#,
        receive: None,
    },
    Maker {
        name: "picture pasted from another program",
        setup: &[],
        command: "edit.paste_external",
        params: r#"{"page":1,"x":3,"y":4}"#,
        receive: Some(receive_picture),
    },
    Maker {
        name: "text pasted from another program",
        setup: &[],
        command: "edit.paste_external",
        params: r#"{"page":1,"x":3,"y":4}"#,
        receive: Some(receive_text),
    },
    Maker {
        name: "link pasted from another program",
        setup: &[],
        command: "edit.paste_hyperlink",
        params: r#"{"address":"https://example.org/a","page":1,"x":3,"y":4}"#,
        receive: None,
    },
];

/// A Gantt chart made while the setting is off, so that the parts it already has hold their own look.
const GANTT_WHILE_OFF: &[(&str, &str)] =
    &[("theme.apply_to_new_shapes", r#"{"on":false}"#), ("shape.drop", r#"{"master":"gantt.gantt-chart-frame","page":1,"x":5,"y":4}"#)];

/// A rectangle whose name colours it, for a legend to show.
const LEGEND_SETUP: &[(&str, &str)] = &[
    ("shape.drop", r#"{"master":"rectangle","page":1,"x":3,"y":5}"#),
    ("shapedata.define", r#"{"id":1,"fields":[{"label":"Name","name":"Name","type":"string","value":"Ann"}]}"#),
    (
        "data_graphic.define",
        r##"{"name":"By Name","items":[{"type":"color_by_value","field":"{Name}","assignments":[{"value":"Ann","fill":"#00aa00"}]}]}"##,
    ),
    ("data_graphic.apply", r#"{"graphic":"By Name","ids":[1]}"#),
];

// ---- the builders: commands that make shapes by their own rules ----------------------------------------------------------------------------

/// Three people, a manager with two reports.
const PEOPLE: &str = "Identifier,Reports To,Name\nA,,Mina\nB,A,Jae\nC,A,Lou\n";

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

/// What a command that makes shapes does, and the setup it needs (made with the setting on, before the count). `"$first"` and `"$last"` in `params` are the `ID`s the first and the last drop of the
/// setup made.
struct Maker {
    name: &'static str,
    setup: &'static [(&'static str, &'static str)],
    command: &'static str,
    params: &'static str,
    receive: Option<fn(&mut Session)>,
}

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-new-shapes-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ---- helpers ----------------------------------------------------------------------------------------------------------------------------

fn receive_picture(s: &mut Session) {
    let content = read_of(Kind::Png, &png_bytes(192, 96));
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
}

fn receive_text(s: &mut Session) {
    let content = read_of(Kind::Text, b"Words from another program");
    assert_eq!(s.receive_clipboard(ClipboardOffer::External(&content)).unwrap(), Received::External);
}

/// A drawing whose page holds Tidepool, with no shape on it: the `Theme` style is in the drawing and no master is linked to it.
fn themed() -> Session {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    s
}

fn set(s: &mut Session, on: bool) {
    let r = run(s, "theme.apply_to_new_shapes", json!({"on": on}));
    assert_eq!(r, json!({"on": on}));
}

fn look(s: &mut Session, id: u32) -> Value {
    let mut look = run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone();
    look.as_object_mut().unwrap().remove("id");
    // How the effects take the theme is which cells call it and the scheme numbers, which a variant writes on a shape that began to follow it: the picture is what is compared.
    look.as_object_mut().unwrap().remove("shadow_theme");
    look.as_object_mut().unwrap().remove("effects_theme");
    look
}

/// What the same master looks like on a drawing that has no theme: its own look.
fn own_look(master: &str) -> Value {
    let mut s = blank_session();
    let id = drop_shape(&mut s, master, 3.0, 4.0);
    look(&mut s, id)
}

/// What the same master looks like on a themed drawing with the setting on.
fn themed_look(master: &str) -> Value {
    let mut s = themed();
    let id = drop_shape(&mut s, master, 3.0, 4.0);
    look(&mut s, id)
}

/// Whether the shape selects a theme: `ISTHEMED()`, the colour scheme of the shape is above 0.
fn selects_a_theme(s: &Session, id: u32) -> bool {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    match diacraft_calc::evaluate_text(d, &SheetRef::Shape(at), None, "ISTHEMED()", &Budget::default()).result {
        EvalResult::Value(Calc::Bool(b)) => b,
        EvalResult::Value(Calc::Number(q)) => q.stored != 0.0,
        other => panic!("ISTHEMED() on {id}: {other:?}"),
    }
}

/// The style links the shape holds itself.
fn own_links(s: &Session, id: u32) -> Links {
    let d = doc(s);
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.links
}

/// The style links of the first shape of the master the instance `id` stands for.
fn master_links(s: &Session, id: u32) -> Links {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    d.master(shape.master.unwrap()).unwrap().shapes.get(0).unwrap().sheet.links
}

fn linked_to_the_theme_style(s: &Session, links: Links) -> bool {
    let style = diacraft_engine::theme::theme_style_id(doc(s));
    style.is_some() && [links.line, links.fill, links.text].contains(&style)
}

/// The colour a cell holds as the last recalculation left it (what is drawn).
fn drawn_colour(s: &Session, id: u32, cell: &str) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap();
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase()).unwrap()
}

/// The `ID` of every shape of page 1, members of groups too.
fn all_ids(s: &Session) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    let mut work: Vec<&Shape> = doc(s).page(1).unwrap().shapes.iter().map(|a| &**a).collect();
    while let Some(shape) = work.pop() {
        out.insert(shape.id);
        work.extend(shape.children.iter().map(|a| &**a));
    }
    out
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

// ---- the setting -------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_setting_is_on_at_first_and_says_what_it_is_without_a_drawing() {
    let mut s = Session::isolated();
    assert!(s.apply_theme_to_new_shapes());
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({})), json!({"on": true}));
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({"on": false})), json!({"on": false}));
    assert!(!s.apply_theme_to_new_shapes());
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({})), json!({"on": false}), "asking changes nothing");
    s.set_apply_theme_to_new_shapes(true);
    assert_eq!(run(&mut s, "theme.apply_to_new_shapes", json!({})), json!({"on": true}));
    for params in [json!({"on": "yes"}), json!({"on": 0}), json!({"off": true})] {
        assert!(matches!(s.execute("theme.apply_to_new_shapes", &params).unwrap_err(), EngineError::BadParams { .. }), "{params}");
    }
    let spec = diacraft_engine::command_specs().iter().find(|c| c.id == "theme.apply_to_new_shapes").unwrap();
    assert_eq!((spec.label, spec.menu.to_vec(), spec.journal), ("Apply Theme to New Shapes", vec!["Design", "Themes"], false));
}

#[test]
fn flipping_the_setting_is_no_undo_step_and_leaves_the_saved_state() {
    let mut s = themed();
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("saved.vsdx")}));
    assert!(!s.is_dirty());
    let before = snapshot(&s);
    set(&mut s, false);
    assert_eq!(snapshot(&s), before);
    assert!(!s.is_dirty());
    set(&mut s, true);
    assert_eq!(snapshot(&s), before);
    assert!(!s.is_dirty());
}

#[test]
fn the_setting_survives_a_new_drawing_and_a_failed_command() {
    let mut s = themed();
    set(&mut s, false);
    run(&mut s, "file.new", json!({}));
    assert!(!s.apply_theme_to_new_shapes(), "the person's, not the drawing's");
    assert!(s.execute("shape.drop", &json!({"master": "no.such", "page": 1, "x": 1, "y": 1})).is_err());
    assert!(!s.apply_theme_to_new_shapes());
}

#[test]
fn tv_v8_off_a_dropped_rectangle_is_not_linked_to_the_theme_style_and_on_again_it_is() {
    let mut s = themed();
    let held = steps(&s);
    set(&mut s, false);
    assert_eq!(steps(&s), held, "no step for the setting");
    let off = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    assert_eq!(steps(&s), held + 1, "the drop alone");
    assert!(!linked_to_the_theme_style(&s, own_links(&s, off)), "{:?}", own_links(&s, off));
    assert!(!linked_to_the_theme_style(&s, master_links(&s, off)));
    assert!(!selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), own_look("rectangle"));
    set(&mut s, true);
    let on = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    assert!(linked_to_the_theme_style(&s, master_links(&s, on)) || linked_to_the_theme_style(&s, own_links(&s, on)));
    assert!(selects_a_theme(&s, on));
    assert_eq!(look(&mut s, on), themed_look("rectangle"));
    // The one made while it was off keeps its own look.
    assert!(!selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), own_look("rectangle"));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_master_the_theme_already_reaches_does_not_theme_a_shape_made_while_it_is_off() {
    let mut s = themed();
    let first = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    assert!(linked_to_the_theme_style(&s, master_links(&s, first)), "the master is themed now");
    let themed_first = look(&mut s, first);
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    assert!(!selects_a_theme(&s, off));
    assert!(!linked_to_the_theme_style(&s, own_links(&s, off)), "no link is written into it");
    assert_eq!(look(&mut s, off), own_look("rectangle"));
    assert_eq!(look(&mut s, first), themed_first, "the one that was there is as it was");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_themed_drop_after_an_unthemed_one_still_follows_the_theme_through_its_master() {
    let mut s = themed();
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    set(&mut s, true);
    let on = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    assert!(linked_to_the_theme_style(&s, master_links(&s, on)), "the master follows the style");
    assert!(!linked_to_the_theme_style(&s, own_links(&s, on)), "and the instance keeps no link of its own");
    assert!(selects_a_theme(&s, on));
    assert!(!selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), own_look("rectangle"));
}

#[test]
fn a_theme_or_a_variant_applied_afterwards_gives_the_shape_the_theme() {
    let mut s = themed();
    drop_shape(&mut s, "rectangle", 3.0, 4.0);
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(selects_a_theme(&s, off));
    assert_eq!(look(&mut s, off), themed_look("rectangle"));

    let mut s = themed();
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let own = look(&mut s, off);
    run(&mut s, "theme.variant", json!({"variant": 1}));
    assert!(selects_a_theme(&s, off), "a variant goes to the shapes that hold a number of their own");
    assert_ne!(look(&mut s, off), own);
}

/// The commands that give a themed page other colours and have no shape begin to follow the theme otherwise: a variant, a colour set of ours and a custom set of the drawing.
fn recolours(s: &mut Session) -> [(&'static str, Value); 3] {
    let set = run(s, "theme.list", json!({}))["color_sets"][0]["id"].clone();
    let custom = json!({
        "accent1": "#0B6E8A", "accent2": "#C75B12", "accent3": "#3E7B27", "accent4": "#8A3FA0", "accent5": "#B08900", "accent6": "#A32638",
        "dark": "#101820", "light": "#FAFAF5", "background": "#E7EEF5"
    });
    [
        ("theme.variant", json!({"variant": 1})),
        ("theme.color_set", json!({"set": set})),
        ("theme.colors_new", json!({"name": "Harbour", "colors": custom})),
    ]
}

/// The master was never themed: the theme went on an empty page and the first shape of the master was made with the setting off. A variant and a colour set give it the theme all the same
/// as it looks when its master was themed from the start.
#[test]
fn a_variant_or_a_colour_set_themes_a_shape_whose_master_was_never_themed() {
    for (command, params) in recolours(&mut themed()) {
        let mut s = themed();
        set(&mut s, false);
        let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
        let own = look(&mut s, off);
        let r = run(&mut s, command, params.clone());
        assert!(r["shapes_linked"].as_u64().is_some_and(|n| n > 0), "{command}: the answer counts the shape that began to follow: {r}");

        let mut t = themed();
        let on = drop_shape(&mut t, "rectangle", 6.0, 4.0);
        run(&mut t, command, params);
        assert_ne!(look(&mut s, off), own, "{command}");
        assert_eq!(look(&mut s, off), look(&mut t, on), "{command}");

        run(&mut s, "edit.undo", json!({}));
        assert_eq!(look(&mut s, off), own, "{command}: one step takes it back");
        assert!(!selects_a_theme(&s, off), "{command}");
    }
}

/// A shape of another page that waits with its own 0 is not touched when the master begins to follow the style for the page the command was given.
#[test]
fn a_variant_for_one_page_leaves_the_waiting_shapes_of_another_as_they_were() {
    let mut s = themed();
    run(&mut s, "page.add", json!({"name": "Second"}));
    let second = doc(&s).pages.iter().map(|p| p.id).max().unwrap();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": second}));
    set(&mut s, false);
    let first = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let there = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": second, "x": 3, "y": 4})));
    // Its effects begin to find the theme's calls through the master, with its own numbers still 0: the picture is what is compared.
    let drawn = |s: &mut Session| {
        let mut look = run(s, "shape.formatting", json!({"ids": [there], "page": second}))["shapes"][0].clone();
        let keys = look.as_object_mut().unwrap();
        keys.remove("shadow_theme");
        keys.remove("effects_theme");
        look
    };
    let kept = drawn(&mut s);
    run(&mut s, "theme.variant", json!({"variant": 1, "page": 1}));
    assert!(selects_a_theme(&s, first));
    assert_eq!(drawn(&mut s), kept);
}

/// A shape with no master holds no number that waits for the theme: it takes a theme from `theme.apply` and from no variant or colour set.
#[test]
fn a_drawn_shape_made_while_it_is_off_takes_a_theme_from_theme_apply_only() {
    let mut s = themed();
    set(&mut s, false);
    let drawn = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2, 2], [4, 3]]})));
    let own = look(&mut s, drawn);
    for (command, params) in recolours(&mut s) {
        run(&mut s, command, params);
        assert_eq!(look(&mut s, drawn), own, "{command}");
    }
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_ne!(look(&mut s, drawn), own);
}

#[test]
fn a_colour_a_master_gives_by_a_theme_formula_stays_the_default_while_it_is_off() {
    let mut s = themed();
    set(&mut s, false);
    let off = drop_shape(&mut s, "c4.container", 3.0, 4.0);
    assert_eq!(drawn_colour(&s, off, "FillForegnd"), "#3a7fc0");
    set(&mut s, true);
    let on = drop_shape(&mut s, "c4.container", 6.0, 4.0);
    assert_ne!(drawn_colour(&s, on, "FillForegnd"), "#3a7fc0", "the theme's accent");
    assert_eq!(drawn_colour(&s, off, "FillForegnd"), "#3a7fc0");
    // And after the master was themed, a shape made while off still gets the default.
    set(&mut s, false);
    let again = drop_shape(&mut s, "c4.container", 8.0, 4.0);
    assert_eq!(drawn_colour(&s, again, "FillForegnd"), "#3a7fc0");
}

#[test]
fn a_uml_class_made_while_it_is_off_and_its_items_read_no_theme() {
    let mut s = themed();
    drop_shape(&mut s, "uml-class.class", 2.0, 6.0);
    let before = all_ids(&s);
    set(&mut s, false);
    drop_shape(&mut s, "uml-class.class", 6.0, 6.0);
    let made: Vec<u32> = all_ids(&s).difference(&before).copied().collect();
    assert!(made.len() >= 4, "{made:?}");
    for id in made {
        assert!(!selects_a_theme(&s, id), "shape {id}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// `params` with `"$first"` and `"$last"` replaced by the first and the last of the `ID`s `made`.
fn filled(params: &str, made: &[u32]) -> Value {
    let text = params
        .replace("\"$first\"", &made.first().copied().unwrap_or_default().to_string())
        .replace("\"$last\"", &made.last().copied().unwrap_or_default().to_string());
    serde_json::from_str(&text).unwrap()
}

/// The shapes `maker` made in a themed drawing with the setting `on`: each with whether it selects a theme.
fn made_by(maker: &Maker, on: bool) -> (Session, Vec<(u32, bool)>) {
    let mut s = themed();
    let mut ids = Vec::new();
    for (command, params) in maker.setup {
        let answer = run(&mut s, command, filled(params, &ids));
        ids.extend(answer["id"].as_u64().and_then(|n| u32::try_from(n).ok()));
    }
    let before = all_ids(&s);
    set(&mut s, on);
    if let Some(receive) = maker.receive {
        receive(&mut s);
    }
    run(&mut s, maker.command, filled(maker.params, &ids));
    let made: Vec<(u32, bool)> = all_ids(&s).difference(&before).map(|id| (*id, selects_a_theme(&s, *id))).collect();
    assert!(!made.is_empty(), "{}: nothing made", maker.name);
    (s, made)
}

#[test]
fn every_command_that_makes_a_shape_follows_the_setting() {
    // Every row is tried before the test fails, so that a failure names all the commands that do not obey.
    let mut wrong = Vec::new();
    for maker in MAKERS {
        let (on, made) = made_by(maker, true);
        if !made.iter().any(|(_, themed)| *themed) {
            wrong.push(format!("{}: on, a new shape takes the theme: {made:?}", maker.name));
        }
        assert_eq!(check_session(&on), Ok(()), "{}", maker.name);
        let (off, made) = made_by(maker, false);
        let themed: Vec<u32> = made.iter().filter(|(_, themed)| *themed).map(|(id, _)| *id).collect();
        if !themed.is_empty() {
            wrong.push(format!("{}: off, no new shape takes the theme: {themed:?} of {made:?}", maker.name));
        }
        let linked: Vec<u32> = made.iter().map(|(id, _)| *id).filter(|id| linked_to_the_theme_style(&off, own_links(&off, *id))).collect();
        if !linked.is_empty() {
            wrong.push(format!("{}: shapes {linked:?} link the theme style", maker.name));
        }
        assert_eq!(check_session(&off), Ok(()), "{}", maker.name);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_autoconnect_copy_keeps_the_look_of_the_shape_it_copies_whatever_the_setting_is() {
    for on in [true, false] {
        let mut s = themed();
        let from = drop_shape(&mut s, "rectangle", 2.0, 6.0);
        let source = look(&mut s, from);
        set(&mut s, on);
        let r = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
        let copy = id_of(&r);
        let now = look(&mut s, copy);
        assert_eq!(now["fill"], source["fill"], "on {on}");
        assert_eq!(now["line"], source["line"], "on {on}");
        assert!(selects_a_theme(&s, copy), "on {on}: a copy keeps what it copies");
    }
}

#[test]
fn the_next_shape_shown_is_the_shape_the_tool_would_draw_with_the_setting() {
    let mut s = themed();
    let on = run(&mut s, "document.next_formatting", json!({}))["formatting"]["fill"].clone();
    set(&mut s, false);
    let off = run(&mut s, "document.next_formatting", json!({}))["formatting"]["fill"].clone();
    assert_ne!(on, off);
    let plain = run(&mut blank_session(), "document.next_formatting", json!({}))["formatting"]["fill"].clone();
    assert_eq!(off, plain);
}

#[test]
fn a_page_with_no_theme_is_not_touched_by_the_setting() {
    let mut s = blank_session();
    set(&mut s, false);
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let d = doc(&s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    assert!(shape.sheet.cell("ColorSchemeIndex").is_none(), "no cell is written where there is no theme to keep out");
}

/// A picture pasted onto a page with no theme holds the whole sheet it had, and no link of the theme style.
#[test]
fn a_picture_pasted_on_a_page_with_no_theme_keeps_its_whole_sheet() {
    let mut s = blank_session();
    receive_picture(&mut s);
    let pasted = run(&mut s, "edit.paste_external", json!({"page": 1, "x": 3.0, "y": 4.0}));
    let id = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let formula = |source: &str, cached: &str| Cell::with_formula(source, Some(diacraft_doc::Value::from_text(cached))).with_unit("IN");
    let cells = |list: &[(&str, Cell)]| -> diacraft_doc::Cells { list.iter().map(|(name, cell)| (CellName::new(name), cell.clone())).collect() };
    let expected = Sheet {
        links: Links { line: Some(0), fill: Some(0), text: Some(0) },
        cells: cells(&[
            ("Angle", Cell::number(0.0)),
            ("FillPattern", Cell::number(0.0)),
            ("FlipX", Cell::number(0.0)),
            ("FlipY", Cell::number(0.0)),
            ("Height", Cell::inches(1.0)),
            ("ImgHeight", formula("Height*1", "1")),
            ("ImgOffsetX", Cell::inches(0.0)),
            ("ImgOffsetY", Cell::inches(0.0)),
            ("ImgWidth", formula("Width*1", "2")),
            ("LinePattern", Cell::number(0.0)),
            ("LocPinX", formula("Width*0.5", "1")),
            ("LocPinY", formula("Height*0.5", "0.5")),
            ("PinX", Cell::inches(3.0)),
            ("PinY", Cell::inches(4.0)),
            ("ResizeMode", Cell::number(0.0)),
            ("Width", Cell::inches(2.0)),
        ]),
        sections: vec![Arc::new(Section {
            cells: cells(&[
                ("NoFill", Cell::number(0.0)),
                ("NoLine", Cell::number(0.0)),
                ("NoShow", Cell::number(0.0)),
                ("NoSnap", Cell::number(0.0)),
                ("NoQuickDrag", Cell::number(0.0)),
            ]),
            rows: [
                Row::indexed(1, Some("MoveTo"), vec![("X", Cell::inches(0.0)), ("Y", Cell::inches(0.0))]),
                Row::indexed(2, Some("LineTo"), vec![("X", formula("Width", "2")), ("Y", Cell::inches(0.0))]),
                Row::indexed(3, Some("LineTo"), vec![("X", formula("Width", "2")), ("Y", formula("Height", "1"))]),
                Row::indexed(4, Some("LineTo"), vec![("X", Cell::inches(0.0)), ("Y", formula("Height", "1"))]),
                Row::indexed(5, Some("LineTo"), vec![("X", Cell::inches(0.0)), ("Y", Cell::inches(0.0))]),
            ]
            .into_iter()
            .collect(),
            ..Section::new("Geometry", Some(0))
        })],
        ..Sheet::default()
    };
    assert_eq!(shape.sheet.as_ref(), &expected);
}

/// A theme style chosen for a shape is the person asking for the theme: the shape follows the page from then on, whatever the setting is.
#[test]
fn a_quick_style_on_a_shape_made_while_it_is_off_gives_it_the_theme() {
    let mut s = themed();
    set(&mut s, false);
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    assert!(!selects_a_theme(&s, id));
    run(&mut s, "shape.quick_style", json!({"ids": [id], "row": 2, "column": 3}));
    assert!(selects_a_theme(&s, id));
}

// ---- files --------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_shape_made_while_it_is_off_keeps_its_own_look_in_both_formats() {
    let mut s = themed();
    let first = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    set(&mut s, false);
    let off = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let (kept, themed_first) = (look(&mut s, off), look(&mut s, first));
    let dir = Dir::new();
    for name in ["drawing.vsdx", "drawing.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        assert!(!selects_a_theme(&t, off), "{name}");
        assert_eq!(look(&mut t, off), kept, "{name}");
        assert_eq!(look(&mut t, first), themed_first, "{name}");
        // The drawing says nothing of the setting: a new session is on.
        assert!(t.apply_theme_to_new_shapes());
        let again = run(&mut t, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 8, "y": 4}));
        assert!(selects_a_theme(&t, id_of(&again)), "{name}");
    }
}

fn import_params(dir: &Dir, csv: &str) -> Value {
    let path = dir.path("people.csv");
    std::fs::write(&path, csv).unwrap();
    json!({"path": path, "mapping": {"identifier": 0, "reports_to": 1, "name": 2}})
}

/// How every shape of page 1 looks, members of groups too, in the order of the `ID`s. Not the fill alone: a card of the chart's first family has none, with a theme or without, and a theme
/// shows in its line and its words.
fn looks(s: &mut Session) -> Vec<(u32, Value)> {
    all_ids(s).into_iter().map(|id| (id, look(s, id))).collect()
}

/// The `ID` of the shape `top` of page 1 and of every member in it.
fn inside(s: &Session, top: u32) -> Vec<u32> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), top).unwrap_or_else(|| panic!("no shape {top}"));
    let mut work: Vec<&Shape> = vec![d.shape(&at).unwrap()];
    let mut out = Vec::new();
    while let Some(shape) = work.pop() {
        out.push(shape.id);
        work.extend(shape.children.iter().map(|a| &**a));
    }
    out.sort_unstable();
    out
}

fn reads_a_theme(s: &Session, top: u32) -> bool {
    inside(s, top).into_iter().any(|id| selects_a_theme(s, id))
}

/// How many of the shapes that draw for `top` select a theme: those with no members. A Gantt chart's bar is a group, which follows no style itself.
fn themed_leaves(s: &Session, top: u32) -> usize {
    let d = doc(s);
    let leaf = |id: &u32| d.shape(&d.find_shape(Owner::Page(1), *id).unwrap()).unwrap().children.is_empty();
    inside(s, top).into_iter().filter(|id| leaf(id) && selects_a_theme(s, *id)).count()
}

fn top_ids(s: &Session) -> Vec<u32> {
    doc(s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// The number the row `row` of the section `section` holds on the shape itself.
fn row_number(shape: &Shape, section: &str, row: &str) -> Option<f64> {
    let cell = shape.sheet.section(&SectionKey::new(section, None))?.row(&RowKey::name(row))?.cells.get("Value")?;
    cell.value.as_ref()?.number()
}

/// The top-level shape of page 1 that is the bar of the task `task` of a Gantt chart.
fn bar_of(s: &Session, task: u32) -> u32 {
    let found = doc(s).page(1).unwrap().shapes.iter().find(|shape| row_number(shape, "Property", "TaskID") == Some(f64::from(task)));
    found.unwrap_or_else(|| panic!("no bar of task {task}")).id
}

/// The days of the calendar `id`, in date order.
fn days_of(s: &Session, id: u32) -> Vec<u32> {
    let d = doc(s);
    let group = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let mut days: Vec<(f64, u32)> = group.children.iter().filter_map(|m| row_number(m, "User", "CalDay").map(|day| (day, m.id))).collect();
    days.sort_by(|a, b| a.0.total_cmp(&b.0));
    days.into_iter().map(|(_, id)| id).collect()
}

/// The marks a timeline placed, the top-level shapes tied to it, in the order of the page: the order of their dates.
fn marks_of(s: &Session, line: u32) -> Vec<u32> {
    let shapes = &doc(s).page(1).unwrap().shapes;
    shapes.iter().filter(|shape| row_number(shape, "User", "Timeline") == Some(f64::from(line))).map(|shape| shape.id).collect()
}

#[test]
fn an_imported_chart_takes_the_themes_colours_or_keeps_its_own() {
    let dir = Dir::new();
    // The stencil's own colours, on a drawing with no theme, and what the theme gives the same drawing when it is applied after.
    let mut plain = blank_session();
    run(&mut plain, "orgchart.import", import_params(&dir, PEOPLE));
    let own = looks(&mut plain);
    run(&mut plain, "theme.apply", json!({"theme": "tidepool"}));
    let theirs = looks(&mut plain);
    assert_ne!(own, theirs, "the theme changes how the cards look");
    let mut s = themed();
    run(&mut s, "orgchart.import", import_params(&dir, PEOPLE));
    assert_eq!(looks(&mut s), theirs, "on: the cards take the theme");
    assert_eq!(check_session(&s), Ok(()));
    let mut s = themed();
    set(&mut s, false);
    run(&mut s, "orgchart.import", import_params(&dir, PEOPLE));
    assert_eq!(looks(&mut s), own, "off: the stencil's own look");
    for id in top_ids(&s) {
        assert!(!reads_a_theme(&s, id), "off: shape {id} reads no theme");
    }
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(looks(&mut s), theirs, "a theme chosen later reaches them");
}

#[test]
fn the_most_people_one_import_takes_land_on_a_themed_page() {
    let dir = Dir::new();
    let mut csv = String::from("Identifier,Reports To,Name\nP0,,Boss\n");
    for i in 1..512 {
        writeln!(csv, "P{i},P{},Person {i}", (i - 1) / 8).unwrap();
    }
    let mut s = themed();
    let made = run(&mut s, "orgchart.import", import_params(&dir, &csv));
    assert_eq!(made["positions"], json!(512));
    let tops = top_ids(&s);
    assert!(tops.iter().all(|id| reads_a_theme(&s, *id)), "every card and connector takes the theme");
}

#[test]
fn five_more_tasks_with_the_setting_off_keep_their_own_look_and_the_old_bars_theirs() {
    let mut s = themed();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    let mut before = Vec::new();
    for task in 1..=5 {
        let bar = bar_of(&s, task);
        let themed = themed_leaves(&s, bar);
        assert!(themed > 0, "made with the setting on");
        before.push((themed, look(&mut s, bar)));
    }
    set(&mut s, false);
    run(&mut s, "gantt.chart", json!({"id": frame, "tasks": 10}));
    for (task, (themed, was)) in (1..=5).zip(before) {
        let bar = bar_of(&s, task);
        assert_eq!(themed_leaves(&s, bar), themed, "bar {task} keeps the theme");
        assert_eq!(look(&mut s, bar), was, "bar {task}");
    }
    for task in 6..=10 {
        assert!(!reads_a_theme(&s, bar_of(&s, task)), "the new bar {task} takes none");
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_gantt_chart_rebuilt_keeps_a_hand_coloured_bar_with_its_task() {
    let mut s = themed();
    let frame = drop_shape(&mut s, "gantt.gantt-chart-frame", 5.5, 4.0);
    let bar = bar_of(&s, 2);
    run(&mut s, "shape.format", json!({"ids": [bar], "fill": "#C0305A"}));
    let coloured = look(&mut s, bar)["fill"].clone();
    run(&mut s, "gantt.chart", json!({"id": frame, "tasks": 7}));
    let now = bar_of(&s, 2);
    assert_eq!(look(&mut s, now)["fill"], coloured, "after two tasks are added");
    // A task added after the first moves the coloured bar a row down: the colour goes with its task.
    let first = bar_of(&s, 1);
    run(&mut s, "gantt.task", json!({"action": "new", "ids": [first]}));
    let (moved, new) = (bar_of(&s, 3), bar_of(&s, 2));
    assert_eq!(look(&mut s, moved)["fill"], coloured);
    assert_ne!(look(&mut s, new)["fill"], coloured);
}

#[test]
fn a_calendar_configured_again_keeps_the_theme_and_a_hand_coloured_day() {
    let mut s = themed();
    let calendar = drop_shape(&mut s, "calendar.month", 5.5, 4.0);
    run(&mut s, "calendar.configure", json!({"id": calendar, "month": 3, "year": 2027}));
    let days = days_of(&s, calendar);
    assert_eq!(days.len(), 31);
    assert!(days.iter().all(|d| selects_a_theme(&s, *d)), "the new days follow the calendar's theme: {days:?}");
    let day = days[9];
    run(&mut s, "shape.format", json!({"ids": [day], "fill": "#C0305A"}));
    let coloured = look(&mut s, day)["fill"].clone();
    run(&mut s, "calendar.configure", json!({"id": calendar, "title": false}));
    let now = days_of(&s, calendar)[9];
    assert_eq!(look(&mut s, now)["fill"], coloured);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_calendar_made_with_the_setting_off_takes_no_theme_when_it_is_configured() {
    let mut s = themed();
    set(&mut s, false);
    let calendar = drop_shape(&mut s, "calendar.month", 5.5, 4.0);
    set(&mut s, true);
    run(&mut s, "calendar.configure", json!({"id": calendar, "month": 3, "year": 2027}));
    let themed_days: Vec<u32> = days_of(&s, calendar).into_iter().filter(|d| selects_a_theme(&s, *d)).collect();
    assert!(themed_days.is_empty(), "{themed_days:?}");
}

#[test]
fn a_hand_coloured_mark_stays_as_the_timeline_grows() {
    let mut s = themed();
    let line = drop_shape(&mut s, "timeline.block-timeline", 5.5, 4.0);
    run(&mut s, "timeline.configure", json!({"id": line, "start": "2027-01-01", "finish": "2027-04-01"}));
    let mark = marks_of(&s, line)[1];
    run(&mut s, "shape.format", json!({"ids": [mark], "fill": "#C0305A"}));
    let coloured: Vec<Value> = inside(&s, mark).into_iter().map(|id| look(&mut s, id)["fill"].clone()).collect();
    run(&mut s, "timeline.configure", json!({"id": line, "finish": "2027-07-01"}));
    let now = marks_of(&s, line)[1];
    let found: Vec<Value> = inside(&s, now).into_iter().map(|id| look(&mut s, id)["fill"].clone()).collect();
    assert_eq!(found, coloured);
}

/// A change of a position's type or family makes it again: it keeps the look it had.
#[test]
fn a_change_of_position_type_keeps_what_the_card_had() {
    for on in [true, false] {
        let mut s = themed();
        set(&mut s, on);
        let card = drop_shape(&mut s, "orgchart.position", 5.5, 4.0);
        assert_eq!(reads_a_theme(&s, card), on);
        // The other setting at the time of the change decides nothing.
        set(&mut s, !on);
        run(&mut s, "shape.run_action", json!({"id": card, "row": "Manager"}));
        assert_eq!(reads_a_theme(&s, card), on, "made with the setting {on}");
        run(&mut s, "orgchart.change_family", json!({"family": "round"}));
        assert_eq!(reads_a_theme(&s, card), on, "in another family, made with the setting {on}");
    }
}

#[test]
fn a_drawing_the_wizard_makes_obeys_the_setting_of_the_session_that_asked() {
    let dir = Dir::new();
    for follow in [true, false] {
        let params = json!({"template": "organization_chart_wizard", "units": "us", "wizard": {"input": import_params(&dir, PEOPLE)}});
        let ready = Prepared::create(params, Arc::new(Progress::default()), follow).unwrap();
        let mut s = Session::isolated();
        s.set_apply_theme_to_new_shapes(follow);
        s.accept_wizard(ready).unwrap();
        let tops = top_ids(&s);
        assert!(!tops.is_empty());
        for id in tops {
            assert_eq!(reads_a_theme(&s, id), follow, "shape {id}");
        }
    }
}

/// The shapes a template puts on its page are new shapes of the drawing made from it.
#[test]
fn the_shapes_a_template_puts_on_the_page_obey_the_setting() {
    for template in ["organization_chart", "cross_functional_flowchart"] {
        for follow in [true, false] {
            let mut s = Session::isolated();
            set(&mut s, follow);
            run(&mut s, "file.new", json!({"template": template}));
            let tops = top_ids(&s);
            assert!(!tops.is_empty(), "{template}");
            assert_eq!(tops.iter().any(|id| reads_a_theme(&s, *id)), follow, "{template}");
        }
    }
}
