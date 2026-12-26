//! The five finished BPMN processes beside BPMN Diagram in File > New: what `file.new` makes of each in both unit systems, held to the tables of the
//! specification (`tables`), and what happens when one cannot be made.

mod tables;

use diacraft_doc::{Document, Owner};
use diacraft_engine::draw::attached::{Side, attached_to};
use diacraft_engine::stencil::store::{self, Provider, Why, with_provider};
use diacraft_engine::{EngineError, Session, template};
use diacraft_i18n::{Catalogs, install, set_language};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use diacraft_testkit_base::parts::Part;
use serde_json::{Value as Json, json};

use super::bpmn_pool::{ids_in_order, started, strip, text_of, undo_steps};
use crate::draw::container::container::{assert_box, boxed, members};
use crate::draw::relayout::relayout::glue_of;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};
use tables::{PROCESSES, Process};

const UNITS: [&str; 2] = ["us", "metric"];

/// The left and the right edge of every pool, in inches on a US Letter page.
const POOL: (f64, f64) = (0.3, 10.7);

/// How far a corner of a flow may be from where the table has it, in inches.
const CLOSE: f64 = 0.003;

// ---- the language ---------------------------------------------------------------------------------------------------------------------------

/// The paragraph of Leave Request, as the program writes it.
const LEAVE_SHOWS: &str = "An employee fills in a leave request and sends it to the manager, then waits for whichever comes first: the answer, or the end of 3 days. \
     The manager checks the team calendar and sends an answer. When it is yes, the employee books the days off. When it is no, the request ends there. \
     When no answer comes in 3 days, the employee asks HR to decide.";

/// A new drawing of a process, with the `ID`s of its page's shapes in the drawing order: the parts of the pools, then the elements, then the flows.
struct Started {
    session: Session,
    process: &'static Process,
    /// How far right and up everything stands from its place on a US Letter page.
    shift: (f64, f64),
    parts: Vec<u32>,
    elements: Vec<u32>,
    flows: Vec<u32>,
}

impl Started {
    fn new(process: &'static Process, units: &str) -> Started {
        let session = started(process.id, units);
        let mut parts = ids_in_order(doc(&session));
        let pools: usize = process.pools.iter().map(|pool| 2 + pool.lanes.len()).sum();
        assert_eq!(parts.len(), pools + process.elements.len() + process.flows.len(), "{} ({units}): the shapes of the page", process.id);
        let flows = parts.split_off(parts.len() - process.flows.len());
        let elements = parts.split_off(parts.len() - process.elements.len());
        Started { session, process, shift: shift_of(units), parts, elements, flows }
    }

    /// The `ID`s of the lanes, through the pools from the top, as the page's order has them: each pool's frame, its list, then its lanes.
    fn lanes(&self) -> Vec<u32> {
        let mut parts = self.parts.iter().copied();
        self.process.pools.iter().flat_map(|pool| parts.by_ref().take(2 + pool.lanes.len()).skip(2).collect::<Vec<_>>()).collect()
    }
}

fn shift_of(units: &str) -> (f64, f64) {
    if units == "metric" { (9.0 / 25.4, -3.0 / 25.4) } else { (0.0, 0.0) }
}

fn process(id: &str) -> &'static Process {
    PROCESSES.iter().find(|p| p.id == id).unwrap()
}

fn master_of(d: &Document, id: u32) -> String {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let master = d.shape(&at).and_then(|shape| shape.master).and_then(|m| d.master(m));
    master.and_then(|m| m.name.as_deref()).unwrap_or_default().to_owned()
}

/// The corners of the path of the flow `id`, and whether it was edited by hand.
fn path_of(s: &mut Session, id: u32) -> (Vec<(f64, f64)>, bool) {
    let told = run(s, "connector.path", json!({ "id": id }));
    let points = told["points"].as_array().unwrap_or_else(|| panic!("flow {id} is no path of lines: {told}"));
    (points.iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect(), told["hand_edited"].as_bool().unwrap())
}

