//! The rows of the three crime-scene stencils: a room's furniture at 1/4 in = 1 ft, the evidence markers at 3/32 in = 1 ft, the outdoor pieces at 1 in = 20 ft, and the
//! labels, compass and title blocks that are paper.

use super::super::Extent::Box;
use super::super::Grade::{Lists, Measured as Observed, Plausible};
use super::super::{MasterScale, Ratio, StencilScale, UnitScale};
use super::symbols::UNSCALED;
use super::{QUARTER, measured_scale, plan_lists, plan_plausible, us_unknown};

/// 3/32 in = 1 ft, 1:128, as millimetres on the metric page.
const MARKERS: UnitScale = UnitScale::paper(Ratio::measured(2.38125, 304.8), Observed, "3/32 in = 1 ft on the metric page (1:128)");

/// 1 in = 20 ft, 1:240.
const TWENTY_FEET: UnitScale = UnitScale::paper(Ratio::inch_to_feet(20.0), Observed, "1 in = 20 ft on the metric page (1:240)");

pub(super) const CRIME_SCENE_INDOOR: StencilScale = StencilScale {
    metric: UnitScale::paper(QUARTER, Lists, "1/4 in = 1 ft by its lists (a 10 by 8 ft room, a 30 in door); a US scale in a file opened as metric"),
    us: us_unknown(QUARTER),
    masters: &[
        MasterScale::of("room").us_size(Box(3048.0, 2438.4)),
        MasterScale::of("lamp").metric(measured_scale(Ratio::measured(3.57, 457.2), "3.57 mm on the blank page, 457.2 mm on the 1:50 page")),
        MasterScale::of("dimension_line")
            .metric(measured_scale(Ratio::measured(35.4, 6096.0), "35.4 mm on the blank page, 6,096 mm on the 1:50 page")),
        MasterScale::of("window").metric(measured_scale(Ratio::measured(6.25, 304.8), "6.25 mm on paper to 304.8 mm")),
        MasterScale::of("lamp_side").metric(MARKERS),
        MasterScale::of("reference_point").metric(MARKERS),
        MasterScale::of("telephone").metric(MARKERS),
        MasterScale::of("scale_label").metric(TWENTY_FEET),
        MasterScale::of("scale_symbol").metric(TWENTY_FEET),
        MasterScale::of("compass").metric(UNSCALED),
        MasterScale::of("text_block").metric(UNSCALED),
        MasterScale::of("title_block").metric(UNSCALED),
    ],
    ..plan_lists("crime-scene-indoor")
};

pub(super) const CRIME_SCENE_EVIDENCE: StencilScale = StencilScale {
    metric: MARKERS,
    us: us_unknown(QUARTER),
    masters: &[
        MasterScale::of("generic_evidence")
            .metric(measured_scale(Ratio::measured(16.68, 2133.6), "16.68 mm on the blank page, 2,133.6 mm on the 1:50 page")),
        body("arm"),
        body("body_outline"),
        body("body_outline_side"),
        body("head"),
        body("leg"),
        body("torso"),
        MasterScale::of("camera").metric(TWENTY_FEET),
        MasterScale::of("compass").metric(UNSCALED),
    ],
    ..plan_plausible("crime-scene-evidence")
};

pub(super) const CRIME_SCENE_OUTDOOR: StencilScale = StencilScale {
    metric: UnitScale::paper(Ratio::inch_to_feet(20.0), Plausible, "1 in = 20 ft (1:240), plausible (a 5.1 m car, an 18 m street)"),
    us: us_unknown(Ratio::inch_to_feet(20.0)),
    masters: &[
        MasterScale::of("cactus").metric(measured_scale(QUARTER, "63.5 mm on the blank page, 3,048 mm on the 1:50 page: 48 times, not 240")),
        MasterScale::of("reference_point").metric(MARKERS),
        MasterScale::of("compass").metric(UNSCALED),
        MasterScale::of("text_block").metric(UNSCALED),
        MasterScale::of("title_block").metric(UNSCALED),
    ],
    ..plan_plausible("crime-scene-outdoor")
};

/// The parts of a body keep the 1/4 in = 1 ft of the room.
const fn body(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(UnitScale::paper(QUARTER, Plausible, "1/4 in = 1 ft, plausible (a 1.8 m body outline)"))
}
