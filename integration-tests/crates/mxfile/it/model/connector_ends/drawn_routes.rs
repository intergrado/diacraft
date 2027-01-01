//! Connectors of draw.io files run where draw.io draws them (S-R58 and S-R63 to S-R65). Each row of
//! `drawn_routes.tsv` is one drawing of two boxes or free points and one connector, composed for this, with the points draw.io's viewer works out for it, in page px with y down.
//! A route is met when its ends and its bends are within half a px of draw.io's.

use diacraft_doc::Shape;
use diacraft_mxfile::Read;

use crate::model::edge_vectors::{edge, only_connector, route, way};
use crate::model::mapping_vectors::shapes_model::{S, read_cells, top, vtx};

const TABLE: &str = include_str!("drawn_routes.tsv");

/// The drawings whose points are not met, each with why. This list only shrinks.
const OFF: &[(&str, &str)] = &[];

/// How near a point of a route is to be to draw.io's, in px.
const NEAR: f64 = 0.5;

/// One row of the table.
struct Drawn {
    case: String,
    style_name: String,
    style: String,
    source: String,
    target: String,
    from: String,
    to: String,
    way: String,
    want: Vec<(f64, f64)>,
}

fn rows() -> Vec<Drawn> {
    diacraft_testkit_base::tsv::rows(TABLE)
        .into_iter()
        .map(|r| Drawn {
            case: r.get("case").to_owned(),
            style_name: r.get("style_name").to_owned(),
            style: r.get("style").to_owned(),
            source: r.get("source").to_owned(),
            target: r.get("target").to_owned(),
            from: r.get("from").to_owned(),
            to: r.get("to").to_owned(),
            way: r.get("way").to_owned(),
            want: r.get("want").split_whitespace().map(|p| pair(p, ',')).collect(),
        })
        .collect()
}

fn pair(text: &str, sep: char) -> (f64, f64) {
    let (x, y) = text.split_once(sep).expect("two numbers");
    (x.parse().expect("a number"), y.parse().expect("a number"))
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}

/// The vertex `id` of a row's `x y w h|style`.
fn vertex(id: &str, shape: &str) -> String {
    let (geometry, style) = shape.split_once('|').expect("a geometry and a style");
    let n: Vec<f64> = geometry.split(' ').map(|v| v.parse().expect("a number")).collect();
    vtx(id, "1", &escape(style), n[0], n[1], n[2], n[3])
}

/// The drawing of `row`, with a box of 10 by 10 px at the page's corner that says where the page is.
fn drawing(row: &Drawn) -> String {
    let mut cells = vtx("z", "1", "", 0.0, 0.0, 10.0, 10.0);
    let mut inside = String::new();
    if !row.way.is_empty() {
        let points: Vec<(f64, f64)> = row.way.split(';').map(|p| pair(p, ' ')).collect();
        inside = way(&points);
    }
    let mut ends = [String::new(), String::new()];
    for (slot, (shape, free, name, id)) in
        ends.iter_mut().zip([(&row.source, &row.from, "sourcePoint", "s"), (&row.target, &row.to, "targetPoint", "t")])
    {
        if shape == "=" {
            *slot = "s".to_owned();
        } else if !shape.is_empty() {
            cells.push_str(&vertex(id, shape));
            *slot = id.to_owned();
        }
        if !free.is_empty() {
            let (x, y) = pair(free, ' ');
            inside.push_str(&format!("<mxPoint x=\"{x}\" y=\"{y}\" as=\"{name}\"/>"));
        }
    }
    let [source, target] = ends;
    cells.push_str(&edge("e", &escape(&row.style), &source, &target, &inside));
    cells
}

/// The route of the connector of `read` in the file's own px, y down, from the place of the corner box.
pub(super) fn file_route(read: &Read) -> Vec<(f64, f64)> {
    route_from_corner(read, &only_connector(read))
}

