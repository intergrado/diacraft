//! Every control handle of every built-in master says what it is for, in words that are not the specs'.

use std::collections::HashSet;

use diacraft_doc::{Shape, Value};
use serde_json::json;

use super::{PACK, TABLE, Tip};
use crate::Session;
use crate::stencil::all_masters;
use crate::stencil::fixtures::build_master;

/// FNV-1a of the lowercase words of every handle tip the specs record (M8), one to a line in hexadecimal.
const SPEC_TIPS: &str = include_str!("spec_tips.tsv");

fn mark(words: &str) -> u64 {
    words.trim().to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325, |held, byte| (held ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
}

/// The words of the `Prompt` of each `Control` row of `shape` and of its members.
fn tips_of(shape: &Shape, tips: &mut Vec<String>) {
    for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Control") {
        for row in section.rows.iter() {
            tips.push(row.cells.get("Prompt").and_then(|cell| cell.value.as_ref()).map(Value::text).unwrap_or_default().to_owned());
        }
    }
    for member in shape.children.iter() {
        tips_of(member, tips);
    }
}

#[test]
fn every_handle_of_every_built_in_master_has_a_tip_that_is_no_tip_of_the_specs() {
    let specs: HashSet<u64> = SPEC_TIPS.lines().filter(|l| !l.starts_with('#')).filter_map(|l| u64::from_str_radix(l, 16).ok()).collect();
    assert!(specs.len() > 200, "{} tips of the specs", specs.len());
    let (mut wrong, mut handles) = (Vec::new(), 0);
    for spec in all_masters() {
        let mut tips = Vec::new();
        for shape in build_master(spec, 1).shapes.iter() {
            tips_of(shape, &mut tips);
        }
        handles += tips.len();
        for tip in tips {
            let letters = tip.chars().filter(|c| c.is_alphabetic()).count();
            if !(5..=60).contains(&letters) || specs.contains(&mark(&tip)) {
                wrong.push(format!("{}: {tip:?}", spec.id));
            }
        }
    }
    assert!(handles > 1000, "{handles} handles");
    wrong.truncate(40);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// What the window shows when the pointer rests on a handle is the tip `shape.controls` answers.
#[test]
fn a_dropped_shapes_handles_say_what_they_do() {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": "metric"})).unwrap();
    for (stencil, master, want) in [
        ("uml-component", "uml-component.provided-interface", vec![Tip::TurnStem.words(), Tip::MoveLabel.words()]),
        ("uml-class", "uml-class.class", vec![Tip::ListWidth.words()]),
        ("uml-sequence", "uml-sequence.lifeline", vec![Tip::Lifeline.words()]),
        ("uml-sequence", "uml-sequence.actor-lifeline", vec![Tip::Lifeline.words()]),
        ("workflow-stages-steps", "workflow-stages-steps.simple-stage", vec![Tip::MoveLine.words()]),
    ] {
        let made = s.execute("shape.drop", &json!({"stencil": stencil, "master": master, "x": 4.0, "y": 4.0, "page": 1})).unwrap();
        let answer = s.execute("shape.controls", &json!({"id": made["id"], "page": 1})).unwrap();
        let tips: Vec<&str> = answer["handles"].as_array().unwrap().iter().map(|h| h["tip"].as_str().unwrap()).collect();
        assert_eq!(tips, want, "{master}");
    }
}

/// A line whose master has another id is read by nobody, and the handle it was written for says that it changes the shape. The row of a line may be one that the master does not have, or has under
/// another name: such a handle has its tip from where it stands.
#[test]
fn a_line_of_the_table_names_a_built_in_master() {
    let masters: HashSet<&str> = all_masters().map(|spec| spec.id).collect();
    let names_none = |line: &&str| line.split('\t').next().is_none_or(|id| !masters.contains(id));
    let dead: Vec<&str> = TABLE.lines().filter(|line| !line.starts_with('#')).filter(names_none).collect();
    assert!(dead.is_empty(), "{dead:#?}");
}

#[test]
fn a_line_of_the_table_names_a_purpose() {
    let lines: Vec<&str> = TABLE.lines().filter(|line| !line.starts_with('#')).collect();
    assert!(lines.len() > 3000);
    for line in lines {
        let parts: Vec<&str> = line.split('\t').collect();
        assert!(matches!(parts.as_slice(), [_, _, name] if Tip::named(name).is_some()), "{line:?}");
    }
}

/// The program holds the table deflated, at less than a quarter of its text, and reads it back to the letter.
#[test]
fn the_packed_table_is_the_table_of_the_repository() {
    let text = include_str!("../../../../../../../../../crates/engine/src/stencil/families/tables/family_general/tips.tsv");
    assert_eq!(TABLE.as_str(), text);
    assert!(PACK.len() * 4 < text.len(), "{} bytes packed and {} as text", PACK.len(), text.len());
}