fn is_close(got: &[(f64, f64)], want: &[(f64, f64)]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a.0 - b.0).abs() < CLOSE && (a.1 - b.1).abs() < CLOSE)
}

fn ids_of(answer: &Json) -> Vec<String> {
    answer["templates"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap().to_owned()).collect()
}

// ---- the list -------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_five_processes_follow_bpmn_diagram_in_flowchart_in_both_units_and_are_found_by_their_words() {
    let mut s = Session::isolated();
    let all = run(&mut s, "template.list", json!({}));
    let ids = ids_of(&all);
    let at = ids.iter().position(|id| id == "bpmn_diagram").unwrap();
    assert_eq!(ids[at + 1..at + 6], PROCESSES.each_ref().map(|p| p.id.to_owned()), "after BPMN Diagram, in this order");
    assert_eq!(ids.len(), 101, "the templates of docs/stencils.md, these five among them");
    let blank = all["templates"][at].clone();
    for (n, process) in PROCESSES.iter().enumerate() {
        let entry = &all["templates"][at + 1 + n];
        assert_eq!((entry["name"].as_str(), entry["category"].as_str()), (Some(process.name), Some("Flowchart")));
        assert_eq!(entry["variants"], json!(["metric", "us"]), "{}", process.id);
        assert!(entry["description"].as_str().unwrap().starts_with("A BPMN process "), "{}", process.id);
        assert!(!all["featured"].as_array().unwrap().contains(&json!(process.id)), "{}: not Featured", process.id);
        assert!(template::is_bpmn(process.id), "{}", process.id);
        // The page is BPMN Diagram's in the same units, but for its name.
        for (start, plain) in entry["starts"].as_array().unwrap().iter().zip(blank["starts"].as_array().unwrap()) {
            let mut named = plain.clone();
            named["page"]["name"] = json!(process.name);
            named["pages"][0]["name"] = json!(process.name);
            assert_eq!(start, &named, "{}", process.id);
        }
    }
    assert!(template::is_bpmn("bpmn_diagram") && !template::is_bpmn("basic_flowchart") && !template::is_bpmn("bpmn"));
    assert_eq!(ids_of(&run(&mut s, "template.list", json!({ "query": "vacation" }))), ["bpmn_leave_request"]);
    let six = ids_of(&run(&mut s, "template.list", json!({ "query": "bpmn" })));
    assert!(ids[at..at + 6].iter().all(|id| six.contains(id)), "{six:?}");
    // An id or a name is taken in any case, with spaces and hyphens for underscores.
    for key in ["BPMN-Leave-Request", "leave request", "bpmn leave_request"] {
        assert_eq!(template::find(key).map(|t| t.id), Some("bpmn_leave_request"), "{key}");
    }
}

// ---- what each holds ------------------------------------------------------------------------------------------------------------------------

#[test]
fn each_process_holds_the_pools_the_elements_and_the_flows_of_its_tables_on_one_page() {
    // The structure parts, the elements, the flows and all the shapes.
    let counts = [(6, 11, 11, 28), (5, 12, 13, 30), (7, 12, 13, 32), (6, 16, 16, 38), (7, 11, 14, 32)];
    for units in UNITS {
        for (process, (parts, elements, flows, all)) in PROCESSES.iter().zip(counts) {
            let what = format!("{} ({units})", process.id);
            assert_eq!(ids_in_order(doc(&started(process.id, units))).len(), all, "{what}: the shapes of the page");
            let of = Started::new(process, units);
            assert_eq!((of.parts.len(), of.elements.len(), of.flows.len()), (parts, elements, flows), "{what}");
            let d = doc(&of.session);
            assert!(of.parts.iter().all(|id| master_of(d, *id).is_empty()), "{what}: the pools' parts are first and come from no master");
            assert_eq!(d.pages.len(), 1, "{what}");
            assert_eq!(&*d.pages.get(0).unwrap().name, process.name, "{what}: the page is named for the template");
            assert_eq!(check_session(&of.session), Ok(()), "{what}");
        }
    }
}

