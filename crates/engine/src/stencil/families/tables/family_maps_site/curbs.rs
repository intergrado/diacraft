//! **The figures of Parking and Roads that paint with more than the shape's own line** (`stencil-rules.md`). The curbs are bands filled
//! gray with no line round them, with a stripe along the edge at the road, black with yellow dashes twice as long as the black between them. The two centre islands have that stripe all round
//! them and grass inside, the two end islands are hatched, and the curved road is dark, with white lines. A theme changes the two grays and leaves the colours of the stripe, of the hatch and
//! of the lines. The older file draws none of this: its figures are thin lines.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, Value};

use crate::stencil::family_general::figure::{Member, Path, grouped};
use crate::stencil::{MASTER_SHAPE_ID, number_text, put};

/// The fill of a curb: the theme's where the page has one, else gray.
const CURB_FILL: &str = "THEMEVAL(\"FillColor\",RGB(191,191,191))";
/// The fill of the curved road: the theme's where the page has one, else dark gray.
const ROAD_FILL: &str = "THEMEVAL(\"FillColor\",RGB(89,89,89))";
/// The fill of the grass inside an island.
const GRASS_FILL: &str = "RGB(112,173,71)";
/// The weight of the stripe, in points.
const STRIPE: f64 = 3.75;
/// The weights of the white lines of the road, 4.5 mm on paper along the edges and 2.1 mm in the middle, in points.
const EDGE_LINE: f64 = 4.5 * 72.0 / 25.4;
const MIDDLE_LINE: f64 = 2.1 * 72.0 / 25.4;
/// `LinePattern` 1, a full line.
const FULL: f64 = 1.0;
/// `LinePattern` 2, dashes.
const DASHED: f64 = 2.0;
/// The pattern of dashes two weights long with gaps of one, where the ends are flat (`LinePattern` 23).
const DASHES: f64 = 23.0;

/// Paints what master `id` has besides its own line; a master with nothing of that stays as it is.
pub(super) fn dress(id: &str, shape: &mut Shape) {
    let Some((stencil, name)) = id.split_once('.') else { return };
    match stencil {
        "parking-roads" => {}
        // The older file draws its curbs and islands as thin lines alone.
        "parking-roads-classic" => return super::older::thin(name, shape),
        _ => return,
    }
    match name {
        // The inner edge of the third corner curb and the outer one of the others are the same path: down the left side, round the corner and along the lower side.
        "corner-curb-1" | "curb-with-ramp" | "corner-curb-3" => filled(shape, CURB_FILL, &stripes(vec![super::radii::curb_edge()])),
        "intersection" => filled(shape, CURB_FILL, &stripes(super::radii::road_edges(&format!("Sheet.{MASTER_SHAPE_ID}!")))),
        "center-island-1" => island(shape, super::radii::island_outline),
        "center-island-2" => island(shape, super::radii::round_box),
        "end-island-1" | "end-island-2" => hatch(shape),
        "curved-road" => filled(shape, ROAD_FILL, &road_lines()),
        _ => {}
    }
}

/// Fills the figure of `shape` with `fill` and lays `members` on it.
fn filled(shape: &mut Shape, fill: &str, members: &[Member]) {
    put(&mut Arc::make_mut(&mut shape.sheet).cells, "FillForegnd", Cell::with_formula(fill, None));
    under(shape, members);
}

/// Lays `members` on the figure of `shape`, which the group draws itself behind them, so that the whole width of a stripe shows.
fn under(shape: &mut Shape, members: &[Member]) {
    put(&mut Arc::make_mut(&mut shape.sheet).cells, "DisplayMode", Cell::constant(Value::from_text("1")));
    grouped(shape, members);
}

/// The grass inside an island, where it has one, and the stripe all round it. `outline` gives the outline of the island, its formulas led by the name of a shape.
fn island(shape: &mut Shape, outline: fn(&str) -> Path) {
    let lead = format!("Sheet.{MASTER_SHAPE_ID}!");
    let lawn = outline(&lead).unlined().hidden_when(format!("NOT({lead}User.Lawn)"));
    let grass = Member::new("Lawn", vec![lawn, super::radii::grass(&lead)])
        .cell("FillForegnd", Cell::with_formula(GRASS_FILL, None))
        .cell("FillPattern", number(1.0));
    let mut members = vec![grass];
    members.extend(stripes(vec![outline(&lead).open()]));
    under(shape, &members);
}

/// The colours of the hatch, black lines on white; its pattern is the `FillPattern` the tables write.
fn hatch(shape: &mut Shape) {
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    put(cells, "FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
    put(cells, "FillBkgnd", Cell::with_formula("RGB(255,255,255)", None));
    put(cells, "FillGradientEnabled", number(0.0));
}

/// The black stripe along `edges` with yellow dashes on it, each twice as long as the black between two of them.
fn stripes(edges: Vec<Path>) -> Vec<Member> {
    vec![line("Stripe", edges.clone(), "RGB(0,0,0)", STRIPE, FULL), line("Stripe dashes", edges, "RGB(255,204,0)", STRIPE, DASHES)]
}

/// The white lines of the curved road: one along each edge and a dashed one in the middle.
fn road_lines() -> Vec<Member> {
    let lead = format!("Sheet.{MASTER_SHAPE_ID}!");
    let white = "RGB(255,255,255)";
    vec![
        line("Edge lines", super::radii::bend_edges(&lead).to_vec(), white, EDGE_LINE, FULL),
        line("Middle line", vec![super::radii::bend_middle(&lead)], white, MIDDLE_LINE, DASHED),
    ]
}

fn number(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

/// A member that draws `edges` with a line of `points` points, flat ends, the colour `colour` and the pattern `pattern`.
fn line(name: &'static str, edges: Vec<Path>, colour: &str, points: f64, pattern: f64) -> Member {
    Member::new(name, edges)
        .cell("LineColor", Cell::with_formula(colour, None))
        .cell("LineWeight", number(points / 72.0).with_unit("PT"))
        .cell("LinePattern", number(pattern))
        .cell("LineCap", number(1.0))
        .cell("LockFromGroupFormat", number(1.0).with_unit("BOOL"))
}
