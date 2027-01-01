//! Configure Timeline in a drawing that was saved as an OpenDocument drawing and opened again. The build that makes the marks anew gives each the look of the one it replaces, and a formula of that
//! look which names the old mark names the new one: the drawing is saved into its file, and the file holds what the drawing shows.

use diacraft_doc::{Document, Owner, Shape, Sheet};
use diacraft_engine::Session;
use diacraft_formula::sheet_refs;
use serde_json::{Value, json};

use super::{cell, dropped, list, marks_of, words_member};
use crate::draw::shapes::edit::{doc, drop_shape, shown_words};
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::native_common::{Dir, opened_itself};

const TIMELINES: [&str; 6] = ["block-timeline", "line-timeline", "cylindrical-timeline", "expanded-timeline", "rule-timeline", "divided-timeline"];

const MILESTONES: [&str; 10] = ["line", "diamond", "pin", "2-triangle", "x", "triangle", "square", "circle", "synchronized", "cylindrical"];

const INTERVALS: [&str; 7] = [
    "square-bracket-interval",
    "curly-bracket-interval",
    "block-interval",
    "synchronized-interval",
    "bracket-interval-1",
    "bracket-interval-2",
    "cylindrical-interval",
];

/// The forms that the menu of a timeline offers.
const FORMS: [&str; 5] = ["Block", "Line", "Cylindrical", "Ruler", "Divided"];

/// The formulas of a sheet, those of its sections and rows too.
fn formulas(sheet: &Sheet) -> impl Iterator<Item = &str> {
    let rows = sheet.sections.iter().flat_map(|section| section.cells.values().chain(section.rows.iter().flat_map(|row| row.cells.values())));
    sheet.cells.values().chain(rows).filter_map(|cell| cell.formula.text())
}

/// Every shape of page 1, the members of groups too.
fn all(doc: &Document) -> Vec<&Shape> {
    let mut found: Vec<&Shape> = doc.page(1).unwrap().shapes.iter().map(|shape| &**shape).collect();
    let mut at = 0;
    while let Some(shape) = found.get(at).copied() {
        found.extend(shape.children.iter().map(|member| &**member));
        at += 1;
    }
    found
}

/// The formulas of the page that name a shape which is not there, each with the shape it stands on.
fn astray(doc: &Document) -> Vec<(u32, String)> {
    let names_none = |formula: &str| sheet_refs(formula).iter().any(|(_, _, id)| doc.find_shape(Owner::Page(1), *id).is_none());
    let of = |shape: &Shape| {
        formulas(&shape.sheet).filter(|formula| names_none(formula)).map(|formula| (shape.id, formula.to_owned())).collect::<Vec<_>>()
    };
    all(doc).into_iter().flat_map(of).collect()
}

/// The words of each shape of the page, with where they stand and how they are aligned, in millionths.
fn shown(s: &mut Session) -> Vec<(u32, String, [i64; 6])> {
    let ids: Vec<u32> = all(doc(s)).into_iter().map(|shape| shape.id).collect();
    let cells = ["Para.HorzAlign", "TxtPinX", "TxtPinY", "TxtWidth", "PinX", "PinY"];
    let mut millionths = |id: u32, name: &str| (cell(s, id, name) * 1.0e6).round() as i64;
    let places: Vec<[i64; 6]> = ids.iter().map(|id| cells.map(|cell| millionths(*id, cell))).collect();
    ids.into_iter().zip(places).map(|(id, places)| (id, shown_words(s, id), places)).collect()
}

/// Configures the shape `id` with each of `changes`, one after another, and saves after each: no save is refused, the check of the save finds no difference, and the file opened again shows the
/// words where the drawing does.
#[track_caller]
fn configure_and_save(s: &mut Session, path: &str, id: u32, changes: &[Value], what: &str) {
    for change in changes {
        let mut params = change.clone();
        (params["id"], params["page"]) = (json!(id), json!(1));
        run(s, "timeline.configure", params);
        assert_eq!(astray(doc(s)), [], "{what}: {change}");
        let saved = save(s);
        assert_eq!((&saved["edited"], &saved["dirty"]), (&json!(true), &json!(false)), "{what}: {change}: {saved}");
        assert_eq!(shown(&mut opened_itself(path)), shown(s), "{what}: {change}");
    }
}

/// `s` saved under `name` and opened again, with the path of the file.
fn saved_and_opened(mut s: Session, dir: &Dir, name: &str) -> (Session, String) {
    let path = dir.path(name);
    run(&mut s, "file.save_as", json!({"path": path}));
    (opened_itself(&path), path)
}

