//! A parking strip keeps its stalls in every state a shape goes through: turned, flipped, grouped, copied to a page of another scale, saved and opened again, with a
//! line glued to it, and a strip of 0.3.0 opens as it was drawn.

use std::time::Instant;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use serde_json::{Value, json};

use super::strip_read::{EDITIONS, Line, MM, Pt, STRIPS, assert_strip, close_to, depth, dropped, lines, number, points, size, stall_of};
use crate::run;
use crate::support::native_common::Dir;

/// The drawing that 0.3.0 saved with the eight strips of the two stencils on its first page.
const OLD: &[u8] = include_bytes!("strips-saved-by-0.3.0.diacraft");

/// The lines and points of a strip.
type Drawing = (Vec<Line>, Vec<Pt>);

fn first_id(answer: &Value) -> u32 {
    u32::try_from(answer["ids"][0].as_u64().unwrap_or_else(|| panic!("no `ids` in {answer}"))).unwrap()
}

fn page_id(s: &Session, page: usize) -> u32 {
    s.document().unwrap().pages.get(page).unwrap().id
}

/// Makes the strip `id` hold more stalls: a parking strip pulled `by` of a stall longer, a radial one with its handle turned `by` of a stall further.
fn pull(s: &mut Session, page: usize, master: &str, units: &str, id: u32, by: f64) {
    let stall = stall_of(units);
    let at = page_id(s, page);
    if master.contains("parking-strip") {
        let wide = number(s, page, id, "Width") * MM + by * stall.step();
        run(s, "sheet.set_cell", json!({ "id": id, "page": at, "cell": "Width", "formula": format!("{wide} mm") }));
        return;
    }
    let rows = if master.ends_with('2') { 2 } else { 1 };
    let (x, y) = (number(s, page, id, "Controls.Row_1") * MM, number(s, page, id, "Controls.Row_1.Y") * MM);
    let angle = x.atan2(y + depth(stall, rows)) + by * stall.turn(stall.radius);
    let reach = x.hypot(y + depth(stall, rows));
    let (x, y) = (reach * angle.sin(), reach * angle.cos() - depth(stall, rows));
    for (cell, value) in [("Controls.Row_1", x), ("Controls.Row_1.Y", y)] {
        run(s, "sheet.set_cell", json!({ "id": id, "page": at, "cell": cell, "formula": format!("{value} mm") }));
    }
}

/// What the strip draws and where its points are, in its own box.
fn drawing(s: &Session, page: usize, id: u32) -> Drawing {
    (lines(s, page, id), points(s, page, id))
}

/// Holds the strip to the same drawing as `held`, to a thousandth of its longer side.
fn assert_same(s: &Session, page: usize, id: u32, held: &Drawing, what: &str) {
    let (lines, points) = drawing(s, page, id);
    let by = close_to(size(s, page, id));
    let near = |a: Pt, b: Pt| (a.0 - b.0).abs() <= by && (a.1 - b.1).abs() <= by;
    assert_eq!(lines.len(), held.0.len(), "{what}: the lines");
    assert!(held.0.iter().all(|w| lines.iter().any(|g| near(g.0, w.0) && near(g.1, w.1))), "{what}: {lines:?}, not {:?}", held.0);
    assert_eq!(points.len(), held.1.len(), "{what}: the points");
    assert!(points.iter().zip(&held.1).all(|(g, w)| near(*g, *w)), "{what}: {points:?}, not {:?}", held.1);
}

fn strips() -> Vec<String> {
    EDITIONS.iter().flat_map(|edition| STRIPS.iter().map(move |strip| format!("{edition}.{strip}"))).collect()
}

