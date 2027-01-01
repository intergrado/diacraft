//! Every built-in master that drops a group: a point inside the largest path a member fills, where no other member lies over it, is met by that member. What the page
//! fills is read as the renderer reads it (`read_cell`), apart from the scene's own reading, and no window is drawn. The masters are split over eight tests.

use diacraft_engine::Session;
use diacraft_engine::doc::{CellAddr, Document, Owner, Resolver, SectionKey, ShapeRef, SheetRef};
use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_engine::stencil::all_masters;
use diacraft_testkit::fixtures::landscape_session;
use diacraft_ui_egui::edit::scene::{Item, Kind, Scene};
use kurbo::{BezPath, PathEl, Size};
use serde_json::json;

macro_rules! shards {
    ($($name:ident: $shard:literal),*) => {$(
        #[test]
        fn $name() {
            sweep($shard);
        }
    )*};
}

const SHARDS: usize = 8;
/// How far the point is kept from every line, and how near the pointer must be to a line to meet it, in inches.
const CLEAR: f64 = 0.02;
const TOL: f64 = 0.01;
/// The samples along each side of a path's box, among which the point farthest from its lines is taken.
const SAMPLES: u32 = 15;
/// A master whose `Text` member is 0 wide: its path paints nothing and is met along its line, which runs through the middle of the diamond behind it.
const UNPAINTED_LINE_ON_TOP: [&str; 1] = ["gantt.milestone"];

/// What a shape puts on the page, its members' with it: the rings it fills and the lines of all its paths, in inches.
#[derive(Default)]
struct Painted {
    rings: Vec<Vec<P>>,
    lines: Vec<Vec<P>>,
}

/// What the sweep looked at in one master's drop, and the members it was not met at.
#[derive(Default)]
struct Looked {
    members: usize,
    covered: usize,
    missed: Vec<String>,
}

pub(super) type P = (f64, f64);

pub(super) fn number(doc: &Document, sheet: &SheetRef, addr: &CellAddr, missing: f64) -> f64 {
    match diacraft_render::read_cell(doc, sheet, addr) {
        diacraft_render::CellValue::Num(n) => n,
        _ => missing,
    }
}

pub(super) fn polylines(path: &BezPath) -> Vec<Vec<P>> {
    let mut out: Vec<Vec<P>> = Vec::new();
    kurbo::flatten(path.iter(), 1.0e-3, |element| match element {
        PathEl::MoveTo(p) => out.push(vec![(p.x, p.y)]),
        PathEl::LineTo(p) => out.last_mut().into_iter().for_each(|line| line.push((p.x, p.y))),
        PathEl::ClosePath => out.last_mut().into_iter().for_each(|line| {
            let first = line.first().copied();
            line.extend(first);
        }),
        _ => {}
    });
    out
}

/// Adds what the shape at `at` paints, and what its members paint, to `painted`.
fn paint(doc: &Document, page: u32, at: &ShapeRef, painted: &mut Painted) {
    let Some(shape) = doc.shape(at).filter(|shape| !shape.del) else { return };
    for child in 0..shape.children.len() {
        paint(doc, page, &at.child(u32::try_from(child).unwrap()), painted);
    }
    let sheet = SheetRef::Shape(at.clone());
    let direct = |name: &str, missing: f64| number(doc, &sheet, &CellAddr::direct(name), missing);
    let (width, height) = (direct("Width", 0.0), direct("Height", 0.0));
    if direct("DisplayMode", 2.0) < 0.5 || width.abs() < 1.0e-9 || height.abs() < 1.0e-9 {
        return;
    }
    let fills = direct("FillPattern", 1.0) != 0.0;
    let per_inch = units_per_inch(doc, page);
    let corners = shape_corners(doc, page, shape.id).unwrap();
    let up = |(x, y): P| {
        let (u, v) = (x / width, y / height);
        let along = |a: f64, b: f64, c: f64| (a + u * (b - a) + v * (c - a)) / per_inch;
        (along(corners[0].0, corners[1].0, corners[3].0), along(corners[0].1, corners[1].1, corners[3].1))
    };
    let res = Resolver::new(doc);
    for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
        let flag = |name: &str| number(doc, &sheet, &CellAddr::in_section("Geometry", key.ix, name), 0.0) != 0.0;
        if flag("NoShow") {
            continue;
        }
        let built = build(doc, &res, &sheet, &key, Size::new(width, height));
        let Some((stroke, fill)) = built else { continue };
        if fills && !flag("NoFill") {
            painted.rings.extend(polylines(&fill).into_iter().map(|ring| ring.into_iter().map(up).collect::<Vec<_>>()));
        }
        painted.lines.extend(polylines(&stroke).into_iter().map(|line| line.into_iter().map(up).collect::<Vec<_>>()));
    }
}

