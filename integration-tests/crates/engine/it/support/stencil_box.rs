//! A box made from the stencil's Rectangle, which holds connection points (a drawn rectangle holds none): 0 bottom, 1 right, 2 top, 3 left and
//! 4 the centre.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::id_of;
use crate::run;

/// The stencil's Rectangle on page `page` between two opposite corners, dropped at their middle and sized to them. Returns its `ID`.
pub(crate) fn stencil_box_on(s: &mut Session, page: u32, [[x0, y0], [x1, y1]]: [[f64; 2]; 2]) -> u32 {
    let (left, bottom, width, height) = (x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs());
    let id = id_of(&run(s, "shape.drop", json!({"page": page, "master": "rectangle", "x": left + width / 2.0, "y": bottom + height / 2.0})));
    run(s, "shape.resize", json!({"page": page, "id": id, "x": left, "y": bottom, "width": width, "height": height}));
    id
}

/// [`stencil_box_on`] the first page.
pub(crate) fn stencil_box(s: &mut Session, corners: [[f64; 2]; 2]) -> u32 {
    stencil_box_on(s, 1, corners)
}
