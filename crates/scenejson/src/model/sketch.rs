//! The hand-drawn look an element opens with: the six cells of a sketched shape.
use super::{cells::put, freehand};
use crate::{ImportError, scene::Element, setting::Setting, tables, work::Budget};
use diacraft_doc::Sheet;

/// Writes the sketch cells of `e`, whose `roughness` is above 0, and counts it when the drawing draws it clean for its points. `paths` is how many of its two paths
/// are painted, its outline and the outline of its fill.
pub(super) fn apply(sheet: &mut Sheet, e: &Element, roughness: f64, paths: u64, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let line_change = if roughness > 1. { tables::SKETCH_ROUGH_LINE_CHANGE } else { tables::SKETCH_LINE_CHANGE };
    for (name, n) in [
        ("SketchEnabled", 1.),
        ("SketchAmount", f64::from(tables::SKETCH_AMOUNT)),
        ("SketchLineChange", line_change),
        ("SketchFillChange", tables::SKETCH_FILL_CHANGE),
        ("SketchLineWeight", tables::SKETCH_LINE_WEIGHT),
        ("SketchSeed", seed(&e.seed)),
    ] {
        put(&mut sheet.cells, name, n, None, b)?;
    }
    if past_the_cap(e, paths, b)? {
        b.note("sketch_approximated", &e.id)?;
    }
    Ok(())
}

/// The element's `seed` modulo [`tables::SKETCH_SEEDS`], from 0 to 65,535; a seed that is missing or no whole number is 1.
fn seed(seed: &Setting) -> f64 {
    match seed {
        // Adding 0 turns the -0 of a negative multiple into 0.
        Setting::Number(n) if n.is_finite() && n.fract() == 0. => n.rem_euclid(tables::SKETCH_SEEDS) + 0.,
        _ => 1.,
    }
}

/// Whether the drawing draws `e` clean for its points: a sketch moves [`tables::SKETCH_MAX_POINTS`] of a shape at most, and on each piece of a painted
/// path that has a length the two ends and a point more than `SketchAmount` between them. Only a line or an arrow has pieces enough to pass it: every other outline has a few.
fn past_the_cap(e: &Element, paths: u64, b: &mut Budget<'_>) -> Result<bool, ImportError> {
    if !matches!(e.kind.as_str(), "line" | "arrow") {
        return Ok(false);
    }
    b.charge(u64::try_from(e.points.len()).map_err(|_| ImportError::limit())?, 0)?;
    // A closed path goes back to its start, a piece that its points leave out.
    let back = e.points.first().filter(|_| freehand::closed(e));
    let ends = e.points.iter().chain(back);
    let pieces = ends.clone().zip(ends.skip(1)).filter(|(from, to)| (to[0] - from[0]).hypot(to[1] - from[1]) > 0.).count();
    let per_piece = paths.saturating_mul(u64::from(tables::SKETCH_AMOUNT) + 2);
    Ok(u64::try_from(pieces).map_err(|_| ImportError::limit())?.saturating_mul(per_piece) > tables::SKETCH_MAX_POINTS)
}