#[test]
fn each_pool_and_each_lane_is_where_its_table_has_it_with_its_text() {
    let strip = strip();
    for units in UNITS {
        for process in &PROCESSES {
            let of = Started::new(process, units);
            let d = doc(&of.session);
            let (dx, dy) = of.shift;
            let mut parts = of.parts.iter();
            for pool in process.pools {
                let what = format!("{} ({units}), {}", process.id, pool.name);
                let height: f64 = pool.lanes.iter().map(|(_, thickness)| thickness).sum();
                let (frame, list) = (*parts.next().unwrap(), *parts.next().unwrap());
                let (left, right, mut top) = (POOL.0 + dx, POOL.1 + dx, pool.bottom + height + dy);
                assert_box(&what, boxed(d, frame), (left, pool.bottom + dy, right, top));
                assert_box(&format!("{what}: the list"), boxed(d, list), (left + strip, pool.bottom + dy, right, top));
                assert_eq!(text_of(d, frame), pool.name, "{what}");
                for (label, thickness) in pool.lanes {
                    let lane = *parts.next().unwrap();
                    assert_box(&format!("{what}: {label}"), boxed(d, lane), (left + strip, top - thickness, right, top));
                    assert_eq!(text_of(d, lane), *label, "{what}");
                    top -= thickness;
                }
            }
        }
    }
}

#[test]
fn each_element_is_of_its_kind_and_in_its_place_its_lane_and_its_words() {
    for units in UNITS {
        for process in &PROCESSES {
            let mut of = Started::new(process, units);
            let lanes: Vec<Vec<u32>> = of.lanes().into_iter().map(|lane| members(&mut of.session, lane)).collect();
            for (n, (want, id)) in process.elements.iter().zip(of.elements.clone()).enumerate() {
                let what = format!("{} ({units}), element {}", process.id, n + 1);
                let d = doc(&of.session);
                assert_eq!((master_of(d, id).as_str(), text_of(d, id).as_str()), (want.master, want.text), "{what}");
                let [x, y, width, height] = want.place;
                let (x, y) = (x + of.shift.0, y + of.shift.1);
                assert_box(&what, boxed(d, id), (x - width / 2.0, y - height / 2.0, x + width / 2.0, y + height / 2.0));
                for (lane, held) in lanes.iter().enumerate() {
                    assert_eq!(held.contains(&id), lane == want.lane, "{what}: lane {lane} of {}", want.lane);
                }
                let fields = run(&mut of.session, "shapedata.list", json!({ "id": id, "hidden": true }))["fields"].as_array().unwrap().clone();
                for (row, value) in want.data {
                    let field = fields.iter().find(|f| f["row"] == *row).unwrap_or_else(|| panic!("{what}: no field {row}"));
                    assert_eq!(field["value"], *value, "{what}: {row}");
                }
                assert_eq!(run(&mut of.session, "shape.alt_text", json!({ "id": id }))["title"], want.title, "{what}");
            }
        }
    }
}

#[test]
fn each_flow_is_glued_at_both_ends_and_takes_the_path_of_its_table() {
    for units in UNITS {
        for process in &PROCESSES {
            let mut of = Started::new(process, units);
            for (n, (want, id)) in process.flows.iter().zip(of.flows.clone()).enumerate() {
                let what = format!("{} ({units}), flow {}", process.id, n + 1);
                let d = doc(&of.session);
                assert_eq!((master_of(d, id).as_str(), text_of(d, id).as_str()), (want.master, want.text), "{what}");
                assert_eq!(glue_of(d, id).len(), 2, "{what}: glued at both ends");
                let corners: Vec<(f64, f64)> = want.corners.iter().map(|(x, y)| (x + of.shift.0, y + of.shift.1)).collect();
                let (path, by_hand) = path_of(&mut of.session, id);
                assert!(is_close(&path, &corners), "{what}: got {path:?}, want {corners:?}");
                assert!(!by_hand, "{what}: the path is the router's own");
            }
        }
    }
    // The flow "No" of Leave Request, as the specification writes it out.
    let mut of = Started::new(process("bpmn_leave_request"), "us");
    let no = of.flows[10];
    assert_eq!(text_of(doc(&of.session), no), "No");
    assert!(is_close(&path_of(&mut of.session, no).0, &[(7.35, 4.875), (7.35, 5.6), (8.5938, 5.6)]));
}

