//! **The words of a connector stand in the file opened again where the session has them** (in `docs/commands/connectors.md`; in
//! `docs/commands/file.md`). The block of such words is as wide as they are, so its middle goes with each edit of the words, and the route gives the place of the middle.
//!
//! Every drawing is composed for the test. Its connectors have a path in the file or none, and words or none.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_frame_units::named;
use crate::io::formats::odgfile::odg_page_drawn::drawn_again;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_drawing};

/// The middle of the line between the two ends is on none of the routes that turn, so that words which stand there are off the route.
const WAYS: [Way; 4] = [
    Way {
        name: "between two free ends",
        ends: r#"svg:x1="8cm" svg:y1="5cm" svg:x2="14cm" svg:y2="9cm""#,
        other: (12.0, 20.0),
        path: "M8000 5000h3000v4000h3000",
    },
    Way {
        name: "round one corner",
        ends: r#"svg:x1="6cm" svg:y1="6cm" svg:x2="13.5cm" svg:y2="12cm" draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="0""#,
        other: (12.0, 12.0),
        path: "M6000 6000h7500v6000",
    },
    Way {
        name: "round two corners on the right",
        ends: r#"svg:x1="6cm" svg:y1="6cm" svg:x2="6cm" svg:y2="13cm" draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="1""#,
        other: (3.0, 12.0),
        path: "M6000 6000h1500v7000h-1500",
    },
    Way {
        name: "round two corners below",
        ends: r#"svg:x1="4.5cm" svg:y1="7cm" svg:x2="11.5cm" svg:y2="7cm" draw:start-shape="a" draw:start-glue-point="2" draw:end-shape="b" draw:end-glue-point="2""#,
        other: (10.0, 5.0),
        path: "M4500 7000v1500h7000v-1500",
    },
];

const TYPED: &str = "Typed words, quite a lot of them";

const TYPE: &[Step] = &[Step::Words(TYPED)];

/// The way a connector runs between the shape A and the shape B: what it says of its ends, the frame of B, and its path as a standard connector.
struct Way {
    name: &'static str,
    ends: &'static str,
    other: (f64, f64),
    path: &'static str,
}