/// The stroke and the fill ring of one `Geometry` section, its cells worked out as the renderer works them out.
pub(super) fn build(doc: &Document, res: &Resolver<'_>, sheet: &SheetRef, key: &SectionKey, size: Size) -> Option<(BezPath, BezPath)> {
    let rows = res.effective_rows(sheet, key)?;
    let (rows, _) = diacraft_render::geom_rows_worked(&rows, |row, name, _| {
        let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: name.clone() };
        match diacraft_render::read_cell(doc, sheet, &addr) {
            value @ (diacraft_render::CellValue::Num(_) | diacraft_render::CellValue::Text(_)) => Some(value),
            _ => None,
        }
    });
    diacraft_geom::build_paths(&rows, size).ok().map(|built| (built.stroke, built.fill))
}

fn area(ring: &[P]) -> f64 {
    ring.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f64>().abs() / 2.0
}

pub(super) fn inside(ring: &[P], p: P) -> bool {
    let crossings = ring.windows(2).filter(|w| {
        let (a, b) = (w[0], w[1]);
        (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0)
    });
    crossings.count() % 2 == 1
}

/// The corners of a block as a ring that ends where it began.
fn closed(corners: &[P]) -> Vec<P> {
    corners.iter().copied().chain(corners.first().copied()).collect()
}

pub(super) fn distance(line: &[P], p: P) -> f64 {
    let pieces = line.windows(2).map(|w| {
        let (a, b) = (w[0], w[1]);
        let ab = (b.0 - a.0, b.1 - a.1);
        let squared = ab.0 * ab.0 + ab.1 * ab.1;
        let t = if squared > 0.0 { (((p.0 - a.0) * ab.0 + (p.1 - a.1) * ab.1) / squared).clamp(0.0, 1.0) } else { 0.0 };
        (a.0 + ab.0 * t - p.0).hypot(a.1 + ab.1 * t - p.1)
    });
    pieces.fold(f64::INFINITY, f64::min)
}

/// The point inside `ring` farthest from its lines that no member in `front` covers or comes near. `None` where there is none.
fn middle(ring: &[P], front: &Painted) -> Option<P> {
    let xs = ring.iter().map(|p| p.0);
    let ys = ring.iter().map(|p| p.1);
    let (x0, x1) = (xs.clone().fold(f64::INFINITY, f64::min), xs.fold(f64::NEG_INFINITY, f64::max));
    let (y0, y1) = (ys.clone().fold(f64::INFINITY, f64::min), ys.fold(f64::NEG_INFINITY, f64::max));
    let share = |i: u32| (f64::from(i) + 0.5) / f64::from(SAMPLES);
    let samples = (0..SAMPLES).flat_map(|i| (0..SAMPLES).map(move |j| (x0 + (x1 - x0) * share(i), y0 + (y1 - y0) * share(j))));
    let free =
        |p: &P| inside(ring, *p) && !front.rings.iter().any(|other| inside(other, *p)) && !front.lines.iter().any(|line| distance(line, *p) < CLEAR);
    let clearest = samples.filter(free).map(|p| (distance(ring, p), p)).max_by(|a, b| a.0.total_cmp(&b.0))?;
    (clearest.0 >= CLEAR).then_some(clearest.1)
}