#[test]
fn each_flow_is_in_the_lane_that_holds_both_its_elements_and_in_no_other() {
    let (mut within, mut between) = (0, 0);
    for units in UNITS {
        for process in &PROCESSES {
            let mut of = Started::new(process, units);
            let lanes: Vec<Vec<u32>> = of.lanes().into_iter().map(|lane| members(&mut of.session, lane)).collect();
            for (n, id) in of.flows.iter().enumerate() {
                let ends: Vec<u32> = glue_of(doc(&of.session), *id).into_iter().map(|(_, shape)| shape).collect();
                let of_both: Vec<bool> = lanes.iter().map(|held| ends.iter().all(|shape| held.contains(shape))).collect();
                let of_flow: Vec<bool> = lanes.iter().map(|held| held.contains(id)).collect();
                assert_eq!(of_flow, of_both, "{} ({units}), flow {}", process.id, n + 1);
                if of_both.contains(&true) { within += 1 } else { between += 1 }
            }
        }
    }
    assert!(within > 0 && between > 0, "flows of both kinds: {within} within a lane, {between} between two");
}

#[test]
fn a_metric_task_is_centred_where_the_specification_writes_it_in_millimetres() {
    let of = Started::new(process("bpmn_purchase_request"), "metric");
    let pay = of.elements[9];
    assert_eq!(text_of(doc(&of.session), pay), "Pay the invoice");
    let (left, bottom, right, top) = boxed(doc(&of.session), pay);
    let mm = [f64::midpoint(left, right), f64::midpoint(bottom, top), right - left, top - bottom].map(|inches| inches * 25.4);
    let want = [222.36, 46.53, 25.4, 22.86];
    assert!(mm.iter().zip(want).all(|(a, b)| (a - b).abs() < 1.0e-6), "{mm:?} against {want:?}");
}

#[test]
fn a_lane_moved_takes_its_elements_and_every_flow_stays_glued() {
    let mut of = Started::new(process("bpmn_purchase_request"), "us");
    let before: Vec<(f64, f64, f64, f64)> = of.elements.iter().map(|id| boxed(doc(&of.session), *id)).collect();
    let finance = of.lanes()[3];
    run(&mut of.session, "swimlane.move", json!({ "lane": finance, "to": 2 }));
    let d = doc(&of.session);
    for (number, y) in [(8, 3.55), (10, 3.55), (11, 3.55), (7, 1.85), (6, 1.85)] {
        let (_, bottom, _, top) = boxed(d, of.elements[number - 1]);
        assert!((f64::midpoint(bottom, top) - y).abs() < 1.0e-6, "element {number} is at {}, not at {y}", f64::midpoint(bottom, top));
    }
    for (was, id) in before.iter().zip(&of.elements) {
        let now = boxed(d, *id);
        assert!((now.0 - was.0).abs() < 1.0e-6 && (now.2 - was.2).abs() < 1.0e-6, "every x is as it was: {was:?}, {now:?}");
    }
    assert!(of.flows.iter().all(|id| glue_of(d, *id).len() == 2), "every flow is still glued at both ends");
}