/// The route of `connector`, one of `read`'s, in the file's own px, y down, from the place of the corner box.
pub(super) fn route_from_corner(read: &Read, connector: &Shape) -> Vec<(f64, f64)> {
    let corner = top(read).into_iter().find(|s| !s.sheet.cells.contains_key("BeginX")).expect("the corner box");
    let (cx, cy) = (S(&corner).n("PinX") * 100.0, S(&corner).n("PinY") * 100.0);
    let (dx, height) = (cx - 5.0, cy + 5.0);
    // `route` gives a place as `(x, 11 in - y)` in px; put the page's own height back.
    route(connector).into_iter().map(|(x, y)| (x - dx, y - 1100.0 + height)).collect()
}

fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The points without those that do nothing: a point at the place of the one before, and one on a straight leg.
fn simplified(points: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut kept: Vec<(f64, f64)> = Vec::new();
    for &p in points {
        if kept.last().is_none_or(|&q| far(p, q) > 0.05) {
            kept.push(p);
        }
    }
    let mut i = 1;
    while i + 1 < kept.len() {
        let (a, b, c) = (kept[i - 1], kept[i], kept[i + 1]);
        let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
        let cross = (u.0 * v.1 - u.1 * v.0).abs() / u.0.hypot(u.1).max(1e-9);
        if cross <= 0.05 && u.0 * v.0 + u.1 * v.1 >= 0.0 {
            kept.remove(i);
        } else {
            i += 1;
        }
    }
    kept
}

/// Why the route `got` does not meet `want`, or `None` when it does.
pub(super) fn miss(got: &[(f64, f64)], want: &[(f64, f64)]) -> Option<String> {
    let (got, want) = (simplified(got), simplified(want));
    let show = |p: &[(f64, f64)]| p.iter().map(|p| format!("{:.1},{:.1}", p.0, p.1)).collect::<Vec<_>>().join(" ");
    // A route of no length to the eye: every point of both within `NEAR` of one place. The stem of a lifeline stands half a px off the middle in draw.io and not here,
    // which gives two points where draw.io's route has a length of half a px.
    let at_one_place = |p: &[(f64, f64)]| want.first().is_some_and(|&first| p.iter().all(|&q| far(first, q) <= NEAR));
    let same = got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| far(*a, *b) <= NEAR) || at_one_place(&got) && at_one_place(&want);
    (!same).then(|| format!("\n    drawn  {}\n    draw.io {}", show(&got), show(&want)))
}

/// Holds every row of the table that `of` picks to draw.io's points, but for those in [`OFF`], which must be off.
fn hold(of: impl Fn(&str) -> bool) {
    let mut failed = Vec::new();
    let mut ids = Vec::new();
    let mut checked = 0;
    for row in rows().into_iter().filter(|r| of(&r.style_name)) {
        checked += 1;
        let off = OFF.iter().find(|(case, _)| *case == row.case);
        match (miss(&file_route(&read_cells(&drawing(&row))), &row.want), off) {
            (Some(why), None) => {
                ids.push(row.case.clone());
                failed.push(format!("{} ({}; {}){why}", row.case, row.style_name, row.style));
            }
            (None, Some((case, _))) => failed.push(format!("{case} is met now and is still listed as off")),
            _ => {}
        }
    }
    assert!(checked > 0, "no row picked");
    let shown = failed.iter().take(12).cloned().collect::<Vec<_>>().join("\n");
    assert!(failed.is_empty(), "{} of {checked} drawings are off: {}\n{shown}", failed.len(), ids.join(" "));
}

#[test]
fn the_ends_of_a_straight_connector_are_where_draw_io_has_them() {
    hold(|style| style == "straight");
}

#[test]
fn an_entity_relation_connector_runs_where_draw_io_draws_it() {
    hold(|style| style == "entityRelationEdgeStyle");
}

#[test]
fn an_orthogonal_connector_runs_where_draw_io_draws_it() {
    hold(|style| style == "orthogonalEdgeStyle");
}

#[test]
fn an_elbow_segment_or_message_connector_runs_where_draw_io_draws_it() {
    hold(|style| style.starts_with("elbowEdgeStyle") || style == "segmentEdgeStyle" || style == "sequenceEdgeStyle");
}
