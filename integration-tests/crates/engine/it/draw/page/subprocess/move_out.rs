//! Create from Selection: what moves to the new page and where it stands there, what stays, and what refuses.

use diacraft_engine::draw::{EndGlue, connector_info, shape_corners, shape_frame};

use super::*;
use crate::draw::shapes::edit::num;

/// The words of a refusal of one shape that is no container.
const SEVERAL: &str = "Select two or more shapes, or a container.";
/// The words of a refusal of a lane, and of a pool.
const LANE: &str = "A swimlane moves only with its whole flowchart. Select the shapes in it.";
const POOL: &str = "A pool does not go on a sub-process page. Select the shapes in it.";

/// The drawing every vector starts from: the lines of the processes are half a point thick.
pub(super) fn thin() -> Drawing {
    let mut d = drawing();
    for id in d.shapes {
        run(&mut d.s, "sheet.set_cell", json!({"id": id, "cell": "LineWeight", "formula": "0.5 pt"}));
    }
    d
}

/// Create from Selection on shapes of the first page.
pub(super) fn move_out(s: &mut Session, ids: &[u32]) -> Json {
    run(s, "process.move_to_subprocess", json!({"page": 1, "ids": ids}))
}

/// The pin of a shape, in drawing units on its page.
pub(super) fn pin(s: &Session, page: u32, id: u32) -> (f64, f64) {
    let frame = shape_frame(doc(s), page, id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    (frame.pin_x, frame.pin_y)
}

/// The box of a shape on its page: left, bottom, right, top.
pub(super) fn boxed(s: &Session, page: u32, id: u32) -> [f64; 4] {
    let corners = shape_corners(doc(s), page, id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let (xs, ys) = (corners.map(|c| c.0), corners.map(|c| c.1));
    let least = |v: [f64; 4]| v.into_iter().fold(f64::INFINITY, f64::min);
    let most = |v: [f64; 4]| v.into_iter().fold(f64::NEG_INFINITY, f64::max);
    [least(xs), least(ys), most(xs), most(ys)]
}

#[track_caller]
pub(super) fn at(got: (f64, f64), want: (f64, f64), what: &str) {
    assert!((got.0 - want.0).abs() < 1.0e-6 && (got.1 - want.1).abs() < 1.0e-6, "{what}: at {got:?}, want {want:?}");
}

/// The size of a shape that a drop of the master makes on a page like the drawing's.
pub(super) fn size_of_a_drop(master: &str) -> (f64, f64) {
    let mut other = drawing();
    let id = drop_shape(&mut other.s, master, 3.5, 4.0);
    let frame = shape_frame(doc(&other.s), 1, id).unwrap();
    (frame.width, frame.height)
}

/// The shapes that stand on a page, in drawing order.
pub(super) fn on_page(s: &Session, page: u32) -> Vec<u32> {
    doc(s).page(page).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

/// The `ID` on the new page of the shape `from`, by the list `key` of an answer.
#[track_caller]
pub(super) fn there(answer: &Json, key: &str, from: u32) -> u32 {
    let pairs = answer[key].as_array().unwrap();
    number(&pairs.iter().find(|pair| number(&pair["from"]) == from).unwrap_or_else(|| panic!("{from} is not in {key}: {answer}"))["to"])
}

/// The shapes an answer's list `key` was made from.
fn sources(answer: &Json, key: &str) -> Vec<u32> {
    answer[key].as_array().unwrap().iter().map(|pair| number(&pair["from"])).collect()
}

/// The shape the begin and the end of a connector are glued to, `None` for a free end.
fn ends(s: &Session, page: u32, id: u32) -> (Option<u32>, Option<u32>) {
    let info = connector_info(doc(s), page, id);
    (info.begin.map(EndGlue::shape), info.end.map(EndGlue::shape))
}

fn refused_words(s: &mut Session, ids: &[u32]) -> String {
    refused(s, "process.move_to_subprocess", json!({"page": 1, "ids": ids}))
}

/// What the query says of Create from Selection for `ids`.
fn can_move(s: &mut Session, ids: &[u32]) -> Json {
    answer(s, json!({"page": 1, "ids": ids}))["can"]["move"].clone()
}

#[test]
fn spp_v9_two_steps_move_to_a_page_of_their_own_and_one_stays_in_their_place() {
    let mut d = thin();
    let ([a, b, c, last], [c1, c2, c3]) = (d.shapes, d.connectors);
    let (before, held) = (steps(&d.s), snapshot(&d.s).document);
    let old = [c1, c3].map(|line| connector_info(doc(&d.s), 1, line));
    let got = move_out(&mut d.s, &[b, c]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    assert_eq!(
        (pages(&d.s), got["name"].as_str(), got["page"].as_u64()),
        (vec!["Page-1".to_owned(), "Page-2".to_owned()], Some("Page-2"), Some(1)),
        "{got}"
    );
    assert_eq!(sources(&got, "moved"), [b, c, c2], "each shape and connector moved, in drawing order: {got}");
    let [new_b, new_c, new_line] = [b, c, c2].map(|from| there(&got, "moved", from));
    assert_eq!(on_page(&d.s, target), [new_b, new_c, new_line]);
    at(pin(&d.s, target, new_b), (1.753_472_2, 9.371_527_8), "B");
    at(pin(&d.s, target, new_c), (3.753_472_2, 9.371_527_8), "C");
    assert_eq!((text(&d.s, target, new_b).as_str(), ends(&d.s, target, new_line)), ("B", (Some(new_b), Some(new_c))));
    assert_eq!(on_page(&d.s, 1), [a, last, c1, c3, id]);
    let left = shape_frame(doc(&d.s), 1, id).unwrap();
    at((left.pin_x, left.pin_y), (3.5, 8.0), "the shape left");
    at((left.width, left.height), size_of_a_drop("predefined_process"), "its size, as a drop of its master makes it");
    assert_eq!(text(&d.s, 1, id), "Page-2");
    let found = links(&mut d.s, id);
    assert_eq!((found.len(), found[0]["kind"].as_str(), found[0]["sub_address"].as_str()), (1, Some("page"), Some("Page-2")), "{found:?}");
    assert_eq!(listed(&answer(&mut d.s, json!({"page": 1}))), [(id, "page".to_owned(), json!(target))]);
    // The ends on what moved are on the whole of the shape left, and the others are as they were.
    let now = [c1, c3].map(|line| connector_info(doc(&d.s), 1, line));
    assert_eq!((now[0].begin, now[0].end), (old[0].begin, Some(EndGlue::Whole { shape: id })));
    assert_eq!((now[1].begin, now[1].end), (Some(EndGlue::Whole { shape: id }), old[1].end));
    assert_eq!(got["reglued"], json!([{"id": c1, "end": "end"}, {"id": c3, "end": "begin"}]), "{got}");
    assert_eq!([&got["stayed"], &got["copied"], &got["lanes"], &got["notes"]], [&json!([]); 4], "{got}");
    assert_eq!((steps(&d.s), next_undo(&d.s)), (before + 1, Some("Move to Sub-Process")));
    check_session(&d.s).unwrap();
    run(&mut d.s, "edit.undo", json!({}));
    assert_eq!(snapshot(&d.s).document, held, "one Undo gives back the shapes with their ids and glue, and one page");
}

#[test]
fn spp_v11_a_selected_connector_that_crosses_stays_and_a_copy_of_it_goes_along() {
    let mut d = thin();
    let ([a, b, c, _], [c1, c2, _]) = (d.shapes, d.connectors);
    let begin = (num(doc(&d.s), c1, "BeginX"), num(doc(&d.s), c1, "BeginY"));
    let point = connector_info(doc(&d.s), 1, c1).end;
    let got = move_out(&mut d.s, &[b, c, c1]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    assert_eq!((got["stayed"].clone(), sources(&got, "copied")), (json!([c1]), vec![c1]), "{got}");
    assert_eq!(sources(&got, "moved"), [b, c, c2], "{got}");
    assert_eq!(ends(&d.s, 1, c1), (Some(a), Some(id)), "it stays, glued to the shape left");
    let (copy, new_b) = (there(&got, "copied", c1), there(&got, "moved", b));
    let made = connector_info(doc(&d.s), target, copy);
    let was = |glue: Option<EndGlue>| match glue {
        Some(EndGlue::Point { index, .. }) => Some(EndGlue::Point { shape: new_b, index }),
        Some(EndGlue::Whole { .. }) => Some(EndGlue::Whole { shape: new_b }),
        None => None,
    };
    assert_eq!((made.begin, made.end), (None, was(point)), "the copy is glued to B as it was, and free at the other end");
    let cells = run(&mut d.s, "sheet.cell", json!({"page": target, "id": copy, "cell": "BeginX"}));
    let shift = pin(&d.s, target, new_b).0 - 3.5;
    let x: f64 = cells["value"].as_f64().or_else(|| cells["value"].as_str()?.parse().ok()).unwrap_or_else(|| panic!("{cells}"));
    assert!((x - begin.0 - shift).abs() < 1.0e-6, "the free end goes by the shift of the shapes: {x}, from {} by {shift}", begin.0);
    check_session(&d.s).unwrap();
}

#[test]
fn spp_v11_a_free_end_a_loop_and_a_line_glued_to_nothing() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    let free = number(&run(&mut d.s, "connector.add", json!({"from": {"id": c}, "to": {"x": 6, "y": 4}}))["id"]);
    let around = number(&run(&mut d.s, "connector.add", json!({"from": {"id": b}, "to": {"id": b}}))["id"]);
    let loose = number(&run(&mut d.s, "connector.add", json!({"from": {"x": 1, "y": 2}, "to": {"x": 3, "y": 2}}))["id"]);
    let got = move_out(&mut d.s, &[b, c]);
    let id = number(&got["id"]);
    assert_eq!(ends(&d.s, 1, free), (Some(id), None), "the connector to a free end stays: {got}");
    at((num(doc(&d.s), free, "EndX"), num(doc(&d.s), free, "EndY")), (6.0, 4.0), "its free end");
    assert!(sources(&got, "moved").contains(&around), "a connector from a shape to itself goes with it: {got}");
    assert!(on_page(&d.s, 1).contains(&loose), "a line glued to nothing stays: {got}");
    run(&mut d.s, "edit.undo", json!({}));
    let named = move_out(&mut d.s, &[b, c, loose]);
    assert!(sources(&named, "moved").contains(&loose), "and goes when it is selected: {named}");
    assert_eq!((named["stayed"].clone(), named["copied"].clone()), (json!([]), json!([])), "{named}");
    check_session(&d.s).unwrap();
}

#[test]
fn spp_v12_one_shape_and_connectors_alone_are_refused_and_a_shape_with_its_connector_is_taken() {
    let mut d = thin();
    let ([a, b, ..], [c1, c2, _]) = (d.shapes, d.connectors);
    let line = "A connector or a line has no sub-process page. Select a shape.";
    for (ids, words) in [(vec![b], SEVERAL), (vec![c1, c2], line), (vec![c1], line), (Vec::new(), "Select a shape first.")] {
        assert_eq!(refused_words(&mut d.s, &ids), words, "{ids:?}");
        assert_eq!(can_move(&mut d.s, &ids).as_str(), Some(words), "{ids:?}");
    }
    assert_eq!(can_move(&mut d.s, &[b, c1]), Json::Null);
    let got = move_out(&mut d.s, &[b, c1]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    assert_eq!(on_page(&d.s, target), [there(&got, "moved", b), there(&got, "copied", c1)], "{got}");
    at(pin(&d.s, 1, id), (3.5, 8.0), "the shape left");
    assert_eq!((ends(&d.s, 1, c1), ends(&d.s, 1, c2)), ((Some(a), Some(id)), (Some(id), Some(d.shapes[2]))));
}

#[test]
fn spp_r25_two_members_of_one_group_are_one_shape_and_a_background_page_is_refused() {
    let mut d = thin();
    let [a, b, c, _] = d.shapes;
    let group = number(&run(&mut d.s, "shape.group", json!({"ids": [a, b]}))["id"]);
    assert_eq!(refused_words(&mut d.s, &[a, b]), SEVERAL, "both stand for their group");
    let got = move_out(&mut d.s, &[a, c]);
    assert!(sources(&got, "moved").contains(&group), "the member's group goes: {got}");
    let back = page_add(&mut d.s, json!({"name": "Back", "background": true}));
    let [x, y] = [2.0, 4.0].map(|x| number(&run(&mut d.s, "shape.drop", json!({"master": "process", "page": back, "x": x, "y": 2}))["id"]));
    let params = json!({"page": back, "ids": [x, y]});
    assert_eq!(refused(&mut d.s, "process.move_to_subprocess", params), "A background page has no sub-process pages.");
}

#[test]
fn spp_v13_a_container_moves_with_what_it_holds_and_the_shape_left_takes_the_place_of_the_step() {
    let mut d = thin();
    let ([a, b, c, _], [c1, c2, _]) = (d.shapes, d.connectors);
    let k = number(&run(&mut d.s, "container.add", json!({"ids": [b, c], "heading": "Stage"}))["id"]);
    for (cell, formula) in [("LineWeight", "2 pt"), ("LinePattern", "1")] {
        run(&mut d.s, "sheet.set_cell", json!({"id": k, "cell": cell, "formula": formula}));
    }
    let old = boxed(&d.s, 1, k);
    assert_eq!(can_move(&mut d.s, &[k]), Json::Null, "a container alone is taken");
    let got = move_out(&mut d.s, &[k]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    let mut moved = sources(&got, "moved");
    moved.sort_unstable();
    let mut wanted = vec![b, c, c2, k];
    wanted.sort_unstable();
    assert_eq!(moved, wanted, "{got}");
    let new_k = there(&got, "moved", k);
    let now = boxed(&d.s, target, new_k);
    let half = 1.0 / 72.0;
    at((now[0] - half, now[3] + half), (1.25, 11.0 - 1.25), "the box of K, grown by half its line");
    let members = run(&mut d.s, "container.info", json!({"page": target, "ids": [new_k]}))["containers"][0]["members"].clone();
    assert_eq!(members, json!([b, c, c2].map(|from| there(&got, "moved", from))), "the two steps and the connector between them: {got}");
    let place = pin(&d.s, target, there(&got, "moved", b));
    at((place.0 - now[0], place.1 - now[1]), (3.5 - old[0], 8.0 - old[1]), "B in K");
    at(pin(&d.s, 1, id), (3.5, 8.0), "the shape left, at B's place and not at K's middle");
    assert_eq!(ends(&d.s, 1, c1), (Some(a), Some(id)));
    check_session(&d.s).unwrap();
}

#[test]
fn spp_v14_a_locked_layer_refuses_all_of_it_and_nothing_changes() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    let k = number(&run(&mut d.s, "container.add", json!({"ids": [b, c]}))["id"]);
    run(&mut d.s, "layer.add", json!({"name": "Fixed"}));
    run(&mut d.s, "layer.assign", json!({"ids": [c], "layers": ["Fixed"]}));
    run(&mut d.s, "layer.set", json!({"layer": "Fixed", "lock": true}));
    // Named itself, and as what a container that is named holds.
    for ids in [vec![b, c], vec![k]] {
        let words = refused_words(&mut d.s, &ids);
        assert!(words.contains(&format!("shape {c} ")) && words.contains("Fixed") && words.contains("locked"), "{ids:?}: {words}");
        assert_eq!(can_move(&mut d.s, &ids), Json::Null, "a lock is told when the command runs");
    }
    assert_eq!(pages(&d.s), ["Page-1"]);
}

#[test]
fn spp_r33_a_lock_on_a_shape_or_on_an_end_refuses_in_its_words() {
    let mut d = thin();
    let ([_, b, c, _], [_, c2, c3]) = (d.shapes, d.connectors);
    for (id, cell, words) in [(c, "LockDelete", "deletion"), (c2, "LockDelete", "deletion"), (c3, "LockBegin", "LockBegin")] {
        run(&mut d.s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": "1"}));
        let said = refused_words(&mut d.s, &[b, c]);
        assert!(said.contains("locked against") && said.contains(words), "{cell} on {id}: {said}");
        run(&mut d.s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": "0"}));
    }
    // The other end of a connector that stays is not touched, so its lock keeps nothing.
    run(&mut d.s, "sheet.set_cell", json!({"id": c3, "cell": "LockEnd", "formula": "1"}));
    move_out(&mut d.s, &[b, c]);
    run(&mut d.s, "edit.undo", json!({}));
    let k = number(&run(&mut d.s, "container.add", json!({"ids": [b, c]}))["id"]);
    run(&mut d.s, "container.lock", json!({"ids": [k], "locked": true}));
    let said = refused_words(&mut d.s, &[b, c]);
    assert!(said.contains(&format!("locked container {k}")), "{said}");
    move_out(&mut d.s, &[k]);
}

#[test]
fn spp_r28_a_connector_on_a_locked_layer_that_would_be_glued_again_refuses() {
    let mut d = thin();
    let ([_, b, c, _], [_, _, c3]) = (d.shapes, d.connectors);
    run(&mut d.s, "layer.add", json!({"name": "Flows"}));
    run(&mut d.s, "layer.assign", json!({"ids": [c3], "layers": ["Flows"]}));
    run(&mut d.s, "layer.set", json!({"layer": "Flows", "lock": true}));
    let words = refused_words(&mut d.s, &[b, c]);
    assert!(words.contains(&format!("shape {c3} ")) && words.contains("Flows"), "{words}");
}

#[test]
fn spp_v17_a_lane_and_a_pool_are_refused_when_the_command_runs_and_a_whole_flowchart_moves() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    let made = run(&mut s, "swimlane.create", json!({"x": 1.0, "y": 8.5, "length": 7.0, "thickness": 1.75, "lanes": 2, "phases": 2}));
    let part = |key: &str| number(&made[key]);
    let (frame, lanes) = (part("frame"), made["lanes"].clone());
    let (sales, stock) = (number(&lanes[0]), number(&lanes[1]));
    let [a, b, c] = [(sales, 2.5), (sales, 4.0), (stock, 6.0)].map(|(lane, x)| {
        let [_, bottom, _, top] = boxed(&s, 1, lane);
        drop_shape(&mut s, "process", x, bottom.midpoint(top))
    });
    let flows = [(a, b), (b, c)].map(|(from, to)| number(&run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"id": to}}))["id"]));
    for ids in [vec![sales], vec![number(&made["phases"][0])], vec![part("lane_list")], vec![a, sales], vec![sales, stock]] {
        assert_eq!(can_move(&mut s, &ids), Json::Null, "{ids:?}: the button is live");
        assert_eq!(refused_words(&mut s, &ids), LANE, "{ids:?}");
    }
    let [left, bottom, right, top] = boxed(&s, 1, frame);
    let old = (left.midpoint(right), bottom.midpoint(top));
    let half = if num(doc(&s), frame, "LinePattern") == 0.0 { 0.0 } else { num(doc(&s), frame, "LineWeight") / 2.0 };
    // The frame alone, and the frame selected together with its lanes and a shape in them: the whole flowchart moves.
    for ids in [vec![frame], vec![frame, sales, stock, number(&made["phases"][1]), a]] {
        let before = steps(&s);
        let got = move_out(&mut s, &ids);
        let (id, target) = (number(&got["id"]), number(&got["target"]));
        for from in [frame, sales, stock, a, b, c].into_iter().chain(flows) {
            there(&got, "moved", from);
        }
        let now = boxed(&s, target, there(&got, "moved", frame));
        at((now[0] - half, now[3] + half), (1.25, 11.0 - 1.25), "the frame, grown by half its line");
        assert_eq!(on_page(&s, 1), [id], "{got}");
        at(pin(&s, 1, id), old, "the shape left, at the frame's old middle");
        assert_eq!((got["lanes"].clone(), got["notes"].clone(), steps(&s)), (json!([]), json!([]), before + 1), "{got}");
        let there_now = run(&mut s, "swimlane.info", json!({"page": target}))["structures"].as_array().unwrap().len();
        assert_eq!(there_now, 1, "it is a flowchart there");
        check_session(&s).unwrap();
        run(&mut s, "edit.undo", json!({}));
    }
}

#[test]
fn spp_v17_a_pool_is_refused_by_itself_and_inside_what_moves() {
    let mut s = blank_session();
    let pool = drop_shape(&mut s, "bpmn.pool", 5.0, 4.0);
    let task = drop_shape(&mut s, "bpmn.task", 5.0, 4.0);
    assert_eq!(can_move(&mut s, &[pool]), Json::Null);
    for ids in [vec![pool], vec![pool, task]] {
        assert_eq!(refused_words(&mut s, &ids), POOL, "{ids:?}");
    }
    let around = number(&run(&mut s, "container.add", json!({"ids": [pool]}))["id"]);
    assert_eq!(refused_words(&mut s, &[around]), POOL, "a sub-process page holds no pool, whatever holds it here");
}

#[test]
fn spp_v31_the_page_is_last_set_up_like_the_overview_and_has_the_layers_of_what_moved() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 11, "height": 8.5}));
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    page_add(&mut s, json!({"name": "Page-2"}));
    page_add(&mut s, json!({"name": "Page-3"}));
    let back = page_add(&mut s, json!({"name": "Back", "background": true}));
    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    let [p1, p2] = [2.0, 4.0].map(|x| drop_shape(&mut s, "process", x, 4.0));
    run(&mut s, "layer.add", json!({"page": 1, "name": "Alpha"}));
    run(&mut s, "layer.add", json!({"page": 1, "name": "Beta"}));
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [p1, p2], "layers": ["Alpha"]}));
    let got = move_out(&mut s, &[p1, p2]);
    let target = number(&got["target"]);
    let names = pages(&s);
    assert_eq!(
        (names.len(), names[3].as_str(), names[4].as_str()),
        (5, got["name"].as_str().unwrap(), "Back"),
        "after the last page that is no background: {names:?}"
    );
    let (overview, made) = (run(&mut s, "page.setup", json!({"page": 1})), run(&mut s, "page.setup", json!({"page": target})));
    for held in ["width", "height", "drawing", "scale", "paper"] {
        assert_eq!(made[held], overview[held], "{held}");
    }
    assert_eq!(doc(&s).page(target).unwrap().back_page, Some(back));
    let layers = run(&mut s, "layer.list", json!({"page": target}))["layers"].clone();
    let layers: Vec<&str> = layers.as_array().unwrap().iter().map(|layer| layer["name"].as_str().unwrap()).collect();
    assert_eq!(layers, ["Alpha"], "the layer of what moved, and no other");
}