#[test]
fn the_timer_on_the_edge_of_a_task_goes_with_it() {
    let mut of = Started::new(process("bpmn_help_desk_ticket"), "us");
    let (find, timer) = (of.elements[5], of.elements[6]);
    let d = doc(&of.session);
    let at = attached_to(d, 1, timer).expect("the timer is attached");
    assert_eq!((at.activity, at.side), (find, Side::Top));
    let (before, task) = (boxed(d, timer), boxed(d, find));
    run(&mut of.session, "shape.move", json!({ "ids": [find], "dx": 0.5, "dy": 0.0 }));
    let d = doc(&of.session);
    let now = boxed(d, timer);
    assert!((now.0 - before.0 - 0.5).abs() < 1.0e-6 && (now.1 - before.1).abs() < 1.0e-6, "{before:?} to {now:?}");
    assert!((f64::midpoint(now.1, now.3) - task.3).abs() < 1.0e-6, "still on the task's upper edge");
}

// ---- the new drawing ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_new_process_is_clean_with_nothing_to_undo_and_the_first_edit_is_the_first_step() {
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.new", json!({ "template": "bpmn_leave_request", "units": "us" }));
    assert_eq!(answer["template"], json!({ "id": "bpmn_leave_request", "name": "Leave Request", "builtin": true, "units": "us" }));
    assert_eq!((&answer["warnings"], &answer["stencils"]), (&json!([]), &json!({ "open": ["bpmn"], "ignored": 0 })));
    assert!(s.path().is_none() && !s.is_dirty(), "unsaved, untitled and clean");
    assert!(s.execute("edit.undo", &json!({})).is_err() && undo_steps(&s) == 0, "nothing to undo");
    let of = process("bpmn_leave_request");
    let ids = ids_in_order(doc(&s));
    assert_eq!(ids.len(), 38, "the process is on the page");
    let task = ids[ids.len() - of.flows.len() - of.elements.len() + 5];
    assert_eq!(text_of(doc(&s), task), "Ask HR to decide");
    let whole = doc(&s).clone();
    run(&mut s, "shape.set_text", json!({ "id": task, "text": "Ask the head of HR" }));
    assert!(s.is_dirty() && undo_steps(&s) == 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text_of(doc(&s), task), "Ask HR to decide");
    assert!(!s.is_dirty(), "clean again");
    assert_eq!(doc(&s), &whole, "the process is given back whole");
}

#[test]
fn the_accessibility_check_finds_nothing_in_a_new_process_and_its_picture_is_named_for_it() {
    let dir = Dir::new();
    for process in &PROCESSES {
        let mut of = Started::new(process, "us");
        let told = run(&mut of.session, "review.check_accessibility", json!({}));
        assert_eq!(told["findings"], json!([]), "{}", process.id);
        assert_eq!(told["shapes_checked"], json!(of.parts.len() + of.elements.len()), "{}: the pools' parts and the elements", process.id);
        let page = run(&mut of.session, "page.alt_text", json!({}));
        assert_eq!((page["title"].as_str(), page["description"].as_str()), (Some(process.name), Some(process.shows)));
        let titles: Vec<String> = of
            .parts
            .clone()
            .into_iter()
            .map(|id| run(&mut of.session, "shape.alt_text", json!({ "id": id }))["title"].as_str().unwrap().to_owned())
            .collect();
        let want: Vec<&str> =
            process.pools.iter().flat_map(|pool| ["Pool", "Lanes"].into_iter().chain(std::iter::repeat_n("Lane", pool.lanes.len()))).collect();
        assert_eq!(titles, want, "{}", process.id);
        let path = dir.path(&format!("{}.svg", process.id));
        run(&mut of.session, "file.export", json!({ "path": path }));
        let svg = String::from_utf8(dir.read(&format!("{}.svg", process.id))).unwrap();
        let first = svg.split_once("<title>").and_then(|(_, rest)| rest.split_once("</title>")).map(|(title, _)| title);
        assert_eq!(first, Some(process.name), "{}: the root's title", process.id);
    }
}

