//! The words of a group on a theme of DiaCraft's own. A theme leaves a group that draws nothing alone (`docs/commands/themes.md`), so the cell
//! of its words says the root style's black. What is drawn, and what every command answers, is the colour that reads on what lies under them; no cell is written.
//!
//! What the masters of the templates show is in `theme_text_on_fill.rs`, and the rule for each kind of member in `diacraft-render`'s `group_words.rs`.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef, Source};
use diacraft_engine::Session;
use diacraft_engine::draw::copy_diagram;
use diacraft_engine::draw::typing_target;
use diacraft_engine::formatting::{Rgb, look_of};
use serde_json::json;

use super::theme_text_on_fill::{THEMES, reads_as_one_colour_can, share_that_reads};
use super::theme_words_read::colours_of_text;
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;
use crate::support::native_common::Dir;

const BLACK: Rgb = Rgb(0, 0, 0);
const WHITE: Rgb = Rgb(255, 255, 255);

/// Three icons of the 3-D stencils, each of several colours under one word.
const ICONS: [(&str, &str); 3] = [
    ("workflow-departments-3d", "workflow-departments-3d.payroll"),
    ("workflow-objects-3d", "workflow-objects-3d.crate"),
    ("workflow-steps-3d", "workflow-steps-3d.request"),
];

fn color_of(s: &Session, id: u32) -> Rgb {
    look_of(doc(s), 1, &[id]).expect("the look").remove(0).color
}

/// Where the colour of the first run of the shape's words comes from.
fn source_of(d: &Document, id: u32) -> Source {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    let color = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    Resolver::new(d).resolve(&SheetRef::Shape(at), &color).expect("the cell").value.source
}

/// A new drawing with `theme` and one rectangle of the fill `fill` in a group with a word on it, and the numbers of the group and of the rectangle.
fn grouped(theme: &str, fill: &str) -> (Session, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({ "theme": theme }));
    let mut rectangle = |x: f64, y: f64| id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": y})));
    let (member, aside) = (rectangle(3.0, 4.0), rectangle(3.0, 7.0));
    run(&mut s, "shape.format", json!({"ids": [member], "fill": fill}));
    run(&mut s, "shape.resize", json!({"id": member, "x": 1.5, "y": 1.5, "width": 3.0, "height": 5.0}));
    run(&mut s, "shape.format", json!({"ids": [aside], "fill": "none"}));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [member, aside]})));
    run(&mut s, "shape.set_text", json!({"id": group, "text": "Word"}));
    (s, group, member)
}

fn svg_of(d: &Document) -> String {
    let svg = diacraft_svg::export_page(&mut diacraft_render::Renderer::new(), d, 1, &diacraft_svg::SvgOptions::default()).expect("the SVG");
    String::from_utf8(svg.bytes).expect("an SVG is text")
}

#[test]
fn a_word_typed_on_a_group_is_light_on_a_dark_member_and_dark_on_a_pale_one_on_each_theme() {
    for theme in THEMES {
        let (mut s, group, member) = grouped(theme, "#102040");
        assert_eq!(color_of(&s, group), WHITE, "{theme}: on dark blue");
        assert_eq!(source_of(doc(&s), group), source_of(doc(&grouped("none", "#102040").0), group), "{theme}: the cell is the root style's");
        run(&mut s, "shape.format", json!({"ids": [member], "fill": "#FFF0C0"}));
        assert_eq!(color_of(&s, group), BLACK, "{theme}: on a pale yellow");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(color_of(&s, group), WHITE, "{theme}: dark blue again");
    }
}

#[test]
fn an_icon_of_several_colours_has_words_that_read_on_most_of_what_lies_under_them() {
    for theme in THEMES {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        run(&mut s, "theme.apply", json!({ "theme": theme }));
        for (k, (stencil, master)) in (0_u8..).zip(ICONS) {
            let made = run(&mut s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": 1.5 + 2.0 * f64::from(k), "y": 4.0}));
            let id = id_of(&made);
            run(&mut s, "shape.set_text", json!({"id": id, "text": "Word"}));
            // The words stand where typing on the group goes.
            let holder = typing_target(doc(&s), 1, id);
            let words = color_of(&s, holder);
            let (share, best) = share_that_reads(doc(&s), holder, words).expect("the word is drawn");
            assert!(
                reads_as_one_colour_can(share, best),
                "{master} on {theme}: {words:?} reads on {share:.2} of the letters, and one colour on {best:.2}"
            );
        }
    }
}

#[test]
fn the_word_follows_a_member_that_is_moved_from_under_it_and_back() {
    let (mut s, group, member) = grouped("fernwood", "#102040");
    run(&mut s, "sheet.set_cell", json!({"id": member, "cell": "PinX", "formula": "-20 in"}));
    assert_eq!(color_of(&s, group), BLACK, "the paper is under the word");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(color_of(&s, group), WHITE);
}

/// A row that a format writes for a part of the words holds every cell, and the colour in it is one that nobody chose: all of the word goes on by the member, in the files too.
#[test]
fn a_part_of_the_word_made_bold_keeps_the_colour_of_the_rest() {
    for (start, end) in [(0, 2), (2, 4), (1, 3)] {
        let (mut s, group, _) = grouped("fernwood", "#102040");
        run(&mut s, "text.format", json!({"ids": [group], "start": start, "end": end, "bold": true}));
        assert_eq!(colours_of_text(&svg_of(doc(&s))), ["#ffffff"], "{start} to {end}");
        let dir = Dir::new();
        for name in ["word.diacraft", "word.vsdx"] {
            let path = dir.path(name);
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({ "path": path }));
            assert_eq!(colours_of_text(&svg_of(doc(&back))), ["#ffffff"], "{start} to {end}, {name}");
        }
    }
}