#[test]
fn spp_v32_on_a_scaled_page_the_inch_of_the_gap_follows_the_scale_and_the_quarter_does_not() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 11, "height": 8.5}));
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    let [one, two] = [3.0, 5.5].map(|x| {
        let id = drop_shape(&mut s, "process", x, 5.0);
        for (cell, formula) in [("Width", "10 in"), ("Height", "7.5 in"), ("LineWeight", "0.5 pt")] {
            run(&mut s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula}));
        }
        id
    });
    at(pin(&s, 1, one), (30.0, 50.0), "the first process");
    at(pin(&s, 1, two), (55.0, 50.0), "the second process");
    let got = move_out(&mut s, &[one, two]);
    let target = number(&got["target"]);
    at(pin(&s, target, there(&got, "moved", one)), (15.284_722_2, 70.965_277_8), "the first process");
    at(pin(&s, target, there(&got, "moved", two)), (40.284_722_2, 70.965_277_8), "the second process");
}

#[test]
fn spp_r30_a_turned_shape_counts_as_it_stands_and_a_shape_with_no_line_is_not_grown() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    run(&mut d.s, "shape.rotate", json!({"ids": [b], "by": 90}));
    for id in [b, c] {
        run(&mut d.s, "sheet.set_cell", json!({"id": id, "cell": "LinePattern", "formula": "0"}));
    }
    let got = move_out(&mut d.s, &[b, c]);
    let target = number(&got["target"]);
    let now = boxed(&d.s, target, there(&got, "moved", b));
    at((now[0], now[3]), (1.25, 9.75), "the upright box of B, turned, is the corner of the block");
}

