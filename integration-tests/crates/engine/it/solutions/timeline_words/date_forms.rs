//! The form of the dates of a timeline: `timeline.configure` takes the forms that Shape Data has for a date, and the marks, the milestones and the intervals of the timeline show their dates
//! in it.

use diacraft_doc::{Owner, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use super::{LONG, dropped, marks_of, named, words_member};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{run, snapshot};

/// Each form with what it shows of 4 January 2027, a Monday.
const FORMS: [(&str, &str); 18] = [
    ("d MMM yyyy", "4 Jan 2027"),
    ("M/d/yyyy", "1/4/2027"),
    ("dddd, MMMM d, yyyy", "Monday, January 4, 2027"),
    ("MMMM d, yyyy", "January 4, 2027"),
    ("M/d/yy", "1/4/27"),
    ("yyyy-MM-dd", "2027-01-04"),
    ("d-MMM-yy", "4-Jan-27"),
    ("M.d.yyyy", "1.4.2027"),
    ("MMM. d, yy", "Jan. 4, 27"),
    ("d MMMM yyyy", "4 January 2027"),
    ("MMMM yy", "January 27"),
    ("MMM-yy", "Jan-27"),
    ("M/d/yyyy h:mm am/pm", "1/4/2027 12:00 AM"),
    ("M/d/yyyy h:mm:ss am/pm", "1/4/2027 12:00:00 AM"),
    ("h:mm am/pm", "12:00 AM"),
    ("h:mm:ss am/pm", "12:00:00 AM"),
    ("HH:mm", "00:00"),
    ("HH:mm:ss", "00:00:00"),
];

/// The words that the member `back` from the end of the group `id` holds.
fn words(s: &Session, id: u32, back: usize) -> String {
    let doc = doc(s);
    let group = doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let member = group.children.iter().rev().nth(back).unwrap();
    let parts = member.text.as_ref().map(|text| text.parts.clone()).unwrap_or_default();
    parts
        .iter()
        .filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None })
        .collect::<String>()
        .trim()
        .to_owned()
}

/// A block timeline of 4 January to 1 March 2027 with a milestone on its first day, and an interval from that day on.
fn timeline() -> (Session, [u32; 3]) {
    let (mut s, line) = dropped("timeline.block-timeline");
    run(&mut s, "timeline.configure", json!({"id": line, "page": 1, "start": "2027-01-04", "finish": "2027-03-01"}));
    let milestone = drop_shape(&mut s, "timeline.diamond-milestone", 5.5, 5.0);
    run(&mut s, "timeline.configure", json!({"id": milestone, "page": 1, "start": "2027-01-04"}));
    let interval = drop_shape(&mut s, "timeline.block-interval", 5.5, 5.0);
    run(&mut s, "timeline.configure", json!({"id": interval, "page": 1, "start": "2027-01-04", "finish": "2027-02-01"}));
    assert!([milestone, interval].iter().all(|id| named(&mut s, 1, *id, "Timeline") == line), "both are on the timeline");
    (s, [line, milestone, interval])
}

/// What the first mark, the milestone and the interval show as their dates.
fn shown(s: &mut Session, [line, milestone, interval]: [u32; 3]) -> [String; 3] {
    let mark = marks_of(s, line)[0];
    [words(s, mark, 0), words(s, milestone, 1), words(s, interval, 1)]
}

#[test]
fn every_form_of_a_date_is_given_to_the_marks_and_to_what_stands_on_the_timeline() {
    let (mut s, ids) = timeline();
    let mut wrong = Vec::new();
    for (form, date) in FORMS.into_iter().rev() {
        let steps = snapshot(&s).undo_steps;
        run(&mut s, "timeline.configure", json!({"id": ids[0], "page": 1, "date_format": form}));
        let [mark, milestone, interval] = shown(&mut s, ids);
        if mark != date || milestone != date || !interval.starts_with(&format!("{date} – ")) || snapshot(&s).undo_steps != steps + 1 {
            wrong.push(format!("{form}: {mark:?}, {milestone:?}, {interval:?}, not {date:?}"));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
    let last = shown(&mut s, ids);
    assert_eq!(last[2], "4 Jan 2027 – 1 Feb 2027", "the last of them is the form of a drop");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&mut s, ids)[0], "1/4/2027", "an undo gives the form before it back");
}

