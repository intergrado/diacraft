//! The multi-instance mark of a lane of a BPMN pool (vectors): three upright bars at the bottom middle of the lane's body, which
//! follow the lane's `Prop.BpmnMultiInstance` however it was set, in every way a lane is made, sized, turned, saved and exported.

use std::sync::Arc;

use diacraft_doc::{Document, Owner, Resolver, SectionKey, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::units_per_inch;
use serde_json::{Value as Json, json};

use crate::draw::container::container::{boxed, members};
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::container::lanes::swimlane_cells::opened;
use crate::draw::shapes::edit::{doc, id_of, num};
use crate::support::odg_build::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The strip of a pool's lane, and the size of the pool a drop makes, in inches.
const STRIP: f64 = 0.5;
const POOL_WIDTH: f64 = 7.2677;
/// The mark, in inches of the paper: its box, a bar, the clear gap between two of them, and the room under it.
const MARK: (f64, f64) = (0.15, 0.25);
const BAR: f64 = 0.03;
const ABOVE: f64 = 0.02;

/// The most points of a section that is no mark: the box of a lane, back at its start.
const BOX_POINTS: usize = 5;

type Box4 = (f64, f64, f64, f64);

// ---- helpers ------------------------------------------------------------------------------------------------------------------------------------------------

fn id(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap()).unwrap()
}

/// A page with a dropped pool, its middle at (`x`, `y`). → the session, the frame and the lane.
fn pool_on(mut s: Session, (x, y): (f64, f64)) -> (Session, u32, u32) {
    let frame = id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.pool", "page": 1, "x": x, "y": y, "snap": false})));
    let lane = lanes(&mut s)[0];
    (s, frame, lane)
}

fn pool() -> (Session, u32, u32) {
    pool_on(blank_session(), (5.0, 5.0))
}

/// The lanes of the page's structure, the first one first.
fn lanes(s: &mut Session) -> Vec<u32> {
    structure(s)["lanes"].as_array().unwrap().iter().map(|lane| id(&lane["id"])).collect()
}

/// Chooses Multi-Instance on the menu of `lane`. → the answer.
fn choose(s: &mut Session, lane: u32) -> Json {
    run(s, "shape.run_action", json!({"id": lane, "row": "Row_1"}))
}

fn set_row(s: &mut Session, lane: u32, on: bool) {
    run(s, "shapedata.set", json!({"id": lane, "row": "BpmnMultiInstance", "value": on}));
}

/// Whether the lane's row says it stands for two or more.
fn row(s: &mut Session, lane: u32) -> bool {
    let cell = run(s, "sheet.cell", json!({"page": 1, "id": lane, "cell": "Prop.BpmnMultiInstance"}));
    cell["value"].as_bool().unwrap_or_else(|| cell["value"].as_f64().is_some_and(|n| n != 0.0))
}

/// The items of the menu of the shape, by what they show: (label, ticked).
fn items(s: &mut Session, shape: u32) -> Vec<(String, bool)> {
    let answer = run(s, "shape.actions", json!({"id": shape}));
    answer["items"].as_array().unwrap().iter().map(|i| (i["label"].as_str().unwrap().to_owned(), i["checked"].as_bool().unwrap())).collect()
}

fn shape_of(d: &Document, id: u32) -> Shape {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().as_ref().clone()
}

/// The bars the shape `id` shows, each as the box of what its strokes cover, in the shape's own frame: a run of each section that is shown and is not filled, half a line round its points. The box of the
/// lane, which no theme fills, is no bar.
pub(crate) fn bars(d: &Document, id: u32) -> Vec<Box4> {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    let res = Resolver::new(d);
    let half = num(d, id, "LineWeight") * units_per_inch(d, 1) / 2.0;
    let mut out: Vec<Box4> = Vec::new();
    for key in res.effective_sections(&sheet, "Geometry").unwrap() {
        let flag = |name: &str| {
            let addr = diacraft_doc::CellAddr { section: Some(key.clone()), row: None, cell: diacraft_doc::CellName::new(name) };
            res.resolve(&sheet, &addr).and_then(|f| f.value.cell?.value.as_ref()?.number()).is_some_and(|n| n != 0.0)
        };
        if flag("NoShow") || !flag("NoFill") {
            continue;
        }
        let rows = res.effective_rows(&sheet, &key).unwrap();
        if rows.len() <= BOX_POINTS {
            continue;
        }
        for row in rows {
            let at =
                |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap();
            let (x, y) = (at("X"), at("Y"));
            if row.row_type.as_deref() == Some("MoveTo") {
                out.push((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY));
            }
            let bar = out.last_mut().unwrap();
            *bar = (bar.0.min(x - half), bar.1.min(y - half), bar.2.max(x + half), bar.3.max(y + half));
        }
    }
    out
}

