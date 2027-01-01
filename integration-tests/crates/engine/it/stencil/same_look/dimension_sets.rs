//! The baselines and the multi-ordinates through a file (S-R10, SV4): the further dimensions that show and their numbers are the same when the drawing is opened again,
//! what does not show is in no picture, and a set that is glued to two shapes stays glued.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use serde_json::json;

use super::drawing::Drawing;
use super::drop_sizes::{self, Page};
use super::reader::Reader;
use crate::support::odg_build::Dir;
use crate::{check_session, run};

/// The sets of dimensions, and how long each is at its drop, in millimetres.
const SETS: [(&str, f64); 6] = [
    ("dimensioning-architectural.horizontal-baseline", 25.4),
    ("dimensioning-architectural.vertical-baseline", 25.0),
    ("dimensioning-engineering.horizontal-baseline", 25.0),
    ("dimensioning-engineering.ordinate-multi-horizontal", 25.0),
    ("dimensioning-engineering.ordinate-multi-vertical", 25.0),
    ("dimensioning-engineering.vertical-baseline", 25.0),
];

fn page_id(doc: &Document) -> u32 {
    doc.pages.get(0).unwrap().id
}

/// The dimension at the place `at` of the first page's list and its members.
fn read(doc: &Document, at: usize) -> Reader<'_> {
    Reader::new(doc, &[ShapeRef::top(Owner::Page(page_id(doc)), u32::try_from(at).unwrap())])
}

/// The numbers that show on the dimension at the place `at` of the page, the least first.
fn numbers(doc: &Document, at: usize) -> Vec<String> {
    let mut found = words(doc, at);
    found.sort_by(|a, b| a.parse::<f64>().unwrap().total_cmp(&b.parse::<f64>().unwrap()));
    found
}

/// The numbers of the set `master` that says these `lengths`, the least first, once its end is on the other side of its begin: an ordinate says on which side a point is, and a baseline how long a line
/// is.
fn past_the_begin<const N: usize>(master: &str, mut lengths: [String; N]) -> [String; N] {
    if master.contains(".ordinate-") {
        lengths.reverse();
        lengths = lengths.map(|length| format!("-{length}"));
    }
    lengths
}