#[test]
fn a_turned_flipped_and_grouped_strip_draws_the_same_and_still_follows_its_size() {
    for master in strips() {
        for units in ["metric", "us"] {
            let what = format!("{master} {units}");
            let stall = stall_of(units);
            let (mut s, id) = dropped(&master, units);
            let held = drawing(&s, 0, id);
            run(&mut s, "shape.rotate", json!({ "ids": [id], "by": 35.0 }));
            assert_same(&s, 0, id, &held, &format!("{what} turned"));
            run(&mut s, "shape.flip", json!({ "ids": [id], "axis": "horizontal" }));
            run(&mut s, "shape.flip", json!({ "ids": [id], "axis": "vertical" }));
            assert_same(&s, 0, id, &held, &format!("{what} flipped"));
            pull(&mut s, 0, &master, units, id, 1.02);
            assert_strip(&mut s, 0, &master, units, id, stall, &format!("{what} turned, flipped and pulled"));

            let (mut s, id) = dropped(&master, units);
            let answer = run(&mut s, "shape.group", json!({ "ids": [id] }));
            let group = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
            assert_same(&s, 0, id, &held, &format!("{what} grouped"));
            if master.contains("parking-strip") {
                let wide = number(&s, 0, group, "Width") * MM + 1.02 * stall.step();
                let first = page_id(&s, 0);
                run(&mut s, "sheet.set_cell", json!({ "id": group, "page": first, "cell": "Width", "formula": format!("{wide} mm") }));
                assert_strip(&mut s, 0, &master, units, id, stall, &format!("{what} in a group that is pulled"));
            } else {
                pull(&mut s, 0, &master, units, id, 1.02);
                assert_strip(&mut s, 0, &master, units, id, stall, &format!("{what} in a group, its handle moved"));
            }
        }
    }
}

#[test]
fn a_strip_copied_to_a_page_of_another_scale_still_follows_its_size() {
    for master in strips() {
        for units in ["metric", "us"] {
            let what = format!("{master} {units}");
            let (mut s, id) = dropped(&master, units);
            run(&mut s, "page.add", json!({}));
            let to = page_id(&s, 1);
            let (unit, drawn) = if units == "us" { ("in", 240.0) } else { ("mm", 100.0) };
            run(&mut s, "page.scale", json!({ "page": to, "paper": 1.0, "paper_unit": unit, "drawing": drawn, "drawing_unit": unit }));
            let from = page_id(&s, 0);
            run(&mut s, "edit.copy", json!({ "ids": [id], "page": from }));
            let pasted = first_id(&run(&mut s, "edit.paste", json!({ "page": to })));
            let stall = stall_of(units);
            assert_strip(&mut s, 1, &master, units, pasted, stall, &format!("{what} pasted"));
            pull(&mut s, 1, &master, units, pasted, 1.02);
            assert_strip(&mut s, 1, &master, units, pasted, stall, &format!("{what} pasted and pulled"));
        }
    }
}

#[test]
fn a_strip_saved_in_every_format_opens_with_the_same_drawing_and_still_follows_its_size() {
    for master in strips() {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let what = format!("{master} {units} {name}");
                let dir = Dir::new();
                let (mut made, id) = dropped(&master, units);
                pull(&mut made, 0, &master, units, id, 1.02);
                let held = drawing(&made, 0, id);
                run(&mut made, "file.save_as", json!({ "path": dir.path(name) }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path(name) }));
                let id = s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
                assert_same(&s, 0, id, &held, &what);
                pull(&mut s, 0, &master, units, id, 1.02);
                assert_strip(&mut s, 0, &master, units, id, stall_of(units), &format!("{what} opened and pulled"));
            }
        }
    }
}

/// The place of the begin of the line `line` on the page, and whether it is glued.
fn begin(s: &Session, line: u32) -> ((f64, f64), bool) {
    let doc = s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), line).unwrap());
    let at = |name: &str| worked.number_at(&res, &sheet, &CellAddr::direct(name)).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == line);
    ((at("BeginX"), at("BeginY")), glued)
}

/// Holds the begin of the line on connection point `n` (from 0) of the strip, which stands upright on the page.
fn assert_on_point(s: &Session, id: u32, line: u32, n: usize, what: &str) {
    let (x, y) = points(s, 0, id)[n];
    let want = (number(s, 0, id, "PinX") - number(s, 0, id, "LocPinX") + x / MM, number(s, 0, id, "PinY") - number(s, 0, id, "LocPinY") + y / MM);
    let (got, glued) = begin(s, line);
    let near = (got.0 - want.0).abs() < 1e-4 && (got.1 - want.1).abs() < 1e-4;
    assert!(glued && near, "{what}: the line begins at {got:?}, the point is at {want:?}, glued {glued}");
}

#[test]
fn a_line_glued_to_a_point_of_a_strip_stays_there_when_the_strip_holds_more_stalls() {
    for master in strips() {
        for units in ["metric", "us"] {
            let count = if master.contains("radial-strip-1") {
                4
            } else if master.contains("parking-strip-2") {
                7
            } else {
                6
            };
            for n in 0..count {
                let what = format!("{master} {units} point {}", n + 1);
                let (mut s, id) = dropped(&master, units);
                assert_eq!(points(&s, 0, id).len(), count, "{what}");
                let first = page_id(&s, 0);
                let added = run(&mut s, "connector.add", json!({ "page": first, "from": { "id": id, "point": n }, "to": { "x": 7.0, "y": 8.0 } }));
                let line = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
                assert_on_point(&s, id, line, n, &what);
                pull(&mut s, 0, &master, units, id, 1.02);
                assert_on_point(&s, id, line, n, &format!("{what} with more stalls"));
            }
        }
    }
}