/// The three bars of a body whose middle is at `middle` and whose lower side is at `bottom`, `k` drawing units to a paper inch.
fn wanted(middle: f64, bottom: f64, k: f64) -> Vec<Box4> {
    let low = bottom + ABOVE * k;
    [-1.0, 0.0, 1.0]
        .map(|n| {
            let left = middle + (n * 2.0 * BAR - BAR / 2.0) * k;
            (left, low, left + BAR * k, low + MARK.1 * k)
        })
        .to_vec()
}

#[track_caller]
fn assert_bars(what: &str, got: &[Box4], want: &[Box4]) {
    let near = |a: &Box4, b: &Box4| [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)].iter().all(|(a, b)| (a - b).abs() < 1.0e-6);
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| near(a, b)), "{what}: got {got:?}, want {want:?}");
}

/// The bars of a lane that lies across the page, its strip on the left.
fn across(d: &Document, lane: u32) -> Vec<Box4> {
    wanted((STRIP + num(d, lane, "Width")) / 2.0, 0.0, 1.0)
}

/// The page exported as SVG text.
fn svg(s: &mut Session) -> String {
    let dir = Dir::new();
    let path = dir.path("page.svg");
    run(s, "file.export", json!({"path": path, "page": 1}));
    std::fs::read_to_string(&path).unwrap()
}