#[test]
fn spp_v34_the_end_that_stays_keeps_its_connection_point() {
    let mut d = thin();
    let ([_, b, c, last], [_, _, c3]) = (d.shapes, d.connectors);
    let points = |s: &Session, id: u32| diacraft_engine::draw::connection_points(doc(s), 1, id);
    let right = points(&d.s, c).into_iter().max_by(|p, q| p.x.total_cmp(&q.x)).unwrap().index;
    let left = points(&d.s, last).into_iter().min_by(|p, q| p.x.total_cmp(&q.x)).unwrap().index;
    run(&mut d.s, "shape.delete", json!({"ids": [c3]}));
    let ends = json!({"from": {"id": c, "point": right}, "to": {"id": last, "point": left}});
    let line = number(&run(&mut d.s, "connector.add", ends)["id"]);
    let got = move_out(&mut d.s, &[b, c]);
    let info = connector_info(doc(&d.s), 1, line);
    let id = number(&got["id"]);
    assert_eq!((info.begin, info.end), (Some(EndGlue::Whole { shape: id }), Some(EndGlue::Point { shape: last, index: left })), "{got}");
}

#[test]
fn spp_v35_connectors_that_come_to_join_the_same_two_shapes_are_all_kept() {
    let mut d = thin();
    let ([a, b, c, _], [c1, c2, _]) = (d.shapes, d.connectors);
    let more = number(&run(&mut d.s, "connector.add", json!({"from": {"id": a}, "to": {"id": c}}))["id"]);
    let got = move_out(&mut d.s, &[b, c]);
    let id = number(&got["id"]);
    assert_eq!((ends(&d.s, 1, c1), ends(&d.s, 1, more)), ((Some(a), Some(id)), (Some(a), Some(id))), "{got}");
    assert_eq!(sources(&got, "moved"), [b, c, c2], "{got}");
    check_session(&d.s).unwrap();
}

