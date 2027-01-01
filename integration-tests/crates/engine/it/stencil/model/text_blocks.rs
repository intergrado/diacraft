//! The words of every built-in master have the room they are drawn in, here and in the file. Each master is dropped, made half as wide again and a quarter taller, and given other words
//! (its first text field of Shape Data, or the text of a shape that has none). At each step no text block is narrower than its widest letter and no letter is taller than the shape it
//! stands on. A block lower than its words breaks nothing: they stand over its edges in every program. A dropped shape has the rows of letters that its words use, and a `.vsdx` file of
//! the drawing holds each text block whole, with the value that each formula of the block and of the letter size works out to.

use std::collections::BTreeSet;

use diacraft_calc::{Budget, EvalOptions, recalc_all_with};
use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, ShapeList, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, all_masters};
use diacraft_render::Renderer;
use diacraft_vsdx::{WriteOptions, read, write_with};
use serde_json::json;

use crate::blank_session;
use crate::draw::shapes::edit::{doc, id_of};
use crate::stencil::model::text_rows;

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

/// The number of parts the sweep over the catalogue is split in, so that each test is short.
pub(super) const PARTS: usize = 16;

/// How much two lengths may differ and count as the same (inches).
const TOUCH: f64 = 1e-6;

/// The lengths of a text block: a sheet that holds one of the block's cells holds all of these, or a program that reads a missing one as 0 loses the block.
const LENGTHS: [&str; 6] = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"];
const ANGLE: &str = "TxtAngle";
/// The margins of a block, which are cells of the same sheet.
const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// The masters that need others on the page before them.
pub(super) const FOLLOWS: [(&str, &[&str]); 5] = [
    ("timeline.expanded-timeline", &["timeline.block-timeline"]),
    ("timeline.synchronized-interval", &["timeline.block-timeline", "timeline.block-interval"]),
    ("timeline.synchronized-milestone", &["timeline.block-timeline", "timeline.diamond-milestone"]),
    ("xfunc.separator", &["xfunc.swimlane"]),
    ("xfunc.separator-vertical", &["xfunc.swimlane-vertical"]),
];

/// The masters whose blocks or boxes are smaller than their words on purpose. Each is one line, or one letter, which every program draws over the edges of its block: nothing is broken to a new line.
const KEPT: [Kept; 3] = [
    Kept {
        what: "width",
        why: "one letter, on a point or in a box of its own",
        masters: &[
            "legend.question",
            "wireframe-mobile-text-and-annotations.font-size-selector",
            "wireframe-web-text-and-annotations.font-size-selector",
        ],
    },
    Kept {
        what: "letter",
        why: "a shape that is a line of its words",
        masters: &[
            "annotations.ceiling",
            "crime-scene-indoor.scale-label",
            "crime-scene-outdoor.scale-label",
            "pe-annotations.10-pt-text",
            "pe-annotations.10-pt-text-and-line",
        ],
    },
    Kept {
        what: "letter",
        why: "a thin symbol or a mark for a point, with its name beside it",
        masters: &[
            "blocks-perspective.vanishing-point",
            "ee-transmission-paths-classic.label",
            "ee-transmission-paths.2-line-bus",
            "ee-transmission-paths.3-line-bus",
            "ee-transmission-paths.label",
            "ee-transmission-paths.transmission-path",
            "hvac-equipment.access-door",
        ],
    },
];

/// Masters whose blocks are smaller than their words, and why that is right.
struct Kept {
    /// What is less than it should be, as [`Fault::what`].
    what: &'static str,
    why: &'static str,
    masters: &'static [&'static str],
}

/// What is wrong with the words of one shape of a drawing.
struct Fault {
    /// What is less than it should be: `width` or `letter`.
    what: &'static str,
    shape: u32,
    said: String,
}

/// How a shape was given other words.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Said {
    /// By the first text field of its Shape Data that a person fills.
    Field,
    /// As the text of the shape, which has no such field.
    Typed,
    /// It takes none.
    Refused,
}

/// Every shape under the one at `at`, that one first.
pub(super) fn family_of(shapes: &ShapeList, at: &ShapeRef) -> Vec<(ShapeRef, Shape)> {
    fn below(shape: &Shape, at: ShapeRef, out: &mut Vec<(ShapeRef, Shape)>) {
        for (place, child) in shape.children.iter().enumerate() {
            let mut path = at.path.clone();
            path.push(u32::try_from(place).unwrap());
            below(child, ShapeRef { owner: at.owner, path }, out);
        }
        out.push((at, shape.clone()));
    }
    let mut out = Vec::new();
    below(shapes.get(at.path[0] as usize).unwrap(), at.clone(), &mut out);
    out.reverse();
    out
}

