//! Where the words of the built-in masters stand when they are dropped: no word is broken inside itself, and no words of a part stand on its edge or
//! off one of its corners, unless the shape is a line of its words or a label beside itself. A group of shapes holds its words in members, each of
//! which is a part of its own.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, FormulaSlot, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, all_masters};
use diacraft_render::{Drawn, Renderer};
use serde_json::json;

use super::text_blocks::{FOLLOWS, family_of};
use crate::blank_session;
use crate::draw::shapes::edit::{doc, id_of};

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

const PARTS: usize = 16;

/// How near an edge a point is and counts as on it (inches).
const TOUCH: f64 = 1e-6;

/// The masters whose words stand on an edge of the shape or off a corner of it, and why that is right: the shape has no box, or its words are a label
/// that the spec puts beside it.
const BESIDE: [(&str, &str); 7] = [
    ("blocks-perspective.vanishing-point", "a mark for a point, with its name beside it"),
    ("ee-fundamental-items.battery", "a designator below and beside the symbol"),
    ("ee-fundamental-items.resistor", "a designator below and beside the symbol"),
    ("ee-transmission-paths-classic.label", "a letter on a point"),
    ("ee-transmission-paths.bus-width", "the width of a bus below and beside its stroke"),
    ("ee-transmission-paths.label", "a letter on a point"),
    ("ee-transmission-paths.transmission-path", "a designator on a path of no height"),
];

/// Masters that a person writes words of their own on, whose words stand about the middle of their block: an axis label, a COM object, a
/// signature block, a title block and a map's axis.
const WRITTEN: [&str; 5] =
    ["charting.x-axis-label", "com-ole.com-object", "banners.signature-block", "crime-scene-indoor.title-block", "marketing.position-map"];

/// The lines among the masters whose words a row places by a block or a local pin. A drop of a line writes a block of its own, which must not stand
/// over the master's.
const LINES: [&str; 13] = [
    "charting.column-header",
    "charting.x-axis",
    "charting.y-axis",
    "charting.z-axis",
    "com-ole.interface",
    "crime-scene-indoor.callout",
    "crime-scene-outdoor.callout",
    "ee-ic-components.horizontal-extension",
    "ee-ic-components.vertical-extension",
    "me-gdt.datum-targets",
    "metro-shapes.stop-callout",
    "planting-classic.plant-callout",
    "planting.plant-callout",
];

/// The frame of a text block around its own pin.
struct Block {
    centre: (f64, f64),
    size: (f64, f64),
}

fn cell(resolver: &Resolver<'_>, at: &ShapeRef, name: &str) -> Option<f64> {
    let found = resolver.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name))?;
    found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number())
}

/// The text block of the shape at `at` in the shape's own box, and that box. `None` for a shape whose cells place none.
fn block_of(resolver: &Resolver<'_>, at: &ShapeRef) -> Option<Block> {
    let read = |name: &str| cell(resolver, at, name);
    let (pin_x, pin_y) = (read("TxtPinX")?, read("TxtPinY")?);
    let (width, height) = (read("TxtWidth")?, read("TxtHeight")?);
    let (local_x, local_y) = (read("TxtLocPinX")?, read("TxtLocPinY")?);
    let angle = read("TxtAngle").unwrap_or(0.0);
    let (dx, dy) = (width / 2.0 - local_x, height / 2.0 - local_y);
    let centre = (pin_x + dx * angle.cos() - dy * angle.sin(), pin_y + dx * angle.sin() + dy * angle.cos());
    Some(Block { centre, size: (read("Width")?.abs(), read("Height")?.abs()) })
}

/// Whether the words stand on an edge of the part, or off one of its corners. Words that are clear below, over or beside the part stand well.
fn astride(block: &Block) -> bool {
    let (x, y) = block.centre;
    let (width, height) = block.size;
    let on = |v: f64, end: f64| v.abs() < TOUCH || (v - end).abs() < TOUCH;
    let outside = |v: f64, end: f64| v < -TOUCH || v > end + TOUCH;
    let (out_x, out_y) = (outside(x, width), outside(y, height));
    (on(x, width) && !out_y) || (on(y, height) && !out_x) || (out_x && out_y)
}

