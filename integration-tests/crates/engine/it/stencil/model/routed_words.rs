//! **The words of a routed master stand in a block as large as they are**: a label has the lines that a person typed, stands upright and on its line, however long the word and
//! whatever way the line runs.

use diacraft_doc::{Cell, Document};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, all_masters, ensure_master};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{id_of, route};
use crate::run;
use crate::support::odg_build::Dir;

/// The masters whose block had a fixed small size, which cut every word wider than it: the signal lines of Instruments, the pipelines, and the connectors of six more stencils.
const SMALL: [&str; 31] = [
    "drill-down.pivot-connector",
    "pe-instruments.capillary-tube",
    "pe-instruments.data",
    "pe-instruments.electric",
    "pe-instruments.electric-2",
    "pe-instruments.electric-3",
    "pe-instruments.electric-binary",
    "pe-instruments.electric-binary-2",
    "pe-instruments.electromagnetic",
    "pe-instruments.electromagnetic-2",
    "pe-instruments.heat-trace",
    "pe-instruments.heated-cooled",
    "pe-instruments.hydraulic",
    "pe-instruments.hydraulic-2",
    "pe-instruments.mechanical",
    "pe-instruments.mechanical-2",
    "pe-instruments.pneumatic",
    "pe-instruments.pneumatic-2",
    "pe-instruments.pneumatic-binary",
    "pe-instruments.signal",
    "pe-pipelines.major-pipeline",
    "pe-pipelines.major-pipeline-l",
    "pe-pipelines.major-pipeline-r",
    "pe-pipelines.minor-pipeline",
    "pe-pipelines.minor-pipeline-l",
    "pe-pipelines.minor-pipeline-r",
    "process-improvement.dynamic-connector",
    "tqm.dynamic-connector",
    "tqm.no-result",
    "tqm.result",
    "work-flow-diagram.dynamic-connector",
];

/// How many of the routed masters a route may lay.
const ROUTED: usize = 134;

/// A word about an inch wide at the smallest size of letters that the masters use.
const WORD: &str = "Refrigerant return header B";

/// The ways of the lines: level and long, level and short, upright, and with a bend.
const WAYS: [Way; 4] =
    [("level", (1.0, 6.0), (4.0, 6.0)), ("short", (1.0, 6.0), (1.3, 6.0)), ("upright", (2.0, 4.0), (2.0, 7.0)), ("bent", (1.0, 4.0), (4.0, 6.0))];

/// A way of a line: what it is, where it begins and where it ends.
type Way = (&'static str, (f64, f64), (f64, f64));

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

/// The routed masters a route may lay, those whose `ShapeRouteStyle` is not 16, each with a drawing that holds it and its number there.
fn routed() -> Vec<(&'static MasterSpec, Document, u32)> {
    let mut out = Vec::new();
    for spec in all_masters().filter(|spec| spec.is_connector() && !spec.is_fixed_1d()) {
        let mut d = Document::empty();
        let id = ensure_master(&mut d, spec).unwrap();
        let style = cell_of(&d, id, "ShapeRouteStyle").and_then(|c| c.value.as_ref()?.number());
        if style != Some(16.0) {
            out.push((spec, d, id));
        }
    }
    out
}

/// The cell `name` of the shape of the master `id` of `d`.
fn cell_of<'d>(d: &'d Document, id: u32, name: &str) -> Option<&'d Cell> {
    d.master(id).unwrap().shapes.get(0).unwrap().sheet.cell(name)
}

/// The formula of the cell `name` of the shape of the master `id` of `d`.
fn formula(d: &Document, id: u32, name: &str) -> String {
    cell_of(d, id, name).and_then(|cell| cell.formula.text()).unwrap_or("").to_owned()
}

