//! Every built-in master with a begin and an end, reversed: a handle that moved the figure moves it still, two reversals give the shape that was there, and the words of a figure of its
//! own stay readable and on their place of it.

use diacraft_doc::{CellAddr, Document, Resolver};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, all_masters};
use diacraft_testkit_base::parts::Part;
use serde_json::json;

use super::{ID, PathCell, block_in_frame, differences, direction, ends, handles, near, path_cells, points, same_box, sheet_of};
use crate::draw::connect::connectors::connect_style::cell;
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, run};

/// The names before the dot of the cells that make a figure a shape's own, when a place of its paths reads one.
const OWN: [&str; 5] = ["Controls.", "User.", "Prop.", "Scratch.", "Char."];

/// The masters with a begin and an end that are this part's. The expanded timeline is left out: it is dropped only on a page with a timeline.
fn one_dimensional(part: Part) -> impl Iterator<Item = &'static MasterSpec> {
    part.of(all_masters().filter(|spec| spec.is_connector() && spec.id != "timeline.expanded-timeline"))
}

/// A new drawing with a shape of `spec`, none for a master that locks its ends: such a shape is not reversed.
fn dropped(spec: &MasterSpec) -> Option<(Session, u32)> {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": spec.id, "page": 1, "x": 5.0, "y": 5.0})));
    let locked = ["LockBegin", "LockEnd"].iter().any(|name| cell(doc(&s), id, name).unwrap_or(0.0) != 0.0);
    (!locked).then_some((s, id))
}

/// Whether a place of the paths `cells` is worked out from a handle, the data or the text of a shape.
fn has_own_figure(cells: &[PathCell]) -> bool {
    cells.iter().filter_map(|c| c.formula.as_deref()).any(|formula| OWN.iter().any(|name| formula.contains(name)))
}

/// The numbers that say how shape `id` is drawn: its paths and its frame.
fn figure(s: &Session, id: u32) -> Vec<f64> {
    let d = doc(s);
    let frame = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];
    path_cells(d, id).iter().map(|c| c.value).chain(frame.iter().map(|name| cell(d, id, name).unwrap_or(0.0))).collect()
}

fn same_figure(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1.0e-7)
}

/// The handles of shape `id` that move its figure, each with its axis. Each is moved a little along the axis, and the move is taken back.
fn moving_handles(s: &mut Session, id: u32) -> Vec<String> {
    let still = figure(s, id);
    let mut out = Vec::new();
    for handle in handles(doc(s), id).handles {
        for (axis, at) in [("X", handle.local.0), ("Y", handle.local.1)] {
            let name = format!("Controls.{}.{axis}", handle.label());
            let write = json!({"id": id, "page": 1, "cell": name, "formula": format!("{} in", at + 0.07)});
            if s.execute("sheet.set_cell", &write).is_err() {
                continue;
            }
            if !same_figure(&still, &figure(s, id)) {
                out.push(name);
            }
            run(s, "edit.undo", json!({}));
        }
    }
    out
}

fn a_handle_that_moved_the_figure_moves_it_after_a_reversal(part: Part) {
    let (mut tried, mut failed) = (0_usize, Vec::new());
    for spec in one_dimensional(part) {
        let Some((mut s, id)) = dropped(spec) else { continue };
        if handles(doc(&s), id).handles.is_empty() {
            continue;
        }
        let before = moving_handles(&mut s, id);
        run(&mut s, ID, json!({"id": id, "page": 1}));
        let after = moving_handles(&mut s, id);
        tried += before.len();
        failed.extend(before.into_iter().filter(|name| !after.contains(name)).map(|name| format!("{}: {name}", spec.id)));
    }
    assert!(tried > 0, "no handle was tried");
    assert!(failed.is_empty(), "{} of {tried} handles move nothing any more: {}", failed.len(), failed.join(", "));
}

diacraft_testkit_base::in_parts!(
    a_handle_that_moved_the_figure_moves_it_after_a_reversal: part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8
);