pub(super) fn number(resolver: &Resolver<'_>, at: &ShapeRef, name: &str) -> f64 {
    let found = resolver.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name));
    found.and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).unwrap_or(0.0)
}

/// The `ID`s of the shape `id` and of the ones in it that show a letter.
fn shows_words(renderer: &mut Renderer, d: &Document, id: u32) -> BTreeSet<u32> {
    let top = d.find_shape(Owner::Page(1), id).unwrap();
    let family = family_of(&d.page(1).unwrap().shapes, &top);
    let shown = family.iter().filter(|(at, _)| {
        let text = renderer.shape_text_at(d, 1, at);
        text.is_some_and(|text| text.runs.iter().any(|run| !run.text.trim().is_empty()))
    });
    shown.map(|(_, shape)| shape.id).collect()
}

/// What is wrong with the words of the shape `id` and of every shape in it, as they are laid out on the page.
fn faults(renderer: &mut Renderer, d: &Document, id: u32) -> Vec<Fault> {
    let top = d.find_shape(Owner::Page(1), id).unwrap();
    let resolver = Resolver::new(d);
    // A line has a length and no height.
    let line = resolver.resolve(&SheetRef::Shape(top.clone()), &CellAddr::direct("BeginX")).is_some_and(|found| found.value.cell.is_some());
    let card = number(&resolver, &top, "Height").abs();
    let mut out = Vec::new();
    for (at, shape) in family_of(&d.page(1).unwrap().shapes, &top) {
        if number(&resolver, &at, "HideText") != 0.0 {
            continue;
        }
        let Some(text) = renderer.shape_text_at(d, 1, &at) else { continue };
        let glyphs = || text.laid.lines.iter().flat_map(|line| &line.runs).flat_map(|run| run.glyphs.iter().map(move |glyph| (run, glyph)));
        let seen = |drawn: &diacraft_render::Drawn| match drawn {
            diacraft_render::Drawn::Letter(letter) => !letter.is_whitespace(),
            diacraft_render::Drawn::Cluster(letters) => !letters.trim().is_empty(),
            _ => false,
        };
        let widest = glyphs().filter(|(_, glyph)| seen(&glyph.drawn)).map(|(_, glyph)| glyph.advance).fold(0.0_f64, f64::max);
        if widest <= 0.0 {
            continue;
        }
        let tallest = glyphs().map(|(run, _)| run.size).fold(0.0_f64, f64::max);
        let words: String = text.runs.iter().map(|run| run.text.as_str()).collect::<String>().chars().take(24).collect();
        let mut fault = |what, room: f64, needs: f64| {
            if room < needs - TOUCH {
                out.push(Fault { what, shape: shape.id, said: format!("shape {} {words:?}: {what} {room:.4} < {needs:.4}", shape.id) });
            }
        };
        fault("width", text.size.0 - number(&resolver, &at, "LeftMargin") - number(&resolver, &at, "RightMargin"), widest);
        if !line {
            fault("letter", card, tallest);
        }
    }
    out
}