fn half_a_year() -> [Value; 3] {
    [json!({"scale": "months"}), json!({"start": "2027-01-01", "finish": "2027-07-01"}), json!({"scale": "weeks"})]
}

#[test]
fn each_timeline_is_configured_in_a_saved_opendocument_drawing() {
    let dir = Dir::new();
    for (at, kind) in TIMELINES.into_iter().enumerate() {
        for extension in ["odg", "otg"] {
            let (s, id) = dropped(&format!("timeline.{kind}"));
            let (mut s, path) = saved_and_opened(s, &dir, &format!("{at}.{extension}"));
            configure_and_save(&mut s, &path, id, &half_a_year(), &format!("{kind}, .{extension}"));
        }
    }
}

#[test]
fn a_timeline_of_each_form_is_configured_in_a_saved_opendocument_drawing() {
    let dir = Dir::new();
    for form in FORMS {
        let (mut s, id) = dropped("timeline.block-timeline");
        list(&mut s, id, "TimelineType", form);
        let (mut s, path) = saved_and_opened(s, &dir, &format!("{form}.odg"));
        configure_and_save(&mut s, &path, id, &half_a_year(), form);
    }
}

#[test]
fn each_milestone_and_interval_is_configured_in_a_saved_opendocument_drawing() {
    let dir = Dir::new();
    let milestones = MILESTONES.map(|kind| (format!("{kind}-milestone"), [json!({"start": "2027-02-01"}), json!({"start": "2027-03-05"})]));
    let stretches = || [json!({"start": "2027-01-05", "finish": "2027-02-10"}), json!({"start": "2027-01-06", "finish": "2027-03-11"})];
    for (at, (kind, dates)) in milestones.into_iter().chain(INTERVALS.map(|kind| (kind.to_owned(), stretches()))).enumerate() {
        let (mut s, id) = dropped("timeline.block-timeline");
        if kind.starts_with("synchronized") {
            drop_shape(&mut s, "timeline.diamond-milestone", 4.0, 5.0);
            drop_shape(&mut s, "timeline.block-interval", 6.0, 5.0);
        }
        let on_it = drop_shape(&mut s, &format!("timeline.{kind}"), 5.5, 5.0);
        let (mut s, path) = saved_and_opened(s, &dir, &format!("{at}.odg"));
        configure_and_save(&mut s, &path, on_it, &dates, &kind);
        configure_and_save(&mut s, &path, id, &half_a_year(), &format!("the timeline under a {kind}"));
    }
}

/// The alignment that a person gave a date stays with the date that is made in its place. Its formula names the new mark and the new date, and a shape of the page that is not made anew by the number
/// it had.
#[test]
fn a_date_made_anew_keeps_the_alignment_a_person_gave_it() {
    let dir = Dir::new();
    let (mut s, id) = dropped("timeline.block-timeline");
    let first = marks_of(&mut s, id)[0];
    let date = words_member(&s, first);
    let align = |s: &mut Session, shape: u32, formula: &str| {
        run(s, "sheet.set_cell", json!({"id": shape, "page": 1, "cell": "Para.HorzAlign", "formula": formula}));
    };
    align(&mut s, date, &format!("IF(Sheet.{first}!Width>0,Sheet.{date}!Width*0+2,Sheet.{id}!Width)"));
    let (mut s, path) = saved_and_opened(s, &dir, "a.odg");
    configure_and_save(&mut s, &path, id, &[json!({"scale": "months"})], "a date with an alignment of its own");
    let old = first;
    let first = marks_of(&mut s, id)[0];
    assert_ne!(first, old);
    let date = words_member(&s, first);
    let held = run(&mut s, "sheet.cell", json!({"id": date, "page": 1, "cell": "Para.HorzAlign"}));
    assert_eq!(held["formula"], format!("IF(Sheet.{first}!Width>0,Sheet.{date}!Width*0+2,Sheet.{id}!Width)"), "{held}");
    assert_eq!(held["value"], 2.0, "{held}");
}

/// Opening and saving with no edit between writes the bytes of the file.
#[test]
fn a_timeline_saved_with_no_edit_is_the_file_it_was() {
    let dir = Dir::new();
    let (s, _) = dropped("timeline.block-timeline");
    let (mut s, _) = saved_and_opened(s, &dir, "a.odg");
    let before = dir.read("a.odg");
    assert_eq!(save(&mut s)["edited"], false);
    assert_eq!(dir.read("a.odg"), before);
}
