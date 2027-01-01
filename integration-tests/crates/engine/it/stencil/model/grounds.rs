//! The words of the built-in masters can be read on the ground behind them: a text block with a background (`TextBkgnd`) and words of its own keeps a
//! WCAG contrast of at least 3 between the two, in a plain drawing and under a theme, and the ground of a numbered marker follows the marker's fill.

use std::collections::BTreeSet;

use diacraft_color::Rgba;
use diacraft_doc::{Document, Owner, Resolver, Shape};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, Units, all_masters, ensure_master_in};
use diacraft_render::Renderer;
use serde_json::json;

use super::text_blocks::{FOLLOWS, family_of};
use super::word_places::{cell, dropped};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::Dir;

macro_rules! parts {
    ($($name:ident: $part:expr,)*) => {
        $(
            #[test]
            fn $name() {
                sweep($part);
            }
        )*
    };
}

/// The least contrast of the words with their ground (WCAG 2.2, large letters and graphics).
const LEAST: f64 = 3.0;

/// The theme the masters are looked at under, one with a dark accent for white words.
const THEME: &str = "tidepool";

/// A red a person gives a marker.
const RED: Rgba = Rgba { r: 255, g: 0, b: 0, a: 255 };

/// The numbered markers with a dark fill and a white number, whose words stand on a ground.
const DARK: [&str; 8] = [
    "pin-marking.arrow-11",
    "pin-marking.arrow-7",
    "pin-marking.arrow-8",
    "pin-marking.flag",
    "pin-marking.pin-5",
    "pin-marking.pin-6",
    "pin-marking.star-4",
    "pin-marking.tick",
];

const PARTS: usize = 8;

parts! {
    the_words_on_a_ground_can_be_read_part_0: 0,
    the_words_on_a_ground_can_be_read_part_1: 1,
    the_words_on_a_ground_can_be_read_part_2: 2,
    the_words_on_a_ground_can_be_read_part_3: 3,
    the_words_on_a_ground_can_be_read_part_4: 4,
    the_words_on_a_ground_can_be_read_part_5: 5,
    the_words_on_a_ground_can_be_read_part_6: 6,
    the_words_on_a_ground_can_be_read_part_7: 7,
}

/// The ground the words of each shape of `id` stand on, and whether they can be read on it.
struct Ground {
    shape: u32,
    words: String,
    colour: Rgba,
    /// The least contrast of the words' runs with the ground.
    contrast: f64,
}