/// The words that show on the dimension at the place `at` of the page and on its members.
pub(super) fn words(doc: &Document, at: usize) -> Vec<String> {
    let reader = read(doc, at);
    let mut found: Vec<String> = Vec::new();
    for placed in &reader.shapes {
        let sheet = SheetRef::Shape(placed.at.clone());
        if reader.worked.number_at(&reader.res, &sheet, &CellAddr::direct("HideText")).unwrap_or(0.0) != 0.0 {
            continue;
        }
        let words: String = shown_parts_with(&reader.worked, &placed.at)
            .iter()
            .filter_map(|part| match part {
                TextPart::Chars(text) | TextPart::Fld { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect();
        if !words.trim().is_empty() {
            found.push(words.trim().to_owned());
        }
    }
    found
}

fn drawings(doc: &Document) -> Vec<Drawing> {
    (0..SETS.len()).map(|at| read(doc, at).drawing()).collect()
}

/// Drops every one of [`SETS`], in that order. → their `ID`s
fn dropped(s: &mut Session) -> Vec<u32> {
    let page = page_id(s.document().unwrap());
    let drop = |(at, (master, _)): (usize, &(&str, f64))| {
        let x = 2.0 + 1.5 * f64::from(u32::try_from(at).unwrap());
        u32::try_from(run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": 5.5}))["id"].as_u64().unwrap()).unwrap()
    };
    SETS.iter().enumerate().map(drop).collect()
}

fn set(s: &mut Session, id: u32, cell: &str, place: &str) {
    let page = page_id(s.document().unwrap());
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": place}));
}

/// Puts the end of the shape `id` `share` of its length from its begin, along its own line.
fn stretch(s: &mut Session, id: u32, share: f64) {
    let page = page_id(s.document().unwrap());
    let placed = run(s, "shape.placement", json!({"ids": [id], "page": page}))["shapes"][0].clone();
    let at = |end: &str, axis: &str| placed[end][axis].as_f64().unwrap();
    let to = |axis: &str| at("begin", axis) + (at("end", axis) - at("begin", axis)) * share;
    run(s, "shape.set_end", json!({"id": id, "page": page, "end": "end", "x": to("x"), "y": to("y")}));
}

#[test]
fn the_lines_and_the_numbers_that_show_are_the_same_in_each_format() {
    // The end as the drop put it, and on the other side of the begin.
    for share in [1.0, -1.0] {
        let mut s = drop_sizes::blank(Page::Metric);
        let ids = dropped(&mut s);
        for id in &ids {
            set(&mut s, *id, "Controls.Row_1", "39.63 mm");
            set(&mut s, *id, "Controls.Row_3", "49.63 mm");
            if share < 0.0 {
                stretch(&mut s, *id, share);
            }
        }
        let made = drawings(s.document().unwrap());
        let said: Vec<Vec<String>> = (0..SETS.len()).map(|at| numbers(s.document().unwrap(), at)).collect();
        for ((master, long), said) in SETS.iter().zip(&said) {
            let lengths = [format!("{long:.2}"), "39.63".to_owned(), "49.63".to_owned()];
            let want = if share < 0.0 { past_the_begin(master, lengths) } else { lengths };
            assert_eq!(*said, want, "{master}, the end at {share}");
        }
        let dir = Dir::new();
        for name in ["sets.vsdx", "sets.odg", "sets.diacraft"] {
            let path = dir.path(name);
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({"path": path}));
            assert_eq!(check_session(&back), Ok(()), "{name}");
            let again = drawings(back.document().unwrap());
            for (at, (master, _)) in SETS.iter().enumerate() {
                assert!(made[at].alike(&again[at]), "{name}: {master} is drawn otherwise, the end at {share}");
                assert_eq!(numbers(back.document().unwrap(), at), said[at], "{name}: {master}, the end at {share}");
            }
        }
    }
}

/// Asserts that the sets of the file `name` go on after it is opened: made longer, each hides what no longer reaches past its end, and made shorter it shows it again. One whose end is dragged past
/// its begin is mirrored.
fn goes_on_after_it_is_opened(name: &str) {
    let mut s = drop_sizes::blank(Page::Metric);
    for id in dropped(&mut s) {
        set(&mut s, id, "Controls.Row_1", "32.29 mm");
    }
    let dir = Dir::new();
    let path = dir.path(name);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    for (at, (master, long)) in SETS.iter().enumerate() {
        let id = back.document().unwrap().pages.get(0).unwrap().shapes.get(at).unwrap().id;
        stretch(&mut back, id, 200.0 / long);
        assert_eq!(numbers(back.document().unwrap(), at), ["200.00"], "{name}: {master}");
        stretch(&mut back, id, long / 200.0);
        let both = [format!("{long:.2}"), "32.29".to_owned()];
        assert_eq!(numbers(back.document().unwrap(), at), both, "{name}: {master}");
        stretch(&mut back, id, -1.0);
        assert_eq!(numbers(back.document().unwrap(), at), past_the_begin(master, both), "{name}: {master}, its end past its begin");
        let reader = read(back.document().unwrap(), at);
        let sheet = SheetRef::Shape(reader.shapes[0].at.clone());
        let mirrored = reader.worked.number_at(&reader.res, &sheet, &CellAddr::direct("FlipX")).unwrap_or(0.0) != 0.0;
        assert!(mirrored, "{name}: {master}, its end past its begin");
    }
}

#[test]
fn a_set_of_a_vsdx_goes_on_hiding_and_showing_its_further_dimensions() {
    goes_on_after_it_is_opened("sets.vsdx");
}

#[test]
fn a_set_of_a_diacraft_file_goes_on_hiding_and_showing_its_further_dimensions() {
    goes_on_after_it_is_opened("sets.diacraft");
}

#[test]
fn a_set_of_an_odg_goes_on_hiding_and_showing_its_further_dimensions() {
    goes_on_after_it_is_opened("sets.odg");
}

/// The numbers of an exported page: every text of digits and one point.
fn numbers_of_a_picture(s: &mut Session, dir: &Dir, name: &str) -> Vec<String> {
    let path = dir.path(name);
    run(s, "file.export", json!({"path": path}));
    let svg = std::fs::read_to_string(&path).unwrap();
    let texts = svg.split("<text").skip(1).filter_map(|rest| rest.split_once('>')?.1.split_once("</text>"));
    let plain = |markup: &str| markup.split('<').map(|piece| piece.split_once('>').map_or(piece, |(_, words)| words)).collect::<String>();
    let mut found: Vec<String> = texts.map(|(body, _)| plain(body)).filter(|words| words.parse::<f64>().is_ok()).collect();
    found.sort();
    found
}

#[test]
fn what_does_not_show_is_in_no_picture() {
    let dir = Dir::new();
    for (master, long) in SETS {
        let mut s = drop_sizes::blank(Page::Metric);
        let page = page_id(s.document().unwrap());
        let id =
            u32::try_from(run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 5.5}))["id"].as_u64().unwrap()).unwrap();
        assert_eq!(numbers_of_a_picture(&mut s, &dir, "dropped.svg"), [format!("{long:.2}")], "{master}");
        set(&mut s, id, "Controls.Row_2", "59.63 mm");
        assert_eq!(numbers_of_a_picture(&mut s, &dir, "pulled.svg"), [format!("{long:.2}"), "59.63".to_owned()], "{master}");
    }
}

/// The shapes of the page that the ends of a line are glued to, by how many inches each stands from the left: the numbers of the shapes are not kept in each format.
fn glued_to(doc: &Document) -> BTreeSet<String> {
    let page = doc.pages.get(0).unwrap();
    let left = |id: u32| page.shapes.iter().find(|shape| shape.id == id).and_then(|shape| shape.sheet.cell("PinX")?.value.as_ref()?.number());
    let rows = page.connects.iter().filter(|row| matches!(row.from_cell.as_deref(), Some("BeginX" | "EndX")));
    rows.map(|row| format!("{:.1}", left(row.to_sheet).unwrap())).collect()
}

#[test]
fn a_set_glued_to_two_shapes_keeps_its_glue_in_each_format() {
    let dir = Dir::new();
    for (master, _) in SETS {
        let mut s = drop_sizes::blank(Page::Metric);
        let page = page_id(s.document().unwrap());
        let mut drop =
            |master: &str, x: f64, y: f64| run(&mut s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y}))["id"].clone();
        let (a, b, line) = (drop("rectangle", 2.0, 3.0), drop("rectangle", 5.0, 6.0), drop(master, 4.0, 8.0));
        for (end, to) in [("begin", &a), ("end", &b)] {
            run(&mut s, "connector.reconnect", json!({"id": line, "end": end, "target": {"id": to, "point": 0}}));
        }
        let both = BTreeSet::from(["2.0".to_owned(), "5.0".to_owned()]);
        assert_eq!(glued_to(s.document().unwrap()), both, "{master}: as it was glued");
        for name in ["glued.vsdx", "glued.odg", "glued.drawio"] {
            let path = dir.path(name);
            run(&mut s, "file.save_as", json!({"path": path}));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({"path": path}));
            assert_eq!(glued_to(back.document().unwrap()), both, "{master}: {name}");
        }
    }
}