/// A process saved in each of the three formats and opened again is the same number of shapes of each kind, in the same places, with every flow glued.
fn a_process_saved_as_diacraft_vsdx_and_odg_and_opened_again_holds_the_same(part: Part) {
    let dir = Dir::new();
    let cases = PROCESSES.iter().flat_map(|process| ["diacraft", "vsdx", "odg"].map(|ext| (process, ext)));
    for (process, ext) in part.of(cases) {
        let what = format!("{}.{ext}", process.id);
        let mut of = Started::new(process, "metric");
        let path = dir.path(&what);
        run(&mut of.session, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let (was, now) = (ids_in_order(doc(&of.session)), ids_in_order(doc(&back)));
        assert_eq!(now.len(), was.len(), "{what}: the shapes");
        let texts = |s: &Session, ids: &[u32]| ids.iter().map(|id| text_of(doc(s), *id)).collect::<Vec<_>>();
        assert_eq!(texts(&back, &now), texts(&of.session, &was), "{what}: the words, in the drawing order");
        let pools = run(&mut back, "swimlane.info", json!({}))["structures"].as_array().unwrap().len();
        assert_eq!(pools, process.pools.len(), "{what}: the pools");
        let flows = &now[now.len() - process.flows.len()..];
        assert!(flows.iter().all(|id| glue_of(doc(&back), *id).len() == 2), "{what}: every flow is glued at both ends");
    }
}
diacraft_testkit_base::in_parts!(a_process_saved_as_diacraft_vsdx_and_odg_and_opened_again_holds_the_same: part_1, part_2, part_3, part_4);

// ---- when it cannot be made -------------------------------------------------------------------------------------------------------------------

#[test]
fn a_name_that_is_no_process_and_a_variant_of_one_are_refused_and_the_drawing_stays() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let before = snapshot(&s);
    for (params, words) in [
        (json!({ "template": "bpmn_leave" }), "no template `bpmn_leave`"),
        (json!({ "template": "bpmn_leave_request", "variant": "horizontal" }), "`variant` is for a built-in template that has variants"),
        (json!({ "template": "bpmn_leave_request", "wizard": { "empty": true } }), "this template has no startup wizard"),
        (json!({ "template": "bpmn_leave_request", "sample": "order_process" }), "give `sample` alone"),
    ] {
        let why = s.execute("file.new", &params).unwrap_err().to_string();
        assert!(why.contains(words), "{params}: {why}");
        assert_eq!(snapshot(&s), before, "{params}: the edit and its undo step are still there");
    }
}

#[test]
fn a_process_whose_stencil_failed_is_refused_in_words_and_one_whose_stencil_has_not_come_waits() {
    with_provider(&Provider::fetched(), || {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        let (before, open) = (snapshot(&s), s.stencils().open_builtins().to_vec());
        let ask = json!({ "template": "bpmn_leave_request", "units": "us" });
        let waits = s.execute("file.new", &ask).unwrap_err();
        assert!(matches!(&waits, EngineError::NotLoaded { cmd, stencil, .. } if cmd == "file.new" && stencil == "bpmn"), "{waits:?}");
        assert_eq!(snapshot(&s), before);
        store::fail("bpmn", Why::Server(404));
        let refused = s.execute("file.new", &ask).unwrap_err();
        assert!(matches!(&refused, EngineError::StencilUnavailable { stencil, .. } if stencil == "bpmn"), "{refused:?}");
        let words = "the template `bpmn_leave_request` was not made: BPMN Shapes could not be loaded: the server answered 404.";
        assert!(refused.to_string().ends_with(words), "{refused}");
        assert_eq!((snapshot(&s), s.stencils().open_builtins().to_vec()), (before, open), "the drawing on view, its history and its stencils stay");
    });
}

/// Installs the made language `de` with a row for each context, English text and translation, for this test's process.
fn german(rows: &[(&str, &str, &str)]) -> &'static Catalogs {
    let text: String = rows.iter().map(|(context, english, translation)| format!("{context}\t{english}\t{translation}\n")).collect();
    install(Catalogs::from_owned("de", &text))
}

/// The texts of the shapes of the first page, in the drawing order.
fn texts_of(s: &Session) -> Vec<String> {
    ids_in_order(doc(s)).iter().map(|id| text_of(doc(s), *id)).collect()
}

fn holds(s: &Session, text: &str) -> bool {
    texts_of(s).iter().any(|held| held == text)
}