/// How many bars the SVG draws. The outline of a lane and its bars are stroked as one path, in which a bar is an open run of four strokes, one after the other: eight points.
fn bars_in_svg(text: &str) -> usize {
    let paths = text.split("<path ").skip(1).map(|rest| rest.split("/>").next().unwrap());
    let is_bar = |run: &&str| run.matches('L').count() == 7 && !run.contains(['C', 'Q', 'Z']);
    let bars_of = |path: &str| {
        path.split(" d=\"").nth(1).or_else(|| path.strip_prefix("d=\"")).map_or(0, |d| d.split('"').next().unwrap().split('M').filter(is_bar).count())
    };
    paths.filter(|path| path.contains("stroke=\"") && !path.contains("stroke=\"none\"")).map(bars_of).sum()
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The drawing of `s` with each lane as a drawing of an earlier release holds it: a lane whose row is as it is, and no mark, no tick and no spoken word.
fn without_marks(s: &Session) -> Document {
    let mut d = doc(s).clone();
    let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
    for at in 0..page.shapes.len() {
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
        if sheet.section(&SectionKey::new("Property", None)).is_none_or(|p| p.rows.iter().all(|r| r.name.as_deref() != Some("BpmnMultiInstance"))) {
            continue;
        }
        sheet.remove_sections(|section| section.name.as_str() == "Geometry" && section.rows.len() > BOX_POINTS);
        for section in sheet.sections.iter_mut() {
            let section = Arc::make_mut(section);
            match section.name.as_str() {
                "User" => section.retain_rows(|row| row.name.as_deref() != Some("visAltDescription")),
                "Actions" => section.rows.iter_mut().for_each(|row| {
                    Arc::make_mut(row).cells.remove("Checked");
                }),
                _ => {}
            }
        }
    }
    d
}

// ---- the item -----------------------------------------------------------------------------------------------------------------------------------------------

/// The item writes the row, ticks itself and draws the mark, in one step; chosen again, it leaves the lane as it was. The frame has no such item.
#[test]
fn multi_instance_on_a_dropped_pools_lane_draws_three_bars_and_takes_them_away_again() {
    let (mut s, frame, lane) = pool();
    let bare = shape_of(doc(&s), lane);
    assert_bars("a new lane", &bars(doc(&s), lane), &[]);
    let steps = snapshot(&s).undo_steps;

    let answer = choose(&mut s, lane);
    assert_eq!((&answer["effect"], &answer["changed"]), (&json!("toggle"), &json!(true)), "{answer}");
    assert!(row(&mut s, lane), "the row is true");
    assert_eq!(items(&mut s, lane), [("Multi-Instance".to_owned(), true)]);
    let middle = STRIP + (POOL_WIDTH - 2.0 * STRIP) / 2.0;
    let got = bars(doc(&s), lane);
    assert_bars("the mark", &got, &wanted(middle, 0.0, 1.0));
    assert!((got[2].2 - got[0].0 - MARK.0).abs() < 1.0e-6, "the three bars and the two gaps are {} in wide: {got:?}", MARK.0);
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Shape Action")));
    assert_eq!(check_session(&s), Ok(()));

    let answer = choose(&mut s, lane);
    assert_eq!(answer["changed"], json!(true), "{answer}");
    assert!(!row(&mut s, lane), "the row is false");
    assert_eq!(items(&mut s, lane), [("Multi-Instance".to_owned(), false)]);
    assert_eq!(shape_of(doc(&s), lane), bare, "the lane is the one it was");
    assert!(items(&mut s, frame).iter().all(|(label, _)| label != "Multi-Instance"), "the frame has no such item");
}

/// The strokes of a bar lie so close that the bar is solid with the line a pool's lane has.
#[test]
fn a_bar_is_solid() {
    let (mut s, _, lane) = pool();
    choose(&mut s, lane);
    let d = doc(&s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), lane).unwrap());
    let res = Resolver::new(d);
    let mark = res.effective_sections(&sheet, "Geometry").unwrap().last().unwrap().clone();
    let rows = res.effective_rows(&sheet, &mark).unwrap();
    let mut xs: Vec<f64> = rows
        .iter()
        .map(|row| row.cells.iter().find(|(n, _)| n.as_str() == "X").and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap())
        .collect();
    xs.sort_by(f64::total_cmp);
    let line = num(d, lane, "LineWeight");
    let steps: Vec<f64> = xs.windows(2).map(|pair| pair[1] - pair[0]).filter(|step| *step > 1.0e-9).collect();
    let gaps = steps.iter().filter(|step| **step > line).count();
    assert_eq!(gaps, 2, "only the two gaps between the bars are wider than the line of {line}: {steps:?}");
}

/// The row of a lane set by the Shape Data command draws the mark too; a lane made thicker keeps its mark the same way above its new edge; the picture shows six bars.
#[test]
fn a_second_lane_marked_by_its_shape_data_and_the_first_made_thicker_show_six_bars() {
    let (mut s, _, lower) = pool();
    choose(&mut s, lower);
    let upper = id(&run(&mut s, "swimlane.insert", json!({"lane": lower, "where": "before"}))["id"]);
    assert_bars("a lane that was added", &bars(doc(&s), upper), &[]);
    assert_eq!(bars_in_svg(&svg(&mut s)), 3);
    set_row(&mut s, upper, true);
    for lane in [upper, lower] {
        assert_bars("each lane", &bars(doc(&s), lane), &across(doc(&s), lane));
    }
    let before = boxed(doc(&s), lower);
    run(&mut s, "swimlane.resize", json!({"id": lower, "size": before.3 - before.1 + 0.5}));
    let after = boxed(doc(&s), lower);
    assert!((after.1 - (before.1 - 0.5)).abs() < 1.0e-6, "the lower edge went down half an inch: {before:?} {after:?}");
    assert_bars("the lane made thicker", &bars(doc(&s), lower), &across(doc(&s), lower));
    assert_eq!(bars_in_svg(&svg(&mut s)), 6);
}

