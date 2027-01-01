//! The kind of route a connector is drawn in, by its own cells and its page's, and the `draw:type` that says it.

/// The number that says how a connector is drawn: its own cell's, or, where that is 0, the page's (`own` and `page`: `ShapeRouteStyle` and `RouteStyle`, or `ConLineRouteExt` and `LineRouteExt`),
/// or, where that says nothing either, 1: right angles, of straight lines. `None` for a connector with no such cell.
pub(super) fn drawn_kind(own: Option<f64>, page: Option<f64>) -> Option<f64> {
    let says = |kind: &f64| *kind != 0.0;
    own.map(|own| Some(own).filter(says).or(page.filter(says)).unwrap_or(1.0))
}

/// The `draw:type` of a connector drawn in the kinds `style` and `ext` ([`drawn_kind`] of each pair of cells), `None` for the default one, a right-angle route. Straight is 2, or 16 as the
/// Connectors menu writes it.
pub(super) fn type_of(style: Option<f64>, ext: Option<f64>) -> Option<&'static str> {
    match (style, ext) {
        (Some(2.0), Some(1.0)) | (Some(16.0), None | Some(1.0)) => Some("line"),
        (Some(1.0), Some(2.0)) => Some("curve"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/elements/shapes/connector_text/route_type/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/odg/src/write/elements/shapes/connector_text/route_type/kani_proofs.rs"]
mod kani_proofs;
