//! What a template drops on its first page when it opens: swimlanes, an organization chart's first shape, or a BPMN pool.

use super::Measure;
use crate::stencil::Units;

/// The master an organization chart's template drops on its page: the Executive.
pub(crate) const ORG_CHART_SEED: &str = "orgchart.executive";

/// The master a BPMN pool is made by.
pub(crate) const POOL_SEED: &str = "bpmn.pool";

/// Where the left edge of every pool of the BPMN templates is, and how wide the pool is, in inches on a US Letter page.
pub(crate) const POOL_LEFT: f64 = 0.3;
pub(crate) const POOL_WIDTH: f64 = 10.4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seed {
    /// The lanes and phases of a cross-functional flowchart, and how thick a lane is in a drawing of each unit system.
    Swimlanes {
        lanes: usize,
        phases: usize,
        metric_thickness: Measure,
        us_thickness: Measure,
    },
    OrgChart,
    /// One BPMN pool with one lane, as wide as every pool of the BPMN templates and at the top of the page.
    Pool,
}

impl Seed {
    /// The built-in masters the seed drops: their stencils' files are what a template waits for in the browser besides its own stencils. The lanes of a cross-functional
    /// flowchart are made by a rule and drop no master.
    pub fn masters(self) -> &'static [&'static str] {
        match self {
            Seed::Swimlanes { .. } => &[],
            Seed::OrgChart => &[ORG_CHART_SEED],
            Seed::Pool => &[POOL_SEED],
        }
    }
}

/// How far right and how far up, in inches, what a BPMN template holds stands from its place on a US Letter page: on an A4 page 9 mm to the right and 3 mm down, which is the middle of that
/// page.
pub(crate) fn bpmn_shift(units: Units) -> (f64, f64) {
    match units {
        Units::Us => (0.0, 0.0),
        Units::Metric => (9.0 / 25.4, -3.0 / 25.4),
    }
}