/// A body too low for the mark shows none and keeps the row; as high as it was, it shows the mark again. A body too narrow shows none either.
#[test]
fn a_small_body_shows_no_mark_and_keeps_the_row() {
    let (mut s, _, lane) = pool();
    choose(&mut s, lane);
    let set =
        |s: &mut Session, cell: &str, inches: f64| run(s, "sheet.set_cell", json!({"id": lane, "cell": cell, "formula": format!("{inches} in")}));
    for (cell, small, large) in [("Height", 0.3, 1.0), ("Width", STRIP + 0.19, 3.0)] {
        set(&mut s, cell, small);
        assert_bars("a small body", &bars(doc(&s), lane), &[]);
        assert!(row(&mut s, lane), "the row is still true");
        assert_eq!(items(&mut s, lane), [("Multi-Instance".to_owned(), true)]);
        set(&mut s, cell, large);
        assert_bars("a body that holds it", &bars(doc(&s), lane), &across(doc(&s), lane));
    }
}

/// A lane of the pool made by a drop of the Lane, by an insert before and after, and the first one: the item works on each, and marks no other.
#[test]
fn the_item_works_on_every_lane_a_pool_gets() {
    let (mut s, _, first) = pool();
    choose(&mut s, first);
    let before = id(&run(&mut s, "swimlane.insert", json!({"lane": first, "where": "before"}))["id"]);
    let after = id(&run(&mut s, "swimlane.insert", json!({"lane": first, "where": "after"}))["id"]);
    let at = boxed(doc(&s), after);
    let dropped =
        id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.lane", "page": 1, "x": (at.0 + at.2) / 2.0, "y": at.1 + 0.1, "snap": false})));
    assert_eq!(lanes(&mut s), [before, first, after, dropped]);
    let marked = |s: &Session| [before, first, after, dropped].map(|lane| bars(doc(s), lane).len());
    assert_eq!(marked(&s), [0, 3, 0, 0], "the lane that was marked keeps its mark");
    for (lane, want) in [(before, [3, 3, 0, 0]), (after, [3, 3, 3, 0]), (dropped, [3, 3, 3, 3])] {
        choose(&mut s, lane);
        assert_eq!(marked(&s), want);
        assert_bars("the mark", &bars(doc(&s), lane), &across(doc(&s), lane));
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The Lane dropped alone, an instance of its master: the mark is in the middle of its whole width.
#[test]
fn a_lane_dropped_alone_shows_the_mark() {
    for k in [1.0, 2.0] {
        let mut s = blank_session();
        if k > 1.0 {
            run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": k}));
        }
        let lane = id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.lane", "page": 1, "x": 5.0, "y": 4.0, "snap": false})));
        assert!(doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), lane).unwrap()).unwrap().master.is_some());
        assert_bars("before", &bars(doc(&s), lane), &[]);
        choose(&mut s, lane);
        let middle = num(doc(&s), lane, "Width") / 2.0;
        let got = bars(doc(&s), lane);
        assert_eq!(got.len(), 3, "at {k} to 1: {got:?}");
        for (bar, want) in got.iter().zip(wanted(middle, 0.0, k)) {
            // The line of the master is the page's, so a bar is as wide as its strokes and that line make it.
            assert!(((bar.0 + bar.2) - (want.0 + want.2)).abs() < 1.0e-6, "at {k} to 1, the middle of a bar: {bar:?}, want {want:?}");
            assert!(((bar.1 + bar.3) - (want.1 + want.3)).abs() < 1.0e-6, "at {k} to 1, the height of a bar: {bar:?}, want {want:?}");
        }
        choose(&mut s, lane);
        assert_bars("again", &bars(doc(&s), lane), &[]);
    }
}

// ---- where the mark stands ----------------------------------------------------------------------------------------------------------------------------------

/// In a pool of upright lanes the bars stand upright too, at the bottom middle of the body, under the title.
#[test]
fn in_a_pool_of_upright_lanes_the_bars_stand_upright_at_the_bottom_middle() {
    let (mut s, frame, lane) = pool();
    run(&mut s, "swimlane.insert", json!({"lane": lane}));
    choose(&mut s, lane);
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "vertical"}));
    let upright = |d: &Document, lane: u32| wanted(num(d, lane, "Width") / 2.0, 0.0, 1.0);
    assert_bars("a marked lane turned", &bars(doc(&s), lane), &upright(doc(&s), lane));
    let second = lanes(&mut s)[1];
    choose(&mut s, second);
    assert_bars("an upright lane marked", &bars(doc(&s), second), &upright(doc(&s), second));
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "horizontal"}));
    for lane in [lane, second] {
        assert_bars("turned back", &bars(doc(&s), lane), &across(doc(&s), lane));
    }
}