#[test]
fn a_colour_that_a_person_chose_stays_and_a_run_beside_it_goes_by_the_member() {
    let (mut s, group, _) = grouped("fernwood", "#102040");
    run(&mut s, "text.format", json!({"ids": [group], "start": 2, "end": 4, "color": "#000000"}));
    assert_eq!(colours_of_text(&svg_of(doc(&s))), ["#000000", "#ffffff"], "the black that was chosen, and the run that nobody touched");
    run(&mut s, "text.format", json!({"ids": [group], "color": "#C04020"}));
    assert_eq!(color_of(&s, group), Rgb(0xC0, 0x40, 0x20));
}

/// A classifier of UML asks the theme for the colour of its words itself. The answer is for the group's own cells, which paint nothing, so its words go by the header they stand on as well.
#[test]
fn a_group_that_asks_the_theme_itself_goes_by_its_members_too_and_keeps_its_call() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "uml-class.class", "stencil": "uml-class", "page": 1, "x": 4.0, "y": 4.0})));
    let source = source_of(doc(&s), id);
    assert!(!matches!(source, Source::Style { id: 0, .. } | Source::Default), "the classifier's own call: {source:?}");
    let at = doc(&s).find_shape(Owner::Page(1), id).expect("the classifier");
    let header = doc(&s).shape(&at).and_then(|shape| shape.children.get(1)).expect("the header band").id;
    for (fill, light) in [("#102040", true), ("#FFF0C0", false)] {
        run(&mut s, "shape.format", json!({"ids": [header], "fill": fill}));
        assert_eq!(color_of(&s, id) == WHITE, light, "on {fill}: {:?}", color_of(&s, id));
        assert_eq!(source_of(doc(&s), id), source, "on {fill}: no cell is written");
    }
}

#[test]
fn on_a_theme_of_another_program_and_on_none_the_words_stay_black() {
    let (s, group, _) = grouped("fernwood", "#102040");
    let mut another = doc(&s).clone();
    for at in 0..another.themes.len() {
        let theme = another.themes.get_mut(at).unwrap();
        let bytes = String::from_utf8(theme.bytes.to_vec()).expect("the part is XML").replace("{D1AC4AF7-", "{11111111-");
        *theme = Arc::new(diacraft_vsdx::read_theme_part(&theme.part, bytes.as_bytes()));
    }
    assert_eq!(look_of(&another, 1, &[group]).expect("the look")[0].color, BLACK);
    let (s, group, _) = grouped("none", "#102040");
    assert_eq!(color_of(&s, group), BLACK);
}

/// The answer of `shape.formatting`, the picture that an SVG is made of and the text for other programs' clipboard say one colour. A `.vsdx` is written from the cells, which say none.
#[test]
fn the_answer_the_export_and_the_clipboard_say_the_same_and_no_cell_is_written() {
    let (mut s, group, _) = grouped("inkstone", "#102040");
    let before = doc(&s).clone();
    let answered = run(&mut s, "shape.formatting", json!({"ids": [group]}));
    assert_eq!(answered["shapes"][0]["color"].as_str().map(str::to_ascii_lowercase).as_deref(), Some("#ffffff"), "{answered}");
    assert_eq!(colours_of_text(&svg_of(doc(&s))), ["#ffffff"]);
    let xml = copy_diagram(doc(&s), 1, &[group]).expect("a copy").xml;
    assert!(xml.contains("fontColor=#FFFFFF"), "{xml}");
    let html = diacraft_engine::formatting::copy_whole_offers(doc(&s), 1, group, None).expect("the offers").html.expect("text with its looks");
    assert!(html.to_ascii_lowercase().contains("#ffffff"), "{html}");
    assert_eq!(*doc(&s), before, "nothing is written");
    assert!(matches!(source_of(doc(&s), group), Source::Style { id: 0, .. } | Source::Default));
}