#[test]
fn a_process_takes_the_language_asked_for_and_english_where_a_catalog_has_no_row_and_without_one() {
    let catalogs = german(&[("template.bpmn_leave_request", "Send the request", "Den Antrag senden")]);
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "bpmn_leave_request", "units": "us", "language": "de" }));
    assert!(holds(&s, "Den Antrag senden") && !holds(&s, "Send the request"), "{:?}", texts_of(&s));
    assert!(holds(&s, "Send the answer") && holds(&s, "Yes"), "no row, so English: {:?}", texts_of(&s));
    // With no `language`, English whatever the window shows.
    set_language(catalogs.lang("de").unwrap());
    let answer = run(&mut s, "file.new", json!({ "template": "bpmn_leave_request", "units": "us" }));
    assert!(holds(&s, "Send the request") && !holds(&s, "Den Antrag senden"), "{:?}", texts_of(&s));
    assert!(answer["template"].get("shown").is_none(), "{answer}");
}

#[test]
fn the_pools_the_lanes_the_flows_and_the_page_take_the_rows_of_their_own_template() {
    german(&[
        ("template.bpmn_leave_request", "Leave Request", "Urlaubsantrag"),
        ("template.bpmn_leave_request", "Employee", "Mitarbeiter"),
        ("template.bpmn_leave_request", "Yes", "Ja"),
        ("template.bpmn_leave_request", LEAVE_SHOWS, "Was die Zeichnung zeigt."),
        ("template.bpmn_purchase_request", "Manager", "Leitung"),
    ]);
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.new", json!({ "template": "bpmn_leave_request", "units": "us", "language": "de" }));
    let frames = texts_of(&s);
    assert_eq!(frames[0], "Mitarbeiter", "the first pool");
    assert!(holds(&s, "Manager"), "the row of another starter is not taken: {frames:?}");
    assert!(holds(&s, "Ja") && !holds(&s, "Yes"), "{frames:?}");
    let page = doc(&s).pages.get(0).unwrap().name.to_string();
    let told = run(&mut s, "page.alt_text", json!({}));
    assert_eq!(page, "Urlaubsantrag");
    assert_eq!((told["title"].as_str(), told["description"].as_str()), (Some("Urlaubsantrag"), Some("Was die Zeichnung zeigt.")));
    assert_eq!((&answer["template"]["name"], &answer["template"]["shown"]), (&json!("Leave Request"), &json!("Urlaubsantrag")));
    // A lane of the other starter.
    run(&mut s, "file.new", json!({ "template": "bpmn_purchase_request", "units": "us", "language": "de" }));
    assert!(holds(&s, "Leitung") && !holds(&s, "Manager"), "{:?}", texts_of(&s));
}

#[test]
fn a_name_too_long_for_a_page_name_leaves_the_page_in_english() {
    let long = "Antrag auf Erholungsurlaub und Freistellung";
    german(&[("template.bpmn_leave_request", "Leave Request", long)]);
    let mut s = Session::isolated();
    let answer = run(&mut s, "file.new", json!({ "template": "bpmn_leave_request", "units": "us", "language": "de" }));
    assert_eq!(&*doc(&s).pages.get(0).unwrap().name, "Leave Request");
    assert_eq!(answer["template"]["shown"], long);
    assert_eq!(run(&mut s, "page.alt_text", json!({}))["title"], long);
}

#[test]
fn a_cross_functional_variant_takes_its_lane_and_phase_titles_in_the_language() {
    german(&[
        ("template.cross_functional_flowchart", "Customer", "Kunde"),
        ("template.cross_functional_flowchart", "Handling", "Bearbeitung"),
        ("template.cross_functional_flowchart", "Report a problem", "Problem melden"),
    ]);
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "template": "cross_functional_flowchart", "variant": "horizontal", "language": "de" }));
    assert!(holds(&s, "Kunde") && holds(&s, "Bearbeitung"), "{:?}", texts_of(&s));
    assert!(holds(&s, "Service desk"), "no row, so English");
    // The sample's own words stay English.
    assert!(holds(&s, "Report a problem") && !holds(&s, "Problem melden"), "{:?}", texts_of(&s));
}