/// What is wrong with the text cells in a `.vsdx` file of the drawing: a block of which a part is missing, and a value that is not what its formula works out to.
fn faults_of_the_file(d: &Document) -> Vec<String> {
    let bytes = write_with(d, None, &WriteOptions::default()).unwrap().bytes;
    let file = read(&bytes, &diacraft_vsdx::Limits::default()).unwrap().0;
    let resolver = Resolver::new(&file);
    let holds = |shape: &Shape, name: &str| shape.sheet.cells.contains_key(name);
    let mut out = Vec::new();
    let lists = file
        .masters
        .iter()
        .map(|master| (Owner::Master(master.id), &master.shapes))
        .chain(file.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes)));
    for (owner, shapes) in lists {
        for place in 0..shapes.len() {
            for (at, shape) in family_of(shapes, &ShapeRef::top(owner, u32::try_from(place).unwrap())) {
                let master = resolver.master_step(&at).ok().flatten().and_then(|step| resolver.shape(&step.shape));
                let held = |name: &str| holds(&shape, name) || master.is_some_and(|master| holds(master, name));
                let missing: Vec<&str> = LENGTHS.into_iter().filter(|name| !held(name)).collect();
                if !missing.is_empty() && (missing.len() < LENGTHS.len() || held(ANGLE)) {
                    out.push(format!("{owner:?} shape {}: {missing:?} missing beside others", shape.id));
                }
            }
        }
    }
    let report = recalc_all_with(&file, &Budget::default(), EvalOptions::default());
    assert!(!report.budget_exhausted, "every cell of the file is worked out");
    let number = |said: &Option<String>| said.as_deref().and_then(|said| said.split(' ').next()?.parse::<f64>().ok());
    for cell in &report.differed {
        let name = cell.address.cell.as_str();
        // A number of a master is written with nine digits, so a formula that reads it can differ in the tenth.
        if number(&cell.saved).zip(number(&cell.actual)).is_some_and(|(saved, actual)| (saved - actual).abs() <= TOUCH) {
            continue;
        }
        let of_a_letter = name == "Size" && cell.address.section.as_ref().is_some_and(|section| section.name.as_str() == "Character");
        if of_a_letter || (cell.address.section.is_none() && (LENGTHS.contains(&name) || MARGINS.contains(&name) || name == ANGLE)) {
            out.push(format!("{} {}: the file says {:?} and the formula gives {:?}", cell.sheet, cell.cell, cell.saved, cell.actual));
        }
    }
    out
}

/// Gives the shape other words: its first text field of Shape Data that a person fills, or its own text.
fn other_words(s: &mut Session, id: u32) -> Said {
    let listed = s.execute("shapedata.list", &json!({"id": id, "page": 1})).unwrap();
    let rows = listed["fields"].as_array().unwrap();
    let field = rows.iter().find(|field| field["type"] == "string").and_then(|field| field["row"].as_str());
    let (command, params, said) = match field {
        Some(row) => ("shapedata.set", json!({"id": id, "page": 1, "row": row, "value": "Wanda Moreau"}), Said::Field),
        None => ("shape.set_text", json!({"id": id, "page": 1, "text": "Wanda Moreau"}), Said::Typed),
    };
    if s.execute(command, &params).is_ok() { said } else { Said::Refused }
}

/// Drops the master `id` on a page of its own, makes it another size and gives it other words, and says after each step what is wrong with its words.
fn each_step(id: &str, renderer: &mut Renderer, mut look: impl FnMut(&Session, &str, Vec<Fault>)) {
    let mut s = blank_session();
    let first = FOLLOWS.iter().find(|(follower, _)| *follower == id).map_or(&[][..], |(_, first)| first);
    let drop = |s: &mut Session, id: &str| {
        let answer = s.execute("shape.drop", &json!({"master": id, "page": 1, "x": 5.0, "y": 4.0, "snap": false})).unwrap();
        // A master that stands for a report places the report's table, and nothing on a page that has no shape to report.
        if answer.get("report").is_some() {
            assert!(doc(s).pages.get(0).unwrap().shapes.is_empty(), "{id} placed something: {answer}");
            return None;
        }
        assert!(answer["id"].is_u64(), "the drop of {id} names no shape: {answer}");
        Some(id_of(&answer))
    };
    for before in first {
        drop(&mut s, before);
    }
    let Some(shape) = drop(&mut s, id) else { return };
    // A shape that shows no words has no room meant for them (a line, a pattern, a group with a caption of its own), so words typed on it are looked at in the file alone.
    let showed = shows_words(renderer, doc(&s), shape);
    // A shape whose words stand on others of the page (a swimlane, a container) may have made some: the shape asked for is the one looked at.
    let found = faults(renderer, doc(&s), shape);
    look(&s, "dropped", found);
    let at = doc(&s).find_shape(Owner::Page(1), shape).unwrap();
    let size = |name: &str| number(&Resolver::new(doc(&s)), &at, name).abs();
    let (width, height) = (size("Width") * 1.5, size("Height") * 1.25);
    // A shape that is locked against a new size, or is a line, keeps the one it has.
    if s.execute("shape.resize", &json!({"id": shape, "page": 1, "x": 1.0, "y": 1.0, "width": width, "height": height})).is_ok() {
        let found = faults(renderer, doc(&s), shape);
        look(&s, "resized", found);
    }
    match other_words(&mut s, shape) {
        Said::Field => {
            let found = faults(renderer, doc(&s), shape);
            look(&s, "with another value", found);
        }
        Said::Typed => {
            let found = faults(renderer, doc(&s), shape).into_iter().filter(|fault| showed.contains(&fault.shape)).collect();
            look(&s, "with other words", found);
        }
        Said::Refused => {}
    }
}

