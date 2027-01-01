//! **A lifeline and an activation grow**: the stem of a UML lifeline ends at its Extend Lifeline handle and the
//! points follow it, an activation bar's pairs follow its length, and the menu's Actor and Show Destruction draw. Every place is read from a real drop.
//!
//! Places are inches in the shape's own frame: a lifeline's head is the box from 0 up to its height and the stem hangs below 0.

use diacraft_doc::{CellAddr, Document, Owner, RawAttrs, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{Rect, Shape as _, Size};
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::Dir;

/// How far a place may be out, in inches.
const NEAR: f64 = 1.0e-3;

/// The step between two points of a lifeline and two pairs of an activation, in inches.
const STEP: f64 = 0.25;

/// The stem of a lifeline as dropped: 10.289 heads of 9 mm, in inches.
const STEM_ON_DROP: f64 = 10.289 * 9.0 / 25.4;

/// Half the side of the destruction cross, 2.5 mm, in inches.
const HALF_CROSS: f64 = 2.5 / 25.4;

/// What the handle at the stem's lower end says it does, in DiaCraft's own words.
const LIFELINE_TIP: &str = "Make the lifeline longer or shorter";

const LIFELINE: &str = "uml-sequence.lifeline";
const ACTOR: &str = "uml-sequence.actor-lifeline";
const ACTIVATION: &str = "uml-sequence.activation";

/// The `BaseID` a lifeline of 0.2.8 and 0.3.0 holds.
const WRITTEN_BY_0_3_0: &str = "{D1AC000B-0000-4000-8000-000000000014}";

/// A shown section of the shape, its box in the shape's own frame, and whether it is filled and lined.
struct Drawn {
    bounds: Rect,
    line: bool,
}

fn drawing() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    s
}

fn page_of(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().id
}

fn drop_at(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let page = page_of(s);
    let answer = run(s, "shape.drop", json!({"stencil": "uml-sequence", "master": master, "x": x, "y": y, "page": page}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// A lifeline of `master` dropped near the top of the page, with room for a stem of 6 inches under it.
fn lifeline(s: &mut Session, master: &str) -> u32 {
    drop_at(s, master, 4.0, 10.0)
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() <= NEAR, "{what}: {got}, not {want}");
}

/// The number the cell `cell` of the shape `id` holds, in inches for a length.
fn number(s: &Session, id: u32, cell: &str) -> f64 {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page_of(s)), id).unwrap();
    let res = Resolver::new(doc);
    Worked::new(doc).number_at(&res, &SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("shape {id} holds no number in {cell}"))
}

/// The points of the shape `id` as `(x, y)` in its own frame, from its own or its master's `Connection` rows.
fn points(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page_of(s)), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Connection").unwrap_or_default() {
        for row in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let at = |name: &str| worked.number_at(&res, &sheet, &CellAddr::in_row("Connection", key.ix, row.key.clone(), name));
            if let (Some(x), Some(y)) = (at("X"), at("Y")) {
                out.push((x, y));
            }
        }
    }
    out
}

/// The shown sections of the shape `id`.
fn shown(s: &Session, id: u32) -> Vec<Drawn> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page_of(s)), id).unwrap();
    let sheet = SheetRef::Shape(at);
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let (width, height) = (number(s, id, "Width"), number(s, id, "Height"));
    let mut out = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |cell: &str| worked.number_at(&res, &sheet, &CellAddr::in_section("Geometry", key.ix, cell)).unwrap_or(0.0) != 0.0;
        if flag("NoShow") {
            continue;
        }
        let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
        let (rows, _) = worked.geom_rows(&sheet, &key, &rows);
        let built = build_paths(&rows, Size::new(width, height)).unwrap_or_else(|e| panic!("a section cannot be drawn: {e}"));
        out.push(Drawn { bounds: built.stroke.bounding_box(), line: !flag("NoLine") });
    }
    out
}

