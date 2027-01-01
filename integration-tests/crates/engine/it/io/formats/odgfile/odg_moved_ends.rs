//! **Every line, arrow and connector of every stencil can be moved by an end in an `.odg` that was opened, and saved** (item 5): each master with two ends is saved,
//! opened, moved by its end in both directions, turned, saved into the file and read back with the ends, the size and the turn that the session has. **The file read again follows its ends as the session
//! does**: the end is moved once more in both. A size or a turn whose formula the file lost would stay as it was.
//!
//! The masters of a stencil are on one page, as in the sweep of the resized masters (`odg_resized_masters.rs`), whose parts these are.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{StencilSpec, stencils};
use serde_json::json;

use crate::io::formats::odgfile::odg_connector_glue::P;
use crate::io::formats::odgfile::odg_limits::LINE_GROUPS;
use crate::io::formats::odgfile::odg_resized_masters::{SWEEP_PARTS, differences, is_left_out, opened, stencils_of};
use crate::support::odg_build::Dir;
use crate::{for_a_sweep, run};

macro_rules! sweep_parts {
    ($($part:ident => $k:literal),* $(,)?) => {
        $(
            mod $part {
                #[test]
                fn every_master_with_two_ends_is_saved_with_its_end_moved_and_follows_its_ends_when_it_is_read_again() {
                    super::sweep($k);
                }
            }
        )*

        /// The parts there is a test for.
        const TESTED_PARTS: &[usize] = &[$($k),*];
    };
}

sweep_parts! {
    part_1 => 0,
    part_2 => 1,
    part_3 => 2,
    part_4 => 3,
    part_5 => 4,
    part_6 => 5,
    part_7 => 6,
    part_8 => 7,
    part_9 => 8,
    part_10 => 9,
    part_11 => 10,
    part_12 => 11,
    part_13 => 12,
    part_14 => 13,
    part_15 => 14,
    part_16 => 15,
    part_17 => 16,
    part_18 => 17,
    part_19 => 18,
    part_20 => 19,
}

/// The cells that say where the two ends of a shape are, how large it is and how it is turned.
const PLACE: [&str; 9] = ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width", "Height", "Angle"];

/// How far a number of the file may be from the session's: hundredths of a millimeter for a length, and as little for a turn.
const SAME: f64 = 1.0e-3;

/// What is done to an arrow made of parts, after its name.
const EDITS: [(&str, &[Option<P>]); 5] = [
    ("its end moved aside", &[Some((1.3, 0.9))]),
    ("turned", &[None]),
    ("turned, and then its end moved", &[None, Some((1.3, 0.9))]),
    ("its end moved aside, and then level again", &[Some((1.3, 0.9)), Some((1.3, 0.0))]),
    ("its end moved along", &[Some((1.3, 0.0))]),
];

/// A shape with two ends on the page: its number, its master and where its end was when it was dropped.
struct Line {
    id: u32,
    master: &'static str,
    end: P,
}

/// The number that the cell `name` of the shape `id` comes to; `None` for a cell that neither the shape nor its master has.
fn number(d: &Document, id: u32, name: &str) -> Option<f64> {
    let at = SheetRef::Shape(d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id)?);
    Resolver::new(d).resolve(&at, &CellAddr::direct(name))?.value.cell?.value.as_ref()?.number()
}

/// Moves the end of the line to `by` from where it was dropped: the words of a refusal. An end that the shape guards stays.
fn move_end(s: &mut Session, line: &Line, by: P) -> Result<(), String> {
    let to = |at: f64| format!("{at} in");
    let writes = json!([{ "cell": "EndX", "formula": to(line.end.0 + by.0) }, { "cell": "EndY", "formula": to(line.end.1 + by.1) }]);
    match s.execute("sheet.set_cells", &json!({ "id": line.id, "writes": writes })) {
        Err(refused) if !refused.to_string().contains("is guarded by") => Err(format!("{}: its end is not moved: {refused}", line.master)),
        _ => Ok(()),
    }
}

/// Turns the line by 30 degrees: the words of a refusal. One that is locked against it stays.
fn turn(s: &mut Session, line: &Line) -> Result<(), String> {
    match s.execute("shape.rotate", &json!({ "ids": [line.id], "by": 30 })) {
        Err(refused) if !refused.to_string().contains("locked against turning") => Err(format!("{}: it is not turned: {refused}", line.master)),
        _ => Ok(()),
    }
}

/// What of the ends, the size and the turn of the line is not in `read` as `made` has it, with the first of the cells.
fn moved(made: &Document, read: &Document, line: &Line) -> Option<String> {
    let off = PLACE.iter().find_map(|name| {
        let (was, now) = (number(made, line.id, name).unwrap_or(0.0), number(read, line.id, name).unwrap_or(0.0));
        let turned = (was - now).rem_euclid(std::f64::consts::TAU);
        let apart = if *name == "Angle" { turned.min(std::f64::consts::TAU - turned) } else { (was - now).abs() };
        (apart > SAME).then(|| format!("{name} is {was} and {now} in the file"))
    })?;
    Some(format!("{}: {off}", line.master))
}