/// One step of an edit of the connector, or of the shape B that it is glued to.
#[derive(Clone, Copy, Debug)]
enum Step {
    Words(&'static str),
    Larger,
    Bold,
    Move,
    MoveAll,
    /// The shape A goes, and the connector stays with a free end.
    LoseShape,
    /// The drawing is saved as a `.diacraft`, which is opened in its place, and at the end as an `.odg` again.
    Native,
}

/// The first page with the shapes A and B and a connector of the kind `kind`, and its words in the middle of their lines.
fn drawing(way: &Way, kind: &str, words: &str, has_path: bool) -> Drawing {
    let rect = |id: &str, (x, y): (f64, f64)| {
        format!(
            r#"<draw:rect draw:style-name="gr1" draw:name="{id}" xml:id="{id}" draw:id="{id}" svg:x="{x}cm" svg:y="{y}cm" svg:width="3cm" svg:height="2cm"/>"#
        )
    };
    let kind = if kind.is_empty() { String::new() } else { format!(r#" draw:type="{kind}""#) };
    let path = if has_path { format!(r#" svg:d="{}""#, way.path) } else { String::new() };
    let connector = format!(
        r#"<draw:connector{kind} draw:name="line" draw:text-style-name="middle" {}{path}><text:p>{words}</text:p></draw:connector>"#,
        way.ends
    );
    let middle = r#"<style:style style:name="middle" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#;
    let new = Drawing::new();
    Drawing { auto: format!("{}{middle}", new.auto), ..new }.page(&[rect("a", (3.0, 5.0)), rect("b", way.other), connector].concat())
}

fn play(s: &mut Session, dir: &Dir, steps: &[Step]) {
    let [first, other, line] = ["a", "b", "line"].map(|name| named(s.document().unwrap(), name).id);
    for step in steps {
        let (command, params): (&str, Value) = match step {
            Step::Words(words) => ("shape.set_text", json!({ "id": line, "text": words })),
            Step::Larger => ("text.format", json!({ "ids": [line], "size": 24 })),
            Step::Bold => ("text.format", json!({ "ids": [line], "bold": true })),
            Step::Move => ("shape.move", json!({ "ids": [other], "dx": 0.7, "dy": 0.4 })),
            Step::MoveAll => ("shape.move", json!({ "ids": [first, other, line], "dx": 1.0, "dy": -0.5 })),
            Step::LoseShape => ("shape.delete", json!({ "ids": [first], "connectors": false })),
            Step::Native => {
                run(s, "file.save_as", json!({ "path": dir.path("between.diacraft") }));
                *s = Session::isolated();
                ("file.open", json!({ "path": dir.path("between.diacraft") }))
            }
        };
        run(s, command, params);
    }
    if steps.iter().any(|step| matches!(step, Step::Native)) {
        run(s, "file.save_as", json!({ "path": dir.path("after.odg") }));
    }
}

/// The words of the connector stand in the middle of its block, and so on the place that its route gives them.
#[track_caller]
fn assert_centred(s: &Session, what: &str) {
    let sheet = &named(s.document().unwrap(), "line").sheet;
    let number = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().parse::<f64>().unwrap());
    // With no cell the turning centre is the half of the width.
    if let (Some(centre), Some(width)) = (number("TxtLocPinX"), number("TxtWidth")) {
        assert!((centre - width / 2.0).abs() < 1e-6, "{what}: the centre {centre} of a block {width} wide");
    }
}

/// Each of `edits` on a connector of the kind `kind`, along each way, with words in the file and with none.
fn assert_words_stay(kind: &str, has_path: bool, edits: &[&[Step]]) {
    for way in &WAYS {
        for words in ["", "a"] {
            for steps in edits {
                let dir = Dir::new();
                let mut s = open_drawing(&dir, &drawing(way, kind, words, has_path));
                play(&mut s, &dir, steps);
                let what = format!("a connector `{kind}` {}, path {has_path}, words {words:?}, {steps:?}", way.name);
                assert_centred(&s, &what);
                drawn_again(&mut s, &dir, &what);
            }
        }
    }
}

#[test]
fn odg_words_typed_on_a_connector_with_no_path_stand_there_when_the_file_is_opened_again() {
    assert_words_stay("", false, &[TYPE, &[Step::Move, Step::Words(TYPED)], &[Step::Words(TYPED), Step::Move]]);
}

#[test]
fn odg_words_typed_on_a_connector_with_a_path_stand_there_when_the_file_is_opened_again() {
    assert_words_stay("", true, &[TYPE, &[Step::Move, Step::Words(TYPED)], &[Step::Words(TYPED), Step::Move]]);
}

#[test]
fn odg_words_typed_on_a_straight_or_a_curved_connector_stand_there_when_the_file_is_opened_again() {
    for kind in ["line", "lines", "curve"] {
        assert_words_stay(kind, false, &[TYPE, &[Step::Move, Step::Words(TYPED)]]);
    }
}

#[test]
fn odg_words_of_a_connector_that_grow_stand_there_when_the_file_is_opened_again() {
    assert_words_stay(
        "",
        false,
        &[&[Step::Words("some"), Step::Larger], &[Step::Words("some words"), Step::Bold], &[Step::Words(TYPED), Step::Words("few")]],
    );
}

#[test]
fn odg_words_typed_on_a_connector_after_a_diacraft_file_stand_there_when_the_drawing_is_opened_again() {
    assert_words_stay("", false, &[&[Step::Native, Step::Words(TYPED)], &[Step::Words("some"), Step::Native, Step::Words(TYPED)]]);
}

/// The save gives such a connector its first path, and the pins of its words are the ones that it was opened with: a file with a path holds them in DiaCraft's data.
#[test]
fn odg_words_of_a_connector_that_gets_its_first_path_stand_there_when_the_file_is_opened_again() {
    let edits: [&[Step]; 4] = [&[Step::MoveAll], &[Step::MoveAll, Step::Words(TYPED)], &[Step::LoseShape], &[Step::LoseShape, Step::Words(TYPED)]];
    for kind in ["", "line", "curve"] {
        assert_words_stay(kind, false, &edits);
    }
}
