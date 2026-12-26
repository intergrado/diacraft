//! The appointment and the multi-day event on a calendar: the width of an event after Configure, and words that follow the Shape Data.

use diacraft_doc::{CellName, Owner, RowKey, SectionKey, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run};

/// The box of a shape of page 1: its lowest and highest corner.
type Bounds = (f64, f64, f64, f64);

fn bounds(s: &Session, id: u32) -> Bounds {
    let corners = shape_corners(doc(s), 1, id).unwrap();
    corners.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |(a, b, c, d), p| (a.min(p.0), b.min(p.1), c.max(p.0), d.max(p.1)))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn shape_of(s: &Session, id: u32) -> &Shape {
    let at = doc(s).find_shape(Owner::Page(1), id).unwrap();
    doc(s).shape(&at).unwrap()
}

/// A month calendar of February 2028 whose weeks begin on Monday.
fn february(s: &mut Session) -> u32 {
    let month = drop_shape(s, "calendar.month", 4.25, 5.5);
    run(s, "calendar.configure", json!({"id": month, "month": 2, "year": 2028, "first_weekday": "monday"}));
    month
}

/// The box of the day cell of `calendar` that holds the date `iso`.
fn day(s: &Session, calendar: u32, iso: &str) -> Bounds {
    let cell = shape_of(s, calendar)
        .children
        .iter()
        .find(|member| {
            let serial = member
                .sheet
                .section(&SectionKey::new("User", None))
                .and_then(|section| section.row(&RowKey::name("CalDay"))?.cells.get(&CellName::new("Value"))?.value.as_ref()?.number());
            serial.and_then(diacraft_calc::serial_to_iso).is_some_and(|date| date.starts_with(iso))
        })
        .unwrap_or_else(|| panic!("the calendar shows {iso}"));
    bounds(s, cell.id)
}

/// A multi-day event or an appointment dropped on the middle of the day `iso`.
fn drop_on(s: &mut Session, calendar: u32, master: &str, iso: &str) -> u32 {
    let (x0, y0, x1, y1) = day(s, calendar, iso);
    id_of(&run(s, "shape.drop", json!({"master": master, "page": 1, "x": (x0 + x1) / 2.0, "y": (y0 + y1) / 2.0})))
}

fn configure(s: &mut Session, id: u32, more: Value) -> Value {
    let mut params = json!({"id": id, "page": 1});
    for (name, value) in more.as_object().unwrap() {
        params[name] = value.clone();
    }
    run(s, "calendar.configure", params)
}

/// The middle of the box is inside the row of the day cell `cell`.
fn in_row(event: Bounds, cell: Bounds) -> bool {
    let middle = (event.1 + event.3) / 2.0;
    middle > cell.1 && middle < cell.3
}

#[test]
fn a_multi_day_event_is_as_wide_as_its_days_after_configure() {
    let mut s = blank_session();
    let month = february(&mut s);
    let event = drop_on(&mut s, month, "calendar.multi-day-event", "2028-02-08");
    let answer = configure(&mut s, event, json!({"start": "2028-02-08", "end": "2028-02-10"}));
    let (first, last) = (day(&s, month, "2028-02-08"), day(&s, month, "2028-02-10"));
    let got = bounds(&s, event);
    assert!(near(got.0, first.0) && near(got.2, last.2), "from the first day to the last: {got:?}, {first:?} to {last:?}");
    assert!(in_row(got, first), "in the row of the first day: {got:?} {first:?}");
    assert_eq!(answer.get("notes"), None, "{answer}");
}

#[test]
fn a_multi_day_event_over_the_end_of_a_week_ends_there_with_a_note() {
    let mut s = blank_session();
    let month = february(&mut s);
    let event = drop_on(&mut s, month, "calendar.multi-day-event", "2028-02-10");
    let answer = configure(&mut s, event, json!({"start": "2028-02-10", "end": "2028-02-16"}));
    // The week of the 10th begins on Monday the 7th and ends on Sunday the 13th.
    let (first, sunday) = (day(&s, month, "2028-02-10"), day(&s, month, "2028-02-13"));
    let got = bounds(&s, event);
    assert!(near(got.0, first.0) && near(got.2, sunday.2), "to the end of the week: {got:?}, {first:?} to {sunday:?}");
    assert!(answer["notes"][0].as_str().is_some_and(|note| note.contains("week")), "{answer}");
}

#[test]
fn a_multi_day_event_moved_to_another_week_stands_in_the_row_of_its_first_day() {
    let mut s = blank_session();
    let month = february(&mut s);
    let event = drop_on(&mut s, month, "calendar.multi-day-event", "2028-02-08");
    configure(&mut s, event, json!({"start": "2028-02-22", "end": "2028-02-23"}));
    let (first, last) = (day(&s, month, "2028-02-22"), day(&s, month, "2028-02-23"));
    let got = bounds(&s, event);
    assert!(near(got.0, first.0) && near(got.2, last.2) && in_row(got, first), "{got:?}, {first:?} to {last:?}");
}

/// The words a shape shows: its characters and the text of its fields.
fn words(s: &Session, id: u32) -> String {
    let shape = shape_of(s, id);
    let member = shape.children.iter().next_back().map_or(shape, |m| &**m);
    let parts = member.text.as_ref().map(|t| t.parts.iter());
    parts
        .into_iter()
        .flatten()
        .filter_map(|part| match part {
            TextPart::Chars(chars) => Some(chars.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn words_member(s: &Session, id: u32) -> u32 {
    shape_of(s, id).children.iter().next_back().unwrap().id
}

fn set_data(s: &mut Session, id: u32, row: &str, value: &str) {
    run(s, "shapedata.set", json!({"id": id, "page": 1, "row": row, "value": value}));
}

#[test]
fn the_words_of_an_appointment_follow_its_shape_data() {
    let mut s = blank_session();
    let appointment = drop_shape(&mut s, "calendar.appointment", 4.25, 5.5);
    configure(&mut s, appointment, json!({"date": "2028-02-10", "subject": "Standup", "start_time": "09:00", "end_time": "09:30"}));
    assert_eq!(words(&s, appointment), "9:00 AM–9:30 AM Standup");
    set_data(&mut s, appointment, "Subject", "Review");
    assert_eq!(words(&s, appointment), "9:00 AM–9:30 AM Review", "a new subject shows at once");
    set_data(&mut s, appointment, "StartTime", "2028-02-10T13:15:00");
    set_data(&mut s, appointment, "EndTime", "2028-02-10T14:00:00");
    assert_eq!(words(&s, appointment), "1:15 PM–2:00 PM Review", "new times show at once");
}

#[test]
fn the_words_of_a_multi_day_event_follow_its_shape_data() {
    let mut s = blank_session();
    let event = drop_shape(&mut s, "calendar.multi-day-event", 4.25, 5.5);
    configure(&mut s, event, json!({"subject": "Fair"}));
    set_data(&mut s, event, "Subject", "Trade fair");
    assert_eq!(words(&s, event), "Trade fair");
}

#[test]
fn words_typed_over_an_appointment_stay_when_it_is_configured_again() {
    let mut s = blank_session();
    let appointment = drop_shape(&mut s, "calendar.appointment", 4.25, 5.5);
    let member = words_member(&s, appointment);
    run(&mut s, "shape.set_text", json!({"id": member, "page": 1, "text": "Lunch with the client"}));
    configure(&mut s, appointment, json!({"subject": "Review"}));
    set_data(&mut s, appointment, "StartTime", "2028-02-10T13:15:00");
    assert_eq!(words(&s, appointment), "Lunch with the client");
}
