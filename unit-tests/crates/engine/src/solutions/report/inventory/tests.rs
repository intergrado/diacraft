use std::sync::Arc;

use diacraft_doc::{Master, Owner};
use serde_json::{Value, json};

use super::*;
use crate::Session;

fn order(names: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = names.iter().map(|s| (*s).to_owned()).collect();
    v.sort_by(|a, b| name_order(a, b));
    v
}

#[test]
fn names_go_from_a_to_z_by_their_lowercase_then_by_their_text() {
    assert_eq!(
        order(&["5-Point Star", "rectangle", "Rectangle", "16-Point Star", "24-Point Star"]),
        ["16-Point Star", "24-Point Star", "5-Point Star", "Rectangle", "rectangle"]
    );
    assert_eq!(name_order("Ab", "ab"), Ordering::Less, "an upper-case letter's code is lower");
    assert_eq!(name_order("abc", "ABD"), Ordering::Less, "the lowercase forms decide first");
    assert_eq!(name_order("", "a"), Ordering::Less);
    assert_eq!(name_order("Éclair", "éclair"), Ordering::Less);
    assert_eq!(name_order("x", "x"), Ordering::Equal);
}

#[test]
fn a_kind_is_the_masters_name_else_its_universal_name_and_none_for_no_name() {
    let mut doc: Document = crate::snap::blank_drawing();
    let named = |id: u32, name: Option<&str>, name_u: Option<&str>| Master {
        id,
        name: name.map(Arc::from),
        name_u: name_u.map(Arc::from),
        ..Master::default()
    };
    for m in [
        named(1, Some(" Pump\n"), Some("PumpU")),
        named(2, None, Some("Valve")),
        named(3, Some(" \t"), Some("Tee")),
        named(4, Some("\u{1}"), Some("  ")),
        named(5, None, None),
    ] {
        doc.add_master(m).unwrap();
    }
    assert_eq!(kind_name(&doc, Some(1)).as_deref(), Some("Pump"), "plain text, trimmed");
    assert_eq!(kind_name(&doc, Some(2)).as_deref(), Some("Valve"));
    assert_eq!(kind_name(&doc, Some(3)).as_deref(), Some("Tee"), "a blank Name gives way to NameU");
    assert_eq!(kind_name(&doc, Some(4)), None);
    assert_eq!(kind_name(&doc, Some(5)), None);
    assert_eq!(kind_name(&doc, Some(9)), None, "no master of that ID");
    assert_eq!(kind_name(&doc, None), None);
}

/// A drawing whose masters are the first of `names` (`ID` 1, 2, ...), and the tally of one shape of each master `ID` in `masters` (`None`: a shape with no
/// master), all read at the first place of the first page.
fn tallied(names: &[&str], masters: &[Option<u32>]) -> (Document, Tally) {
    let mut doc: Document = crate::snap::blank_drawing();
    for (id, name) in (1_u32..).zip(names) {
        doc.add_master(Master { id, name: Some(Arc::from(*name)), ..Master::default() }).unwrap();
    }
    let mut tally = Tally::default();
    let reader = Reader::new(&doc);
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0] };
    for master in masters {
        tally.add(&reader, &at, &Shape { master: *master, ..Shape::new(1) });
    }
    drop(reader);
    (doc, tally)
}

#[test]
fn a_tally_merges_masters_of_one_name_and_leaves_out_the_nameless() {
    let (doc, tally) = tallied(&["Rectangle", "Rectangle", "circle", ""], &[Some(1), Some(2), Some(2), Some(3), Some(4), Some(77), None]);
    assert_eq!(tally.counted(), 4, "a shape with no master's name is not counted");
    assert_eq!(tally.rows(&doc), [("circle".to_owned(), 1), ("Rectangle".to_owned(), 3)]);
    assert!(Tally::default().rows(&doc).is_empty());
}

#[test]
fn a_master_judged_nameless_stays_nameless_and_is_judged_once() {
    let (doc, tally) = tallied(&[" "], &[Some(1), Some(1), Some(1)]);
    assert_eq!(tally.counted(), 0);
    assert!(tally.rows(&doc).is_empty());
    assert_eq!(tally.nameless.len(), 1);
}

#[test]
fn the_words_of_a_run_that_counted_nothing_go_on_for_inventory_only_and_only_after_reading() {
    let (inventory, door_schedule) = (crate::report::REPORTS[0], crate::report::REPORTS[1]);
    assert_eq!(with_what_it_counts(inventory, 0, "A.".to_owned()), "A.");
    assert_eq!(with_what_it_counts(inventory, 1, "A.".to_owned()), "A. It counts the shapes that come from a master, and connectors.");
    assert_eq!(with_what_it_counts(door_schedule, 5, "A.".to_owned()), "A.", "the other reports keep their one sentence");
}

// ---- drain parts count by their part text -----------------------------------------------------------------------------------

/// A US drawing at 1 inch to 1 foot.
fn plan() -> Session {
    let mut s = Session::new();
    run(&mut s, "file.new", &json!({"units": "us"}));
    run(&mut s, "page.scale", &json!({"page": 1, "paper": 1.0, "drawing": 12.0}));
    s
}

fn run(s: &mut Session, command: &str, params: &Value) -> Value {
    s.execute(command, params).unwrap_or_else(|error| panic!("{command}: {error}"))
}

