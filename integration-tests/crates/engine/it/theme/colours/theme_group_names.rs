//! The names that stand on the groups of the BPMN and the UML stencils take the face and the colour of the page's theme (and its vector).
//! A group follows no style, so its master asks the theme for its words. With no theme a name looks as the words on any group do.
//!
//! The theme answers for a fill of the group's own, and a group paints none: what the name stands on is a member, and the colour that is drawn reads there.
//!
//! A command writes the name on the group. What a person types on a BPMN figure goes to its `Label` member, which follows the theme as every shape does.

use std::collections::BTreeSet;

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::draw::typing_target;
use diacraft_engine::formatting::{Rgb, look_of};
use serde_json::{Value, json};

use super::theme_text_on_fill::{THEMES, seen_contrast};
use crate::draw::shapes::edit::{doc, id_of};
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::native_common::{Dir, opened};

macro_rules! variants_of {
    ($($name:ident: $theme:literal),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                every_name_reads_in_the_four_variants($theme);
            }
        )*
    };
}

variants_of! {
    a_name_on_a_group_reads_in_each_variant_of_tidepool: "tidepool",
    a_name_on_a_group_reads_in_each_variant_of_fernwood: "fernwood",
    a_name_on_a_group_reads_in_each_variant_of_cinderglow: "cinderglow",
    a_name_on_a_group_reads_in_each_variant_of_inkstone: "inkstone",
    a_name_on_a_group_reads_in_each_variant_of_plumline: "plumline",
}

/// The lowest contrast asked of a name as it is drawn. The colour reads at 4.5 to 1 at the middle of a gradient, and a name that begins at the left edge of a header may stand on its darker end.
const AT_LEAST: f64 = 2.5;

/// A master of each kind of figure with the stencil it is in, and whether its name stands on the paper: beside the figure, or in one that paints no fill.
const NAMED: [(&str, &str, bool); 8] = [
    ("bpmn", "bpmn.task", false),
    ("bpmn", "bpmn.gateway", true),
    ("bpmn", "bpmn.start-event", true),
    ("bpmn", "bpmn.data-object", true),
    ("bpmn", "bpmn.text-annotation", true),
    ("uml-class", "uml-class.class", false),
    ("uml-component", "uml-component.component", false),
    ("uml-deployment", "uml-deployment.node", false),
];

/// The face and the colour of the words of a shape.
type Look = (Option<String>, Rgb);

/// A new drawing with `theme`.
fn drawing(theme: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({ "theme": theme }));
    s
}

/// Drops one of each of [`NAMED`] with a name on it. → their numbers, in that order.
fn drop_named(s: &mut Session) -> Vec<u32> {
    let mut ids = Vec::new();
    for ((stencil, master, _), k) in NAMED.iter().zip(0_u8..) {
        let (x, y) = (1.5 + 2.5 * f64::from(k % 4), 2.0 + 3.0 * f64::from(k / 4));
        let id = id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": y})));
        run(s, "shape.set_text", json!({"id": id, "text": "Name"}));
        ids.push(id);
    }
    ids
}

/// The looks of the words of the shapes `ids` of the first page.
fn words_of(d: &Document, ids: &[u32]) -> Vec<Look> {
    let page = d.pages.get(0).expect("the first page").id;
    look_of(d, page, ids).expect("the looks").into_iter().map(|look| (look.font, look.color)).collect()
}

/// The look of a word on a group that a person made of two rectangles, which asks no theme.
fn plain_words() -> Look {
    let mut s = drawing("none");
    let ids: Vec<u32> =
        [2.0, 5.0].iter().map(|x| id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0})))).collect();
    let group = id_of(&run(&mut s, "shape.group", json!({ "ids": ids })));
    run(&mut s, "shape.set_text", json!({"id": group, "text": "Name"}));
    words_of(doc(&s), &[group]).remove(0)
}

/// The body face and the dark colour of a theme of the catalogue.
fn face_and_dark(s: &mut Session, theme: &str) -> (String, Rgb) {
    let listed = run(s, "theme.list", json!({}));
    let held = listed["themes"].as_array().expect("the themes").iter().find(|held| held["id"] == theme).expect("the theme");
    let word = |value: &Value| value.as_str().expect("a word").to_owned();
    let hex = word(&held["colours"]["dark1"]);
    let channel = |at: usize| u8::from_str_radix(&hex[at..at + 2], 16).expect("a channel");
    (word(&held["fonts"]["body"]), Rgb(channel(1), channel(3), channel(5)))
}

/// Holds the names of `ids`, which stand for [`NAMED`] in order, to the theme `theme`: each is in the theme's body face, and in its dark colour where it stands on the paper.
#[track_caller]
fn assert_of_the_theme(s: &mut Session, ids: &[u32], theme: &str, when: &str) {
    let (face, dark) = face_and_dark(s, theme);
    for ((_, master, on_the_paper), (font, color)) in NAMED.iter().zip(words_of(doc(s), ids)) {
        assert_eq!(font.as_deref(), Some(face.as_str()), "{when}: the face of {master} on {theme}");
        if *on_the_paper {
            assert_eq!(color, dark, "{when}: the colour of {master} on {theme}");
        }
    }
}