/// The size is the paper's, on a page that has a drawing scale and on one that is given another.
#[test]
fn on_a_page_with_a_drawing_scale_the_mark_is_as_large_on_paper() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 2.0}));
    let (mut s, _, lane) = pool_on(s, (5.0, 5.0));
    choose(&mut s, lane);
    let middle = |d: &Document| (num(d, lane, "Width") + num(d, lane, "TxtHeight")) / 2.0;
    assert_bars("at 1 to 2", &bars(doc(&s), lane), &wanted(middle(doc(&s)), 0.0, 2.0));
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 3.0}));
    assert_bars("at 1 to 3", &bars(doc(&s), lane), &wanted(middle(doc(&s)), 0.0, 3.0));
}

/// A marked lane of a pool of one, turned upright, keeps upright strokes in a box of 0.15 x 0.25 in, above its lower edge and in the middle of its width, however wide it is made.
#[test]
fn a_marked_lane_turned_upright_and_made_wider_keeps_an_upright_mark_above_its_edge() {
    let (mut s, frame, lane) = pool();
    choose(&mut s, lane);
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "vertical"}));
    assert!(row(&mut s, lane), "the row is true still");
    for width in [1.25, 2.25] {
        if width > 1.25 {
            run(&mut s, "swimlane.resize", json!({"id": lane, "size": width}));
        }
        assert!((num(doc(&s), lane, "Width") - width).abs() < 1.0e-6, "the lane is {width} in wide");
        assert_bars("an upright mark", &bars(doc(&s), lane), &wanted(width / 2.0, 0.0, 1.0));
    }
}

/// On a page at 1 to 10 the mark is as large on paper as on an unscaled page, so ten times as large in the drawing.
#[test]
fn on_a_page_at_one_to_ten_the_mark_is_as_large_on_paper_and_as_far_above_the_edge() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({"page": 1, "paper": 1.0, "drawing": 10.0}));
    let (mut s, _, lane) = pool_on(s, (40.0, 50.0));
    choose(&mut s, lane);
    // The strip that the mark was drawn beside: the text block of a heading is a share of the width that is set here.
    let strip = num(doc(&s), lane, "TxtHeight");
    for (cell, formula) in [("Width", "60 in"), ("Height", "12.5 in")] {
        run(&mut s, "sheet.set_cell", json!({"id": lane, "cell": cell, "formula": formula}));
    }
    let d = doc(&s);
    let (width, height) = (num(d, lane, "Width"), num(d, lane, "Height"));
    assert!((width - 60.0).abs() < 1.0e-6 && (height - 12.5).abs() < 1.0e-6, "the lane is {width} by {height} in of the drawing");
    let got = bars(d, lane);
    assert_bars("at 1 to 10", &got, &wanted((width + strip) / 2.0, 0.0, 10.0));
    assert!((got[2].2 - got[0].0 - 1.5).abs() < 1.0e-6, "the box is 1.5 in of the drawing wide: {got:?}");
    assert!((got[0].1 - 0.2).abs() < 1.0e-6 && (got[0].3 - got[0].1 - 2.5).abs() < 1.0e-6, "0.2 in up and 2.5 in high: {got:?}");
}

/// The mark is part of the lane's own figure and no member: the structure is the one it was, and a pool that moves takes it along.
#[test]
fn the_mark_is_no_member_and_moves_with_the_pool() {
    let (mut s, frame, lane) = pool();
    let task = id_of(&run(&mut s, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 4.0, "y": 5.0, "snap": false})));
    let told = |s: &mut Session| (structure(s), members(s, lane), doc(s).pages.get(0).unwrap().shapes.len());
    let before = told(&mut s);
    assert_eq!(before.1, [task]);
    choose(&mut s, lane);
    assert_eq!(told(&mut s), before, "the same lanes and members, and no shape more");
    let (at, drawn) = (boxed(doc(&s), lane), bars(doc(&s), lane));
    run(&mut s, "shape.move", json!({"ids": [frame], "dx": 0.5, "dy": -1.0}));
    let moved = boxed(doc(&s), lane);
    assert!((moved.0 - at.0 - 0.5).abs() < 1.0e-6 && (moved.1 - at.1 + 1.0).abs() < 1.0e-6, "the lane moved: {at:?} {moved:?}");
    assert_bars("in the lane's own frame", &bars(doc(&s), lane), &drawn);
    assert_eq!(bars_in_svg(&svg(&mut s)), 3);
}

