//! The electrical masters that DiaCraft draws after its own drawings (`assets/stencil-art/`): each is its drawing in the state the drawing shows, and each menu choice and
//! Shape Data row still does what it says.

mod shown;

use std::sync::Arc;

use diacraft_calc::{Budget, EvalOptions, commit};
use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, ShapeRef, Value};
use serde_json::{Value as Json, json};
use shown::{Painted, shares_of};

use super::all;
use crate::Session;
use crate::iconset::IconSeg;
use crate::stencil::art::{self, Drawing};
use crate::stencil::family_general::figure::harness_tests::{self as harness, Built};
use crate::test_support::us_sizes::declare;

/// The masters with a drawing, with the Shape Data rows that show the state the drawing shows.
const DRAWN: [(&str, &[(&str, &str)]); 19] = [
    ("ee-fundamental-items.inductor", &[]),
    ("ee-maintenance-symbols.feedback", &[]),
    ("ee-semiconductors.photodiode", &[]),
    ("ee-semiconductors-classic.photodiode", &[]),
    ("ee-semiconductors-classic.igfet-n-type", &[("SubType", "Depletion")]),
    ("ee-semiconductors-classic.igfet-p-type", &[("Type", "Depletion")]),
    ("ee-switches-relays.fuse", &[]),
    ("ee-switches-relays-classic.pressure-actuated", &[]),
    ("ee-telecom.reproducing", &[]),
    ("ee-terminals-connectors.f-m-3-conductor-4", &[]),
    ("ee-semiconductors.four-layer-diode", &[]),
    ("ee-semiconductors-classic.four-layer-diode", &[]),
    ("ee-switches-relays-classic.change-over-contact", &[]),
    ("ee-switches-relays-classic.two-way-contact", &[]),
    ("ee-switches-relays-classic.mercury-switch-2", &[]),
    ("ee-qualifying-symbols.3-phase-delta-2", &[]),
    ("ee-qualifying-symbols-classic.3-phase-delta-2", &[]),
    ("ee-qualifying-symbols.3-phase-delta-3", &[]),
    ("ee-qualifying-symbols-classic.3-phase-delta-3", &[]),
];

/// Two places this close, in shares of the box, are one.
const SAME: f64 = 2e-3;

fn built(id: &str) -> Built {
    let ee = all().find(|ee| ee.facts.id == id).unwrap_or_else(|| panic!("no master {id}"));
    harness::build(&ee.facts, false).0
}

/// Chooses `value` in the Shape Data row `row` of the master and works it out again.
fn choose(built: &mut Built, row: &str, value: &str) {
    set(built, "Property", row, Cell::constant(Value::from_text(value)).with_unit("STR"));
}

/// Writes the `Value` of the row `row` of the section `section` of the master's own shape, and works the master out again.
fn set(built: &mut Built, section: &str, row: &str, cell: Cell) {
    let mut master = (**built.doc.master(1).unwrap()).clone();
    let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.set_cell(&CellAddr::in_row(section, None, RowKey::name(row), "Value"), cell).unwrap();
    let mut doc = Document::new_blank();
    doc.add_master(master).unwrap();
    commit(&mut doc, &Budget::default(), EvalOptions::default());
    built.doc = doc;
}

/// What the master paints, in shares of its box.
fn painted(built: &Built) -> Vec<Painted> {
    shares_of(&built.doc, &ShapeRef::top(Owner::Master(1), 0))
}

/// Whether a shown path has a vertex at `(x, y)`; only filled paths count where `filled`.
fn has(paths: &[Painted], filled: bool, (x, y): (f64, f64)) -> bool {
    paths.iter().filter(|path| !filled || path.filled).any(|path| path.places.iter().any(|p| (p.0 - x).abs() <= SAME && (p.1 - y).abs() <= SAME))
}

/// The ends of the runs and segments of a drawing, in shares of its box.
fn ends(drawing: &Drawing) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for run in drawing.layers.iter().flat_map(|layer| layer.paths).flat_map(|path| path.runs) {
        out.push(run.start);
        out.extend(run.segs.iter().map(|seg| match *seg {
            IconSeg::Line(x, y) | IconSeg::Quad(_, _, x, y) | IconSeg::Cubic(_, _, _, _, x, y) => (x, y),
        }));
    }
    out
}

/// The share of a box of a drawing's place in its view box of `w` by `h`, `y` counted down.
fn share((w, h): (f64, f64), x: f64, y: f64) -> (f64, f64) {
    (x / w, 1.0 - y / h)
}

