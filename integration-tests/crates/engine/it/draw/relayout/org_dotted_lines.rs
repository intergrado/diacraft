//! A dotted-line report between two positions is no reporting line: the hierarchy, the layout, the export and the commands on what stands below a position leave it out, and it stays
//! glued and is routed.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

fn put(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": 1, "x": x, "y": y})))
}

/// Joins `from` to `to` with the Dotted-line report of the stencil `family`.
fn dotted(s: &mut Session, family: &str, from: u32, to: u32) -> u32 {
    let master = format!("{family}.dotted-line-report");
    let params = json!({"page": 1, "from": {"id": from}, "to": {"id": to}, "stencil": family, "master": master});
    id_of(&run(s, "connector.add", params))
}

fn centre(s: &Session, id: u32) -> (f64, f64) {
    let c = shape_corners(doc(s), 1, id).unwrap();
    (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

/// The shapes the two ends of `connector` are glued to, the begin first.
fn ends(s: &Session, connector: u32) -> Vec<u32> {
    let connects = &doc(s).page(1).unwrap().connects;
    ["BeginX", "EndX"]
        .into_iter()
        .flat_map(|cell| connects.iter().filter(move |c| c.from_sheet == connector && c.from_cell.as_deref() == Some(cell)).map(|c| c.to_sheet))
        .collect()
}

fn info(s: &mut Session) -> Value {
    run(s, "orgchart.info", json!({}))
}

#[test]
fn a_dotted_line_puts_no_position_under_another_at_the_next_layout() {
    for family in ["orgchart", "orgchart-shaded"] {
        let mut s = blank_session();
        let (first, second) = (put(&mut s, "executive", 2.0, 8.0), put(&mut s, "manager", 6.0, 8.0));
        let line = dotted(&mut s, family, first, second);
        run(&mut s, "orgchart.layout", json!({"layout": "top_to_bottom"}));
        let (a, b) = (centre(&s, first), centre(&s, second));
        assert!((a.1 - b.1).abs() < 1.0e-6, "{family}: neither is under the other: {a:?} {b:?}");
        assert_eq!(info(&mut s)["links"], 0, "{family}: a dotted line is no reporting line");
        assert_eq!(ends(&s, line), [first, second], "{family}: it stays glued");
    }
}

#[test]
fn a_dotted_line_is_no_manager_of_the_export_and_closes_no_loop() {
    let dir = Dir::new();
    let mut s = blank_session();
    let (first, second) = (put(&mut s, "executive", 2.0, 8.0), put(&mut s, "manager", 6.0, 8.0));
    let line = dotted(&mut s, "orgchart", first, second);
    let path = dir.path("people.csv");
    run(&mut s, "orgchart.export", json!({"path": path}));
    let table = diacraft_data::decode_text(&std::fs::read(&path).unwrap(), None, 1 << 20).unwrap().text.into_owned();
    let mut rows = table.lines();
    let column = rows.next().and_then(|heading| heading.split(',').position(|name| name == "Reports_To")).unwrap_or_else(|| panic!("{table}"));
    let managers: Vec<Option<&str>> = rows.map(|row| row.split(',').nth(column)).collect();
    assert_eq!(managers, [Some(""), Some("")], "nobody reports to anyone: {table}");
    // A dotted line to the second makes no loop, and the second may be the manager of the first. The dotted line stays.
    let linked = run(&mut s, "orgchart.link", json!({"id": first, "manager": second}));
    assert_eq!(linked["replaced"], json!([]), "{linked}");
    assert_eq!(ends(&s, line), [first, second], "the dotted line stays");
}

#[test]
fn a_link_to_a_new_manager_leaves_the_dotted_line_and_the_chart_reads_the_new_one_alone() {
    let mut s = blank_session();
    let boss = put(&mut s, "executive", 4.0, 9.0);
    let (other, report) = (put(&mut s, "manager", 2.0, 6.0), put(&mut s, "position", 6.0, 6.0));
    run(&mut s, "orgchart.link", json!({"id": other, "manager": boss}));
    let line = dotted(&mut s, "orgchart", other, report);
    let linked = run(&mut s, "orgchart.link", json!({"id": report, "manager": boss}));
    assert_eq!(linked["replaced"], json!([]), "{linked}");
    assert_eq!(ends(&s, line), [other, report]);
    let told = info(&mut s);
    assert_eq!((told["links"].as_u64(), told["roots"].clone()), (Some(2), json!([boss])), "{told}");
}

#[test]
fn a_style_of_the_chart_leaves_a_dotted_line_dotted() {
    let mut s = blank_session();
    let boss = put(&mut s, "executive", 4.0, 9.0);
    let report = put(&mut s, "manager", 4.0, 7.0);
    run(&mut s, "orgchart.link", json!({"id": report, "manager": boss}));
    let line = dotted(&mut s, "orgchart", boss, report);
    run(&mut s, "orgchart.change_style", json!({"style": "tide-ledger", "page": 1}));
    assert_eq!(run(&mut s, "sheet.cell", json!({"id": line, "page": 1, "cell": "LinePattern"}))["value"].as_f64(), Some(2.0));
}

#[test]
fn rotate_diagram_does_not_follow_a_dotted_line() {
    let mut s = blank_session();
    let top = put(&mut s, "executive", 2.0, 9.0);
    let (manager, report) = (put(&mut s, "manager", 6.0, 6.0), put(&mut s, "position", 6.0, 3.0));
    run(&mut s, "orgchart.link", json!({"id": report, "manager": manager}));
    dotted(&mut s, "orgchart", top, manager);
    let before = (centre(&s, manager), centre(&s, report));
    run(&mut s, "shape.rotate_diagram", json!({"how": "rotate_right", "ids": [manager], "page": 1}));
    assert_eq!((centre(&s, manager), centre(&s, report)), before, "nothing leads into the manager but the dotted line");
}
