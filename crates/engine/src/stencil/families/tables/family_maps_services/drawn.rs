//! What the drawings of the building services, plant and security masters need besides their looks (`data/family_maps_services.own.stab`): the solid posts of a gate and the
//! thinner lines of a shipping container's walls.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape};

use crate::stencil::family_general::figure::{Member, Path, f, grouped, h, mm_member};
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, art, put};

/// How high the posts of a gate are, and how wide: the wall's thickness, in millimetres of the drawing (the looks' `WALL`).
const POST_MM: f64 = 100.0;

/// What the drawing of the master `spec` describes, over the shape as its look built it.
pub(super) fn after(spec: &MasterSpec, shape: &mut Shape) {
    match spec.id {
        "valves-1.relief-angle" => relief_head(shape),
        "warehouse-shipping.gate" => gate_posts(shape),
        "warehouse-shipping.shipping-container" => {
            if let Some(drawing) = art::of(spec.id) {
                // The first path is the outline, which the look draws.
                art::over(drawing, 1, shape);
            }
        }
        _ => {}
    }
}

/// The filled head of the relief angle valve's arrow: a triangle 2 mm long of its 7.5 mm box, its tip at the arrow's end, solid in the line's colour.
fn relief_head(shape: &mut Shape) {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let frame = [format!("{group}!Width*0.5"), format!("{group}!Height*0.5"), format!("{group}!Width"), format!("{group}!Height")];
    let head = Path::shares(&[(-0.866667, 0.666667), (-0.6, 0.566667), (-0.6, 0.766667)]).unlined();
    let member = Member { frame: Some(frame), ..Member::new("Head", vec![head]) }
        .cell("FillForegnd", Cell::with_formula(&format!("{group}!LineColor"), None))
        .cell("FillPattern", Cell::with_formula("1", None))
        .cell("LinePattern", Cell::with_formula("0", None));
    grouped(shape, &[member]);
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    put(cells, "DisplayMode", Cell::with_formula("1", None));
    put(cells, "SelectMode", Cell::with_formula("0", None));
}

/// The hinge post and the latch post of a gate, solid in the line's colour: a member of the gate, which has no height, as high as the wall is thick and about its line.
fn gate_posts(shape: &mut Shape) {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let thick = mm_member(POST_MM);
    let post = |left: &str, right: &str| {
        Path::from(f(left), f("0")).line(f(right), f("0")).line(f(right), h(1.0)).line(f(left), h(1.0)).line(f(left), f("0")).unlined()
    };
    let posts = vec![post("0", &thick), post(&format!("Width-{thick}"), "Width")];
    let frame = [format!("{group}!Width*0.5"), format!("{group}!Height*0.5"), format!("{group}!Width"), thick.clone()];
    let member = Member { frame: Some(frame), ..Member::new("Posts", posts) }
        .cell("FillForegnd", Cell::with_formula(&format!("{group}!LineColor"), None))
        .cell("FillPattern", Cell::with_formula("1", None))
        .cell("LinePattern", Cell::with_formula("0", None));
    grouped(shape, &[member]);
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    // A group draws its own figure over its members otherwise.
    put(cells, "DisplayMode", Cell::with_formula("1", None));
    // The shape was one piece, and is one for the pointer still.
    put(cells, "SelectMode", Cell::with_formula("0", None));
}
