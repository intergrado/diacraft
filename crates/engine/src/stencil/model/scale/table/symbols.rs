//! The rows of the plan symbols and of the small things a plan is marked with: a symbol keeps its size on paper and has no drawing scale, but for the masters a source shows at one.

use super::super::Extent::{Box, Line};
use super::super::Grade::{Lists, Measured as Observed};
use super::super::{MasterScale, Ratio, StencilScale, UnitScale};
use super::{BASE, EIGHTH, ON_PAPER, QUARTER, R1_50, R1_100, SYMBOLS_48, SYMBOLS_50, plan_lists, plan_plausible};

/// A symbol with no drawing scale: 1:1.
pub(super) const UNSCALED: UnitScale = UnitScale::one(Observed, "no drawing scale: a symbol keeps its size on paper on a page of any scale");

/// Fifty times the blank-page size, a master that keeps its scale among symbols that have none.
const FIFTY: UnitScale = UnitScale::paper(R1_50, Observed, "fifty times the blank-page size on the metric Floor Plan (1:50)");

// ---- Plan symbols -------------------------------------------------------------------------------------------------------------------------------------

/// The metric form of these symbols is as large on paper on every page, but for the two lines. A master of one identity reads it on a US page too: those have no US form.
pub(super) const PLUMBING: StencilScale = StencilScale {
    metric: ON_PAPER,
    masters: &[
        MasterScale::of("boiler").us_size(Box(19.05, 25.4)),
        MasterScale::of("heating-cooling-coil").metric(UNSCALED),
        MasterScale::of("water-surface").metric(UNSCALED),
    ],
    ..plan_symbols("plumbing")
};

pub(super) const IRRIGATION: StencilScale = StencilScale {
    masters: &[
        spray_head("var_circ_spray_head"),
        spray_head("var_rect_spray_head"),
        MasterScale::of("backflow_preventer").metric(UnitScale::paper(
            Ratio::metric(200.0),
            Observed,
            "200 times its blank-page size on the 1:200 Site Plan",
        )),
    ],
    ..plan_symbols("irrigation")
};

/// A US Electrical and Telecom master that kept its drawing size on the 1:48 and 1:50 pages.
const KEPT_48: UnitScale = UnitScale::drawing(QUARTER, Observed, "kept its drawing size on the US 1:48 Floor Plan and the 1:50 crime-scene page");

/// The US Wire connecter: 96 in long on the 1:48 and 1:50 pages and 1 in on the blank page, which takes a scale past 1:8 and within eight of both pages.
const WIRE_US: UnitScale = UnitScale::drawing(EIGHTH, Observed, "96 in long on the US 1:48 and 1:50 pages and 1 in on the blank page: 1:96");

pub(super) const ELECTRICAL_TELECOM: StencilScale = StencilScale {
    us: UnitScale::one(Observed, "29 of 35 US masters keep their size on paper on the 1:48 and 1:50 pages: 1:1, provisionally"),
    masters: &[
        hundredfold("batten_fluores"),
        hundredfold("modular_fluores"),
        hundredfold("wire_connecter").us(WIRE_US).us_size(Line(2438.4)),
        fiftyfold("multi_light_bar").us(KEPT_48).us_size(Box(609.6, 139.7)),
        fiftyfold("office_fluores"),
        fiftyfold("service_panels").us(KEPT_48).us_size(Box(76.2, 304.8)),
        us_only("track_light", KEPT_48).us_size(Box(2438.4, 152.4)),
        us_only("troffer_fluores", KEPT_48),
        us_only("surface_fluores", KEPT_48),
        us_only("surface_ceiling_light", UnitScale::one(Observed, "0.25 in on paper on the US 1:48 and 1:50 pages")).us_size(Box(6.35, 6.35)),
    ],
    ..plan_symbols("electrical-telecom")
};

// Sources: M5, M20.

pub(super) const VIDEO_SURVEILLANCE: StencilScale = StencilScale {
    masters: &[MasterScale::of("camera").us_size(Box(9.525, 6.35)), hundredfold("wire_connecter").us(WIRE_US)],
    ..plan_symbols("video-surveillance")
};

pub(super) const ALARM_ACCESS_CONTROL: StencilScale =
    StencilScale { masters: &[MasterScale::of("card_access").us_size(Box(6.35, 6.35))], ..plan_symbols("alarm-access-control") };

