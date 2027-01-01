//! **Two stops at one place, a hard edge, in an `.odg`**: the gradient of a shape that paints it, an organization chart card (a group that draws its own figure) among them, is written
//! with the stops on both sides of the edge, and read back as it was. Each save checks its file by the reader that takes a part at a time.

use std::sync::Arc;

use diacraft_doc::{Owner, SectionKey};
use diacraft_engine::Session;
use diacraft_engine::check::seams::with_parts_of;
use serde_json::{Value, json};

use crate::draw::shapes::edit::id_of;
use crate::support::odg_build::{Dir, part_bytes};
use crate::{blank_session, run};

const RED: &str = "#FF0000";
const GREEN: &str = "#00FF00";
const BLUE: &str = "#0000FF";

/// A gradient definition of a saved file: its `draw:start-color`, `draw:end-color` and `draw:angle`, and its stops as offset and colour.
#[derive(Debug)]
struct Definition {
    start: String,
    end: String,
    angle: String,
    stops: Vec<(String, String)>,
}

/// The value of the attribute `name` of the tag that `tag` begins.
fn attribute(tag: &str, name: &str) -> String {
    tag.split_once(&format!(" {name}=\"")).and_then(|(_, rest)| rest.split_once('"')).map_or_else(String::new, |(value, _)| value.to_owned())
}

fn definitions(styles: &str) -> Vec<Definition> {
    let definition = |block: &str| {
        let block = block.split("</draw:gradient>").next().unwrap_or(block);
        let head = format!(" {}", block.split('>').next().unwrap_or(block));
        let stops = block.split("<loext:gradient-stop ").skip(1).map(|stop| {
            let stop = format!(" {stop}");
            (attribute(&stop, "svg:offset"), attribute(&stop, "loext:color-value"))
        });
        Definition {
            start: attribute(&head, "draw:start-color"),
            end: attribute(&head, "draw:end-color"),
            angle: attribute(&head, "draw:angle"),
            stops: stops.collect(),
        }
    };
    styles.split("<draw:gradient ").skip(1).map(definition).collect()
}

/// Whether two stops of `definition` stand at one place with two colours.
fn has_an_edge(definition: &Definition) -> bool {
    definition.stops.windows(2).any(|pair| pair[0].0 == pair[1].0 && pair[0].1 != pair[1].1)
}

/// `content.xml` and `styles.xml` of the file `name`.
fn parts(dir: &Dir, name: &str) -> (String, String) {
    let bytes = dir.read(name);
    let part = |of: &str| String::from_utf8(part_bytes(&bytes, of).unwrap_or_default()).expect("text");
    (part("content.xml"), part("styles.xml"))
}

/// The colour, the place and the place's formula of each stop of the fill of the shape `id` of the first page.
fn stops_of(s: &Session, id: u32) -> Vec<(String, String, Option<String>)> {
    let doc = s.document().expect("a drawing");
    let shape = doc.find_shape(Owner::Page(1), id).and_then(|at| doc.shape(&at)).expect("the shape");
    let Some(section) = shape.sheet.section(&SectionKey::new("FillGradient", None)) else { return Vec::new() };
    let value = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).map(|v| v.text().to_owned());
    let formula = |row: &diacraft_doc::Row| row.cells.get("GradientStopPosition").and_then(|cell| cell.formula.text().map(str::to_owned));
    let stop = |row: &Arc<diacraft_doc::Row>| {
        (value(row, "GradientStopColor").unwrap_or_default(), value(row, "GradientStopPosition").unwrap_or_default(), formula(row))
    };
    section.rows.iter().filter(|row| !row.del).map(stop).collect()
}

/// Saves `s` as `name`, its file checked a part at a time.
fn save(s: &mut Session, dir: &Dir, name: &str) {
    let saved = with_parts_of(1, || run(s, "file.save_as", json!({ "path": dir.path(name) })));
    assert_eq!((&saved["checked"]["done"], &saved["checked"]["classes"]), (&json!(true), &json!([])), "{saved}");
}

fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

