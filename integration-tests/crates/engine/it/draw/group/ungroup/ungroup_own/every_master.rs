//! Every grouped shape of every built-in stencil is dropped and taken apart: the page looks the same before and after, no shape names a master, and one Undo gives the shape back. The
//! walk is cut into parts, which run beside each other.

use std::path::PathBuf;

use diacraft_engine::Session;
use diacraft_engine::stencil::all_masters;
use diacraft_render::Rendered;
use serde_json::{Value as Json, json};

use super::of_master::{IN_ORDER, LOCKED, every};
use crate::draw::group::group::render;
use crate::draw::shapes::edit::doc;
use crate::{blank_session, check_session, run};

macro_rules! parts {
    ($($name:ident => $part:literal),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                walk($part);
            }
        )*
    };
}

parts! {
    the_first_part_of_the_masters_is_taken_apart_and_looks_the_same => 0,
    the_second_part_of_the_masters_is_taken_apart_and_looks_the_same => 1,
    the_third_part_of_the_masters_is_taken_apart_and_looks_the_same => 2,
    the_fourth_part_of_the_masters_is_taken_apart_and_looks_the_same => 3,
    the_fifth_part_of_the_masters_is_taken_apart_and_looks_the_same => 4,
    the_sixth_part_of_the_masters_is_taken_apart_and_looks_the_same => 5,
    the_seventh_part_of_the_masters_is_taken_apart_and_looks_the_same => 6,
    the_eighth_part_of_the_masters_is_taken_apart_and_looks_the_same => 7,
    the_ninth_part_of_the_masters_is_taken_apart_and_looks_the_same => 8,
    the_tenth_part_of_the_masters_is_taken_apart_and_looks_the_same => 9,
    the_eleventh_part_of_the_masters_is_taken_apart_and_looks_the_same => 10,
    the_twelfth_part_of_the_masters_is_taken_apart_and_looks_the_same => 11,
    the_thirteenth_part_of_the_masters_is_taken_apart_and_looks_the_same => 12,
    the_fourteenth_part_of_the_masters_is_taken_apart_and_looks_the_same => 13,
    the_fifteenth_part_of_the_masters_is_taken_apart_and_looks_the_same => 14,
    the_sixteenth_part_of_the_masters_is_taken_apart_and_looks_the_same => 15,
}

/// How many parts the walk is cut into.
const PARTS: usize = 16;

/// The fewest groups that a part of the walk looks at, and the fewest of them that no lock keeps whole: a walk that meets fewer has lost sight of some. There were 2,355 and 931 in all when it was made.
const LEAST: (usize, usize) = (100, 35);

/// How far a byte of the picture may be from what it was: the last digit of a number may move the edge of a line by a hair.
const HAIR: u8 = 40;

/// The most bytes of the picture that may be further off.
const MOST_OFF: usize = 24;

/// What became of a group that the walk looked at.
enum Looked {
    /// It was refused as a protected shape or a list.
    Whole,
    /// It was taken apart, with what is wrong, in words.
    Apart(Option<String>),
}

/// The files of `assets/stencils/` that hold groups, with their paths.
fn stencil_files() -> Vec<PathBuf> {
    let folder = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/stencils"));
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().path()).collect();
    files.retain(|path| path.extension().is_some_and(|extension| extension == "diacraft-stencil"));
    files.sort();
    files
}

/// What the page looks like otherwise than in `picture`, in words, when it is more than a hair here and there.
pub(super) fn looks_otherwise(s: &Session, picture: &Rendered) -> Option<String> {
    let now = render(s);
    let off = now.rgba_premul.iter().zip(&picture.rgba_premul).filter(|(a, b)| a.abs_diff(**b) > HAIR).count();
    (off > MOST_OFF || now.skipped.len() != picture.skipped.len()).then(|| format!("{off} bytes of the picture differ"))
}