#[test]
fn spp_r29_a_name_a_program_gives_is_used_or_refused() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    page_add(&mut d.s, json!({"name": "Taken"}));
    for name in ["page7", "taken", ""] {
        refused(&mut d.s, "process.move_to_subprocess", json!({"ids": [b, c], "name": name}));
    }
    let got = run(&mut d.s, "process.move_to_subprocess", json!({"ids": [b, c], "name": "Pick / pack"}));
    assert_eq!((got["name"].as_str(), text(&d.s, 1, number(&got["id"])).as_str()), (Some("Pick / pack"), "Pick / pack"), "{got}");
    assert_eq!(listed(&answer(&mut d.s, json!({"page": 1}))).len(), 1, "the link finds the page");
}

#[test]
fn spp_e9_both_pages_fit_themselves_when_auto_size_is_on() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    // More than the page holds under the gap: the block is taller than 9.75 in.
    let [high, far] = [10.4, 0.5].map(|y| drop_shape(&mut d.s, "process", 1.5, y));
    run(&mut d.s, "page.auto_size", json!({"on": true}));
    let got = move_out(&mut d.s, &[b, c, high, far]);
    let target = number(&got["target"]);
    let low = boxed(&d.s, target, there(&got, "moved", far))[1];
    let setup = run(&mut d.s, "page.setup", json!({"page": target}));
    assert!(low >= 0.0, "the page took in what would have passed its lower edge: {low}, {setup}");
    assert!(setup["height"].as_f64().unwrap() >= 11.0, "{setup}");
    let top = boxed(&d.s, target, there(&got, "moved", high))[3];
    let height = setup["height"].as_f64().unwrap();
    assert!((height - top - 1.25).abs() < 0.01, "it grew at the bottom, so the block is still at the top: {top} of {height}");
}

#[test]
fn spp_e6_a_moved_step_keeps_its_own_page_and_the_ids_are_not_given_again() {
    let mut d = thin();
    let [_, b, c, _] = d.shapes;
    let below = number(&create(&mut d.s, b)["target"]);
    let got = move_out(&mut d.s, &[b, c]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    assert_eq!(listed(&answer(&mut d.s, json!({"page": target}))), [(there(&got, "moved", b), "page".to_owned(), json!(below))], "{got}");
    // Undone, the shape left and the page made are gone, and their ids are not given again.
    run(&mut d.s, "edit.undo", json!({}));
    let next = drop_shape(&mut d.s, "process", 6.0, 3.0);
    assert!(next > id, "the overview gives no id twice: {next}, {id}");
    let again = page_add(&mut d.s, json!({}));
    assert_eq!(again, target, "a page takes the number of the one undone");
    let next = number(&run(&mut d.s, "shape.drop", json!({"master": "process", "page": again, "x": 6, "y": 3}))["id"]);
    assert!(got["moved"].as_array().unwrap().iter().all(|pair| number(&pair["to"]) < next), "{next}: {got}");
}