/// The two halves of a word that a line of `lines` breaks, in the text `full`. `None` where every line ends between words.
fn broken(full: &str, lines: &[String]) -> Option<(char, char)> {
    let text: Vec<char> = full.chars().collect();
    let mut at = 0;
    let mut last: Option<usize> = None;
    for line in lines {
        let mut first = None;
        for letter in line.chars().filter(|c| !c.is_whitespace()) {
            let next = (at..text.len()).find(|&i| !text[i].is_whitespace())?;
            if text[next] != letter {
                return None;
            }
            first.get_or_insert(next);
            at = next + 1;
        }
        if let (Some(end), Some(start)) = (last, first)
            && start == end + 1
            && text[end].is_alphanumeric()
            && text[start].is_alphanumeric()
        {
            return Some((text[end], text[start]));
        }
        if first.is_some() {
            last = Some(at - 1);
        }
    }
    None
}

/// The words of the shape at `at` and the letters of each line they are laid out in. `None` for a shape that shows none.
fn laid(renderer: &mut Renderer, d: &Document, at: &ShapeRef) -> Option<(String, Vec<String>)> {
    let text = renderer.shape_text_at(d, 1, at)?;
    let full: String = text.runs.iter().map(|run| run.text.as_str()).collect();
    if full.trim().is_empty() {
        return None;
    }
    let lines = text
        .laid
        .lines
        .iter()
        .map(|line| {
            line.runs
                .iter()
                .flat_map(|run| run.glyphs.iter())
                .filter_map(|glyph| match &glyph.drawn {
                    Drawn::Letter(letter) => Some(letter.to_string()),
                    Drawn::Cluster(letters) => Some(letters.to_string()),
                    _ => None,
                })
                .collect()
        })
        .collect();
    Some((full, lines))
}

/// What is wrong with the words of the shape `id` and of every shape in it.
fn faults(renderer: &mut Renderer, s: &Session, id: u32) -> Vec<String> {
    let d = doc(s);
    let top = d.find_shape(Owner::Page(1), id).unwrap();
    let resolver = Resolver::new(d);
    let mut out = Vec::new();
    for (at, shape) in family_of(&d.page(1).unwrap().shapes, &top) {
        if cell(&resolver, &at, "HideText").unwrap_or(0.0) != 0.0 {
            continue;
        }
        let Some((full, lines)) = laid(renderer, d, &at) else { continue };
        if let Some((end, start)) = broken(&full, &lines) {
            out.push(format!("shape {} {full:?} is broken between {end:?} and {start:?}: {lines:?}", shape.id));
        }
        // A line's words stand on it or beside it by design.
        if cell(&resolver, &at, "BeginX").is_none()
            && let Some(block) = block_of(&resolver, &at)
            && astride(&block)
        {
            out.push(format!("shape {} {full:?} stands at {:?} on a part {:?}", shape.id, block.centre, block.size));
        }
    }
    out
}

/// Drops the master `id` on a page of its own, after what it needs there. `None` for a master that places a report and no shape.
fn dropped(id: &str) -> Option<(Session, u32)> {
    let mut s = blank_session();
    let first = FOLLOWS.iter().find(|(follower, _)| *follower == id).map_or(&[][..], |(_, first)| first);
    let mut shape = None;
    for master in first.iter().copied().chain([id]) {
        let answer = s.execute("shape.drop", &json!({"master": master, "page": 1, "x": 5.0, "y": 4.0, "snap": false})).unwrap();
        if answer.get("report").is_some() {
            return None;
        }
        shape = Some(id_of(&answer));
    }
    Some((s, shape?))
}

fn sweep(part: usize) {
    let mut renderer = crate::support::untimed::renderer();
    let mut wrong = Vec::new();
    let mut checked = 0_usize;
    for master in all_masters().filter(|master| !master.is_hidden()).skip(part).step_by(PARTS) {
        check(master, &mut renderer, &mut wrong);
        checked += 1;
    }
    assert!(checked > 100, "the sweep looked at the masters: {checked}");
    let masters: BTreeSet<&str> = wrong.iter().filter_map(|said| said.split(' ').next()).collect();
    assert!(wrong.is_empty(), "{} faults on {} masters:\n{}", wrong.len(), masters.len(), wrong.join("\n"));
}

fn check(master: &MasterSpec, renderer: &mut Renderer, wrong: &mut Vec<String>) {
    let Some((s, shape)) = dropped(master.id) else { return };
    let beside = BESIDE.iter().any(|(id, _)| *id == master.id);
    let found = faults(renderer, &s, shape).into_iter().filter(|said| !(beside && said.contains(" stands at ")));
    wrong.extend(found.map(|said| format!("{} {said}", master.id)));
}

#[test]
fn a_master_that_is_named_as_beside_has_words_on_an_edge_or_off_a_corner() {
    let mut renderer = crate::support::untimed::renderer();
    for (id, why) in BESIDE {
        let (s, shape) = dropped(id).unwrap();
        let found = faults(&mut renderer, &s, shape);
        assert!(found.iter().any(|said| said.contains(" stands at ")), "{id} is named as beside itself ({why}) and is not");
    }
}

