//! A click inside a closed figure of a built-in master meets it, but for a figure that is hollow by its nature. Every master is dropped alone on a page and the closed outlines that its shapes
//! and members paint are taken as the renderer reads them. **Many places of each are asked, not one**: of a grid over the outline's box, those inside it that are clear of every line by the window's reach at
//! 400 %, so that words in the middle or a small size hide no open figure. An outline is hollow when more than a tenth of its places let the click through. `hollow_sweep/hollow.tsv` names the masters with
//! such an outline, each with its kind. The masters are split over eight tests.
//!
//! **A master that is not listed may still be open.** The sweep asks nothing of a shape whose box has no width or no height, such as the callouts, nor of an outline with no place clear of its lines. A block
//! of words that covers the inside takes the click there, such as the title of a diagram frame, and a hole between two filled sections counts as filled, such as the middle of a roundabout.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use diacraft_engine::doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_engine::stencil::{all_masters, find_master};
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::edit::scene::Scene;
use kurbo::Size;
use serde_json::json;

use super::face_sweep::{P, build, distance, inside, number, polylines};

macro_rules! shards {
    ($($name:ident: $shard:literal),*) => {$(
        #[test]
        fn $name() {
            sweep($shard);
        }
    )*};
}

const SHARDS: usize = 8;
/// The reach of the window round a line, five points at 100 %, in inches.
pub(super) const REACH: f64 = 5.0 / 96.0;
/// The reach that the sweep asks with: the window's at 400 %.
const CLOSE: f64 = REACH / 4.0;
/// The places along each side of an outline's box.
const SAMPLES: u32 = 11;
/// The share of the places of an outline that may let the click through, for the corners a curve in few pieces cuts.
const PASSED: f64 = 0.1;
/// How near the ends of a run must come for it to be a closed outline, in inches.
const CLOSED: f64 = 1.0e-6;
const LIST: &str = include_str!("hollow_sweep/hollow.tsv");
/// Why a figure lets a click through: a filled body whose circular arcs the pointer reads as straight lines (`arc`), outlines that cross where data or a menu puts them, so that one fill would leave holes
/// (`crossing`), a frame, a line icon, a lane, the drawn outline of a body, the tile of a fill pattern, a region round others, a ring, or an outline whose spec gives it no fill, a black one or none that was
/// recorded (`unsaid`).
const KINDS: [&str; 10] = ["arc", "crossing", "frame", "icon", "lane", "outline", "pattern", "region", "ring", "unsaid"];

/// A closed outline of a shape, and where the shape stands among the drop's.
struct Outline {
    of: String,
    ring: Vec<P>,
}

/// What the drop paints: its closed outlines and every line a click may meet.
#[derive(Default)]
struct Painted {
    outlines: Vec<Outline>,
    lines: Vec<Vec<P>>,
}

/// Adds what the shape at `at` and its members paint. A section that shows neither a line nor a fill paints nothing and is no figure.
fn paint(doc: &Document, page: u32, at: &ShapeRef, of: &str, painted: &mut Painted) {
    let Some(shape) = doc.shape(at).filter(|shape| !shape.del) else { return };
    for child in 0..shape.children.len() {
        let place = u32::try_from(child).unwrap();
        paint(doc, page, &at.child(place), &format!("{of}.{place}"), painted);
    }
    let sheet = SheetRef::Shape(at.clone());
    let direct = |name: &str, missing: f64| number(doc, &sheet, &CellAddr::direct(name), missing);
    let (width, height) = (direct("Width", 0.0), direct("Height", 0.0));
    if direct("DisplayMode", 2.0) < 0.5 || (width.abs() < 1.0e-9 && height.abs() < 1.0e-9) {
        return;
    }
    let (lines, fills) = (direct("LinePattern", 1.0) != 0.0, direct("FillPattern", 1.0) != 0.0);
    let per_inch = units_per_inch(doc, page);
    let corners = shape_corners(doc, page, shape.id).unwrap();
    let up = |(x, y): P| {
        let (u, v) = (if width == 0.0 { 0.0 } else { x / width }, if height == 0.0 { 0.0 } else { y / height });
        let along = |a: f64, b: f64, c: f64| (a + u * (b - a) + v * (c - a)) / per_inch;
        (along(corners[0].0, corners[1].0, corners[3].0), along(corners[0].1, corners[1].1, corners[3].1))
    };
    let res = Resolver::new(doc);
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |name: &str| number(doc, &sheet, &CellAddr::in_section("Geometry", key.ix, name), 0.0) != 0.0;
        let (line, fill) = (lines && !flag("NoLine"), fills && !flag("NoFill"));
        if flag("NoShow") || !(line || fill) {
            continue;
        }
        let Some((stroke, _)) = build(doc, &res, &sheet, &key, Size::new(width, height)) else { continue };
        for run in polylines(&stroke) {
            let run: Vec<P> = run.into_iter().map(up).collect();
            let ends = run.first().zip(run.last()).map_or(f64::INFINITY, |(a, b)| (a.0 - b.0).hypot(a.1 - b.1));
            if run.len() > 3 && ends < CLOSED {
                painted.outlines.push(Outline { of: of.to_owned(), ring: run.clone() });
            }
            if line {
                painted.lines.push(run);
            }
        }
    }
}

