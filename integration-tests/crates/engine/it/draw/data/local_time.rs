//! **A session's fields tell the time of its zone**: Current Date and Time, the document's dates, `sheet.evaluate` and a dropped title block show the wall clock of the
//! zone, with the offset of the moment shown. A session whose clock is pinned and whose zone is not is in UTC.

use diacraft_doc::{Owner, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shown_parts_with;
use diacraft_engine::draw::worked::Worked;
use jiff::Timestamp;
use jiff::tz::{TimeZone, offset};
use serde_json::{Value, json};

use crate::draw::shapes::edit::drop_shape;
use crate::stencil::store::stencil_open::Dir;
use crate::{blank_session, run};

/// 2030-04-05 20:30 UTC.
const EVENING: &str = "2030-04-05T20:30:00Z";
/// The picture the fields are read by.
const PICTURE: &str = "yyyy-MM-dd HH:mm";

fn seconds(iso: &str) -> i64 {
    iso.parse::<Timestamp>().unwrap().as_second()
}

/// A drawing whose clock stands at `at` and whose zone is `zone` (`None`: none pinned).
fn session_at(at: &str, zone: Option<TimeZone>) -> Session {
    let mut s = blank_session();
    s.pin_clock(Some(seconds(at)));
    s.pin_zone(zone);
    s
}

fn nine_hours_east() -> Option<TimeZone> {
    Some(TimeZone::fixed(offset(9)))
}

/// Puts the date field `field` in a new shape and gives what it shows.
fn field(s: &mut Session, field: &str) -> String {
    let id = drop_shape(s, "rectangle", 2.0, 2.0);
    let made = run(s, "text.insert_field", json!({"id": id, "category": "date_time", "field": field, "format": PICTURE}));
    made["shown"].as_str().unwrap().to_owned()
}

/// Sets the drawing's creation and last edit times, as a file holds them.
fn dated(s: &mut Session, iso: &str) {
    s.edit("test: dates", |d| {
        let props = std::sync::Arc::make_mut(&mut d.props);
        props.created = Some(iso.into());
        props.modified = Some(iso.into());
        Ok(())
    })
    .unwrap();
}

#[test]
fn current_date_and_time_shows_the_zones_wall_clock() {
    let mut s = session_at(EVENING, nine_hours_east());
    assert_eq!(field(&mut s, "current"), "2030-04-06 05:30");
}

#[test]
fn the_creation_date_shifts_by_the_same() {
    let mut s = session_at(EVENING, nine_hours_east());
    dated(&mut s, EVENING);
    assert_eq!(field(&mut s, "creation"), "2030-04-06 05:30");
    assert_eq!(field(&mut s, "last_edit"), "2030-04-06 05:30");
}

#[test]
fn a_pinned_clock_with_no_zone_pinned_is_in_utc() {
    let mut s = session_at(EVENING, None);
    assert_eq!(field(&mut s, "current"), "2030-04-05 20:30");
}

#[test]
fn summer_time_counts_at_the_moment() {
    let berlin = TimeZone::get("Europe/Berlin").unwrap();
    let mut s = session_at("2030-01-15T12:00:00Z", Some(berlin.clone()));
    assert_eq!(field(&mut s, "current"), "2030-01-15 13:00");
    s.pin_clock(Some(seconds("2030-07-15T12:00:00Z")));
    assert_eq!(field(&mut s, "current"), "2030-07-15 14:00");
}

#[test]
fn a_documents_date_takes_the_offset_of_its_own_moment() {
    let mut s = session_at("2030-01-15T12:00:00Z", Some(TimeZone::get("Europe/Berlin").unwrap()));
    dated(&mut s, "2030-07-15T12:00:00Z");
    assert_eq!(field(&mut s, "creation"), "2030-07-15 14:00");
}

#[test]
fn a_formula_evaluated_reads_the_zones_wall_clock() {
    let mut s = session_at(EVENING, nine_hours_east());
    let answer = run(&mut s, "sheet.evaluate", json!({"page": 1, "formula": "FORMAT(NOW(),\"yyyy-MM-dd HH:mm\")"}));
    assert!(answer["value"].to_string().contains("2030-04-06 05:30"), "{answer}");
}

/// The text the shape `id` of page 1 and its members show.
fn words_of(s: &Session, id: u32) -> String {
    let d = s.document().unwrap();
    let worked = Worked::new(d);
    let top = d.find_shape(Owner::Page(1), id).unwrap();
    let members = d.shape(&top).map_or(0, |shape| shape.children.len());
    let mut places = vec![top.clone()];
    places.extend((0..members).map(|k| {
        let mut path = top.path.clone();
        path.push(u32::try_from(k).unwrap());
        diacraft_doc::ShapeRef { owner: top.owner, path }
    }));
    places
        .iter()
        .flat_map(|at| shown_parts_with(&worked, at).into_owned())
        .filter_map(|part| match part {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_dropped_title_blocks_date_is_the_zones_day() {
    let mut s = session_at(EVENING, nine_hours_east());
    let id = drop_shape(&mut s, "title-blocks.date", 4.0, 4.0);
    let words = words_of(&s, id);
    assert!(words.contains("6 April 2030"), "{words}");
    let unchanged: Value = run(&mut s, "text.update_fields", json!({}));
    assert!(words_of(&s, id).contains("6 April 2030"), "{unchanged}");
}

/// A drawing with no field of the clock is saved byte for byte the same under two zones.
#[test]
fn a_drawing_with_no_clock_field_is_saved_the_same_under_two_zones() {
    let dir = Dir::new();
    let mut saved = Vec::new();
    for (name, zone) in [("east.vsdx", nine_hours_east()), ("west.vsdx", Some(TimeZone::fixed(offset(-11))))] {
        let mut s = session_at(EVENING, zone);
        drop_shape(&mut s, "rectangle", 2.0, 2.0);
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        saved.push(std::fs::read(&path).unwrap());
    }
    assert_eq!(saved[0], saved[1]);
}