/// The words of each member of the group `id`, and the middle of each as a share of the group's width.
fn boxes(s: &Session, id: u32) -> Vec<(String, f64)> {
    let d = doc(s);
    let top = d.find_shape(Owner::Page(1), id).unwrap();
    let resolver = Resolver::new(d);
    let width = cell(&resolver, &top, "Width").unwrap();
    let mut renderer = crate::support::untimed::renderer();
    family_of(&d.page(1).unwrap().shapes, &top)
        .into_iter()
        .skip(1)
        .filter_map(|(at, _)| {
            let text = renderer.shape_text_at(d, 1, &at)?;
            let words: String = text.runs.iter().map(|run| run.text.as_str()).collect();
            Some((words, cell(&resolver, &at, "PinX")? / width))
        })
        .collect()
}

#[test]
fn each_datum_letter_stands_in_a_box_of_its_own_and_the_frame_shows_no_words() {
    /// The words of each box with its two sides.
    type Boxes = &'static [(&'static str, f64, f64)];
    // The boxes of each frame, in shares of its width, from the figure of the frame.
    let frames: [(&str, Boxes); 3] = [
        ("me-gdt.1-datum-frame", &[("Ø", 0.143, 0.857), ("A", 0.857, 1.0)]),
        ("me-gdt.2-datum-frame", &[("Ø", 0.125, 0.75), ("A", 0.75, 0.875), ("B", 0.875, 1.0)]),
        ("me-gdt.3-datum-frame", &[("Ø", 0.111, 0.667), ("A", 0.667, 0.778), ("B", 0.778, 0.889), ("C", 0.889, 1.0)]),
    ];
    for (id, want) in frames {
        let (s, shape) = dropped(id).unwrap();
        // The members come from the top of the stack down: the one on top, which typing on the frame reaches, holds the last datum.
        let mut members = boxes(&s, shape);
        assert_eq!(members.first().map(|(words, _)| words.as_str()), want.last().map(|(words, ..)| *words), "{id}");
        members.sort_by(|a, b| a.1.total_cmp(&b.1));
        let said: Vec<&str> = members.iter().map(|(words, _)| words.as_str()).collect();
        assert_eq!(said, want.iter().map(|(words, ..)| *words).collect::<Vec<_>>(), "{id}");
        for ((words, middle), (_, left, right)) in members.iter().zip(want) {
            assert!(middle > left && middle < right, "{id}: {words} stands at {middle} and its box is {left} to {right}");
        }
        let d = doc(&s);
        let top = d.find_shape(Owner::Page(1), shape).unwrap();
        let mut renderer = crate::support::untimed::renderer();
        let own = renderer.shape_text_at(d, 1, &top).map_or_else(String::new, |text| text.runs.iter().map(|run| run.text.as_str()).collect());
        assert_eq!(own, "", "{id}: the group shows no words itself");
        // Typing on the frame reaches the member on top, the box of the last datum.
        assert_eq!(cell(&Resolver::new(d), &top, "IsTextEditTarget"), Some(0.0), "{id}");
    }
}

#[test]
fn the_words_of_an_evidence_marker_stand_below_it_and_follow_their_handle() {
    let (mut s, shape) = dropped("crime-scene-evidence.baseball-bat").unwrap();
    let block = |s: &Session| {
        let d = doc(s);
        block_of(&Resolver::new(d), &d.find_shape(Owner::Page(1), shape).unwrap()).unwrap()
    };
    let before = block(&s);
    let (width, _) = before.size;
    assert!(before.centre.1 < 0.0 && (before.centre.0 - width * 0.499).abs() < 1e-3, "below the marker: {:?}", before.centre);
    s.execute("shape.move_control", &json!({"page": 1, "id": shape, "row": "Row_3", "dx": 0.25, "dy": -0.25})).unwrap();
    let after = block(&s);
    assert!((after.centre.0 - before.centre.0 - 0.25).abs() < 1e-6, "the words follow the handle: {:?}", after.centre);
}

#[test]
fn words_typed_on_a_master_whose_spec_reads_no_block_stand_in_the_middle_of_it() {
    // A master with no words of its own, whose block the spec reads as a pin at 0 and a size of 0, and whose text is not locked.
    let (mut s, shape) = dropped("directional-map-3d.block-1").unwrap();
    s.execute("shape.set_text", &json!({"page": 1, "id": shape, "text": "North"})).unwrap();
    let d = doc(&s);
    let block = block_of(&Resolver::new(d), &d.find_shape(Owner::Page(1), shape).unwrap()).unwrap();
    assert!(!astride(&block), "{:?} on {:?}", block.centre, block.size);
}

