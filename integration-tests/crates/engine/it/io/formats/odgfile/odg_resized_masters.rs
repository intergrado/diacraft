//! **Every shape of every stencil can be made wider in an `.odg` that was opened, and saved**: each master is saved, opened, given another `Width` in its ShapeSheet, saved into the
//! file and read back with the place, the size and the outline that the session has. A width that the shape guards stays as it is, and so does the shape.
//!
//! The masters of a stencil are on one page: a drawing for each of the thousands of them would take ten times as long, and a save looks at each shape alone.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Owner, Resolved, Resolver, ShapeRef, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::stencil::{StencilSpec, stencils};
use serde_json::json;

use crate::support::odg_build::Dir;
use crate::{for_a_sweep, run};

macro_rules! sweep_parts {
    ($($part:ident => $k:literal),* $(,)?) => {
        $(
            mod $part {
                #[test]
                fn every_master_made_wider_is_saved_into_the_file_and_reads_back_as_the_session_has_it() {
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
    part_21 => 20,
    part_22 => 21,
    part_23 => 22,
    part_24 => 23,
    part_25 => 24,
    part_26 => 25,
    part_27 => 26,
    part_28 => 27,
    part_29 => 28,
    part_30 => 29,
    part_31 => 30,
    part_32 => 31,
    part_33 => 32,
    part_34 => 33,
    part_35 => 34,
    part_36 => 35,
    part_37 => 36,
    part_38 => 37,
    part_39 => 38,
    part_40 => 39,
}

/// The parts the sweep of the stencils is cut into, each a test of its own that nextest runs side by side: a part holds every stencil whose place in the catalogue leaves its number when divided by this
/// count, so that the parts together hold each stencil once.
pub(super) const SWEEP_PARTS: usize = 20;

/// The parts of the sweep of this file, twice as many: parts `k` and `k + SWEEP_PARTS` share the stencils of the part `k` of [`SWEEP_PARTS`].
const WIDENED_PARTS: usize = 2 * SWEEP_PARTS;

/// The width that each shape is given.
const WIDTH: &str = "7 cm";

/// The masters that the sweep leaves out, each with the reason. The list only shrinks: a master of it that gives a shape on an empty page fails
/// [`a_master_that_is_left_out_gives_no_shape_on_an_empty_page`] until its row is gone.
pub(crate) const LEFT_OUT: [(&str, &str); 6] = [
    ("pe-annotations.equipment-list", "its drop runs a report and places no shape"),
    ("pe-annotations.instrument-list", "its drop runs a report and places no shape"),
    ("pe-annotations.pipeline-list", "its drop runs a report and places no shape"),
    ("pe-annotations.valve-list", "its drop runs a report and places no shape"),
    ("xfunc.separator", "it divides a cross-functional flowchart, which an empty page has none of"),
    ("xfunc.separator-vertical", "it divides a cross-functional flowchart, which an empty page has none of"),
];

/// The cells that say where a shape is and how large.
const PLACE: [&str; 13] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// How far a number of a shape in the file may be from the session's (inches): DiaCraft's data keeps the numbers themselves.
const SAME: f64 = 1.0e-6;

/// How far one may be of a shape with two ends, whose ends and path are the file's own, in hundredths of a millimeter.
const SAME_OF_A_LINE: f64 = 1.0e-3;

/// The stencils of the part `part` of the sweep.
pub(super) fn stencils_of(part: usize) -> impl Iterator<Item = &'static StencilSpec> {
    stencils().iter().enumerate().filter(move |(at, _)| at % SWEEP_PARTS == part).map(|(_, stencil)| stencil)
}

/// The stencils of the part `part` of the sweep of this file, one of [`WIDENED_PARTS`].
fn widened_in(part: usize) -> impl Iterator<Item = &'static StencilSpec> {
    stencils().iter().enumerate().filter(move |(at, _)| at % WIDENED_PARTS == part).map(|(_, stencil)| stencil)
}

pub(super) fn is_left_out(master: &str) -> bool {
    LEFT_OUT.iter().any(|(id, _)| *id == master)
}

/// The drawing read again from the file at `path`.
pub(super) fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(for_a_sweep(&mut s), "file.open", json!({ "path": path }));
    s
}

fn number(cell: &Resolved<'_>) -> Option<f64> {
    cell.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// The numbers of the shape at `at` and of its members that say where each is, how large, and what outline it draws, by the shape and the cell. A row of an outline is a 1 beside its cells, so that one that
/// is gone is another number.
fn figure(resolver: &Resolver<'_>, at: ShapeRef) -> BTreeMap<String, f64> {
    let mut found = BTreeMap::new();
    let mut waiting = vec![at];
    while let Some(at) = waiting.pop() {
        let shape = resolver.shape(&at).unwrap();
        waiting.extend((0..).take(shape.children.len()).map(|member| at.child(member)));
        let (id, sheet) = (shape.id, SheetRef::Shape(at));
        for name in PLACE {
            let held = resolver.resolve(&sheet, &CellAddr::direct(name)).as_ref().and_then(number);
            found.extend(held.map(|held| (format!("{id} {name}"), held)));
        }
        for section in resolver.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            for row in resolver.effective_rows(&sheet, &section).unwrap_or_default() {
                let row_of = format!("{id} Geometry {:?} {:?}", section.ix, row.key);
                let cells = row.cells.iter().filter_map(|(name, cell)| Some((format!("{row_of} {}", name.as_str()), number(cell)?)));
                found.extend(cells);
                found.insert(row_of, 1.0);
            }
        }
    }
    found
}

/// What of the first page of `read`, a file read again, is not as `made`, the drawing of the session, has it: a line for each shape of the page that differs, with the first of its numbers that do. `name_of`
/// says what a shape is, by its number.
pub(super) fn differences(made: &Document, read: &Document, name_of: impl Fn(u32) -> String) -> Vec<String> {
    let page = |doc: &Document| doc.pages.get(0).unwrap().id;
    let (of_made, of_read) = (Resolver::new(made), Resolver::new(read));
    let mut said = Vec::new();
    for shape in made.pages.get(0).unwrap().shapes.iter() {
        let what = name_of(shape.id);
        let Some(at) = read.find_shape(Owner::Page(page(read)), shape.id) else {
            said.push(format!("{what}: it is not in the file"));
            continue;
        };
        let was = figure(&of_made, made.find_shape(Owner::Page(page(made)), shape.id).unwrap());
        let now = figure(&of_read, at);
        let slack = if was.contains_key(&format!("{} BeginX", shape.id)) { SAME_OF_A_LINE } else { SAME };
        let names: BTreeSet<&String> = was.keys().chain(now.keys()).collect();
        let held = |figure: &BTreeMap<String, f64>, name: &String| figure.get(name).copied().unwrap_or(0.0);
        let off: Vec<String> = names
            .into_iter()
            .filter(|name| (held(&was, name) - held(&now, name)).abs() > slack)
            .map(|name| format!("{name} is {} and {} in the file", held(&was, name), held(&now, name)))
            .collect();
        if !off.is_empty() {
            said.push(format!("{what}: {} numbers, {}", off.len(), off.iter().take(3).cloned().collect::<Vec<_>>().join(", ")));
        }
    }
    said
}

/// The sweep of the part `part`: every fault of the part is in the words of its failure.
#[track_caller]
fn sweep(part: usize) {
    let (mut faults, mut wider) = (Vec::new(), 0);
    for stencil in widened_in(part) {
        let dir = Dir::new();
        let path = dir.path("a.odg");
        let mut s = Session::isolated();
        run(for_a_sweep(&mut s), "file.new", json!({}));
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        let mut masters: BTreeMap<u32, &str> = BTreeMap::new();
        for (at, master) in stencil.listed().filter(|m| !m.is_hidden() && !is_left_out(m.id)).enumerate() {
            let x = 4.0 + 40.0 * at as f64;
            let made = run(&mut s, "shape.drop", json!({ "master": master.id, "stencil": stencil.id, "page": page, "x": x, "y": 4.0 }));
            let id = made["id"].as_u64().unwrap_or_else(|| panic!("{} gives no shape: {made}", master.id));
            masters.insert(u32::try_from(id).unwrap(), master.id);
        }
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut s = opened(&path);
        for (id, master) in &masters {
            match s.execute("sheet.set_cell", &json!({ "id": id, "cell": "Width", "formula": WIDTH })) {
                Ok(_) => wider += 1,
                Err(refused) if refused.to_string().contains("is guarded by") => {}
                Err(refused) => faults.push(format!("{master}: its width is refused: {refused}")),
            }
        }
        match s.execute("file.save", &json!({})) {
            Ok(_) => {
                let name_of = |id: u32| masters.get(&id).map_or_else(|| format!("shape {id} of {}", stencil.id), |master| (*master).to_owned());
                faults.extend(differences(s.document().unwrap(), opened(&path).document().unwrap(), name_of));
            }
            Err(refused) => faults.push(format!("{}: the save is refused: {refused}", stencil.id)),
        }
    }
    assert!(faults.is_empty(), "{} faults:\n{}", faults.len(), faults.join("\n"));
    assert!(wider > 0, "the part has shapes that a person can make wider");
}

#[test]
fn the_parts_of_the_sweep_hold_every_stencil_once() {
    assert_eq!(TESTED_PARTS, (0..WIDENED_PARTS).collect::<Vec<_>>(), "a test for each part of the sweep");
    let shipped: BTreeSet<&str> = stencils().iter().map(|stencil| stencil.id).collect();
    // The parts of this file, and the parts of `SWEEP_PARTS` that another sweep runs.
    let widened: Vec<&str> = (0..WIDENED_PARTS).flat_map(widened_in).map(|stencil| stencil.id).collect();
    let halved: Vec<&str> = (0..SWEEP_PARTS).flat_map(stencils_of).map(|stencil| stencil.id).collect();
    for held in [widened, halved] {
        assert_eq!(held.len(), shipped.len(), "no stencil is in two parts");
        assert_eq!(held.into_iter().collect::<BTreeSet<_>>(), shipped, "the parts hold the stencils there are");
    }
}

#[test]
fn a_master_that_is_left_out_gives_no_shape_on_an_empty_page() {
    for (id, reason) in LEFT_OUT {
        let stencil = stencils().iter().find(|s| s.listed().any(|m| m.id == id)).unwrap_or_else(|| panic!("{id} is in no stencil: its row goes"));
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        let _ = s.execute("shape.drop", &json!({ "master": id, "stencil": stencil.id, "page": page, "x": 4.0, "y": 4.0 }));
        assert_eq!(s.document().unwrap().pages.get(0).unwrap().shapes.len(), 0, "{id} gives a shape now ({reason}): the sweep can hold it");
    }
}