/// The shapes of `read` at the places that the shapes `ids` have on the first page of `made`.
fn at_the_same_places(made: &Document, read: &Document, ids: &[u32]) -> Vec<u32> {
    let shapes = |d: &Document| -> Vec<u32> { d.pages.get(0).expect("the first page").shapes.iter().map(|shape| shape.id).collect() };
    let (was, is) = (shapes(made), shapes(read));
    assert_eq!(was.len(), is.len(), "as many shapes");
    ids.iter().map(|id| is[was.iter().position(|held| held == id).expect("a shape of the page")]).collect()
}

/// The names of [`NAMED`] on `theme` against what one sees behind them, in the picture.
fn every_name_reads_in_the_four_variants(theme: &str) {
    let mut s = drawing(theme);
    let ids = drop_named(&mut s);
    let mut lost = Vec::new();
    for variant in 0..4 {
        run(&mut s, "theme.variant", json!({ "variant": variant }));
        let d = doc(&s);
        // The names stand where typing on the groups goes.
        let holders: Vec<u32> = ids.iter().map(|id| typing_target(d, 1, *id)).collect();
        for (((_, master, _), id), (_, color)) in NAMED.iter().zip(&holders).zip(words_of(d, &holders)) {
            let seen = seen_contrast(d, *id, color).expect("the name is drawn");
            if seen < AT_LEAST {
                lost.push(format!("variant {variant}: {master} has {color:?}, {seen:.2}:1"));
            }
        }
    }
    assert!(lost.is_empty(), "{theme}: {} of {} names cannot be read:\n{}", lost.len(), 4 * ids.len(), lost.join("\n"));
}

#[test]
fn the_name_on_a_group_is_in_the_face_and_the_colour_of_each_theme_in_turn() {
    let faces: BTreeSet<String> = THEMES.iter().map(|theme| face_and_dark(&mut drawing("none"), theme).0).collect();
    assert!(faces.len() > 1, "the themes have different faces: {faces:?}");
    let mut s = drawing(THEMES[0]);
    let ids = drop_named(&mut s);
    assert_of_the_theme(&mut s, &ids, THEMES[0], "dropped");
    for theme in &THEMES[1..] {
        run(&mut s, "theme.apply", json!({ "theme": theme }));
        assert_of_the_theme(&mut s, &ids, theme, "after another theme");
    }
}

#[test]
fn with_no_theme_and_with_the_theme_taken_off_a_name_looks_as_the_words_on_any_group_do() {
    let plain = plain_words();
    let mut s = drawing("none");
    let ids = drop_named(&mut s);
    assert_eq!(words_of(doc(&s), &ids), vec![plain.clone(); ids.len()], "no theme");
    run(&mut s, "theme.apply", json!({"theme": THEMES[0]}));
    assert_of_the_theme(&mut s, &ids, THEMES[0], "a theme applied later");
    run(&mut s, "theme.apply", json!({"theme": "none"}));
    assert_eq!(words_of(doc(&s), &ids), vec![plain; ids.len()], "the theme taken off");
}

#[test]
fn with_apply_theme_to_new_shapes_off_a_name_stays_plain_until_a_theme_is_chosen() {
    let mut s = drawing(THEMES[0]);
    run(&mut s, "theme.apply_to_new_shapes", json!({"on": false}));
    let ids = drop_named(&mut s);
    assert_eq!(words_of(doc(&s), &ids), vec![plain_words(); ids.len()]);
    run(&mut s, "theme.apply", json!({"theme": THEMES[1]}));
    assert_of_the_theme(&mut s, &ids, THEMES[1], "a theme chosen later");
}

#[test]
fn a_file_of_each_format_gives_the_names_back_as_they_were_and_they_take_the_next_theme() {
    let dir = Dir::new();
    let mut s = drawing(THEMES[0]);
    let ids = drop_named(&mut s);
    let made = words_of(doc(&s), &ids);
    for ext in ["vsdx", "diacraft", "odg"] {
        let path = dir.path(&format!("names.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = opened(&path);
        let read = at_the_same_places(doc(&s), doc(&again), &ids);
        assert_eq!(words_of(doc(&again), &read), made, "{ext}");
        run(&mut again, "theme.apply", json!({"theme": THEMES[1]}));
        assert_of_the_theme(&mut again, &read, THEMES[1], ext);
    }
}

/// `save` fails for a save whose check reads the file back and finds a difference.
#[test]
fn an_edit_saved_into_an_odg_leaves_the_names_as_they_were() {
    let dir = Dir::new();
    let mut s = drawing(THEMES[0]);
    let ids = drop_named(&mut s);
    let path = dir.path("names.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut again = opened(&path);
    let read = at_the_same_places(doc(&s), doc(&again), &ids);
    run(&mut again, "shape.move", json!({"ids": [read[0]], "dx": 0.25, "dy": 0.0}));
    save(&mut again);
    let last = opened(&path);
    let kept = at_the_same_places(doc(&again), doc(&last), &read);
    assert_eq!(words_of(doc(&last), &kept), words_of(doc(&s), &ids));
}