/// Drops `master` with the pointer at (`x`, `y`) in drawing inches.
fn put(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let answer = run(s, "shape.drop", &json!({"master": master, "page": 1, "x": x / 12.0, "y": y / 12.0}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn say(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", &json!({"id": id, "page": 1, "row": row, "value": value}));
}

/// The rows of the Inventory of page 1, as (name, quantity), and the shapes counted.
fn inventory(s: &mut Session) -> (Vec<(String, String)>, u64) {
    let answer = run(s, "report.run", &json!({"report": "inventory"}));
    let rows = answer["rows"].as_array().unwrap().iter().map(|r| (r[0].as_str().unwrap().to_owned(), r[1].as_str().unwrap().to_owned()));
    (rows.collect(), answer["matched"].as_u64().unwrap())
}

fn owned(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter().map(|(name, n)| ((*name).to_owned(), (*n).to_owned())).collect()
}

/// The parts by their part text, two of one text in one row, and the rectangle by its master's name.
#[test]
fn drain_parts_count_by_their_part_text() {
    let mut s = plan();
    for x in [48.0, 96.0] {
        put(&mut s, "dwv-fittings.sanitary-tee", x, 48.0);
    }
    let reducing = put(&mut s, "dwv-fittings.sanitary-tee", 144.0, 48.0);
    say(&mut s, reducing, "Branch", "2 in");
    let bend = put(&mut s, "dwv-fittings.quarter-bend", 48.0, 120.0);
    say(&mut s, bend, "Material", "ABS");
    put(&mut s, "rectangle", 144.0, 120.0);
    let want = [("3 in 1/4 Bend, ABS", "1"), ("3 in Sanitary Tee, PVC", "2"), ("3 x 3 x 2 in Sanitary Tee, PVC", "1"), ("Rectangle", "1")];
    assert_eq!(inventory(&mut s), (owned(&want), 5));
}

/// A pipe counts by pieces: two pipes of one size and material share a row, whatever their length.
#[test]
fn pipes_count_by_pieces() {
    let mut s = plan();
    put(&mut s, "dwv-fittings.pipe", 48.0, 48.0);
    let other = put(&mut s, "dwv-fittings.pipe", 120.0, 120.0);
    run(&mut s, "connector.reconnect", &json!({"id": other, "end": "end", "page": 1, "target": {"x": 20.0, "y": 10.0}}));
    assert_eq!(inventory(&mut s), (owned(&[("3 in Pipe, PVC", "2")]), 2));
}

/// The part text of a person counts, a cleared or a blank one gives way to the master's name.
#[test]
fn a_typed_part_text_counts_and_a_cleared_one_gives_way_to_the_master() {
    let mut s = plan();
    let tees: Vec<u32> = [48.0, 96.0, 144.0].iter().map(|x| put(&mut s, "dwv-fittings.sanitary-tee", *x, 48.0)).collect();
    say(&mut s, tees[0], "Part", "Kitchen tee");
    say(&mut s, tees[1], "Part", "");
    say(&mut s, tees[2], "Part", "   ");
    assert_eq!(inventory(&mut s), (owned(&[("Kitchen tee", "1"), ("Sanitary Tee", "2")]), 3));
}

/// A part text of 5,000 characters is one kind, and the table cuts it as it cuts a master's name.
#[test]
fn a_very_long_part_text_is_one_kind_and_the_table_cuts_it() {
    let mut s = plan();
    let long = "x".repeat(5_000);
    for x in [48.0, 96.0] {
        let tee = put(&mut s, "dwv-fittings.sanitary-tee", x, 48.0);
        say(&mut s, tee, "Part", &long);
    }
    let (rows, counted) = inventory(&mut s);
    assert_eq!((rows.len(), rows[0].1.as_str(), counted), (1, "2", 2));
    assert_eq!(rows[0].0.chars().count(), 160, "cut as any cell");
}

/// Valves and the shapes of a garden count by their masters' names as before.
#[test]
fn valves_and_a_garden_count_by_their_masters() {
    let mut s = plan();
    put(&mut s, "pe-valves-fittings.gate-valve", 48.0, 48.0);
    put(&mut s, "garden-planning.raised-bed", 120.0, 120.0);
    let (rows, counted) = inventory(&mut s);
    assert_eq!((rows.iter().map(|row| row.1.as_str()).collect::<Vec<_>>(), counted), (vec!["1", "1"], 2), "{rows:?}");
    assert!(rows.iter().all(|row| !row.0.contains(" in ")), "{rows:?}");
}

/// The walk of a page of 10,000 shapes that are no parts reads one cell of each: the word of a part, and no part text.
#[test]
fn a_shape_that_is_no_part_is_read_for_one_cell() {
    let mut doc: Document = crate::snap::blank_drawing();
    doc.add_master(Master { id: 1, name: Some(Arc::from("Rectangle")), ..Master::default() }).unwrap();
    let shape = Shape { master: Some(1), ..Shape::new(1) };
    let mut tally = Tally::default();
    let reader = Reader::new(&doc);
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0] };
    crate::tally::stencil::inventory_cells_read();
    for _ in 0..10_000 {
        tally.add(&reader, &at, &shape);
    }
    assert_eq!((crate::tally::stencil::inventory_cells_read(), tally.counted()), (10_000, 10_000));
}
