//! Where the connection points of the furniture and plan shapes stand on a dropped shape: where their stencil pages have
//! them, as shares of the shape's size, on a blank page, on a page of the stencil's own scale and after a save; a line glued to one stays on it when the shape moves, turns and is mirrored.

use diacraft_doc::{CellAddr, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use serde_json::{Value, json};

use super::{Page, blank, put};
use crate::run;
use crate::support::native_common::Dir;

const STREETS: Places = &[
    (0.0, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
    (0.0, 1.0),
    (0.0, 0.5),
    (1.0, 0.5),
    (1.0, 1.0),
    (1.0, 1.0),
    (1.0, 1.0),
    (1.0, 1.0),
    (1.0, 1.0),
    (1.0, 1.0),
    (0.25, 1.0),
    (0.25, 1.0),
    (0.25, 1.0),
    (0.25, 1.0),
    (0.25, 1.0),
    (0.25, 1.0),
    (0.25, 0.5),
    (0.75, 1.0),
    (0.75, 1.0),
    (0.75, 1.0),
    (0.75, 1.0),
    (0.75, 1.0),
    (0.75, 1.0),
    (0.75, 0.5),
];

const INTERSECTION: Places = &[
    (0.67, 0.0),
    (0.669, 0.668),
    (0.67, 0.0),
    (0.669, 0.668),
    (0.67, 0.0),
    (0.669, 0.668),
    (0.67, 0.0),
    (0.669, 0.668),
    (0.67, 0.0),
    (0.669, 0.668),
    (0.67, 0.0),
    (0.669, 0.668),
    (0.501, 0.0),
    (0.5, 0.668),
];

const INTERSECTION_US: Places = &[
    (0.667, 0.0),
    (0.667, 0.667),
    (0.667, 0.0),
    (0.667, 0.667),
    (0.667, 0.0),
    (0.667, 0.667),
    (0.667, 0.0),
    (0.667, 0.667),
    (0.667, 0.0),
    (0.667, 0.667),
    (0.667, 0.0),
    (0.667, 0.667),
    (0.5, 0.0),
    (0.5, 0.667),
];

/// How near a share or a place must come: the pages give three decimals.
const NEAR: f64 = 6.0e-4;

/// The older plan shapes whose handles go with their own figures, with the rows that show, in their order.
const OLDER_HANDLES: &[(&str, &str, Page, &[Handle])] = &[
    ("cubicles-classic", "cubicles-classic.corner-surface", Page::Metric, &[("Row_1", 0.5, 0.25), ("Row_2", 0.5, 0.794_628), ("Row_3", 0.5, 0.0)]),
    ("cubicles-classic", "cubicles-classic.corner-surface", Page::Us, &[("Row_1", 0.5, 0.25), ("Row_2", 0.5, 0.765_165), ("Row_3", 0.5, 0.0)]),
    (
        "office-furniture-classic",
        "office-furniture-classic.corner-surface",
        Page::Metric,
        &[("Row_1", 0.5, 0.25), ("Row_2", 0.5, 0.833_333), ("Row_3", 0.5, 0.0)],
    ),
    (
        "office-furniture-classic",
        "office-furniture-classic.corner-surface",
        Page::Us,
        &[("Row_1", 0.5, 0.25), ("Row_2", 0.5, 0.765_165), ("Row_3", 0.5, 0.0)],
    ),
    ("cabinets-classic", "cabinets-classic.track-45-deg", Page::Metric, &[("Row_1", 0.677_333, 1.0)]),
    ("cabinets-classic", "cabinets-classic.track-45-deg", Page::Us, &[("Row_1", 0.666_667, 1.0)]),
];

/// A master, its stencil, the page it is dropped on and its points.
struct Wanted {
    stencil: &'static str,
    master: &'static str,
    page: Page,
    points: Places,
}

type Places = &'static [(f64, f64)];

/// A row of a handle that shows: its name, and its place as shares of the box.
type Handle = (&'static str, f64, f64);

fn both(stencil: &'static str, master: &'static str, points: Places) -> [Wanted; 2] {
    [Wanted { stencil, master, page: Page::Metric, points }, Wanted { stencil, master, page: Page::Us, points }]
}

/// Every master with its points, on a page of each unit.
fn wanted() -> Vec<Wanted> {
    let mut list: Vec<Wanted> = [
        both("bath-kitchen-classic", "bath-kitchen-classic.basin", &[(0.5, 1.1)]),
        both("crime-scene-indoor", "crime-scene-indoor.sink-1", &[(0.5, 1.083)]),
        both("cabinets", "cabinets.base-corner", &[(0.333, 1.0), (1.0, 0.333)]),
        both("cabinets", "cabinets.wall-corner", &[(0.14, 1.0), (1.0, 0.14)]),
        both("cabinets-classic", "cabinets-classic.wall-corner", &[(1.0, 0.75), (0.25, 0.0)]),
        both("cabinets", "cabinets.track-45-deg", &[(1.0, 0.333), (0.333, 1.0)]),
        both("cabinets-classic", "cabinets-classic.track-45-deg", &[(1.0, 0.333), (0.333, 1.0)]),
        both("cubicles", "cubicles.curved-panel", &[(0.0, 1.0), (1.0, 0.0)]),
        both("cubicles-classic", "cubicles-classic.curved-panel", &[(0.0, 1.0), (1.0, 0.0)]),
        both("cubicles", "cubicles.corner-surface", &[(1.0, 0.25), (0.25, 1.0)]),
        both("cubicles-classic", "cubicles-classic.corner-surface", &[(1.0, 0.25), (0.25, 1.0)]),
        both("office-furniture", "office-furniture.corner-surface", &[(1.0, 0.25), (0.249, 1.0)]),
        both("office-furniture-classic", "office-furniture-classic.corner-surface", &[(1.0, 0.25), (0.249, 1.0)]),
        both("office-furniture", "office-furniture.sofa-connectors-inwards", &[(0.344, 0.9), (0.344, 0.1)]),
    ]
    .into_iter()
    .flatten()
    .collect();
    // The older Base corner keeps its own figure and places on a metric page; its US form is the current one.
    let classic = |page, points| Wanted { stencil: "cabinets-classic", master: "cabinets-classic.base-corner", page, points };
    list.push(classic(Page::Metric, &[(0.333, 0.5), (1.0, 0.333)]));
    list.push(classic(Page::Us, &[(0.333, 1.0), (1.0, 0.333)]));
    list.extend(both("crime-scene-outdoor", "crime-scene-outdoor.streets", STREETS));
    // The Intersection's places on a US page are whole feet, so two of them read otherwise than on a metric one.
    let outdoor = |page, points| Wanted { stencil: "crime-scene-outdoor", master: "crime-scene-outdoor.intersection", page, points };
    list.push(outdoor(Page::Metric, INTERSECTION));
    list.push(outdoor(Page::Us, INTERSECTION_US));
    list
}

fn page_id(s: &Session) -> u32 {
    s.document().and_then(|d| d.pages.iter().next().map(|p| p.id)).expect("a page")
}

/// Gives the drawing the scale of the master's stencil: 1:100 on a metric page and 1/8 inch for a foot on a US one; 1/4 inch for the indoor crime scene; 1:240 and one inch for 240 outdoors.
fn own_scale(s: &mut Session, wanted: &Wanted) {
    let outdoors = wanted.stencil == "crime-scene-outdoor";
    let params = match wanted.page {
        Page::Metric => json!({"paper": 1.0, "paper_unit": "mm", "drawing": if outdoors { 240.0 } else { 100.0 }, "drawing_unit": "mm"}),
        Page::Us => {
            let (paper, drawing) = match wanted.stencil {
                "crime-scene-indoor" => (0.25, 12.0),
                "crime-scene-outdoor" => (1.0, 240.0),
                _ => (0.125, 12.0),
            };
            json!({"paper": paper, "paper_unit": "in", "drawing": drawing, "drawing_unit": "in"})
        }
    };
    run(s, "page.scale", params);
}

fn drop_wanted(s: &mut Session, wanted: &Wanted) -> u32 {
    let at = put(s, wanted.stencil, wanted.master).unwrap_or_else(|why| panic!("{}: {why}", wanted.master)).at;
    s.document().and_then(|d| d.shape(&at)).expect("the dropped shape").id
}

/// The points of the shape `id` as shares of its own box: what the shape's frame holds them at, whatever its turn and mirroring.
fn shares(s: &Session, id: u32) -> Vec<(f64, f64)> {
    let doc = s.document().expect("a drawing");
    let page = page_id(s);
    let [origin, right, _, up] = shape_corners(doc, page, id).expect("the box of the shape");
    let along = |p: (f64, f64), to: (f64, f64)| {
        let (dx, dy) = (to.0 - origin.0, to.1 - origin.1);
        ((p.0 - origin.0) * dx + (p.1 - origin.1) * dy) / (dx * dx + dy * dy)
    };
    connection_points(doc, page, id).iter().map(|p| (along((p.x, p.y), right), along((p.x, p.y), up))).collect()
}

/// What the points of the shape `id` differ from those wanted, in words.
fn faults(s: &Session, id: u32, wanted: &Wanted, when: &str) -> Option<String> {
    let got = shares(s, id);
    let same = got.len() == wanted.points.len() && got.iter().zip(wanted.points).all(|(g, w)| (g.0 - w.0).abs() <= NEAR && (g.1 - w.1).abs() <= NEAR);
    (!same).then(|| format!("{} {when}: points at {got:.4?}, want {:?}", wanted.master, wanted.points))
}

fn assert_none(wrong: Vec<String>) {
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_dropped_plan_shape_has_its_points_where_its_page_has_them() {
    let mut wrong = Vec::new();
    for wanted in &wanted() {
        for scaled in [false, true] {
            let mut s = blank(wanted.page);
            if scaled {
                own_scale(&mut s, wanted);
            }
            let id = drop_wanted(&mut s, wanted);
            let when = format!("{:?} {}", wanted.page, if scaled { "at its scale" } else { "blank" });
            wrong.extend(faults(&s, id, wanted, &when));
        }
    }
    assert_none(wrong);
}

/// The first shape of the first page of the drawing open in `s`.
fn first_shape(s: &Session) -> u32 {
    s.document().and_then(|d| d.pages.iter().next()).and_then(|page| page.shapes.iter().next()).map(|shape| shape.id).expect("a shape on the page")
}

#[test]
fn a_saved_plan_shape_keeps_its_points() {
    let dir = Dir::new();
    let mut wrong = Vec::new();
    for (number, wanted) in wanted().iter().enumerate() {
        let mut s = blank(wanted.page);
        own_scale(&mut s, wanted);
        drop_wanted(&mut s, wanted);
        for kind in ["vsdx", "odg", "diacraft"] {
            let path = dir.path(&format!("{number}.{kind}"));
            run(&mut s, "file.save_as", json!({ "path": path }));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({ "path": path }));
            wrong.extend(faults(&back, first_shape(&back), wanted, &format!("{:?} from .{kind}", wanted.page)));
        }
    }
    assert_none(wrong);
}

/// The number a cell of the shape `id` holds.
fn number(s: &mut Session, id: u32, cell: &str) -> f64 {
    let page = page_id(s);
    run(s, "sheet.cell", json!({ "page": page, "id": id, "cell": cell }))["value"].as_f64().unwrap_or_else(|| panic!("{cell} of {id}"))
}

/// The ends of the connectors against the points they are glued to, after `when`.
fn ends(s: &mut Session, lines: &[(u32, usize)], shape: u32, wanted: &Wanted, when: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    for &(line, point) in lines {
        let end = (number(s, line, "BeginX"), number(s, line, "BeginY"));
        let at = connection_points(s.document().expect("a drawing"), page_id(s), shape)[point];
        if (end.0 - at.x).hypot(end.1 - at.y) > 1.0e-6 {
            wrong.push(format!(
                "{} {:?} {when}: the line at point {point} ends at {end:.4?}, the point is at ({:.4}, {:.4})",
                wanted.master, wanted.page, at.x, at.y
            ));
        }
    }
    wrong
}

#[test]
fn a_line_glued_to_a_point_of_a_plan_shape_stays_on_it() {
    let mut wrong = Vec::new();
    for wanted in &wanted() {
        let mut s = blank(wanted.page);
        own_scale(&mut s, wanted);
        let id = drop_wanted(&mut s, wanted);
        let page = page_id(&s);
        let mut lines = Vec::new();
        for (point, _) in wanted.points.iter().enumerate() {
            let far = 6.0 + f64::from(u8::try_from(point).expect("a few points"));
            let params = json!({ "from": { "id": id, "point": point }, "to": { "x": far, "y": far }, "page": page });
            let answer = run(&mut s, "connector.add", params);
            lines.push((answer["id"].as_u64().and_then(|n| u32::try_from(n).ok()).unwrap_or_else(|| panic!("no line: {answer}")), point));
        }
        wrong.extend(ends(&mut s, &lines, id, wanted, "drawn"));
        let steps: [(&str, &str, Value); 3] = [
            ("moved", "shape.move", json!({ "ids": [id], "dx": 2.0, "dy": 1.0, "page": page })),
            ("turned", "shape.rotate", json!({ "ids": [id], "by": 30.0, "page": page })),
            ("mirrored", "shape.flip", json!({ "ids": [id], "axis": "horizontal", "page": page })),
        ];
        for (when, command, params) in steps {
            run(&mut s, command, params);
            wrong.extend(ends(&mut s, &lines, id, wanted, when));
            wrong.extend(faults(&s, id, wanted, when));
        }
    }
    assert_none(wrong);
}

/// The Track 45 deg. is dropped mirrored, and its points on the page say so.
#[test]
fn a_dropped_track_is_mirrored_with_its_points_on_the_page() {
    let mut s = blank(Page::Metric);
    run(&mut s, "page.scale", json!({"paper": 1.0, "paper_unit": "mm", "drawing": 100.0, "drawing_unit": "mm"}));
    let page = page_id(&s);
    // The place of a drop is in inches on paper: 10 mm on paper at 1:100 is 1,000 mm on the page.
    let middle = 10.0 / 25.4;
    let answer = run(&mut s, "shape.drop", json!({"master": "cabinets.track-45-deg", "stencil": "cabinets", "page": page, "x": middle, "y": middle}));
    let id = answer["id"].as_u64().and_then(|n| u32::try_from(n).ok()).expect("a shape");
    assert_eq!(number(&mut s, id, "FlipX"), 1.0, "FlipX");
    assert_eq!(number(&mut s, id, "Angle"), 0.0, "Angle");
    let got: Vec<(f64, f64)> = connection_points(s.document().expect("a drawing"), page, id).iter().map(|p| (p.x * 25.4, p.y * 25.4)).collect();
    let want = [(771.5, 923.8), (1076.2, 1228.5)];
    assert!(got.len() == 2 && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).hypot(g.1 - w.1) < 0.5), "{got:.1?}");
}

/// The cell `name` of the shape at `at`, in the unit the drawing holds it in: inches of the drawing for a length.
fn value(s: &Session, at: &ShapeRef, name: &str) -> f64 {
    let doc = s.document().expect("a drawing");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name));
    found
        .and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()))
        .unwrap_or_else(|| panic!("no {name}"))
}