pub(super) const INITIATION_ANNUNCIATION: StencilScale =
    StencilScale { masters: &[MasterScale::of("multiplex_panel").us_size(Box(6.35, 6.35))], ..plan_symbols("initiation-annunciation") };

pub(super) const HVAC_EQUIPMENT: StencilScale = StencilScale {
    masters: &[MasterScale::of("rotary_pump").us_size(Box(9.525, 9.525)), MasterScale::of("propeller-fan").metric(ON_PAPER).us(ON_PAPER)],
    ..plan_symbols("hvac-equipment")
};

pub(super) const PIPES_1: StencilScale = StencilScale { masters: &[MasterScale::of("crossings").us_size(Line(25.4))], ..plan_symbols("pipes-1") };

pub(super) const PIPES_2: StencilScale = StencilScale { masters: &[MasterScale::of("butt_welds").us_size(Line(25.4))], ..plan_symbols("pipes-2") };

pub(super) const VALVES_1: StencilScale = StencilScale {
    masters: &[MasterScale::of("in_line_valves").us_size(Box(12.7, 6.35)), MasterScale::of("characterised_port").metric(SYMBOLS_50).us(SYMBOLS_48)],
    ..plan_symbols("valves-1")
};

pub(super) const VALVES_2: StencilScale =
    StencilScale { masters: &[MasterScale::of("in_line_valves").us_size(Box(12.7, 6.35))], ..plan_symbols("valves-2") };

// ---- Symbols among other plan things ------------------------------------------------------------------------------------------------------------------

/// Space Plan resources are drawn at 1:100, but for the four markers of its people and machines.
pub(super) const SPACE_PLAN_RESOURCES: StencilScale = StencilScale {
    metric: UnitScale::paper(R1_100, Lists, "1:100 by its design-scale row"),
    masters: &[
        MasterScale::of("asset").metric(UNSCALED).us(UNSCALED),
        MasterScale::of("computer").metric(UNSCALED).us(UNSCALED),
        MasterScale::of("person").metric(UNSCALED).us(UNSCALED),
        MasterScale::of("printer").metric(UNSCALED).us(UNSCALED),
    ],
    ..plan_lists("space-plan-resources")
};

/// The older set of Office Equipment has three outlets without a scale; its other masters are as the newer stencil's.
pub(super) const OFFICE_EQUIPMENT_CLASSIC: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("power_point").metric(UNSCALED),
        MasterScale::of("switch").metric(UNSCALED).us(UNSCALED),
        MasterScale::of("telephone_jack").metric(UNSCALED).us(UNSCALED),
        // A thing drawn at its real size: its master has a scale at 1:1 too, and holds a drop factor of its own.
        MasterScale::of("monitor")
            .metric(UnitScale::one(Observed, "1:1 with a scale: a thing drawn at its real size").typed(4.0).held(0.01))
            .us(UnitScale::drawing(QUARTER, Observed, "1/4 in = 1 ft: a thing drawn at its real size").held(1.0 / 48.0)),
    ],
    ..plan_plausible("office-equipment-classic")
};

/// A plan symbol stencil: no drawing scale, metric or US.
const fn plan_symbols(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: UNSCALED, us: UNSCALED, ..BASE }
}

/// A spray head of Irrigation: a hundred times its blank-page size on the 1:200 page.
const fn spray_head(master: &'static str) -> MasterScale {
    MasterScale::of(master)
        .metric(UnitScale::paper(R1_100, Observed, "a hundred times its blank-page size on the metric Site Plan (1:200)"))
        .us(UnitScale::drawing(EIGHTH, Observed, "1/8 in = 1 ft on the US page"))
}

// Sources: M5, M20.

/// An Electrical and Telecom master a hundred times its blank-page size on the 1:50 Floor Plan.
const fn hundredfold(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(UnitScale::paper(R1_100, Observed, "a hundred times its blank-page size on the metric Floor Plan (1:50)"))
}

/// An Electrical and Telecom master fifty times its blank-page size on the 1:50 Floor Plan.
const fn fiftyfold(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(FIFTY)
}

/// A master of the US file only, at its US scale whichever page it is built for.
const fn us_only(master: &'static str, scale: UnitScale) -> MasterScale {
    MasterScale::of(master).metric(scale).us(scale)
}