#[test]
fn every_master_with_a_drawing_is_its_drawing_in_the_state_it_shows() {
    let mut wrong = Vec::new();
    for (id, rows) in DRAWN {
        let Some(drawing) = art::of(id) else {
            wrong.push(format!("{id}: no drawing"));
            continue;
        };
        let mut built = built(id);
        rows.iter().for_each(|(row, value)| choose(&mut built, row, value));
        let paths = painted(&built);
        let lost: Vec<(f64, f64)> = ends(drawing).into_iter().filter(|place| !has(&paths, false, *place)).collect();
        if !lost.is_empty() {
            wrong.push(format!("{id}: the drawing's places {lost:?} are not painted"));
        }
        let drawn = ends(drawing);
        let extra: Vec<(f64, f64)> = paths
            .iter()
            .flat_map(|path| path.places.iter().copied())
            .filter(|p| !drawn.iter().any(|q| (p.0 - q.0).abs() <= SAME && (p.1 - q.1).abs() <= SAME))
            .collect();
        if !extra.is_empty() {
            wrong.push(format!("{id}: the places {extra:?} are not the drawing's"));
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_light_of_a_photodiode_falls_on_it_or_leaves_it_as_its_type_says() {
    for (id, view, out_tip, out_corner, in_tip, in_corner) in [
        ("ee-semiconductors.photodiode", (51.18, 51.18), (29.684, 8.394), (28.046, 14.331), (23.543, 16.582), (25.181, 10.645)),
        ("ee-semiconductors-classic.photodiode", (47.24, 35.43), (27.399, 2.051), (25.887, 7.459), (21.73, 9.51), (23.242, 4.102)),
    ] {
        let mut built = built(id);
        let paths = painted(&built);
        let at = |(x, y): (f64, f64)| share(view, x, y);
        assert!(has(&paths, true, at(in_tip)) && has(&paths, true, at(in_corner)), "{id}: as dropped, the heads point at the diode");
        assert!(!has(&paths, true, at(out_corner)), "{id}: as dropped, no head points away");
        choose(&mut built, "SubType", "Light emitting");
        let paths = painted(&built);
        assert!(has(&paths, true, at(out_tip)) && has(&paths, true, at(out_corner)), "{id}: Light emitting, the heads point away");
        assert!(!has(&paths, true, at(in_corner)), "{id}: Light emitting, no head points at the diode");
    }
}

#[test]
fn a_photodiode_drops_as_photosensitive() {
    for id in ["ee-semiconductors.photodiode", "ee-semiconductors-classic.photodiode"] {
        let (mut s, _, shape) = dropped(id);
        let listed = run(&mut s, "shapedata.list", json!({ "id": shape }));
        let kind = listed["fields"].as_array().unwrap().iter().find(|field| field["row"] == "SubType").unwrap();
        assert_eq!(kind["value"], "Photosensitive", "{id}");
    }
}

#[test]
fn the_envelope_of_a_photodiode_shows_while_its_row_says_visible() {
    // The left point of the case circle, which no lead of the symbol shares.
    for (id, view, left) in
        [("ee-semiconductors.photodiode", (51.18, 51.18), (7.165, 25.59)), ("ee-semiconductors-classic.photodiode", (47.24, 35.43), (6.6136, 17.715))]
    {
        let mut built = built(id);
        choose(&mut built, "Envelope", "Visible");
        assert!(has(&painted(&built), false, share(view, left.0, left.1)), "{id}: Visible");
        choose(&mut built, "Envelope", "Invisible");
        assert!(!has(&painted(&built), false, share(view, left.0, left.1)), "{id}: Invisible");
    }
}

#[test]
fn the_channel_of_an_insulated_gate_transistor_is_broken_for_enhancement_and_whole_for_depletion() {
    let view = (35.43, 39.37);
    for (id, row) in [("ee-semiconductors-classic.igfet-n-type", "SubType"), ("ee-semiconductors-classic.igfet-p-type", "Type")] {
        let mut built = built(id);
        let gaps = [13.1, 16.17, 20.17, 23.237];
        let broken = painted(&built);
        assert!(gaps.iter().all(|y| has(&broken, false, share(view, 15.184, *y))), "{id}: Enhancement, three pieces");
        choose(&mut built, row, "Depletion");
        let whole = painted(&built);
        assert!(!gaps.iter().any(|y| has(&whole, false, share(view, 15.184, *y))), "{id}: Depletion, one bar");
        assert!(has(&whole, false, share(view, 15.184, 9.085)) && has(&whole, false, share(view, 15.184, 27.256)), "{id}: Depletion");
    }
}

#[test]
fn the_core_the_arrow_and_the_taps_of_an_inductor_show_as_its_rows_say() {
    let view = (51.18, 51.18);
    let at = |x: f64, y: f64| share(view, x, y);
    let id = "ee-fundamental-items.inductor";
    let bare = painted(&built(id));
    assert!(!has(&bare, false, at(4.094, 14.3)) && !has(&bare, false, at(15.0, 34.0)) && !has(&bare, false, at(14.842, 13.5)), "as dropped");
    let mut inductor = built(id);
    choose(&mut inductor, "Core", "Magnetic");
    assert!(has(&painted(&inductor), false, at(4.094, 14.3)) && !has(&painted(&inductor), false, at(23.03, 14.3)), "a core");
    choose(&mut inductor, "Core", "Magnetic with Gap");
    assert!(has(&painted(&inductor), false, at(23.03, 14.3)) && has(&painted(&inductor), false, at(28.15, 14.3)), "a core with a gap");
    choose(&mut inductor, "Adjustability", "Adjustable");
    assert!(has(&painted(&inductor), false, at(15.0, 34.0)) && has(&painted(&inductor), false, at(37.0, 13.0)), "the arrow");
    choose(&mut inductor, "Taps", "2");
    let tapped = painted(&inductor);
    assert!(has(&tapped, false, at(14.842, 13.5)) && has(&tapped, false, at(25.59, 13.5)) && !has(&tapped, false, at(36.338, 13.5)), "two taps");
}

fn run(s: &mut Session, command: &str, params: Json) -> Json {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}

/// Drops `master` on a metric drawing and gives the session, the page and the shape.
fn dropped(master: &str) -> (Session, u32, u32) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({ "units": "metric" }));
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    let stencil = master.split('.').next().unwrap();
    let answer = run(&mut s, "shape.drop", json!({ "stencil": stencil, "master": master, "x": 4.0, "y": 4.0, "page": page }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    (s, page, id)
}

/// What the shape `id` of `page` paints, in inches of the page.
fn on_page(doc: &Document, page: u32, id: u32) -> Vec<Painted> {
    shown::page_places(doc, &doc.find_shape(Owner::Page(page), id).unwrap())
}

/// Saves the drop of `master` in each of `kinds`, opens it, and asks that every place it painted is painted again.
fn saves_and_reopens(master: &str, kinds: &[&str]) {
    let dir = std::env::temp_dir().join(format!("ee-drawn-{}-{master}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for ext in kinds {
        let (mut s, page, id) = dropped(master);
        let path = dir.join(format!("x.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let read = back.document().unwrap();
        let back_page = read.pages.iter().find(|p| !p.background).unwrap().id;
        let (made, got) = (on_page(s.document().unwrap(), page, id), on_page(read, back_page, id));
        let places = |paths: &[Painted]| paths.iter().flat_map(|path| path.places.iter().copied()).collect::<Vec<_>>();
        let (made, got) = (places(&made), places(&got));
        assert!(!made.is_empty(), "{master} as {ext}: nothing was painted");
        let lost = made.iter().filter(|p| !got.iter().any(|q| (p.0 - q.0).abs() <= 0.01 && (p.1 - q.1).abs() <= 0.01)).count();
        assert_eq!(lost, 0, "{master} as {ext}: {lost} of {} places are lost", made.len());
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_case_circle_of_a_four_layer_diode_shows_while_its_row_says_visible() {
    for (id, view, left) in [
        ("ee-semiconductors.four-layer-diode", (51.18, 51.18), (7.29, 25.59)),
        ("ee-semiconductors-classic.four-layer-diode", (52.48, 39.37), (7.347, 19.685)),
    ] {
        let mut built = built(id);
        choose(&mut built, "Envelope", "Visible");
        assert!(has(&painted(&built), false, share(view, left.0, left.1)), "{id}: Visible");
        choose(&mut built, "Envelope", "Invisible");
        assert!(!has(&painted(&built), false, share(view, left.0, left.1)), "{id}: Invisible");
    }
}

#[test]
fn the_mercury_switch_lies_level_in_the_middle_and_tilts_to_the_side_its_row_names() {
    let id = "ee-switches-relays-classic.mercury-switch-2";
    let level = share((39.37, 4.92), 13.9, 0.29);
    let mut switch = built(id);
    assert!(has(&painted(&switch), false, level), "as dropped");
    // The upper left corner of the capsule turned about its middle by 8 degrees: down for Left, up for Right.
    for (side, (x, y)) in [("Left", (13.6543, 1.1162)), ("Right", (14.2583, -0.4940))] {
        choose(&mut switch, "Position", side);
        let tilted = painted(&switch);
        assert!(!has(&tilted, false, level) && has(&tilted, false, share((39.37, 4.92), x, y)), "{side}");
        assert!(tilted.iter().filter(|path| path.filled).count() == 1, "{side}: one mercury pool");
    }
}

#[test]
fn the_ground_of_an_open_delta_hangs_where_its_row_says() {
    for (id, view, corner, middle) in [
        ("ee-qualifying-symbols.3-phase-delta-2", (19.69, 19.69), (0.70, 17.76), (9.845, 17.76)),
        ("ee-qualifying-symbols-classic.3-phase-delta-2", (11.81, 11.81), (0.50, 10.59), (5.905, 10.59)),
    ] {
        let stem = 0.10 * view.0;
        let ground = |(x, y): (f64, f64)| share(view, x, y + stem);
        let mut delta = built(id);
        let bare = painted(&delta);
        assert!(!has(&bare, false, ground(corner)) && !has(&bare, false, ground(middle)), "{id}: ungrounded as dropped");
        choose(&mut delta, "SubType", "Common point");
        let common = painted(&delta);
        assert!(has(&common, false, ground(corner)) && !has(&common, false, ground(middle)), "{id}: Common point");
        choose(&mut delta, "SubType", "Midpoint");
        let midpoint = painted(&delta);
        assert!(has(&midpoint, false, ground(middle)) && !has(&midpoint, false, ground(corner)), "{id}: Midpoint");
    }
}

/// The labels the menu of shape `id` shows.
fn menu_labels(s: &mut Session, id: u32) -> Vec<String> {
    let menu = run(s, "shape.actions", json!({ "id": id }));
    menu["items"].as_array().unwrap().iter().filter_map(|item| item["label"].as_str().map(str::to_owned)).collect()
}

#[test]
fn the_grounded_item_of_a_closed_delta_hangs_a_ground_and_then_reads_ungrounded() {
    for id in ["ee-qualifying-symbols.3-phase-delta-1", "ee-qualifying-symbols-classic.3-phase-delta-1"] {
        let (mut s, page, shape) = dropped(id);
        let places = |s: &Session| on_page(s.document().unwrap(), page, shape).iter().map(|path| path.places.len()).sum::<usize>();
        let bare = places(&s);
        assert_eq!(menu_labels(&mut s, shape), ["Grounded"], "{id}");
        run(&mut s, "shape.run_action", json!({ "id": shape, "row": "Row_1" }));
        assert_eq!(menu_labels(&mut s, shape), ["Ungrounded"], "{id}: grounded");
        assert!(places(&s) > bare, "{id}: the ground sign is painted");
        run(&mut s, "shape.run_action", json!({ "id": shape, "row": "Row_2" }));
        assert_eq!(menu_labels(&mut s, shape), ["Grounded"], "{id}: ungrounded again");
        assert_eq!(places(&s), bare, "{id}: no ground sign");
    }
}

#[test]
fn a_figure_its_family_draws_keeps_its_places_in_a_box_twice_as_wide_and_half_as_high() {
    // The inductor's turns follow the shape of its box, and have a test of their own.
    for id in [
        "ee-semiconductors.photodiode",
        "ee-semiconductors-classic.photodiode",
        "ee-semiconductors-classic.igfet-n-type",
        "ee-semiconductors-classic.igfet-p-type",
        "ee-semiconductors.four-layer-diode",
        "ee-semiconductors-classic.four-layer-diode",
        "ee-switches-relays-classic.mercury-switch-2",
        "ee-qualifying-symbols.3-phase-delta-1",
        "ee-qualifying-symbols-classic.3-phase-delta-1",
        "ee-qualifying-symbols.3-phase-delta-2",
        "ee-qualifying-symbols-classic.3-phase-delta-2",
    ] {
        let mut built = built(id);
        let places = |paths: Vec<Painted>| paths.into_iter().flat_map(|path| path.places).collect::<Vec<_>>();
        let before = places(painted(&built));
        let (width, height) = (built.width, built.height);
        built.write(None, "Width", width * 2.0);
        built.write(None, "Height", height * 0.5);
        let after = places(painted(&built));
        let near = |a: &(f64, f64), others: &[(f64, f64)]| others.iter().any(|b| (a.0 - b.0).abs() <= SAME && (a.1 - b.1).abs() <= SAME);
        assert!(before.iter().all(|p| near(p, &after)) && after.iter().all(|p| near(p, &before)), "{id}: {before:?} became {after:?}");
    }
}

/// The master as it is built for a US page.
fn built_on_a_us_page(id: &str) -> Built {
    let ee = all().find(|ee| ee.facts.id == id).unwrap_or_else(|| panic!("no master {id}"));
    harness::build(&ee.facts, true).0
}

#[test]
fn a_flat_box_has_the_turns_of_an_inductor_on_its_foot_line_and_the_case_of_a_fuse_across_the_same_share_of_it() {
    // The box of the family's own US inductor is eight times as wide as high: the turns stand on the foot line and are as high as the box.
    let _flat = declare("ee-fundamental-items.inductor", None);
    let mut inductor = built_on_a_us_page("ee-fundamental-items.inductor");
    let turn = 4.094 / 51.18;
    assert!(has(&painted(&inductor), false, (turn, 0.0)), "the turns stand on the foot line");
    choose(&mut inductor, "Taps", "3");
    assert!(has(&painted(&inductor), false, (14.842 / 51.18, 1.5346)), "a turn is as high as the box");
    // The box of the family's own US fuse is twice as wide as high: the case takes the same share of its width as on a metric page, as the drawing has it.
    let _family = declare("ee-switches-relays.fuse", None);
    let fuse = painted(&built_on_a_us_page("ee-switches-relays.fuse"));
    assert!(has(&fuse, false, (0.378, 0.8)) && has(&fuse, false, (0.622, 0.2)), "the case across the box as the drawing has it");
}

/// A cell of the member that holds the words of a built master.
fn words(built: &Built, cell: &str) -> f64 {
    let member = built.sheets().pop().unwrap();
    built.number(&member, &CellAddr::direct(cell)).unwrap()
}

#[test]
fn the_name_of_an_inductor_rises_over_its_core_its_taps_and_its_arrow_and_stays_on_a_plain_drop() {
    let mut inductor = built("ee-fundamental-items.inductor");
    let plain = words(&inductor, "TxtPinY");
    let highest = |built: &Built| painted(built).iter().flat_map(|path| &path.places).map(|p| p.1).fold(0.0, f64::max) * built.height;
    assert!((plain - 1.04 * inductor.height).abs() < 1e-6, "as dropped, the name stands where its spec has it");
    for (row, value) in [("Core", "Magnetic with Gap"), ("Taps", "3"), ("Adjustability", "Adjustable")] {
        choose(&mut inductor, row, value);
        let bottom = words(&inductor, "TxtPinY") - words(&inductor, "TxtHeight");
        assert!(bottom >= highest(&inductor) - 1e-9, "{row}: the name's block ends at {bottom}, a part reaches {}", highest(&inductor));
    }
}

#[test]
fn the_name_of_an_inductor_keeps_the_metric_gap_above_its_turns_in_a_flat_box() {
    // The turns of a square box end at 0.64 of it, and those of the flat box of the family's own US inductor at its height.
    let _flat = declare("ee-fundamental-items.inductor", None);
    let (metric, us) = (built("ee-fundamental-items.inductor"), built_on_a_us_page("ee-fundamental-items.inductor"));
    let gap = |built: &Built, top: f64| words(built, "TxtPinY") - built.height * top;
    assert!((gap(&metric, 0.64) - gap(&us, 1.0)).abs() < 1e-3, "{} and {}", gap(&us, 1.0), gap(&metric, 0.64));
}

#[test]
fn the_name_of_a_fuse_keeps_its_gap_to_the_case_in_a_flat_box() {
    // The box of the family's own US fuse is flat, and the one read on a US page is a square as the metric one is.
    let _family = declare("ee-switches-relays.fuse", None);
    let gap = |built: &Built| words(built, "TxtPinX") - built.width * 0.622;
    let (metric, us) = (built("ee-switches-relays.fuse"), built_on_a_us_page("ee-switches-relays.fuse"));
    assert!((words(&metric, "TxtPinX") - 0.955 * metric.width).abs() < 1e-6, "a metric drop leaves the name");
    assert!((gap(&us) - gap(&metric)).abs() < 1e-3, "{} and {}", gap(&us), gap(&metric));
}

#[test]
fn a_drawn_master_of_each_kind_saves_and_reopens_as_vsdx_and_odg() {
    for master in [
        "ee-switches-relays.fuse",
        "ee-semiconductors.photodiode",
        "ee-semiconductors-classic.igfet-n-type",
        "ee-switches-relays-classic.change-over-contact",
        "ee-switches-relays-classic.mercury-switch-2",
        "ee-qualifying-symbols.3-phase-delta-2",
        "ee-qualifying-symbols.3-phase-delta-3",
    ] {
        saves_and_reopens(master, &["vsdx", "odg"]);
    }
}