#[test]
fn a_language_the_window_does_not_offer_is_refused_in_words_that_list_the_codes() {
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let before = snapshot(&s);
    for (command, params) in [
        ("file.new", json!({ "template": "bpmn_leave_request", "language": "xx" })),
        ("file.new", json!({ "language": "xx" })),
        ("file.new", json!({ "template": "bpmn_leave_request", "language": "pseudo" })),
        ("template.list", json!({ "language": "xx" })),
        ("document.inspect", json!({ "language": "xx" })),
    ] {
        let refused = s.execute(command, &params).unwrap_err();
        assert!(matches!(&refused, EngineError::BadParams { cmd, .. } if cmd == command), "{refused:?}");
        let words = refused.to_string();
        for code in ["en, da", "de", "pt-br"] {
            assert!(words.contains(code), "{params}: {words}");
        }
        assert_eq!(snapshot(&s), before, "{params}");
    }
}

#[test]
fn the_list_of_templates_adds_the_shown_name_in_a_language_and_the_search_finds_both() {
    german(&[
        ("template", "Basic Flowchart", "Einfaches Flussdiagramm"),
        ("template", "Horizontal Cross-Functional Flowchart", "Funktionsübergreifend quer"),
        ("template.bpmn_leave_request", "Leave Request", "Urlaubsantrag"),
    ]);
    let mut s = Session::isolated();
    let listed = run(&mut s, "template.list", json!({ "language": "de" }));
    let of = |id: &str| listed["templates"].as_array().unwrap().iter().find(|t| t["id"] == id).unwrap().clone();
    let flowchart = of("basic_flowchart");
    assert_eq!((&flowchart["name"], &flowchart["shown"]), (&json!("Basic Flowchart"), &json!("Einfaches Flussdiagramm")));
    assert_eq!(of("bpmn_leave_request")["shown"], "Urlaubsantrag");
    assert_eq!(of("bpmn_diagram")["shown"], "BPMN Diagram", "no row, so English");
    let choices = of("cross_functional_flowchart")["variant_choices"].as_array().unwrap().clone();
    assert_eq!((&choices[1]["name"], &choices[1]["shown"]), (&json!("Horizontal Cross-Functional Flowchart"), &json!("Funktionsübergreifend quer")));
    let plain = run(&mut s, "template.list", json!({}));
    assert!(plain["templates"].as_array().unwrap().iter().all(|t| t.get("shown").is_none()));
    let found = |s: &mut Session, query: &str, language: Option<&str>| {
        let mut params = json!({ "query": query });
        if let Some(code) = language {
            params["language"] = json!(code);
        }
        ids_of(&run(s, "template.list", params))
    };
    assert_eq!(found(&mut s, "urlaub", Some("de")), ["bpmn_leave_request"]);
    assert_eq!(found(&mut s, "leave request", Some("de")), ["bpmn_leave_request"], "the English name is found too");
    assert_eq!(found(&mut s, "urlaub", None), Vec::<String>::new());
}

#[test]
fn a_drawing_that_says_its_template_gives_the_name_in_the_language_asked_for() {
    german(&[("template", "Basic Flowchart", "Einfaches Flussdiagramm")]);
    let dir = Dir::new();
    let app = "<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"><Template>NEW_BASFLO_U.vstx</Template></Properties>";
    let file = dir.write("drawing.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "Drawing")).app(app).build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": file }));
    assert_eq!(run(&mut s, "document.inspect", json!({}))["source_template"], json!({ "id": "basic_flowchart", "units": "us" }));
    assert_eq!(
        run(&mut s, "document.inspect", json!({ "language": "de" }))["source_template"],
        json!({ "id": "basic_flowchart", "units": "us", "name": "Basic Flowchart", "shown": "Einfaches Flussdiagramm" })
    );
}
