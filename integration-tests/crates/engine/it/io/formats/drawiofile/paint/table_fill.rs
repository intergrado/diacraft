//! A lane and a table with a title, filled in the title, in the body or in both, saved as a `.drawio` file with the same two keys.

use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_library::{file_of, lab, opened};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save, style_of};
use crate::run;
use crate::support::native_common::Dir;

const KINDS: [&str; 2] = ["swimlane;", "shape=table;childLayout=tableLayout;"];

/// The keys of the file, and the two that a save writes for them.
const CASES: [(&str, &str, Option<&str>); 3] = [
    ("fillColor=#aaccff;", "#AACCFF", None),
    ("fillColor=#aaccff;swimlaneFillColor=#aaccff;", "#AACCFF", Some("#AACCFF")),
    ("fillColor=none;swimlaneFillColor=#ffcc88;", "none", Some("#FFCC88")),
];

fn opening(style: &str) -> (Session, Dir) {
    let cells = lab("a", style, "Title", 40.0, 40.0, 90.0, 80.0);
    let (session, dir, _) = opened("filled.drawio", &file_of(&cells));
    (session, dir)
}

/// The id of the only shape of the page.
fn only_id(session: &Session) -> u32 {
    let doc = session.document().expect("a document");
    doc.first_foreground_page().expect("a page").shapes.iter().next().expect("a shape").id
}

/// What a save of `session` writes for the fill and the body fill of shape `id`, in capitals, and the style.
fn keys(xml: &str, id: u32) -> (Option<String>, Option<String>) {
    let cell = format!("s{id}");
    let read = |key: &str| key_of(xml, &cell, key).map(|value| if value == "none" { value } else { value.to_ascii_uppercase() });
    (read("fillColor"), read("swimlaneFillColor"))
}

fn expected(fill: &str, body: Option<&str>) -> (Option<String>, Option<String>) {
    (Some(fill.to_owned()), body.map(str::to_owned))
}

#[test]
fn a_title_and_a_body_come_back_with_their_two_colours_three_times_over() {
    for kind in KINDS {
        for (colours, fill, body) in CASES {
            let style = format!("{kind}startSize=30;{colours}");
            let (session, _dir) = opening(&style);
            let mut doc = session.document().expect("a document").clone();
            for round in 1..=3 {
                let (xml, _) = save(&doc);
                let id = doc.first_foreground_page().expect("a page").shapes.iter().next().expect("a shape").id;
                assert_eq!(keys(&xml, id), expected(fill, body), "{style} round {round}: {}", style_of(&xml, &format!("s{id}")));
                doc = reopen(&xml);
            }
        }
    }
}

#[test]
fn a_fill_a_person_sets_on_a_title_with_a_body_colour_alone_fills_the_body() {
    for kind in KINDS {
        let (mut session, _dir) = opening(&format!("{kind}startSize=30;fillColor=none;swimlaneFillColor=#ffcc88;"));
        let id = only_id(&session);
        run(&mut session, "shape.format", json!({"ids": [id], "fill": "#ff0000"}));
        let doc = session.document().expect("a document");
        let (xml, _) = save(doc);
        assert_eq!(keys(&xml, id), expected("none", Some("#FF0000")), "{kind}: {}", style_of(&xml, &format!("s{id}")));
    }
}