/// The relative luminance of an opaque colour (WCAG 2.2).
fn luminance([r, g, b]: [f64; 3]) -> f64 {
    let linear = |v: f64| if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn channels(c: Rgba) -> [f64; 3] {
    [f64::from(c.r) / 255.0, f64::from(c.g) / 255.0, f64::from(c.b) / 255.0]
}

/// `colour` laid over `ground` with `opacity`.
fn over(colour: Rgba, opacity: f64, ground: [f64; 3]) -> [f64; 3] {
    let top = channels(colour);
    let mix = |at: usize| top[at] * opacity + ground[at] * (1.0 - opacity);
    [mix(0), mix(1), mix(2)]
}

fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The shapes of the shape `id` that show words on a ground.
fn grounds(renderer: &mut Renderer, s: &Session, id: u32) -> Vec<Ground> {
    let d = doc(s);
    let top = d.find_shape(Owner::Page(1), id).unwrap();
    let resolver = Resolver::new(d);
    let mut out = Vec::new();
    for (at, shape) in family_of(&d.page(1).unwrap().shapes, &top) {
        if cell(&resolver, &at, "HideText").unwrap_or(0.0) != 0.0 {
            continue;
        }
        let Some(text) = renderer.shape_text_at(d, 1, &at) else { continue };
        let Some(ground) = text.laid.background.filter(|ground| ground.opacity > 0.0) else { continue };
        let paper = over(ground.color, ground.opacity, [1.0, 1.0, 1.0]);
        let worst = text
            .laid
            .lines
            .iter()
            .flat_map(|line| &line.runs)
            .filter(|run| run.opacity > 0.0 && !run.glyphs.is_empty())
            .map(|run| contrast(over(run.color, run.opacity, paper), paper))
            .min_by(f64::total_cmp);
        let Some(contrast) = worst else { continue };
        let words: String = text.runs.iter().map(|run| run.text.as_str()).collect();
        if words.trim().is_empty() {
            continue;
        }
        out.push(Ground { shape: shape.id, words, colour: ground.color, contrast });
    }
    out
}

fn faint(renderer: &mut Renderer, s: &Session, id: u32, state: &str) -> Vec<String> {
    grounds(renderer, s, id)
        .into_iter()
        .filter(|ground| ground.contrast < LEAST)
        .map(|ground| format!("{state}: shape {} {:?} on {:?}, contrast {:.2}", ground.shape, ground.words, ground.colour, ground.contrast))
        .collect()
}

/// Whether a part of the master holds a background of its own.
fn holds_ground(shape: &Shape) -> bool {
    shape.sheet.cell("TextBkgnd").is_some() || shape.children.iter().any(|member| holds_ground(member))
}

/// Whether a drop of the master may show words on a ground: it holds one, or it is a connector, whose label gets one at the drop, or a drop needs others
/// before it.
fn may_have_a_ground(master: &MasterSpec) -> bool {
    if master.is_connector() || FOLLOWS.iter().any(|(follower, _)| *follower == master.id) {
        return true;
    }
    let mut d = Document::new_blank();
    let Ok(id) = ensure_master_in(&mut d, master, Units::Metric) else { return true };
    let held = d.master(id).unwrap();
    (0..held.shapes.len()).any(|at| holds_ground(held.shapes.get(at).unwrap()))
}

fn sweep(part: usize) {
    let mut renderer = crate::support::untimed::renderer();
    let mut wrong = Vec::new();
    let mut checked = 0_usize;
    for master in all_masters().filter(|master| !master.is_hidden()).skip(part).step_by(PARTS) {
        if !may_have_a_ground(master) {
            continue;
        }
        let Some((mut s, shape)) = dropped(master.id) else { continue };
        let mut found = faint(&mut renderer, &s, shape, "plain");
        run(&mut s, "theme.apply", json!({"theme": THEME}));
        found.extend(faint(&mut renderer, &s, shape, "themed"));
        wrong.extend(found.into_iter().map(|said| format!("{} {said}", master.id)));
        checked += 1;
    }
    assert!(checked > 0, "no master of part {part} can show words on a ground");
    let masters: BTreeSet<&str> = wrong.iter().filter_map(|said| said.split(' ').next()).collect();
    assert!(wrong.is_empty(), "{} faults on {} masters:\n{}", wrong.len(), masters.len(), wrong.join("\n"));
}

/// The number of a dropped numbered marker: the ground behind it, and the `ID` of the member that holds it (the first of the group).
fn number_of(renderer: &mut Renderer, s: &Session, shape: u32) -> (Ground, u32) {
    let d = doc(s);
    let top = d.find_shape(Owner::Page(1), shape).unwrap();
    let marker = d.shape(&top).unwrap().children.get(0).unwrap().id;
    let found = grounds(renderer, s, shape).into_iter().find(|ground| ground.shape == marker);
    (found.unwrap_or_else(|| panic!("the marker {marker} shows its number on a ground")), marker)
}

/// Saves the drawing under `name` in `folder` and gives the path.
fn saved(s: &mut Session, folder: &Dir, name: &str) -> String {
    let path = folder.path(name);
    run(s, "file.save_as", json!({"path": path}));
    path
}

/// Opens the file saved under `name` again and reads the colour of the ground behind the number.
fn opened_again(s: &mut Session, folder: &Dir, name: &str) -> Rgba {
    let path = saved(s, folder, name);
    let mut back = crate::blank_session();
    run(&mut back, "file.open", json!({"path": path}));
    let mut renderer = crate::support::untimed::renderer();
    let top = doc(&back).page(1).unwrap().shapes.get(0).unwrap().id;
    let found = grounds(&mut renderer, &back, top).into_iter().find(|ground| ground.words.trim() == "20");
    found.expect("the number of the marker stands on its ground again").colour
}

#[test]
fn the_ground_of_a_dark_marker_has_the_colour_of_its_fill() {
    let mut renderer = crate::support::untimed::renderer();
    for id in DARK {
        let (s, shape) = dropped(id).unwrap();
        let (ground, _) = number_of(&mut renderer, &s, shape);
        assert_eq!((ground.colour.r, ground.colour.g, ground.colour.b), (52, 101, 164), "{id}: the accent the marker is filled with");
        assert!(ground.contrast >= LEAST, "{id}: {:.2}", ground.contrast);
    }
}

#[test]
fn the_ground_of_a_marker_follows_the_fill_a_person_gives_it() {
    let mut renderer = crate::support::untimed::renderer();
    for id in DARK {
        let (mut s, shape) = dropped(id).unwrap();
        run(&mut s, "shape.format", json!({"ids": [shape], "fill": "#ff0000"}));
        let (ground, _) = number_of(&mut renderer, &s, shape);
        assert_eq!(ground.colour, RED, "{id}");
        assert!(ground.contrast >= LEAST, "{id}: {:.2}", ground.contrast);
    }
}

#[test]
fn a_marker_filled_by_a_number_of_the_colour_table_keeps_the_ground_of_that_colour() {
    let mut renderer = crate::support::untimed::renderer();
    let (mut s, shape) = dropped("pin-marking.arrow-7").unwrap();
    let (_, marker) = number_of(&mut renderer, &s, shape);
    run(&mut s, "sheet.set_cell", json!({"id": marker, "cell": "FillForegnd", "formula": "2"}));
    let (ground, _) = number_of(&mut renderer, &s, shape);
    let held = doc(&s).color(2).unwrap();
    assert_eq!(ground.colour, held, "the ground is the colour that the number 2 names");
}

#[test]
fn the_ground_of_a_marker_is_saved_in_its_colour() {
    let accent = Rgba { r: 52, g: 101, b: 164, a: 255 };
    let (mut s, _) = dropped("pin-marking.arrow-7").unwrap();
    let folder = Dir::new();
    assert_eq!(opened_again(&mut s, &folder, "marker.vsdx"), accent, "vsdx");
    assert_eq!(opened_again(&mut s, &folder, "marker.odg"), accent, "odg");
    saved(&mut s, &folder, "marker.drawio");
    let drawio = String::from_utf8(folder.read("marker.drawio")).unwrap();
    assert!(drawio.to_ascii_lowercase().contains("labelbackgroundcolor=#3465a4"), "drawio: {drawio}");
}