/// The places of the grid over `ring` that are inside it and farther than the reach from every line.
fn places(ring: &[P], lines: &[Vec<P>]) -> Vec<P> {
    let xs = ring.iter().map(|p| p.0);
    let ys = ring.iter().map(|p| p.1);
    let (x0, x1) = (xs.clone().fold(f64::INFINITY, f64::min), xs.fold(f64::NEG_INFINITY, f64::max));
    let (y0, y1) = (ys.clone().fold(f64::INFINITY, f64::min), ys.fold(f64::NEG_INFINITY, f64::max));
    let share = |i: u32| (f64::from(i) + 0.5) / f64::from(SAMPLES);
    let grid = (0..SAMPLES).flat_map(|i| (0..SAMPLES).map(move |j| (x0 + (x1 - x0) * share(i), y0 + (y1 - y0) * share(j))));
    let clear = |p: P| distance(ring, p) > CLOSE && lines.iter().all(|line| distance(line, p) > CLOSE);
    grid.filter(|p| inside(ring, *p) && clear(*p)).collect()
}

/// The closed outlines of the drop that clicks pass through, each with its shape, its size in inches, the first place that lets one through and how many do.
pub(super) fn passed(session: &Session) -> Vec<String> {
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let mut painted = Painted::default();
    for shape in &doc.pages.get(0).unwrap().shapes {
        let at = doc.find_shape(Owner::Page(page), shape.id).unwrap();
        paint(doc, page, &at, &shape.id.to_string(), &mut painted);
    }
    let scene = Scene::build(doc, page, session.revision()).unwrap();
    let mut found = Vec::new();
    for Outline { of, ring } in &painted.outlines {
        let asked = places(ring, &painted.lines);
        let open: Vec<P> = asked.iter().copied().filter(|p| scene.hit(*p, CLOSE).is_none()).collect();
        let count = |list: &[P]| f64::from(u32::try_from(list.len()).unwrap());
        if let Some(p) = open.first().filter(|_| count(&open) > PASSED * count(&asked)) {
            let span =
                |pick: fn(&P) -> f64| ring.iter().map(pick).fold(f64::NEG_INFINITY, f64::max) - ring.iter().map(pick).fold(f64::INFINITY, f64::min);
            let of_all = format!("{} of {} places", open.len(), asked.len());
            found.push(format!("shape {of}, {:.3} x {:.3} in, at ({:.3}, {:.3}), {of_all}", span(|p| p.0), span(|p| p.1), p.0, p.1));
        }
    }
    found
}

/// The lines of the list: the id of each master and the kind of its hollow figure.
fn listed() -> BTreeMap<&'static str, &'static str> {
    LIST.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(|l| l.split_once('\t')).collect()
}

fn sweep(shard: usize) {
    let listed = listed();
    let mut refused = Vec::new();
    let (mut looked, mut unlisted, mut stale) = (0_usize, Vec::new(), Vec::new());
    let masters = all_masters().filter(|spec| spec.report().is_none());
    for spec in masters.enumerate().filter(|(n, _)| n % SHARDS == shard).map(|(_, spec)| spec) {
        let mut session = landscape_session();
        let page = session.document().unwrap().pages.get(0).unwrap().id;
        if session.execute("shape.drop", &json!({"master": spec.id, "page": page, "x": 5.5, "y": 4.25})).is_err() {
            refused.push(spec.id);
            continue;
        }
        looked += 1;
        let found = passed(&session);
        match (found.first(), listed.contains_key(spec.id)) {
            (Some(first), false) => unlisted.push(format!("HOLLOW {} with {} figures, the first: {first}", spec.id, found.len())),
            (None, true) => stale.push(spec.id),
            _ => {}
        }
    }
    println!("shard {shard}: {looked} masters looked at, refused drops {refused:?}");
    assert!(looked > 0, "the shard met no master");
    let faults = format!(
        "{} masters let a click through and are not listed:\n{}\nlisted masters that let no click through: {stale:?}",
        unlisted.len(),
        unlisted.join("\n")
    );
    assert!(unlisted.is_empty() && stale.is_empty(), "{faults}");
}

shards!(
    closed_figures_of_built_in_masters_take_a_click_0: 0,
    closed_figures_of_built_in_masters_take_a_click_1: 1,
    closed_figures_of_built_in_masters_take_a_click_2: 2,
    closed_figures_of_built_in_masters_take_a_click_3: 3,
    closed_figures_of_built_in_masters_take_a_click_4: 4,
    closed_figures_of_built_in_masters_take_a_click_5: 5,
    closed_figures_of_built_in_masters_take_a_click_6: 6,
    closed_figures_of_built_in_masters_take_a_click_7: 7
);

/// Every line of the list is a master of the catalogue with a kind, in the order of the ids and each once.
#[test]
fn the_list_of_hollow_figures_names_masters_with_their_kinds() {
    let mut last = "";
    for line in LIST.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (id, kind) = line.split_once('\t').unwrap_or_else(|| panic!("a line has two columns: {line:?}"));
        assert!(find_master(id).is_some(), "no master {id}");
        assert!(KINDS.contains(&kind), "{id}: the kind {kind} is none of {KINDS:?}");
        assert!(last < id, "the list is in the order of the ids, each once: {id} after {last}");
        last = id;
    }
}