/// A square with the gradient `params` of the `stops`, saved as `a.odg`.
fn square(dir: &Dir, mut params: Value, stops: &[(f64, &str)]) -> (Session, u32) {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 5.0 })));
    params["ids"] = json!([id]);
    params["page"] = json!(1);
    params["stops"] = stops.iter().map(|(position, color)| json!({ "position": position, "color": color })).collect();
    run(&mut s, "shape.gradient", params);
    save(&mut s, dir, "a.odg");
    (s, id)
}

/// The one definition of the file `name`.
fn definition_of(dir: &Dir, name: &str) -> Definition {
    let (content, styles) = parts(dir, name);
    assert!(content.contains("draw:fill=\"gradient\""), "{content}");
    let mut found = definitions(&styles);
    assert_eq!(found.len(), 1, "{styles}");
    found.remove(0)
}

fn pairs(stops: &[(String, String)]) -> Vec<(&str, &str)> {
    stops.iter().map(|(offset, color)| (offset.as_str(), color.as_str())).collect()
}

#[test]
fn a_hard_edge_is_written_with_the_stops_on_both_sides_and_read_back() {
    let linear = || json!({ "kind": "linear", "angle": 0 });
    let radial = || json!({ "kind": "radial", "origin": "center" });
    type Case = (&'static str, Value, Vec<(f64, &'static str)>, Vec<(&'static str, &'static str)>, (&'static str, &'static str));
    let cases: [Case; 6] = [
        (
            "linear",
            linear(),
            vec![(0.0, RED), (0.25, RED), (0.25, BLUE), (1.0, BLUE)],
            vec![("0", "#ff0000"), ("0.25", "#ff0000"), ("0.25", "#0000ff"), ("1", "#0000ff")],
            ("#ff0000", "#0000ff"),
        ),
        // (The offsets of a gradient with a centre run from the outer edge in.)
        (
            "radial",
            radial(),
            vec![(0.0, RED), (0.25, RED), (0.25, BLUE), (1.0, BLUE)],
            vec![("0", "#0000ff"), ("0.75", "#0000ff"), ("0.75", "#ff0000"), ("1", "#ff0000")],
            ("#0000ff", "#ff0000"),
        ),
        (
            "an edge at 0",
            linear(),
            vec![(0.0, RED), (0.0, BLUE), (1.0, BLUE)],
            vec![("0", "#ff0000"), ("0", "#0000ff"), ("1", "#0000ff")],
            ("#ff0000", "#0000ff"),
        ),
        (
            "an edge at 1",
            linear(),
            vec![(0.0, RED), (1.0, RED), (1.0, BLUE)],
            vec![("0", "#ff0000"), ("1", "#ff0000"), ("1", "#0000ff")],
            ("#ff0000", "#0000ff"),
        ),
        (
            "three at one place, of which the first and the last count",
            linear(),
            vec![(0.0, RED), (0.5, RED), (0.5, GREEN), (0.5, BLUE), (1.0, BLUE)],
            vec![("0", "#ff0000"), ("0.5", "#ff0000"), ("0.5", "#0000ff"), ("1", "#0000ff")],
            ("#ff0000", "#0000ff"),
        ),
        (
            "three stops and one edge",
            linear(),
            vec![(0.0, RED), (0.5, GREEN), (0.5, BLUE)],
            vec![("0", "#ff0000"), ("0.5", "#00ff00"), ("0.5", "#0000ff")],
            ("#ff0000", "#0000ff"),
        ),
    ];
    for (what, params, stops, written, (start, end)) in cases {
        let dir = Dir::new();
        let (s, id) = square(&dir, params, &stops);
        let held = definition_of(&dir, "a.odg");
        assert_eq!(pairs(&held.stops), written, "{what}");
        assert_eq!((held.start.as_str(), held.end.as_str()), (start, end), "{what}");
        let mut back = opened(&dir, "a.odg");
        assert_eq!(stops_of(&back, id), stops_of(&s, id), "{what}: read back");
        // A second save, of the shape moved, writes the same gradient.
        run(&mut back, "shape.move", json!({ "ids": [id], "page": 1, "dx": 0.5, "dy": 0.0 }));
        save(&mut back, &dir, "b.odg");
        assert_eq!(pairs(&definition_of(&dir, "b.odg").stops), written, "{what}: saved again");
    }
}