/// The masters `masters` of the stencil side by side on the page of a new drawing: the session, and those with two ends.
fn drawing(stencil: &StencilSpec, masters: impl Iterator<Item = &'static str>) -> (Session, Vec<Line>) {
    let mut s = Session::isolated();
    run(for_a_sweep(&mut s), "file.new", json!({}));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let mut lines = Vec::new();
    for (at, master) in masters.enumerate() {
        let x = 4.0 + 40.0 * at as f64;
        let made = run(&mut s, "shape.drop", json!({ "master": master, "stencil": stencil.id, "page": page, "x": x, "y": 4.0 }));
        let id = u32::try_from(made["id"].as_u64().unwrap_or_else(|| panic!("{master} gives no shape: {made}"))).unwrap();
        let d = s.document().unwrap();
        if number(d, id, "BeginX").is_some()
            && let Some(end) = number(d, id, "EndX").zip(number(d, id, "EndY"))
        {
            lines.push(Line { id, master, end });
        }
    }
    (s, lines)
}

/// The faults of the masters of one stencil, and how many of them have two ends.
fn faults_of(stencil: &'static StencilSpec) -> (Vec<String>, usize) {
    let masters = stencil.listed().filter(|m| !m.is_hidden() && !is_left_out(m.id)).map(|m| m.id);
    // `made` never leaves the session: it says what each edit comes to where no file is between.
    let (mut made, lines) = drawing(stencil, masters);
    if lines.is_empty() {
        return (Vec::new(), 0);
    }
    let dir = Dir::new();
    let path = dir.path("a.odg");
    run(&mut made, "file.save_as", json!({ "path": path }));
    let mut s = opened(&path);
    let mut faults = Vec::new();
    for line in &lines {
        for session in [&mut made, &mut s] {
            faults.extend(move_end(session, line, (1.3, 0.9)).and_then(|()| turn(session, line)).err());
        }
    }
    if let Err(refused) = s.execute("file.save", &json!({})) {
        faults.push(format!("{}: the save is refused: {refused}", stencil.id));
        return (faults, lines.len());
    }
    let mut back = opened(&path);
    let names: BTreeMap<u32, &str> = lines.iter().map(|line| (line.id, line.master)).collect();
    let name_of = |id: u32| names.get(&id).map_or_else(|| format!("shape {id} of {}", stencil.id), |master| (*master).to_owned());
    faults.extend(differences(s.document().unwrap(), back.document().unwrap(), name_of));
    faults.extend(lines.iter().filter_map(|line| moved(made.document().unwrap(), back.document().unwrap(), line)));
    for line in &lines {
        for session in [&mut made, &mut back] {
            faults.extend(move_end(session, line, (-0.7, 2.1)).err());
        }
    }
    let again = lines.iter().filter_map(|line| moved(made.document().unwrap(), back.document().unwrap(), line));
    faults.extend(again.map(|fault| format!("its end moved once more, {fault}")));
    (faults, lines.len())
}

/// The sweep of the part `part`: every fault of the part is in the words of its failure.
#[track_caller]
fn sweep(part: usize) {
    let (mut faults, mut lines) = (Vec::new(), 0);
    for stencil in stencils_of(part) {
        let (found, with_two_ends) = faults_of(stencil);
        faults.extend(found);
        lines += with_two_ends;
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    assert!(lines > 0, "the part has shapes with two ends");
}

#[test]
fn there_is_a_test_for_each_part_of_the_sweep() {
    assert_eq!(TESTED_PARTS, (0..SWEEP_PARTS).collect::<Vec<_>>());
}

/// **An arrow that is a group of parts takes its turn from its two ends**, by a formula of its master. It is saved into its file after a move of an end, and keeps the formula through the file: read again, it
/// turns when an end is moved. The save was refused where the arrow was turned and made longer, and lost the formula where it was only turned.
#[test]
fn an_arrow_made_of_parts_is_saved_with_its_end_moved_and_turns_with_its_ends_when_it_is_read_again() {
    let mut faults = Vec::new();
    for master in LINE_GROUPS {
        let stencil = stencils().iter().find(|s| s.listed().any(|m| m.id == master)).unwrap_or_else(|| panic!("{master} is in no stencil"));
        for (what, edits) in EDITS {
            for one_session in [false, true] {
                let (mut made, lines) = drawing(stencil, std::iter::once(master));
                let [line] = lines.as_slice() else { panic!("{master} has two ends") };
                let dir = Dir::new();
                let path = dir.path("a.odg");
                run(&mut made, "file.save_as", json!({ "path": path }));
                let mut s = if one_session { drawing(stencil, std::iter::once(master)).0 } else { opened(&path) };
                if one_session {
                    run(&mut s, "file.save_as", json!({ "path": path, "force": true }));
                }
                for by in edits {
                    for session in [&mut made, &mut s] {
                        let done = match *by {
                            Some(by) => move_end(session, line, by),
                            None => turn(session, line),
                        };
                        done.unwrap_or_else(|why| panic!("{why}"));
                    }
                }
                let what = format!("{what}, one session {one_session}");
                if let Err(refused) = s.execute("file.save", &json!({})) {
                    faults.push(format!("{what}: {master}: the save is refused: {refused}"));
                    continue;
                }
                let mut back = opened(&path);
                faults.extend(moved(made.document().unwrap(), back.document().unwrap(), line).map(|fault| format!("{what}: {fault}")));
                for session in [&mut made, &mut back] {
                    move_end(session, line, (-0.7, 2.1)).unwrap_or_else(|why| panic!("{why}"));
                }
                faults.extend(moved(made.document().unwrap(), back.document().unwrap(), line).map(|fault| format!("{what}, and once more: {fault}")));
            }
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
}