fn a_master_reversed_twice_is_as_it_was(part: Part) {
    let (mut own, mut failed) = (0_usize, Vec::new());
    for spec in one_dimensional(part) {
        let Some((mut s, id)) = dropped(spec) else { continue };
        let was = doc(&s).clone();
        let whole = has_own_figure(&path_cells(&was, id));
        own += usize::from(whole);
        for _ in 0..2 {
            run(&mut s, ID, json!({"id": id, "page": 1}));
        }
        let now = doc(&s);
        // A figure of its own comes back cell by cell. Another path is written as numbers, and comes back as the same drawing between the same ends.
        if whole {
            failed.extend(differences(&was, now, id).first().map(|what| format!("{}: {what}", spec.id)));
            continue;
        }
        let (a, b) = (points(now, id), points(&was, id));
        if ends(now, id) != ends(&was, id) || a.len() != b.len() || !a.iter().zip(&b).all(|(a, b)| near(*a, *b)) {
            failed.push(format!("{}: drawn at {a:?}, and was at {b:?}", spec.id));
        }
    }
    assert!(own > 10, "only {own} figures of their own");
    assert!(failed.is_empty(), "{} masters are not as they were:\n{}", failed.len(), failed.join("\n"));
}

diacraft_testkit_base::in_parts!(
    a_master_reversed_twice_is_as_it_was: part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8
);

/// The numbers that say where the words of shape `id` hang in its frame, how large they are, and which way the frame faces.
fn place_of_words(d: &Document, id: u32) -> Vec<f64> {
    let cells = ["Width", "Height", "FlipX", "FlipY", "TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY"];
    cells.iter().map(|name| cell(d, id, name).unwrap_or(0.0)).collect()
}

/// The formula of the cell `name` of shape `id`.
fn formula(d: &Document, id: u32, name: &str) -> Option<String> {
    Resolver::new(d).resolve(&sheet_of(d, id), &CellAddr::direct(name))?.formula.cell?.formula.text().map(str::to_owned)
}

/// The formulas of the cells that the words of shape `id` hang by.
fn pins_of_words(d: &Document, id: u32) -> Vec<Option<String>> {
    ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY"].into_iter().map(|name| formula(d, id, name)).collect()
}

fn the_words_of_a_figure_of_its_own_stay_readable_and_on_their_place_of_it(part: Part) {
    let (mut held, mut failed) = (0_usize, Vec::new());
    for spec in one_dimensional(part) {
        let Some((mut s, id)) = dropped(spec) else { continue };
        if !has_own_figure(&path_cells(doc(&s), id)) {
            continue;
        }
        // A master that locks its text keeps the words that it has.
        let _ = s.execute("shape.set_text", &json!({"id": id, "page": 1, "text": "Two words"}));
        let was = doc(&s).clone();
        run(&mut s, ID, json!({"id": id, "page": 1}));
        let now = doc(&s);
        if same_figure(&place_of_words(now, id), &place_of_words(&was, id)) {
            held += 1;
            let (block, then) = (block_in_frame(now, id), block_in_frame(&was, id));
            if !same_box(&block, &then, 1.0e-6) {
                failed.push(format!("{}: the words fill {block:?} of the frame, and filled {then:?}", spec.id));
            }
        } else if pins_of_words(now, id) != pins_of_words(&was, id) {
            // The formulas of the master put the words elsewhere: they are left alone.
            failed.push(format!("{}: the words hang by {:?}, and hung by {:?}", spec.id, pins_of_words(now, id), pins_of_words(&was, id)));
        }
        // A master that works the angle of its words out turns them by its own formula.
        let angle = formula(&was, id, "TxtAngle").filter(|source| source.contains('('));
        if !near(direction(now, id), direction(&was, id)) && (angle.is_none() || formula(now, id, "TxtAngle") != angle) {
            failed.push(format!("{}: the words run {:?}, and ran {:?}", spec.id, direction(now, id), direction(&was, id)));
        }
        run(&mut s, ID, json!({"id": id, "page": 1}));
        failed.extend(differences(&was, doc(&s), id).first().map(|what| format!("{}: after a second reversal, {what}", spec.id)));
    }
    assert!(held > 10, "the words of only {held} figures are on the same place of the frame");
    assert!(failed.is_empty(), "{} failures:\n{}", failed.len(), failed.join("\n"));
}

diacraft_testkit_base::in_parts!(
    the_words_of_a_figure_of_its_own_stay_readable_and_on_their_place_of_it: part_1, part_2, part_3, part_4, part_5, part_6, part_7, part_8
);
