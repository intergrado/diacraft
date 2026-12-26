//! **The curbs of Parking and Roads** (`stencil-rules.md`): bands filled gray, with a stripe along the edge at the road, black
//! with yellow dashes as long as their gaps on it. The theme changes the fill and leaves the two colours of the stripe.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, Value};

use crate::stencil::family_general::figure::{E, Member, Path, f, grouped, h, w};
use crate::stencil::{number_text, put};

/// The fill of a curb: the theme's where the page has one, else gray.
const FILL: &str = "THEMEVAL(\"FillColor\",RGB(191,191,191))";
/// The weight of the stripe, in points.
const STRIPE: f64 = 3.75;
/// The pattern of dashes as long as their gaps (`LinePattern` 9).
const DASHES: f64 = 9.0;
/// Where the arc of radius 0.82 at a corner of the box is crossed by its middle angle, from the corner outside the box.
const VIA: f64 = 1.240_172_439;

/// Fills the curbs of master `id` and lays the stripe on them; a master that has no curbs stays as it is.
pub(super) fn dress(id: &str, shape: &mut Shape) {
    let edges = match id {
        "parking-roads.corner-curb-3" => corner(),
        "parking-roads.intersection" | "parking-roads-classic.intersection" => crossing(),
        _ => return,
    };
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    put(cells, "FillForegnd", Cell::with_formula(FILL, None));
    // The group draws its own bands behind the members, so that the whole width of the stripe shows.
    put(cells, "DisplayMode", Cell::constant(Value::from_text("1")));
    grouped(shape, &[line("Stripe", edges.clone(), "RGB(0,0,0)", 1.0), line("Stripe dashes", edges, "RGB(255,204,0)", DASHES)]);
}

/// The inner edge of the corner curb: down the left side of the box and along its lower one.
fn corner() -> Vec<Path> {
    vec![Path::from(w(0.0), h(1.0)).line(w(0.0), h(0.0)).line(w(1.0), h(0.0)).open()]
}

/// The edges of the four curbs at the road: a quarter circle of radius 0.82 about a point outside each corner of the box.
fn crossing() -> Vec<Path> {
    let far = 1.0 - VIA;
    let quarter = |from: (E, E), to: (E, E), via: (E, E)| {
        let (x, y) = from;
        Path::from(x, y).arc(to, via, f("Width/Height")).open()
    };
    vec![
        quarter((w(1.0), h(1.82)), (w(1.82), h(1.0)), (w(VIA), h(VIA))),
        quarter((w(1.82), h(0.0)), (w(1.0), h(-0.82)), (w(VIA), h(far))),
        quarter((w(0.0), h(-0.82)), (w(-0.82), h(0.0)), (w(far), h(far))),
        quarter((w(-0.82), h(1.0)), (w(0.0), h(1.82)), (w(far), h(VIA))),
    ]
}

/// A member that draws `edges` with a line of the stripe's weight, flat ends, the colour `colour` and the pattern `pattern`.
fn line(name: &'static str, edges: Vec<Path>, colour: &str, pattern: f64) -> Member {
    let number = |n: f64| Cell::constant(Value::from_text(&number_text(n)));
    Member::new(name, edges)
        .cell("LineColor", Cell::with_formula(colour, None))
        .cell("LineWeight", number(STRIPE / 72.0).with_unit("PT"))
        .cell("LinePattern", number(pattern))
        .cell("LineCap", number(1.0))
        .cell("LockFromGroupFormat", number(1.0).with_unit("BOOL"))
}
