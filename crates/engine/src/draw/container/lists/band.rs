//! The band of a list of phases, which their titles lie in: how deep it is on a page, by the units the drawing's starting margin goes
//! by, and the depth a list keeps of its own.

use super::{Dir, EPS, Screen, own_role, row};
use crate::draw::Problem;
use crate::draw::container::page::Page;
use crate::stencil::Units;
use crate::stencil::swimlane::PHASE_BAND_ROW;

/// The least and the most paper inches a phase list's own band may be: `swimlane.create` takes no other, and a list that says otherwise has the usual one.
pub(in crate::draw::container) const PHASE_BAND_LIMITS: (f64, f64) = (0.1, 4.0);

/// The band of a list of phases that holds none of its own, in paper inches: 0.25 in a drawing in US units and 5 mm in a metric one.
pub(crate) fn phase_band_inches(units: Units) -> f64 {
    match units {
        Units::Us => 0.25,
        Units::Metric => 5.0 / 25.4,
    }
}

/// The band of a phase list that holds the length `held` (its `User.DiaCraftPhaseBand`) in drawing units where a paper inch is `k` of them, on a page in `units`:
/// `held` where it is a length within [`PHASE_BAND_LIMITS`], else the usual one ([`phase_band_inches`]). A number that is none (not finite) is no length.
pub(super) fn band_of(held: Option<f64>, k: f64, units: Units) -> f64 {
    let (least, most) = (PHASE_BAND_LIMITS.0 * k, PHASE_BAND_LIMITS.1 * k);
    held.filter(|b| b.is_finite() && *b >= least - EPS && *b <= most + EPS).unwrap_or(phase_band_inches(units) * k)
}

/// The length the list of phases `list` holds for its band, when it holds one that is within [`PHASE_BAND_LIMITS`]. The read is charged.
pub(super) fn own_band(page: &Page<'_>, list: u32) -> Result<Option<f64>, Problem> {
    page.work.charge(2)?;
    let held = page.sheet(list).and_then(|s| page.reader.worked().number_at(page.reader.resolver(), &s, &row(PHASE_BAND_ROW)));
    let (least, most) = (PHASE_BAND_LIMITS.0 * page.k, PHASE_BAND_LIMITS.1 * page.k);
    Ok(held.filter(|b| b.is_finite() && *b >= least - EPS && *b <= most + EPS))
}

/// How thick the band of the list of phases `list` is, in drawing units ([`band_of`]). The read is charged.
fn phase_band(page: &Page<'_>, list: u32) -> Result<f64, Problem> {
    Ok(band_of(own_band(page, list)?, page.k, Units::of_page(page.doc, page.id)))
}

/// How deep the band of the list of phases `list` is in its structure, whose lanes lie `dir` and have the box `lanes`, and whose phases have the boxes `phases` (all as a layout
/// sees them): as deep as the phases of another program that the list holds stand out before the lanes (ours), else what the list says ([`phase_band`]).
/// The reads are charged.
pub(in crate::draw::container) fn band_beside(page: &Page<'_>, list: u32, dir: Dir, lanes: Screen, phases: &[(u32, Screen)]) -> Result<f64, Problem> {
    for (id, b) in phases {
        page.work.charge(1)?;
        if own_role(page, *id)?.is_none() {
            let out = match dir {
                Dir::Down => lanes.t - b.t,
                Dir::Across => lanes.l - b.l,
            };
            return Ok(band_of(Some(out), page.k, Units::of_page(page.doc, page.id)));
        }
    }
    phase_band(page, list)
}