/// Takes the shape that `drop` puts on a page apart. `None` for a shape that is no group.
fn look_at(s: &mut Session, drop: &Json) -> Option<Looked> {
    let dropped = run(s, "shape.drop", drop.clone());
    let id = u32::try_from(dropped["id"].as_u64()?).unwrap();
    let is_group = every(doc(s)).iter().any(|shape| shape.id == id && shape.has_members());
    if !is_group {
        return None;
    }
    let (before, picture) = (doc(s).clone(), render(s));
    let answer = match s.execute("shape.ungroup", &json!({"ids": [id], "break_master": true})) {
        Ok(answer) => answer,
        Err(refused) => {
            let words = refused.to_string();
            let is_known = words.contains(LOCKED) || words.contains(IN_ORDER);
            return Some(if is_known { Looked::Whole } else { Looked::Apart(Some(format!("refused: {words}"))) });
        }
    };
    let mut wrong: Vec<String> = Vec::new();
    if answer["ungrouped"] != json!(1) {
        wrong.push(format!("the answer is {answer}"));
    }
    if every(doc(s)).iter().any(|shape| shape.master.is_some() || shape.master_shape.is_some()) {
        wrong.push("a shape names a master".to_owned());
    }
    if let Err(why) = check_session(s) {
        wrong.push(why);
    }
    wrong.extend(looks_otherwise(s, &picture));
    run(s, "edit.undo", json!({}));
    if doc(s) != &before {
        wrong.push("Undo does not give it back".to_owned());
    }
    Some(Looked::Apart((!wrong.is_empty()).then(|| wrong.join("; "))))
}

/// Takes the masters of one part of the walk apart, the built-in ones and those of the stencil files. Each is dropped to see whether it is a group: `MasterSpec::is_group` does not know the groups that the
/// family of a stencil makes, such as the positions of an org chart. A fill pattern is no shape, and a separator needs a flowchart.
fn walk(part: usize) {
    let (mut looked, mut apart, mut faults) = (0_usize, 0_usize, Vec::new());
    let mut look = |name: String, s: &mut Session, drop: &Json| {
        let Some(found) = look_at(s, drop) else { return };
        looked += 1;
        if let Looked::Apart(wrong) = found {
            apart += 1;
            faults.extend(wrong.map(|why| format!("{name}: {why}")));
        }
    };
    let can_stand_alone = |id: &str| !id.starts_with("xfunc.separator") && !diacraft_engine::schedule::seams::follows_another(id);
    let shapes = all_masters().filter(|spec| !spec.is_pattern_only() && can_stand_alone(spec.id));
    for spec in shapes.enumerate().filter(|(place, _)| place % PARTS == part).map(|(_, spec)| spec) {
        let mut s = blank_session();
        look(spec.id.to_owned(), &mut s, &json!({"master": spec.id, "page": 1, "x": 5.5, "y": 4.25}));
    }
    for path in stencil_files() {
        let mut s = blank_session();
        let opened = run(&mut s, "stencil.open", json!({"path": path.to_str().unwrap()}));
        let masters = opened["masters"].as_array().cloned().unwrap_or_default();
        assert!(!masters.is_empty(), "{}: {opened}", path.display());
        for master in masters.iter().enumerate().filter(|(place, _)| place % PARTS == part).map(|(_, master)| master) {
            let drop = json!({"stencil": opened["id"], "master": master["id"], "page": 1, "x": 5.5, "y": 4.25});
            let name = format!("{} {}", opened["id"], master["name"]);
            look(name, &mut s, &drop);
            // The next one stands alone: the shape goes, and the drawing keeps its master only.
            let on_page: Vec<u32> = doc(&s).page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
            run(&mut s, "shape.delete", json!({"ids": on_page}));
        }
    }
    assert!(looked >= LEAST.0 && apart >= LEAST.1, "the walk looks at {looked} groups and takes {apart} apart");
    assert!(faults.is_empty(), "{} of {apart} shapes:\n{}", faults.len(), faults.join("\n"));
}
