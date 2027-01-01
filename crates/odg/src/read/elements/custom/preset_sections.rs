//! The `Geometry` sections of a preset that the reader draws at the size of the frame.

use super::space::Space;
use super::subpath::Subpath;
use super::{Parts, RowOut};
use crate::error::OdgError;
use crate::read::values::cells::{self, round9};
use crate::read::{Reader, cost};

/// The `Geometry` sections of the preset `name` at the frame's size: one section for each of its
/// paths, as `Rel` rows of values (a share of the frame, y flipped), each row and cell charged as it is made. `None` for a name the gallery
/// does not hold.
pub(super) fn preset_sections(r: &mut Reader, name: &str, space: Space, mods: &[f64]) -> Result<Option<Parts>, OdgError> {
    use kurbo::PathEl;
    let Some((geometry, dw, dh)) = super::preset::geometry_of(name, space.w, space.h, mods) else { return Ok(None) };
    if geometry.paths.len() > diacraft_doc::MAX_SECTIONS_PER_SHEET.saturating_sub(4) {
        return Err(OdgError::TooComplex { what: "subpaths in one shape", max: diacraft_doc::MAX_SECTIONS_PER_SHEET as u64 });
    }
    let share = |p: kurbo::Point| (round9(p.x / dw), round9(1.0 - p.y / dh));
    let mut out = Vec::with_capacity(geometry.paths.len());
    for sub in &geometry.paths {
        let mut rows: Vec<RowOut> = Vec::new();
        let mut start: Option<(f64, f64)> = None;
        let mut pen = (0.0, 0.0);
        for el in sub.path.elements() {
            let made: Option<RowOut> = match *el {
                PathEl::MoveTo(p) => {
                    let (x, y) = share(p);
                    start = Some((x, y));
                    pen = (x, y);
                    Some(("RelMoveTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y))]))
                }
                PathEl::LineTo(p) => {
                    let (x, y) = share(p);
                    pen = (x, y);
                    Some(("RelLineTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y))]))
                }
                PathEl::QuadTo(q, p) => {
                    let ((a, b), (x, y)) = (share(q), share(p));
                    pen = (x, y);
                    Some(("RelQuadBezTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y)), ("A", cells::plain(a)), ("B", cells::plain(b))]))
                }
                PathEl::CurveTo(c1, c2, p) => {
                    let ((a, b), (c, d), (x, y)) = (share(c1), share(c2), share(p));
                    pen = (x, y);
                    Some((
                        "RelCubBezTo",
                        vec![
                            ("X", cells::plain(x)),
                            ("Y", cells::plain(y)),
                            ("A", cells::plain(a)),
                            ("B", cells::plain(b)),
                            ("C", cells::plain(c)),
                            ("D", cells::plain(d)),
                        ],
                    ))
                }
                // A close is a line back to the subpath's first point, left out when the pen is there already.
                PathEl::ClosePath => start.filter(|s| *s != pen).map(|(x, y)| {
                    pen = (x, y);
                    ("RelLineTo", vec![("X", cells::plain(x)), ("Y", cells::plain(y))])
                }),
            };
            if let Some((ty, cells_out)) = made {
                if rows.len() >= diacraft_doc::MAX_ROWS_PER_SECTION {
                    return Err(OdgError::TooComplex { what: "rows in one subpath", max: diacraft_doc::MAX_ROWS_PER_SECTION as u64 });
                }
                r.take_items(cost::ROW)?;
                r.take_cells(cells_out.len())?;
                rows.push((ty, cells_out));
            }
        }
        r.take_items(cost::SECTION)?;
        let no_fill = sub.fill == super::preset::FillMode::None;
        out.push(Subpath { rows, no_fill, no_line: !sub.stroke, is_covered: false, set: out.len(), shade: sub.fill.shade() });
    }
    Ok(Some(out))
}