#[test]
fn a_hard_edge_with_one_transparency_turns_with_its_shape() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 5.0 })));
    let stops = json!([
        { "position": 0.0, "color": RED, "transparency": 50 },
        { "position": 0.5, "color": RED, "transparency": 50 },
        { "position": 0.5, "color": BLUE, "transparency": 50 },
        { "position": 1.0, "color": BLUE, "transparency": 50 }
    ]);
    run(&mut s, "shape.gradient", json!({ "ids": [id], "page": 1, "kind": "linear", "angle": 0, "stops": stops }));
    run(&mut s, "shape.rotate", json!({ "ids": [id], "page": 1, "angle": 30 }));
    save(&mut s, &dir, "a.odg");
    let (content, _) = parts(&dir, "a.odg");
    assert!(content.contains("draw:opacity=\"50%\""), "{content}");
    let held = definition_of(&dir, "a.odg");
    assert!(has_an_edge(&held) && held.angle == "120deg", "{held:?}");
}

/// The automatic styles of `content` that a group's face holds its figure by.
fn faces(content: &str) -> Vec<&str> {
    content.split("<style:style ").filter(|style| style.contains(":face=\"1\"")).collect()
}

/// A position of an organization chart in the look `family`.
fn card(family: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.drop", json!({ "master": "orgchart.position", "page": 1, "x": 4.0, "y": 5.0 })));
    run(&mut s, "orgchart.change_style", json!({ "style": family, "page": 1 }));
    (s, id)
}

/// The card of the look `family`, whose gradient has a hard edge: saved, read back, and saved again.
fn keeps_its_bands(family: &str) {
    let dir = Dir::new();
    let (mut s, id) = card(family);
    let held = stops_of(&s, id);
    assert!(held.len() >= 4, "{family}: the card has its stops: {held:?}");
    save(&mut s, &dir, "a.odg");
    let (content, styles) = parts(&dir, "a.odg");
    let faces = faces(&content);
    assert!(faces.iter().any(|style| style.contains("draw:fill=\"gradient\"")), "{family}: the card's figure is filled with a gradient: {faces:?}");
    assert!(definitions(&styles).iter().any(has_an_edge), "{family}: {styles}");
    let back = opened(&dir, "a.odg");
    assert_eq!(stops_of(&back, id), held, "{family}: read back, the formulas with it");
    // A save of the file that changes nothing writes it as it was.
    let bytes = dir.read("a.odg");
    let mut again = opened(&dir, "a.odg");
    run(&mut again, "file.save", json!({}));
    assert!(dir.read("a.odg") == bytes, "{family}: saved again byte for byte");
}

#[test]
fn the_card_of_tide_ledger_keeps_its_bands() {
    keeps_its_bands("tide-ledger");
}

#[test]
fn the_card_of_estuary_pair_keeps_its_bands() {
    keeps_its_bands("estuary-pair");
}

#[test]
fn the_card_of_reed_post_keeps_its_bands() {
    keeps_its_bands("reed-post");
}

#[test]
fn the_card_of_salt_pillar_keeps_its_bands() {
    keeps_its_bands("salt-pillar");
}

#[test]
fn the_card_of_pebble_ledge_keeps_its_bands() {
    keeps_its_bands("pebble-ledge");
}

#[test]
fn the_card_turned_has_its_gradient_turned() {
    let dir = Dir::new();
    let (mut s, id) = card("tide-ledger");
    run(&mut s, "shape.rotate", json!({ "ids": [id], "page": 1, "angle": 30 }));
    save(&mut s, &dir, "a.odg");
    let (_, styles) = parts(&dir, "a.odg");
    // Its bands run down, which the file says as no angle; turned by 30 degrees they stand at 30.
    assert!(definitions(&styles).iter().any(|held| has_an_edge(held) && held.angle == "30deg"), "{styles}");
}