/// The handles that show on the shape `id`, as shares of its box.
fn handle_shares(s: &mut Session, at: &ShapeRef, id: u32) -> Vec<(String, f64, f64)> {
    let (width, height) = (value(s, at, "Width"), value(s, at, "Height"));
    let answer = run(s, "shape.controls", json!({"page": 1, "id": id}));
    let found = answer["handles"].as_array().unwrap_or_else(|| panic!("no handles in {answer}"));
    let number = |handle: &Value, key: &str| handle[key].as_f64().unwrap_or_else(|| panic!("no {key} in {handle}"));
    found
        .iter()
        .map(|handle| (handle["row"].as_str().unwrap_or("").to_owned(), number(handle, "local_x") / width, number(handle, "local_y") / height))
        .collect()
}

#[test]
fn an_older_plan_shape_has_the_handles_of_its_own_figure() {
    let mut wrong = Vec::new();
    for &(stencil, master, page, handles) in OLDER_HANDLES {
        let wanted = Wanted { stencil, master, page, points: &[] };
        for scaled in [false, true] {
            let mut s = blank(page);
            if scaled {
                own_scale(&mut s, &wanted);
            }
            let at = put(&mut s, stencil, master).unwrap_or_else(|why| panic!("{master}: {why}")).at;
            let id = s.document().and_then(|d| d.shape(&at)).expect("the dropped shape").id;
            let got = handle_shares(&mut s, &at, id);
            let same = got.len() == handles.len()
                && got.iter().zip(handles).all(|(g, w)| g.0 == w.0 && (g.1 - w.1).abs() <= NEAR && (g.2 - w.2).abs() <= NEAR);
            if !same {
                wrong.push(format!("{master} {page:?} scaled {scaled}: handles at {got:.4?}, want {handles:?}"));
            }
        }
    }
    assert_none(wrong);
}

/// The older Track 45 deg. has lost its second handle and not its words' place: they stand half a line under the box, a line of 10 points with margins of 4 above and below.
#[test]
fn the_words_of_the_older_track_stay_under_its_box() {
    for (page, want) in [(Page::Metric, -0.783_9), (Page::Us, -0.729_4)] {
        let mut s = blank(page);
        let at = put(&mut s, "cabinets-classic", "cabinets-classic.track-45-deg").expect("the Track").at;
        let got = value(&s, &at, "TxtPinY") / value(&s, &at, "Height");
        assert!((got - want).abs() <= 1.0e-3, "{page:?}: the words at {got:.4} of the height, want {want}");
    }
}
