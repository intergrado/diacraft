//! The stamps that DiaCraft's data in a drawing goes by, for the drawings a test writes by hand.

use diacraft_doc::Shape;

use crate::ext::fingerprint::{Outline, OutlineKind, master_frame_fp, master_geometry_fp, outline_fp};

/// The stamp of the `Geometry` sections of a master's shape, as an `as-master` item says it.
pub fn master_geometry(shape: &Shape) -> String {
    master_geometry_fp(shape).text()
}

/// The stamp of the formulas of the frame of a master's shape, as a `frame-as-master` item says it.
pub fn master_frame(shape: &Shape) -> String {
    master_frame_fp(shape).text()
}

/// The fingerprint of the outline of a custom shape that says a path, a view box and a type and nothing else.
pub fn custom_outline(path: &str, view_box: &str, shape_type: &str) -> String {
    let mut outline = Outline::new(OutlineKind::Custom);
    (outline.path, outline.view_box, outline.shape_type) = (Some(path), Some(view_box), Some(shape_type));
    outline_fp(&outline).text()
}

/// The fingerprint of the outline of a custom shape that says a path and a view box and no type.
pub fn untyped_outline(path: &str, view_box: &str) -> String {
    let mut outline = Outline::new(OutlineKind::Custom);
    (outline.path, outline.view_box) = (Some(path), Some(view_box));
    outline_fp(&outline).text()
}

/// The fingerprint of the outline of a polyline or a polygon.
pub fn points_outline(points: &str, view_box: &str) -> String {
    let mut outline = Outline::new(OutlineKind::Points);
    (outline.path, outline.view_box) = (Some(points), Some(view_box));
    outline_fp(&outline).text()
}