// ---- however the row was set --------------------------------------------------------------------------------------------------------------------------------

/// A value typed in the ShapeSheet draws the mark; so does a formula, and the mark goes on following what the formula reads.
#[test]
fn a_shapesheet_edit_and_a_formula_draw_the_mark() {
    let (mut s, _, lane) = pool();
    let set = |s: &mut Session, cell: &str, formula: &str| run(s, "sheet.set_cell", json!({"id": lane, "cell": cell, "formula": formula}));
    for (formula, shown) in [("TRUE", 3), ("FALSE", 0), ("1", 3), ("0", 0), ("Prop.BPMNPoolMainPool", 0)] {
        set(&mut s, "Prop.BpmnMultiInstance", formula);
        assert_eq!(bars(doc(&s), lane).len(), shown, "{formula}");
    }
    set(&mut s, "Prop.BPMNPoolMainPool", "TRUE");
    assert_bars("the row the formula reads", &bars(doc(&s), lane), &across(doc(&s), lane));
    set(&mut s, "Prop.BPMNPoolMainPool", "FALSE");
    assert_bars("and again", &bars(doc(&s), lane), &[]);
}

/// A file whose lane says it is multi-instance and has no mark opens as it is; the next edit of the lane draws the mark. The item works on such a lane, and ticks itself.
#[test]
fn a_lane_of_an_older_drawing_gets_its_mark_by_the_next_edit() {
    let (mut s, _, lane) = pool();
    choose(&mut s, lane);
    let old = without_marks(&s);
    let (mut s, _dir, _) = opened(&old);
    assert!(row(&mut s, lane), "the file's row is true");
    assert_bars("as the file has it", &bars(doc(&s), lane), &[]);
    assert!(!s.is_dirty(), "opening the file changed nothing");
    run(&mut s, "swimlane.resize", json!({"id": lane, "size": 1.5}));
    assert_bars("after a resize", &bars(doc(&s), lane), &across(doc(&s), lane));

    let (s, _, lane) = pool();
    let old = without_marks(&s);
    let (mut s, _dir, _) = opened(&old);
    choose(&mut s, lane);
    assert_bars("after the item", &bars(doc(&s), lane), &across(doc(&s), lane));
    assert_eq!(items(&mut s, lane), [("Multi-Instance".to_owned(), true)]);
}

/// A lane whose row is off holds the outline it had, whatever is done to it: its heading and its box.
#[test]
fn a_lane_that_is_not_multi_instance_holds_its_heading_and_its_box_alone() {
    let (mut s, frame, lane) = pool();
    let sections = |s: &Session| shape_of(doc(s), lane).sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count();
    assert_eq!(sections(&s), 2, "dropped");
    run(&mut s, "swimlane.resize", json!({"id": lane, "size": 1.5}));
    assert_eq!(sections(&s), 2, "made thicker");
    run(&mut s, "swimlane.orientation", json!({"id": frame, "orientation": "vertical"}));
    assert_eq!(sections(&s), 2, "turned");
    set_row(&mut s, lane, false);
    assert_eq!(sections(&s), 2, "told again that it is not");
}

// ---- files, pictures and words ------------------------------------------------------------------------------------------------------------------------------

