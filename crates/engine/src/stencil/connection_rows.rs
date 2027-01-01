//! The `Connection` rows of a master: its points in the box it has on a page of either units.

use diacraft_doc::Section;

use super::{Factor, MAX_POINTS, MasterSpec, Point, Units, plain, row};

/// The ratios of a US box to a metric one for a fixed length across and up.
pub(in crate::stencil) fn box_ratios(metric: (f64, f64), us: (f64, f64)) -> (f64, f64) {
    let ratio = |us: f64, metric: f64| if metric.abs() > 1.0e-9 { us / metric } else { 1.0 };
    (ratio(us.0, metric.0), ratio(us.1, metric.1))
}

/// The `Connection` section: a row for each point, `IX` 0 up, at most [`MAX_POINTS`].
pub(in crate::stencil) fn connections(spec: &MasterSpec) -> Section {
    connections_at(spec, Units::Metric, (spec.width, spec.height))
}

/// [`connections`] for a box of `size` on a page of `units`.
pub(super) fn connections_at(spec: &MasterSpec, units: Units, size: (f64, f64)) -> Section {
    let ratios = match units {
        Units::Us => box_ratios((spec.width, spec.height), spec.size_in(Units::Us)),
        Units::Metric => (1.0, 1.0),
    };
    connection_section(spec.points, size, Factor::Shape, ratios)
}

/// The `Connection` section of `points` in a box of `w` by `h`; a fixed distance in one follows the drop scale by the factor `of` reads, and the US box by `ratios`.
pub(in crate::stencil) fn connection_section(points: &[Point], (w, h): (f64, f64), of: Factor, ratios: (f64, f64)) -> Section {
    let mut section = Section::new("Connection", None);
    for (i, p) in points.iter().take(MAX_POINTS).enumerate() {
        let ix = u32::try_from(i).unwrap_or(u32::MAX);
        let (x, y) = (p.x.scaled(ratios.0), p.y.scaled(ratios.1));
        section.rows.push(row(
            ix,
            None,
            vec![("X", x.cell(w, h, of)), ("Y", y.cell(w, h, of)), ("DirX", plain(p.dx)), ("DirY", plain(p.dy)), ("Type", plain(0.0))],
        ));
    }
    section
}