fn check(master: &MasterSpec, renderer: &mut Renderer, wrong: &mut Vec<String>) {
    let kept = |fault: &Fault| KEPT.iter().any(|kept| kept.what == fault.what && kept.masters.contains(&master.id));
    each_step(master.id, renderer, |s, when, found| {
        wrong.extend(found.into_iter().filter(|fault| !kept(fault)).map(|fault| format!("{} {when}: {}", master.id, fault.said)));
        // Words typed over others leave the rows of those behind here, and the file is written without them.
        if when == "dropped" {
            wrong.extend(text_rows::faults(doc(s)).into_iter().map(|said| format!("{} {when}: {said}", master.id)));
        }
        wrong.extend(faults_of_the_file(doc(s)).into_iter().map(|said| format!("{} {when}, in the file: {said}", master.id)));
    });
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

#[test]
fn a_master_that_is_named_as_kept_has_words_larger_than_their_block() {
    let mut renderer = crate::support::untimed::renderer();
    let mut roomy = Vec::new();
    for kept in KEPT {
        for id in kept.masters {
            let mut found = false;
            each_step(id, &mut renderer, |_, _, faults| found |= faults.iter().any(|fault| fault.what == kept.what));
            if !found {
                roomy.push(format!("{id} is named for its {} ({})", kept.what, kept.why));
            }
        }
    }
    assert!(roomy.is_empty(), "these have the room now:\n{}", roomy.join("\n"));
}

parts! {
    every_master_has_room_for_its_words_part_1: 0,
    every_master_has_room_for_its_words_part_2: 1,
    every_master_has_room_for_its_words_part_3: 2,
    every_master_has_room_for_its_words_part_4: 3,
    every_master_has_room_for_its_words_part_5: 4,
    every_master_has_room_for_its_words_part_6: 5,
    every_master_has_room_for_its_words_part_7: 6,
    every_master_has_room_for_its_words_part_8: 7,
    every_master_has_room_for_its_words_part_9: 8,
    every_master_has_room_for_its_words_part_10: 9,
    every_master_has_room_for_its_words_part_11: 10,
    every_master_has_room_for_its_words_part_12: 11,
    every_master_has_room_for_its_words_part_13: 12,
    every_master_has_room_for_its_words_part_14: 13,
    every_master_has_room_for_its_words_part_15: 14,
    every_master_has_room_for_its_words_part_16: 15,
}

/// A master dropped on a blank page of 1:1 whose text block is sized by its words has the block worked out for that page at the drop, not the master's.
#[test]
fn a_text_block_sized_by_its_words_has_the_size_of_the_page_at_the_drop() {
    for (master, cell) in [
        ("crime-scene-outdoor.mid-size-2-dr-car", "TxtWidth"),
        ("crime-scene-outdoor.mini-pickup", "TxtWidth"),
        ("crime-scene-outdoor.mini-van", "TxtWidth"),
        ("crime-scene-outdoor.police-car", "TxtWidth"),
        ("crime-scene-outdoor.sport-utility-vehicle", "TxtWidth"),
        ("warehouse-shipping.shipping-container", "TxtHeight"),
    ] {
        let mut s = blank_session();
        let made = s.execute("shape.drop", &json!({"master": master, "page": 1, "x": 4.0, "y": 5.0})).unwrap();
        let id = id_of(&made);
        let read = |s: &mut Session| -> (f64, String) {
            let answer = s.execute("sheet.cell", &json!({"id": id, "page": 1, "cell": cell})).unwrap();
            (answer["value"].as_f64().unwrap_or(0.0), answer["formula"].as_str().unwrap_or("").to_owned())
        };
        let (at_drop, formula) = read(&mut s);
        assert!(formula.contains("TEXT"), "{master} {cell}: formula {formula}");
        s.execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": cell, "formula": format!("={formula}"), "force": true})).unwrap();
        let (worked_out, _) = read(&mut s);
        assert!(
            (at_drop - worked_out).abs() <= 1e-6 * worked_out.abs().max(1.0),
            "{master} {cell}: {at_drop} at the drop, {worked_out} once its formula is written"
        );
    }
}