fn look_at(session: &Session, name: &str, group: u32, looked: &mut Looked) {
    let doc = session.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), group).unwrap();
    let children = doc.shape(&at).map(|shape| shape.children.len()).unwrap_or(0);
    let scene = Scene::build(doc, page, session.revision()).unwrap();
    // A shape of one dimension and a group set to group only offer no member: a click on a part of either takes the shape.
    let offers = scene.get(group).is_some_and(|item| item.kind == Kind::Group && item.select_mode != 0);
    let member_at = |n: usize| at.child(u32::try_from(n).unwrap());
    for place in 0..children {
        let (mut own, mut front) = (Painted::default(), Painted::default());
        paint(doc, page, &member_at(place), &mut own);
        (place + 1..children).for_each(|later| paint(doc, page, &member_at(later), &mut front));
        let Some(ring) = own.rings.iter().max_by(|a, b| area(a).total_cmp(&area(b))) else { continue };
        let Some(p) = middle(ring, &front) else {
            looked.covered += 1;
            continue;
        };
        looked.members += 1;
        let member = doc.shape(&member_at(place)).map(|shape| shape.id).unwrap();
        let top = scene.hit(p, TOL).map(|item| item.id);
        let child = scene.hit_child(group, p, TOL);
        // What lies over a part takes the click: a row a list or a container drops over it as a shape of its own, and the words of a later member, a block of their own or met as geometry.
        let lies_over = |other: &Item| {
            other.text_blocks.iter().any(|block| inside(&closed(block), p)) || other.more.iter().any(|reach| inside(&closed(&reach.points), p))
        };
        let covered = top.is_some_and(|id| id != group) || child.is_some_and(|other| other.id != member && lies_over(other));
        if covered {
            looked.covered += 1;
        } else if top != Some(group) || offers && child.map(|item| item.id) != Some(member) {
            looked
                .missed
                .push(format!("{name}: member {place} (ID {member}) at {p:.3?}: the click meets {top:?}, then {:?}", child.map(|item| item.id)));
        }
    }
}

fn sweep(shard: usize) {
    let mut looked = Looked::default();
    let mut refused = Vec::new();
    let masters = all_masters().filter(|spec| spec.report().is_none());
    let mine = masters.enumerate().filter(|(n, _)| n % SHARDS == shard).map(|(_, spec)| spec);
    for spec in mine.filter(|spec| !UNPAINTED_LINE_ON_TOP.contains(&spec.id)) {
        let mut session = landscape_session();
        let page = session.document().unwrap().pages.get(0).unwrap().id;
        let dropped = session.execute("shape.drop", &json!({"master": spec.id, "page": page, "x": 5.5, "y": 4.25}));
        let Ok(answer) = dropped else {
            refused.push(spec.id);
            continue;
        };
        let Some(id) = answer["id"].as_u64().and_then(|n| u32::try_from(n).ok()) else { continue };
        look_at(&session, spec.id, id, &mut looked);
    }
    println!("shard {shard}: {} members looked at, {} covered, refused drops {refused:?}", looked.members, looked.covered);
    assert!(looked.members > 0, "the shard met no member");
    assert!(looked.missed.is_empty(), "{} members not met:\n{}", looked.missed.len(), looked.missed.join("\n"));
}

shards!(
    members_of_built_in_groups_are_met_where_they_fill_0: 0,
    members_of_built_in_groups_are_met_where_they_fill_1: 1,
    members_of_built_in_groups_are_met_where_they_fill_2: 2,
    members_of_built_in_groups_are_met_where_they_fill_3: 3,
    members_of_built_in_groups_are_met_where_they_fill_4: 4,
    members_of_built_in_groups_are_met_where_they_fill_5: 5,
    members_of_built_in_groups_are_met_where_they_fill_6: 6,
    members_of_built_in_groups_are_met_where_they_fill_7: 7
);