/// Whether the box that is the head shows its outline.
fn head_box_shows(s: &Session, id: u32) -> bool {
    let (width, height) = (number(s, id, "Width"), number(s, id, "Height"));
    shown(s, id).iter().any(|d| {
        d.line && d.bounds.x0.abs() < NEAR && d.bounds.y0.abs() < NEAR && (d.bounds.x1 - width).abs() < NEAR && (d.bounds.y1 - height).abs() < NEAR
    })
}

/// How many shown sections stand above the box: the man's head, torso, arms and two legs.
fn figure_sections(s: &Session, id: u32) -> usize {
    let height = number(s, id, "Height");
    shown(s, id).iter().filter(|d| d.bounds.y1 > height + NEAR).count()
}

/// The lowest end of the stem, the line under the middle of the box.
fn foot(s: &Session, id: u32) -> f64 {
    let middle = number(s, id, "Width") * 0.5;
    shown(s, id)
        .iter()
        .filter(|d| d.line && (d.bounds.x0 - middle).abs() < NEAR && (d.bounds.x1 - middle).abs() < NEAR && d.bounds.y0 < -NEAR)
        .map(|d| d.bounds.y0)
        .fold(0.0, f64::min)
}

/// The shown sections that are a 5 mm square about the middle of the box at the height `at`: the two strokes of a destruction.
fn cross_strokes(s: &Session, id: u32, at: f64) -> usize {
    let middle = number(s, id, "Width") * 0.5;
    shown(s, id)
        .iter()
        .filter(|d| {
            d.line
                && (d.bounds.x0 - (middle - HALF_CROSS)).abs() < NEAR
                && (d.bounds.x1 - (middle + HALF_CROSS)).abs() < NEAR
                && (d.bounds.y0 - (at - HALF_CROSS)).abs() < NEAR
                && (d.bounds.y1 - (at + HALF_CROSS)).abs() < NEAR
        })
        .count()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The handle of the lifeline `id` as `shape.controls` lists it.
fn handle(s: &mut Session, id: u32) -> Value {
    let page = page_of(s);
    run(s, "shape.controls", json!({"id": id, "page": page}))["handles"][0].clone()
}

/// The box's lower edge, the stem's top, in page inches.
fn bottom(s: &Session, id: u32) -> f64 {
    number(s, id, "PinY") - number(s, id, "LocPinY")
}

/// Drags the handle to the height `depth` inches under the box.
fn drag_to(s: &mut Session, id: u32, depth: f64) {
    let below = bottom(s, id) - depth;
    let x = handle(s, id)["x"].as_f64().unwrap();
    let page = page_of(s);
    run(s, "shape.move_control", json!({"id": id, "page": page, "row": "Row_1", "x": x, "y": below}));
}

/// Picks the menu item `label` of the shape `id`.
fn pick(s: &mut Session, id: u32, label: &str) {
    let page = page_of(s);
    let row = menu_item(s, id, label)["row"].as_str().unwrap().to_owned();
    run(s, "shape.run_action", json!({"id": id, "page": page, "row": row}));
}

fn menu_item(s: &mut Session, id: u32, label: &str) -> Value {
    let page = page_of(s);
    let answer = run(s, "shape.actions", json!({"id": id, "page": page}));
    answer["items"].as_array().unwrap().iter().find(|i| i["label"] == label).cloned().unwrap_or_else(|| panic!("no item {label} in {answer}"))
}

/// Asserts that point `k` of the lifeline (from 1) is at depth 0.25 `k` up to `last`, and at the stem's top after it.
fn assert_points_down_to(s: &Session, id: u32, last: usize, what: &str) {
    let found = points(s, id);
    assert_eq!(found.len(), 100, "{what}: the points");
    let middle = number(s, id, "Width") * 0.5;
    for (at, (x, y)) in found.into_iter().enumerate() {
        let k = at + 1;
        let want = if k <= last { -STEP * k as f64 } else { 0.0 };
        near(x, middle, &format!("{what}: point {k} across"));
        near(y, want, &format!("{what}: point {k} down"));
    }
}

#[test]
fn a_dropped_lifeline_has_a_point_every_quarter_inch_down_to_the_stems_end() {
    let mut s = drawing();
    for master in [LIFELINE, ACTOR] {
        let id = lifeline(&mut s, master);
        near(foot(&s, id), -STEM_ON_DROP, &format!("{master}: the stem"));
        assert_points_down_to(&s, id, 14, master);
    }
}

#[test]
fn the_handle_dragged_028_up_ends_the_stem_028_higher_in_one_undo_step() {
    let mut s = drawing();
    let id = lifeline(&mut s, LIFELINE);
    let (was, steps) = (foot(&s, id), undo_steps(&s));
    drag_to(&mut s, id, STEM_ON_DROP - 0.28);
    near(foot(&s, id), was + 0.28, "the foot after the drag");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert_points_down_to(&s, id, 13, "dragged up 0.28");
    run(&mut s, "edit.undo", json!({}));
    near(foot(&s, id), was, "the foot after undo");
    assert_points_down_to(&s, id, 14, "after undo");
}

#[test]
fn the_points_stop_where_the_stem_does_with_the_handle_at_6_inches() {
    let mut s = drawing();
    let id = lifeline(&mut s, LIFELINE);
    drag_to(&mut s, id, 6.0);
    near(foot(&s, id), -6.0, "the foot");
    assert_points_down_to(&s, id, 24, "a stem of 6");
}

#[test]
fn a_handle_dragged_above_the_head_leaves_every_point_at_the_stems_top() {
    let mut s = drawing();
    let id = lifeline(&mut s, LIFELINE);
    drag_to(&mut s, id, -0.5);
    assert_points_down_to(&s, id, 0, "a handle above the head");
}

#[test]
fn the_handle_carries_the_tip_extend_lifeline() {
    let mut s = drawing();
    for master in [LIFELINE, ACTOR] {
        let id = lifeline(&mut s, master);
        assert_eq!(handle(&mut s, id)["tip"], LIFELINE_TIP, "{master}");
    }
}

#[test]
fn actor_picked_on_the_menu_shows_the_figure_and_hides_the_box() {
    let mut s = drawing();
    let id = lifeline(&mut s, LIFELINE);
    assert!(head_box_shows(&s, id) && figure_sections(&s, id) == 0, "an object lifeline is a box");
    pick(&mut s, id, "Actor");
    assert!(!head_box_shows(&s, id), "the box is hidden");
    assert_eq!(figure_sections(&s, id), 5, "the head, the torso, the arms and two legs");
    assert_eq!(menu_item(&mut s, id, "Actor")["checked"], true);
    pick(&mut s, id, "Actor");
    assert!(head_box_shows(&s, id) && figure_sections(&s, id) == 0, "picked again, it is a box again");
}

#[test]
fn actor_picked_on_an_actor_lifeline_turns_it_into_a_box() {
    let mut s = drawing();
    let id = lifeline(&mut s, ACTOR);
    assert!(!head_box_shows(&s, id) && figure_sections(&s, id) == 5, "an actor lifeline is a figure");
    pick(&mut s, id, "Actor");
    assert!(head_box_shows(&s, id) && figure_sections(&s, id) == 0, "the figure is hidden and the box shows");
}

#[test]
fn a_long_name_stays_one_line_with_the_figure_and_in_the_box_without_it() {
    let mut s = drawing();
    let id = lifeline(&mut s, LIFELINE);
    let page = page_of(&s);
    run(&mut s, "shape.set_text", json!({"id": id, "page": page, "text": "A participant with a very long name"}));
    near(number(&s, id, "TxtWidth"), number(&s, id, "Width"), "in a box the name wraps in it");
    pick(&mut s, id, "Actor");
    assert!(number(&s, id, "TxtWidth") > number(&s, id, "Width") + NEAR, "under a figure the name is one line: {}", number(&s, id, "TxtWidth"));
}

#[test]
fn show_destruction_draws_a_cross_of_5_millimetres_at_the_stems_lower_end() {
    let mut s = drawing();
    for master in [LIFELINE, ACTOR] {
        let id = lifeline(&mut s, master);
        assert_eq!(cross_strokes(&s, id, foot(&s, id)), 0, "{master}: no cross on drop");
        pick(&mut s, id, "Show Destruction");
        assert_eq!(cross_strokes(&s, id, -STEM_ON_DROP), 2, "{master}: two strokes, corner to corner");
        drag_to(&mut s, id, 6.0);
        assert_eq!(cross_strokes(&s, id, -6.0), 2, "{master}: the cross goes with the stem's end");
        pick(&mut s, id, "Show Destruction");
        assert_eq!(cross_strokes(&s, id, -6.0), 0, "{master}: picked again, it is gone");
    }
}

/// Makes the activation `id` `long` inches long, its end moved up from its begin.
fn lengthen(s: &mut Session, id: u32, long: f64) {
    let (x, y) = (number(s, id, "BeginX"), number(s, id, "BeginY"));
    let page = page_of(s);
    run(s, "connector.reconnect", json!({"page": page, "id": id, "end": "end", "target": {"x": x, "y": y + long}}));
    near(number(s, id, "Width"), long, "the bar is as long as asked");
}

/// Asserts that pair `j` (from 0) of the activation is `0.25 j` below its upper end while the bar reaches that far, else at that end.
fn assert_pairs(s: &Session, id: u32, what: &str) {
    let (long, thick) = (number(s, id, "Width"), number(s, id, "Height"));
    let found = points(s, id);
    assert_eq!(found.len(), 102, "{what}: the points");
    for (at, (x, y)) in found.into_iter().enumerate() {
        let j = at / 2;
        let below = STEP * j as f64;
        let want = if long - below >= -NEAR { long - below } else { long };
        near(x, want, &format!("{what}: pair {j} along the bar"));
        near(y, if at % 2 == 0 { 0.0 } else { thick }, &format!("{what}: pair {j} across"));
    }
}

#[test]
fn a_longer_activation_has_pairs_of_points_down_its_whole_length() {
    let mut s = drawing();
    let id = drop_at(&mut s, ACTIVATION, 4.0, 4.0);
    assert_pairs(&s, id, "on drop");
    lengthen(&mut s, id, 3.0);
    assert_pairs(&s, id, "3 inches long");
    let lowest = points(&s, id).into_iter().map(|(x, _)| x).fold(f64::INFINITY, f64::min);
    near(lowest, 0.0, "a pair at the far end of a bar of 3 inches");
    run(&mut s, "edit.undo", json!({}));
    assert_pairs(&s, id, "after undo");
}

/// A connector from point 20 of the lifeline `id` to a free place.
fn glued_to_point_20(s: &mut Session, id: u32) -> u32 {
    let page = page_of(s);
    let answer = run(s, "connector.add", json!({"page": page, "from": {"id": id, "point": 19}, "to": {"x": 6.5, "y": 3.0}}));
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn assert_begins_at_point_20(s: &Session, lifeline: u32, line: u32, what: &str) {
    near(number(s, line, "BeginX"), number(s, lifeline, "PinX"), &format!("{what}: across"));
    near(number(s, line, "BeginY"), bottom(s, lifeline) - 5.0, &format!("{what}: 5 inches down"));
}

#[test]
fn a_connector_glued_to_point_20_of_a_lifeline_6_long_is_5_inches_down_it_and_follows_it() {
    let mut s = drawing();
    let id = lifeline(&mut s, LIFELINE);
    drag_to(&mut s, id, 6.0);
    let line = glued_to_point_20(&mut s, id);
    assert_begins_at_point_20(&s, id, line, "glued");
    let page = page_of(&s);
    run(&mut s, "shape.move", json!({"page": page, "ids": [id], "dx": 1.0, "dy": -0.25}));
    assert_begins_at_point_20(&s, id, line, "after the lifeline moved");
}

/// The shapes of a drawing with a lifeline dragged 6 long with its figure and its cross, an activation 3 long and a connector on point 20: in that order.
fn grown(s: &mut Session) -> [u32; 3] {
    let id = lifeline(s, LIFELINE);
    drag_to(s, id, 6.0);
    pick(s, id, "Actor");
    pick(s, id, "Show Destruction");
    let bar = drop_at(s, ACTIVATION, 6.5, 3.0);
    lengthen(s, bar, 3.0);
    [id, bar, glued_to_point_20(s, id)]
}

/// What a grown drawing draws and holds, then what it still does: the menu items and the handle.
fn assert_grown(s: &mut Session, [id, bar, line]: [u32; 3], what: &str) {
    assert!(!head_box_shows(s, id) && figure_sections(s, id) == 5, "{what}: the figure");
    near(foot(s, id), -6.0, &format!("{what}: the stem"));
    assert_eq!(cross_strokes(s, id, -6.0), 2, "{what}: the cross");
    assert_points_down_to(s, id, 24, what);
    assert_pairs(s, bar, what);
    assert_begins_at_point_20(s, id, line, what);
    pick(s, id, "Actor");
    assert!(head_box_shows(s, id) && figure_sections(s, id) == 0, "{what}: the item still works");
    drag_to(s, id, 3.0);
    near(foot(s, id), -3.0, &format!("{what}: the handle still works"));
    assert_points_down_to(s, id, 12, &format!("{what}: after another drag"));
}

/// The ids of the shapes of page 1, in the order they are kept.
fn ids(doc: &Document) -> Vec<u32> {
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

#[test]
fn each_of_it_holds_after_a_save_and_a_reopen_in_vsdx_odg_and_diacraft() {
    for ext in ["vsdx", "odg", "diacraft"] {
        let dir = Dir::new();
        let mut s = drawing();
        grown(&mut s);
        let path = dir.path(&format!("x.{ext}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        let [id, bar, line] = <[u32; 3]>::try_from(ids(again.document().unwrap())).unwrap_or_else(|got| panic!("{ext}: three shapes, not {got:?}"));
        assert_grown(&mut again, [id, bar, line], ext);
    }
}

/// Gives the built-in master of the drawing's lifeline the identity that 0.2.8 and 0.3.0 wrote.
fn make_it_a_lifeline_of_0_3_0(s: &mut Session) {
    let edited = s.edit("An older identity", |doc| {
        for at in 0..doc.masters.len() {
            let Some(master) = doc.masters.get_mut(at) else { continue };
            if master.raw.get("BaseID").is_none() {
                continue;
            }
            let pairs = master
                .raw
                .iter()
                .map(|(name, value)| (name.to_owned(), if name == "BaseID" { WRITTEN_BY_0_3_0.to_owned() } else { value.to_owned() }));
            let raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
            std::sync::Arc::make_mut(master).raw = raw;
        }
        Ok(())
    });
    edited.unwrap_or_else(|e| panic!("the master takes the identity: {e}"));
}

#[test]
fn a_lifeline_of_0_3_0_is_still_known_and_its_menu_items_say_they_do_nothing() {
    let mut s = drawing();
    let id = lifeline(&mut s, LIFELINE);
    make_it_a_lifeline_of_0_3_0(&mut s);
    assert_eq!(handle(&mut s, id)["tip"], LIFELINE_TIP, "still a lifeline");
    for label in ["Actor", "Show Destruction"] {
        assert_eq!(menu_item(&mut s, id, label)["enabled"], false, "{label}: the old figure reads no cell of it");
    }
}