#[test]
fn the_words_of_a_slanted_line_stand_level_on_the_page() {
    for id in ["charting.z-axis", "crime-scene-indoor.callout", "crime-scene-outdoor.callout"] {
        let (s, shape) = dropped(id).unwrap();
        let d = doc(&s);
        let top = d.find_shape(Owner::Page(1), shape).unwrap();
        let resolver = Resolver::new(d);
        let angle = cell(&resolver, &top, "Angle").unwrap();
        assert!(angle.abs() > 0.5, "{id} is dropped on a slant: {angle}");
        let on_page = angle + cell(&resolver, &top, "TxtAngle").unwrap();
        assert!(on_page.abs() < 1e-6, "{id}: its words turn {on_page} on the page");
    }
}

#[test]
fn a_drop_of_a_line_shows_the_block_that_its_master_places() {
    let mut wrong = Vec::new();
    for id in LINES {
        let (s, shape) = dropped(id).unwrap();
        let d = doc(&s);
        let instance = d.shape(&d.find_shape(Owner::Page(1), shape).unwrap()).unwrap();
        let master = &d.master(instance.master.unwrap()).unwrap().shapes.get(0).unwrap().sheet;
        for name in ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"] {
            // A cell that says `Inh` holds what the master's formula works out to on the drop, and shows the master's block.
            let own = instance.sheet.cell(name).filter(|cell| !matches!(cell.formula, FormulaSlot::Inherit));
            let own = own.map(|cell| cell.formula.text());
            let held = master.cell(name).and_then(|cell| cell.formula.text());
            if own.is_some_and(|own| own != held) {
                wrong.push(format!("{id} {name}: {own:?} over {held:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The shape of the drop `id` that shows words, itself or a member of it, which is where a person writes their own.
fn written_on(renderer: &mut Renderer, s: &Session, id: u32) -> (u32, ShapeRef) {
    let d = doc(s);
    let top = d.find_shape(Owner::Page(1), id).unwrap();
    family_of(&d.page(1).unwrap().shapes, &top).into_iter().find_map(|(at, shape)| laid(renderer, d, &at).map(|_| (shape.id, at))).unwrap()
}

/// Writes `words` on the shape `id` and says in how many lines they are laid out and where the middle of their block is.
fn written(renderer: &mut Renderer, s: &mut Session, id: u32, at: &ShapeRef, words: &str) -> (Vec<String>, (f64, f64)) {
    s.execute("shape.set_text", &json!({"page": 1, "id": id, "text": words})).unwrap();
    let d = doc(s);
    let (_, lines) = laid(renderer, d, at).unwrap();
    (lines, block_of(&Resolver::new(d), at).unwrap().centre)
}

#[test]
fn words_three_times_as_long_stay_on_one_line_about_the_same_middle() {
    let mut renderer = crate::support::untimed::renderer();
    for master in WRITTEN {
        let (mut s, shape) = dropped(master).unwrap();
        let (id, at) = written_on(&mut renderer, &s, shape);
        let d = doc(&s);
        let (words, lines) = laid(&mut renderer, d, &at).unwrap();
        let before = block_of(&Resolver::new(d), &at).unwrap().centre;
        assert_eq!(lines.len(), 1, "{master}: {lines:?}");
        let longer = format!("{words} {words} {words}");
        let (lines, after) = written(&mut renderer, &mut s, id, &at, &longer);
        assert_eq!(lines.len(), 1, "{master}: {lines:?}");
        assert!((after.0 - before.0).abs() < 1e-6 && (after.1 - before.1).abs() < 1e-6, "{master}: {before:?} to {after:?}");
    }
}

#[test]
fn a_single_word_of_thirty_letters_written_on_an_axis_label_is_not_broken() {
    let mut renderer = crate::support::untimed::renderer();
    let (mut s, shape) = dropped("charting.x-axis-label").unwrap();
    let (id, at) = written_on(&mut renderer, &s, shape);
    let word = "Revenuepersquaremetreandperday";
    assert_eq!(word.chars().count(), 30);
    let (lines, _) = written(&mut renderer, &mut s, id, &at, word);
    assert_eq!(lines, [word.to_owned()]);
}

parts! {
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_1: 0,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_2: 1,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_3: 2,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_4: 3,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_5: 4,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_6: 5,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_7: 6,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_8: 7,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_9: 8,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_10: 9,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_11: 10,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_12: 11,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_13: 12,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_14: 13,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_15: 14,
    no_master_breaks_a_word_or_leaves_it_on_an_edge_part_16: 15,
}