#[test]
fn every_routed_master_holds_the_block_of_its_words() {
    let routed = routed();
    let mut wrong = Vec::new();
    for (spec, d, id) in &routed {
        let letters = if spec.id.starts_with("pe-instruments.") || spec.id.starts_with("pe-pipelines.") { 8 } else { 5 };
        let wanted = [
            ("TxtWidth", format!("MAX(TEXTWIDTH(TheText),{letters}*Char.Size)")),
            ("TxtHeight", "TEXTHEIGHT(TheText,TxtWidth)".to_owned()),
            ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ];
        for (name, text) in wanted {
            let held = formula(d, *id, name);
            if held != text {
                wrong.push(format!("{}: {name} is {held}, wanted {text}", spec.id));
            }
        }
        let local = formula(d, *id, "TxtLocPinY");
        if !["TxtHeight*0.5", "TxtHeight*1", "TxtHeight*0"].contains(&local.as_str()) {
            wrong.push(format!("{}: TxtLocPinY is {local}", spec.id));
        }
    }
    assert_eq!(routed.len(), ROUTED, "the masters that a route may lay");
    assert!(wrong.is_empty(), "{} findings: {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
}

/// The label of the shape `id` as `text.block` shows it: its width, its height, the direction its words read, and the middle of its block, all in inches.
fn label(s: &mut Session, id: u32) -> (f64, f64, f64, (f64, f64)) {
    let block = run(s, "text.block", json!({"id": id}));
    let number = |value: &Value| value.as_f64().unwrap();
    let corners: Vec<(f64, f64)> = block["corners"].as_array().unwrap().iter().map(|c| (number(&c[0]), number(&c[1]))).collect();
    let middle = (corners.iter().map(|c| c.0).sum::<f64>() / 4.0, corners.iter().map(|c| c.1).sum::<f64>() / 4.0);
    (number(&block["width"]), number(&block["height"]), number(&block["direction"]), middle)
}

/// How far `at` is from the path `path`.
fn away(path: &[(f64, f64)], at: (f64, f64)) -> f64 {
    path.windows(2)
        .map(|leg| {
            let (a, b) = (leg[0], leg[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let along = (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / (dx * dx + dy * dy).max(1.0e-12)).clamp(0.0, 1.0);
            (at.0 - a.0 - along * dx).hypot(at.1 - a.1 - along * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

/// A line of the master `master` from `from` to `to`.
fn line(master: &str, from: (f64, f64), to: (f64, f64)) -> (Session, u32) {
    let mut s = blank();
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": 3.0, "y": 8.0})));
    // The Pivot connector's master holds its begin point; the test gives the line the ends it wants.
    for lock in ["LockBegin", "LockEnd"] {
        run(&mut s, "sheet.set_cell", json!({"id": id, "cell": lock, "formula": "0"}));
    }
    for (end, (x, y)) in [("begin", from), ("end", to)] {
        run(&mut s, "connector.reconnect", json!({"id": id, "end": end, "target": {"x": x, "y": y}}));
    }
    (s, id)
}

#[test]
fn a_long_word_on_a_routed_connector_is_one_line_upright_and_on_its_line() {
    let mut wrong = Vec::new();
    for master in SMALL {
        for (way, from, to) in WAYS {
            let (mut s, id) = line(master, from, to);
            run(&mut s, "shape.set_text", json!({"id": id, "text": "x"}));
            let (_, one_line, ..) = label(&mut s, id);
            run(&mut s, "shape.set_text", json!({"id": id, "text": WORD}));
            let (width, height, direction, middle) = label(&mut s, id);
            let path = route(s.document().unwrap(), id);
            if width < 1.0 || height > one_line * 1.01 || direction.abs() > 1.0e-6 || away(&path, middle) > 0.05 {
                wrong.push(format!(
                    "{master} {way}: width {width:.3}, height {height:.3} of {one_line:.3}, direction {direction:.1}, {:.3} from the line",
                    away(&path, middle)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{} findings: {:#?}", wrong.len(), &wrong[..wrong.len().min(20)]);
}

/// The text control of Process Improvement's Dynamic connector is hidden on its master, so it is moved by its cell. The route leaves it on the line, and a value of its own takes the words with it, as
/// far from the straight line between the two ends as it says.
#[test]
fn the_text_control_of_a_routed_connector_still_moves_its_words() {
    let (mut s, id) = line("process-improvement.dynamic-connector", (1.0, 6.0), (4.0, 6.0));
    run(&mut s, "shape.set_text", json!({"id": id, "text": WORD}));
    let (.., before) = label(&mut s, id);
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Controls.TextPosition.Y", "formula": "-0.5 in"}));
    let (.., after) = label(&mut s, id);
    assert!((after.1 - 5.5).abs() < 0.01 && before.1 > 5.8 && (after.0 - before.0).abs() < 0.01, "{before:?} to {after:?}");
}

#[test]
fn no_routed_master_has_words_at_the_top_or_the_bottom_of_their_block() {
    let others: Vec<&str> = routed()
        .iter()
        .filter(|(_, d, id)| cell_of(d, *id, "VerticalAlign").and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|align| align != 1.0))
        .map(|(spec, ..)| spec.id)
        .collect();
    assert!(others.is_empty(), "these masters need TxtLocPinY to hang the words under the line or stand them on it: {others:?}");
}

#[test]
fn the_block_of_a_routed_connector_is_kept_by_a_save() {
    let dir = Dir::new();
    let path = dir.path("words.vsdx");
    let (mut s, id) = line("tqm.dynamic-connector", (1.0, 6.0), (4.0, 6.0));
    run(&mut s, "shape.set_text", json!({"id": id, "text": WORD}));
    let before = label(&mut s, id);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": path}));
    let shape = back.document().unwrap().page(1).unwrap().shapes.iter().next().unwrap().id;
    let after = label(&mut back, shape);
    assert!((before.0 - after.0).abs() < 1.0e-6 && (before.1 - after.1).abs() < 1.0e-6, "{before:?} {after:?}");
}