#[test]
fn a_form_that_is_none_of_them_is_refused_and_changes_nothing() {
    let (mut s, ids) = timeline();
    let before = doc(&s).clone();
    for form in ["", "yy", "{{yyyy-MM-dd}}", "General", "\"x\""] {
        let refused = s.execute("timeline.configure", &json!({"id": ids[0], "page": 1, "date_format": form})).unwrap_err().to_string();
        assert!(refused.contains("date_format"), "{form:?}: {refused}");
    }
    assert_eq!(doc(&s), &before);
}

#[test]
fn a_timeline_keeps_the_form_when_it_is_configured_again_and_gives_it_to_what_is_dropped_on_it() {
    let (mut s, ids) = timeline();
    run(&mut s, "timeline.configure", json!({"id": ids[0], "page": 1, "date_format": "yyyy-MM-dd"}));
    run(&mut s, "timeline.configure", json!({"id": ids[0], "page": 1, "scale": "weeks"}));
    assert_eq!(shown(&mut s, ids), ["2027-01-04", "2027-01-04", "2027-01-04 – 2027-02-01"]);
    let begin = super::cell(&mut s, ids[0], "BeginX");
    let later = drop_shape(&mut s, "timeline.circle-milestone", begin, 5.0);
    assert_eq!(words(&s, later, 1), "2027-01-04", "dropped on the timeline");
    run(&mut s, "timeline.configure", json!({"id": later, "page": 1, "start": "2027-01-06"}));
    assert_eq!(words(&s, later, 1), "2027-01-06", "configured");
    run(&mut s, "shapedata.set", json!({"id": later, "page": 1, "row": "Start", "value": "2027-01-08"}));
    assert_eq!(words(&s, later, 1), "2027-01-08", "its date set in Shape Data");
    let away = drop_shape(&mut s, "timeline.circle-milestone", 5.5, 9.0);
    run(&mut s, "timeline.configure", json!({"id": away, "page": 1, "start": "2027-01-06"}));
    assert_eq!(words(&s, away, 1), "6 Jan 2027", "one on no timeline");
}

#[test]
fn another_form_keeps_the_look_of_a_mark_and_the_words_that_a_person_typed() {
    let (mut s, ids) = timeline();
    let mark = marks_of(&mut s, ids[0])[1];
    let member = words_member(&s, mark);
    run(&mut s, "sheet.set_cell", json!({"id": member, "page": 1, "cell": "Char.Color", "formula": "RGB(200,30,30)"}));
    let caption = {
        let group = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), ids[1]).unwrap()).unwrap();
        group.children.iter().rev().nth(1).unwrap().id
    };
    run(&mut s, "shape.set_text", json!({"id": caption, "page": 1, "text": LONG}));
    run(&mut s, "timeline.configure", json!({"id": ids[0], "page": 1, "date_format": "yyyy-MM-dd"}));
    let mark = marks_of(&mut s, ids[0])[1];
    let member = words_member(&s, mark);
    let colour = run(&mut s, "sheet.cell", json!({"id": member, "page": 1, "cell": "Char.Color"}));
    assert!(colour.to_string().contains("200"), "the date of {} keeps its colour: {colour}", words(&s, mark, 0));
    assert_eq!(words(&s, ids[1], 1), LONG, "the words of the milestone");
}

#[test]
fn a_file_holds_the_form_of_the_dates() {
    let dir = Dir::new();
    for format in ["diacraft", "vsdx", "odg"] {
        let (mut s, ids) = timeline();
        run(&mut s, "timeline.configure", json!({"id": ids[0], "page": 1, "date_format": "d-MMM-yy"}));
        let path = dir.path(&format!("dates.{format}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut opened = Session::isolated();
        run(&mut opened, "file.open", json!({"path": path}));
        assert_eq!(shown(&mut opened, ids), ["4-Jan-27", "4-Jan-27", "4-Jan-27 – 1-Feb-27"], "{format}: as it was saved");
        run(&mut opened, "timeline.configure", json!({"id": ids[0], "page": 1, "finish": "2027-04-01"}));
        assert_eq!(shown(&mut opened, ids)[0], "4-Jan-27", "{format}: configured again");
    }
}