/// The mark comes back from a file of each format, a new one and one saved in place, and the save names no difference.
#[test]
fn the_mark_is_saved_and_opened_in_each_format() {
    // A `.diacraft` file written from a drawing that holds no other format's data holds the whole model and is not checked.
    for (ext, differs) in [("vsdx", json!([])), ("diacraft", Json::Null), ("odg", json!([]))] {
        let dir = Dir::new();
        let path = dir.path(&format!("pool.{ext}"));
        let (mut s, _, lane) = pool();
        choose(&mut s, lane);
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        assert_eq!(saved["checked"]["classes"], differs, "{ext}: the new file reads back as the drawing is: {saved}");
        let mut s = reopened(&path);
        let lane = lanes(&mut s)[0];
        assert!(row(&mut s, lane), "{ext}");
        let near = |s: &Session, lane: u32| {
            let (got, want) = (bars(doc(s), lane), across(doc(s), lane));
            // An `.odg` writes a length to a few places.
            assert!(
                got.len() == 3 && got.iter().zip(&want).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-3 && (a.3 - b.3).abs() < 1.0e-3),
                "{ext}: {got:?}, want {want:?}"
            );
        };
        near(&s, lane);
        // In place: a lane more, marked, and the first one cleared.
        let second = id(&run(&mut s, "swimlane.insert", json!({"lane": lane}))["id"]);
        choose(&mut s, second);
        choose(&mut s, lane);
        let saved = run(&mut s, "file.save", json!({}));
        assert_eq!(saved["checked"]["classes"], differs, "{ext}: the file saved in place reads back as the drawing is: {saved}");
        let mut s = reopened(&path);
        let (first, second) = (lanes(&mut s)[0], lanes(&mut s)[1]);
        assert_eq!(bars(doc(&s), first).len(), 0, "{ext}: the first lane is cleared");
        near(&s, second);
        choose(&mut s, second);
        assert_eq!(bars(doc(&s), second).len(), 0, "{ext}: the mark that was read goes too");
    }
}

/// SVG and PDF show the mark.
#[test]
fn a_picture_and_a_pdf_show_the_mark() {
    let (mut s, _, lane) = pool();
    let pdf = |s: &Session| {
        // The page's content as plain text, to count the runs in: each begins with a point and the operator `m`, with any blank between them.
        let options = diacraft_pdf::PdfOptions { compress: false, ..diacraft_pdf::PdfOptions::default() };
        let made = diacraft_pdf::export_page(&mut diacraft_render::Renderer::new(), doc(s), 1, &options).unwrap();
        let text = String::from_utf8_lossy(&made.bytes);
        let words: Vec<&str> = text.split_ascii_whitespace().collect();
        words.windows(3).filter(|w| w[2] == "m" && w[..2].iter().all(|n| n.parse::<f64>().is_ok())).count()
    };
    let (svg_before, pdf_before) = (bars_in_svg(&svg(&mut s)), pdf(&s));
    assert_eq!(svg_before, 0);
    choose(&mut s, lane);
    assert_eq!((bars_in_svg(&svg(&mut s)), pdf(&s)), (3, pdf_before + 3), "three runs more in each");
}

/// A lane whose mark shows is described as multi-instance, in the picture too, and one whose mark does not show is not. A description a person gave stands, and the check still asks for alt text.
#[test]
fn a_lane_whose_mark_shows_is_described_as_multi_instance() {
    let (mut s, _, lane) = pool();
    let described = |s: &mut Session| run(s, "shape.alt_text", json!({"id": lane}))["description"].as_str().unwrap_or_default().to_owned();
    let missing = |s: &mut Session| {
        let report = run(s, "review.check_accessibility", json!({}));
        report["findings"].as_array().unwrap().iter().any(|f| f["rule"] == "alt_text_missing_on_shape" && f["shape"] == json!(lane))
    };
    assert_eq!((described(&mut s), missing(&mut s)), (String::new(), true));
    choose(&mut s, lane);
    assert_eq!(described(&mut s), "multi-instance");
    assert!(missing(&mut s), "the word is the program's, so a person's text is still missing");
    assert!(svg(&mut s).contains("<desc>multi-instance</desc>"));
    run(&mut s, "sheet.set_cell", json!({"id": lane, "cell": "Height", "formula": "0.3 in"}));
    assert_eq!(described(&mut s), "", "a mark that does not show is not said");
    run(&mut s, "sheet.set_cell", json!({"id": lane, "cell": "Height", "formula": "1.25 in"}));
    assert_eq!(described(&mut s), "multi-instance");
    choose(&mut s, lane);
    assert_eq!(described(&mut s), "");

    run(&mut s, "shape.alt_text", json!({"id": lane, "description": "The suppliers"}));
    choose(&mut s, lane);
    assert_eq!((described(&mut s), missing(&mut s)), ("The suppliers".to_owned(), false));
    choose(&mut s, lane);
    assert_eq!(described(&mut s), "The suppliers");
}