/// The lines of a figure as shares of the box of the shape.
fn shares(s: &Session, id: u32) -> Vec<Line> {
    let (w, h) = size(s, 0, id);
    lines(s, 0, id).iter().map(|l| ((l.0.0 / w, l.0.1 / h), (l.1.0 / w, l.1.1 / h))).collect()
}

/// The five slanted lines of the figure that 0.3.0 drew, from the share `low` to the share `high` of the height.
fn old_slants(low: f64, high: f64) -> Vec<Line> {
    [(0.05, 0.125), (0.25625, 0.33125), (0.4625, 0.5375), (0.66875, 0.74375), (0.875, 0.95)].iter().map(|&(a, b)| ((a, low), (b, high))).collect()
}

fn holds(got: &[Line], wanted: &[Line]) -> bool {
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
    wanted.iter().all(|w| got.iter().any(|g| near(g.0, w.0) && near(g.1, w.1)))
}

#[test]
fn a_strip_of_a_drawing_that_0_3_0_saved_opens_as_it_was_drawn() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.write("old.diacraft", OLD) }));
    // The strips were dropped in the order of the steps file: the four of the stencil, then the four of the Classic one.
    for (n, master) in strips().iter().enumerate() {
        let id = u32::try_from(n + 1).unwrap();
        let got = shares(&s, id);
        if master.contains("parking-strip-1") {
            let mut wanted = old_slants(0.0, 1.0);
            wanted.push(((0.05, 1.0), (0.95, 1.0)));
            assert!(got.len() == 6 && holds(&got, &wanted), "{master}: {got:?}");
        } else if master.contains("parking-strip-2") {
            let mut wanted = old_slants(0.0, 0.5);
            wanted.extend(old_slants(0.5, 1.0));
            wanted.push(((0.05, 0.5), (0.95, 0.5)));
            assert!(got.len() == 11 && holds(&got, &wanted), "{master}: {got:?}");
        } else {
            let rows = if master.ends_with('2') { 2 } else { 1 };
            assert_eq!(got.len(), rows * 19, "{master}: the curve and the three lines of each row: {got:?}");
        }
    }
}

/// What a largest number of stalls costs: the sizes of a saved drawing, and the time of a drop and of a drag with ten strips on a page. Run by hand with `--run-ignored`.
#[test]
#[ignore = "a measure, run by hand"]
fn measure_what_ten_strips_cost() {
    let dir = Dir::new();
    for master in strips() {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "metric" }));
        run(&mut s, "page.scale", json!({ "page": 1, "paper": 1.0, "paper_unit": "mm", "drawing": 200.0, "drawing_unit": "mm" }));
        let save = |s: &mut Session, name: &str| {
            run(s, "file.save_as", json!({ "path": dir.path(name) }));
            dir.read(name).len()
        };
        let mut ids = Vec::new();
        let mut one = (0, 0);
        let started = Instant::now();
        for n in 0..10 {
            let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 1.0 + f64::from(n) }));
            ids.push(u32::try_from(answer["id"].as_u64().unwrap()).unwrap());
            if n == 0 {
                one = (save(&mut s, "one.diacraft"), save(&mut s, "one.vsdx"));
            }
        }
        let drop_ten = started.elapsed();
        let ten = (save(&mut s, "ten.diacraft"), save(&mut s, "ten.vsdx"));
        let started = Instant::now();
        pull(&mut s, 0, &master, "metric", ids[0], 1.02);
        let pull_one = started.elapsed();
        let started = Instant::now();
        for &id in &ids {
            pull(&mut s, 0, &master, "metric", id, 1.02);
        }
        let pull_ten = started.elapsed();
        eprintln!(
            "MEASURE {master}: diacraft one {} ten {}, vsdx one {} ten {} bytes; drop ten (with two saves of one) {drop_ten:?}, pull one of ten {pull_one:?}, pull ten {pull_ten:?}",
            one.0, ten.0, one.1, ten.1
        );
    }
}
