//! The scales of the stencils of Maps and Floor Plans, their drawing aids, Rack-mounted Equipment and the sampled assembly stencils: **one row per stencil**, the single place to correct.
//! Each row gives the metric and the US scale with what it rests on, and the masters that differ. Sizes are millimetres as the specifications write them.
//! The sizes the tester measured on pages are the scale tests' (`scale/measured.rs`).
//!
//! Sources: (the stencils' scales, the provisional symbol scales, US masters, the measured exceptions),
//! (the pages, the measured drops), each per-stencil spec's M5 and M20.

use super::Extent::{Box, Line, Width};
use super::Grade::{Lists, Measured as Observed, Plausible, Rule, Sample, Unknown};
use super::{Extent, MasterScale, Ratio, StencilScale, UnitScale};

/// A row with nothing but its id: the base of the table's rows.
const BASE: StencilScale =
    StencilScale { stencil: "", also: &[], metric: UnitScale::one(Unknown, ""), us: UnitScale::one(Unknown, ""), masters: &[] };

const R1_100: Ratio = Ratio::metric(100.0);
const R1_50: Ratio = Ratio::metric(50.0);
/// 1/8 in = 1 ft, 1:96.
const EIGHTH: Ratio = Ratio::per_foot(0.125);
/// 1/4 in = 1 ft, 1:48.
const QUARTER: Ratio = Ratio::per_foot(0.25);

/// The US scale of a stencil the samples give.
const US_SAMPLE: UnitScale = UnitScale::drawing(EIGHTH, Sample, "1/8 in = 1 ft in a public sample's US file (1 repository, version not known)");
/// The metric scale the stencil's size lists give.
const LISTS_100: UnitScale = UnitScale::paper(R1_100, Lists, "1:100, the stencil's size lists stand in that ratio to the blank-page sizes");

/// The metric scale only believable sizes give.
const PLAUSIBLE_100: UnitScale =
    UnitScale::paper(R1_100, Plausible, "1:100, plausible only (the blank-page sizes times 100 are believable real sizes)");

/// The provisional metric scale of building-service and security symbols.
const SYMBOLS_50: UnitScale = UnitScale::paper(R1_50, Rule, "1:50 provisionally, where the measured drops agree");

/// The provisional US scale of building-service and security symbols.
const SYMBOLS_48: UnitScale =
    UnitScale::drawing(QUARTER, Rule, "1/4 in = 1 ft (1:48) provisionally; the US sizes are the drops measured in drawing units");

/// A drawing aid's scale.
const AID: UnitScale =
    UnitScale::one(Rule, "a paper-sized drawing aid (User.AntiScale 1 in its spec): 1:1, so that a drop beyond the range keeps its size on paper");

/// A map piece's scale.
const MAP: UnitScale = UnitScale::one(Rule, "our reading (map symbols): opened only by the unscaled directional map templates");

// ---- Walls, Shell and Structure ---------------------------------------------------------------------------------------------------------------------

// Sources: walls-shell-structure.md M5, M20.

pub(super) const WALLS_SHELL_STRUCTURE: StencilScale = StencilScale {
    masters: &[
        // The US Door of a sample: 30 by 6 in, in drawing units.
        MasterScale::of("door").us_size(Box(762.0, 152.4)),
        // 20 mm on the blank page and 1,000 mm on the 1:50 Floor Plan: a 1:50 master; the US one stays an inch square on paper (1:1).
        MasterScale::of("grid_origin")
            .metric(measured_scale(R1_50, "20 mm on the blank page, 1,000 mm on the metric Floor Plan (1:50)"))
            .us(UnitScale::one(Observed, "1 in square on paper on the US 1:48 and 1:50 pages"))
            .us_size(Box(25.4, 25.4)),
    ],
    ..plan_sampled("walls-shell-structure")
};

const BUILDING_CORE: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("straight_staircase")
            .metric(data_sized(R1_100, "sized from its data; 2,388 by 914 mm on the metric Floor Plan"))
            .metric_size(Box(2388.0, 914.0)),
        MasterScale::of("elevator")
            .metric(data_sized(R1_100, "sized from its data; about 2,709 by 2,489 mm on the metric Floor Plan"))
            .metric_size(Box(2709.0, 2489.0)),
        // Masters that kept a size of their own data on the blank page, which is no paper size at 1:100 (M5): their size is in drawing units, the least size they
        // keep.
        MasterScale::of("ornamental_stair")
            .metric(data_sized(R1_100, "254 mm square on the blank page: a size of its own data"))
            .metric_size(Box(254.0, 254.0)),
        MasterScale::of("scissor_staircase")
            .metric(data_sized(R1_100, "914.4 by 19.81 mm on the blank page: a size of its own data"))
            .metric_size(Box(914.4, 19.81)),
        MasterScale::of("spiral_staircase")
            .metric(data_sized(R1_100, "610 mm square on the blank page: a size of its own data"))
            .metric_size(Box(610.0, 610.0)),
        MasterScale::of("capsule_elevator")
            .metric(data_sized(R1_100, "2,489 by 2,707 mm on the blank page: a size of its own data"))
            .metric_size(Box(2489.0, 2707.0)),
        MasterScale::of("freight_elevator")
            .metric(data_sized(R1_100, "2,709 by 2,489 mm on the blank page: a size of its own data"))
            .metric_size(Box(2709.0, 2489.0)),
        // The size read on a page of 1:1 was scaled twice; the older file's copy holds 5,500 by 1,400 mm by the same reading.
        MasterScale::of("loading_dock").metric(data_sized(R1_100, "5,182 by 1,372 mm on a page of 1:100")).metric_size(Box(5182.0, 1372.0)),
    ],
    also: &["building-core-classic"],
    ..plan_sampled("building-core")
};

const CABINETS: StencilScale = StencilScale {
    masters: &[MasterScale::of("l_shaped_countertop")
        .metric(data_sized(R1_100, "sized from its data; 1,270 mm square on the metric Home Plan"))
        .metric_size(Box(1270.0, 1270.0))
        .us_size(Box(1270.0, 1270.0))],
    also: &["cabinets-classic"],
    ..plan_sampled("cabinets")
};

const CUBICLES: StencilScale = StencilScale {
    masters: &[MasterScale::of("corner_surface")
        .metric(UnitScale::one(Observed, "50.8 mm square on paper at 1:25 and at 1:100: paper-sized"))
        .us_size(Box(1219.2, 1219.2))],
    also: &["cubicles-classic"],
    ..plan_sampled("cubicles")
};

const GARDEN_ACCESSORIES: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("masonry_fence")
            .metric(data_sized(R1_100, "2,438.4 by 190 mm on the 1:50 and 1:200 pages; its height is no blank-page height times a scale"))
            .metric_size(Box(2438.4, 190.0)),
        MasterScale::of("chain_link_gate")
            .metric(measured_scale(Ratio::measured(10.01, 1100.0), "10.01 mm on the blank page, 1,100 mm on the 1:50 and 1:200 pages")),
        pathway("brick_pathway_1"),
        pathway("brick_pathway_2"),
        pathway("brick_pathway_3"),
        pathway("brick_pathway_4"),
        pathway("brick_pathway_5"),
        pathway("brick_pathway_6"),
        pathway("cobblestone_pathway_1"),
        pathway("cobblestone_pathway_2"),
        pathway("cobblestone_pathway_3"),
        pathway("cobblestone_pathway_4"),
    ],
    also: &["garden-accessories-classic"],
    ..plan_lists("garden-accessories")
};

const PLUMBING: StencilScale = StencilScale {
    metric: UnitScale::paper(
        R1_50,
        Observed,
        "all 22 metric drops on the 1:50 plan are fifty times their blank-page sizes, which replaces the estimate of 1:100",
    ),
    us: us_unknown(R1_50),
    masters: &[MasterScale::of("boiler")
        .us(UnitScale::drawing(QUARTER, Observed, "0.75 by 1 in on the blank US page and 36 by 48 in on the 1:48 plumbing page: 1:48"))
        .us_size(Box(914.4, 1219.2))],
    ..plan_plausible("plumbing")
};

/// Drain, Waste and Vent Fittings, which is DiaCraft's own: every length of a part is a length of the world.
const DWV_FITTINGS: StencilScale = StencilScale {
    stencil: "dwv-fittings",
    metric: UnitScale::drawing(Ratio::metric(20.0), Rule, "1:20, DiaCraft's own choice for a drawing of pipes"),
    us: UnitScale::drawing(Ratio::inch_to_feet(1.0), Rule, "1 in = 1 ft, DiaCraft's own choice for a drawing of pipes"),
    ..BASE
};

const IRRIGATION: StencilScale = StencilScale {
    metric: UnitScale::paper(
        Ratio::metric(200.0),
        Observed,
        "nine of eleven metric drops on the 1:200 Site Plan are 200 times their blank-page sizes",
    ),
    us: us_unknown(Ratio::metric(200.0)),
    masters: &[spray_head("var_circ_spray_head"), spray_head("var_rect_spray_head")],
    ..plan_plausible("irrigation")
};

const HVAC_DUCTWORK: StencilScale = StencilScale {
    // The Variable bend kept a size of its own data on the blank page (M5): its size is in drawing units.
    masters: &[MasterScale::of("variable_bend")
        .metric(data_sized(R1_100, "750 mm square on the blank page: a size of its own data"))
        .metric_size(Box(750.0, 750.0))],
    ..plan_plausible("hvac-ductwork")
};

const WAREHOUSE_SHIPPING: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("container_ramp")
            .metric(data_sized(R1_100, "its length from its data; 7,620 by 1,930 mm on the metric Plant Layout"))
            .metric_size(Box(7620.0, 1930.0)),
        // The Shipping container sizes itself from its data (M5).
        MasterScale::of("shipping_container")
            .metric(data_sized(R1_100, "2,438 by 6,096 mm on the blank page: the size its data name"))
            .metric_size(Box(2438.0, 6096.0)),
    ],
    ..plan_plausible("warehouse-shipping")
};

const PARKING_ROADS: StencilScale = StencilScale {
    metric: UnitScale::paper(Ratio::metric(500.0), Plausible, "1:500, plausible (an end island one 5 m stall long, a 6 m kerb radius)"),
    us: us_unknown(Ratio::metric(500.0)),
    masters: &[
        MasterScale::of("parking_strip_1")
            .metric(data_sized(Ratio::metric(500.0), "laid out from its data; about 9,453 by 5,553.51 mm on the metric Site Plan"))
            .metric_size(Box(9453.0, 5553.51)),
        parking("parking_stall_1", 4370.55, 5553.51),
        parking("parking_stall_2", 6391.86, 10251.98),
        parking("parking_strip_2", 11930.0, 10251.98),
        parking("radial_strip_1", 2500.0, 5000.0),
        parking("radial_strip_2", 2500.0, 10000.0),
        parking("parking_lane_1", 3731.97, 3050.0),
        parking("parking_lane_2", 12136.25, 4955.0),
        parking("road_junction_1", 16100.0, 11121.34),
        parking("road_junction_2", 9112.19, 9112.19),
        parking("straight_road", 6100.0, 15240.0),
    ],
    also: &["parking-roads-classic"],
    ..plan_plausible("parking-roads")
};

const SPORT_FIELDS: StencilScale = StencilScale {
    metric: UnitScale::paper(Ratio::metric(500.0), Lists, "1:500 by its lists (a tennis court drops 22 by 47.6 mm, a doubles court at 1:500)"),
    us: us_unknown(Ratio::metric(500.0)),
    masters: &[MasterScale::of("tennis_court").us_size(Box(10972.8, 23774.4))],
    also: &["sport-fields-recreation-classic"],
    ..plan_lists("sport-fields-recreation")
};

// ---- Crime scene ------------------------------------------------------------------------------------------------------------------------------------

const CRIME_SCENE_INDOOR: StencilScale = StencilScale {
    metric: UnitScale::paper(QUARTER, Lists, "1/4 in = 1 ft by its lists (a 10 by 8 ft room, a 30 in door); a US scale in a file opened as metric"),
    us: us_unknown(QUARTER),
    masters: &[
        MasterScale::of("room").us_size(Box(3048.0, 2438.4)),
        MasterScale::of("lamp").metric(measured_scale(Ratio::measured(3.57, 457.2), "3.57 mm on the blank page, 457.2 mm on the 1:50 page")),
    ],
    ..plan_lists("crime-scene-indoor")
};

const CRIME_SCENE_EVIDENCE: StencilScale = StencilScale {
    metric: UnitScale::paper(QUARTER, Plausible, "1/4 in = 1 ft, plausible (a 1.8 m body outline)"),
    us: us_unknown(QUARTER),
    masters: &[MasterScale::of("generic_evidence")
        .metric(measured_scale(Ratio::measured(16.68, 2133.6), "16.68 mm on the blank page, 2,133.6 mm on the 1:50 page"))],
    ..plan_plausible("crime-scene-evidence")
};

const CRIME_SCENE_OUTDOOR: StencilScale = StencilScale {
    metric: UnitScale::paper(Ratio::inch_to_feet(20.0), Plausible, "1 in = 20 ft (1:240), plausible (a 5.1 m car, an 18 m street)"),
    us: us_unknown(Ratio::inch_to_feet(20.0)),
    masters: &[MasterScale::of("cactus").metric(measured_scale(QUARTER, "63.5 mm on the blank page, 3,048 mm on the 1:50 page: 48 times, not 240"))],
    ..plan_plausible("crime-scene-outdoor")
};

/// A US Electrical and Telecom master that kept its drawing size on the 1:48 and 1:50 pages.
const KEPT_48: UnitScale = UnitScale::drawing(QUARTER, Observed, "kept its drawing size on the US 1:48 Floor Plan and the 1:50 crime-scene page");

/// The US Wire connecter: 96 in long on the 1:48 and 1:50 pages and 1 in on the blank page, which takes a scale past 1:8 and within eight of both pages.
const WIRE_US: UnitScale = UnitScale::drawing(EIGHTH, Observed, "96 in long on the US 1:48 and 1:50 pages and 1 in on the blank page: 1:96");

const ELECTRICAL_TELECOM: StencilScale = StencilScale {
    metric: UnitScale::paper(R1_50, Observed, "28 of 31 metric drops on the 1:50 Floor Plan are fifty times their blank-page sizes"),
    us: UnitScale::one(Observed, "29 of 35 US masters keep their size on paper on the 1:48 and 1:50 pages: 1:1, provisionally"),
    masters: &[
        hundredfold("batten_fluores"),
        hundredfold("modular_fluores"),
        hundredfold("wire_connecter").us(WIRE_US).us_size(Line(2438.4)),
        MasterScale::of("multi_light_bar").us(KEPT_48).us_size(Box(609.6, 139.7)),
        MasterScale::of("service_panels").us(KEPT_48).us_size(Box(76.2, 304.8)),
        us_only("track_light", KEPT_48).us_size(Box(2438.4, 152.4)),
        us_only("troffer_fluores", KEPT_48),
        us_only("surface_fluores", KEPT_48),
        us_only("surface_ceiling_light", UnitScale::one(Observed, "0.25 in on paper on the US 1:48 and 1:50 pages")).us_size(Box(6.35, 6.35)),
    ],
    ..symbols("electrical-telecom")
};

// Sources: M5, M20.

const VIDEO_SURVEILLANCE: StencilScale = StencilScale {
    metric: UnitScale::paper(R1_50, Observed, "19 metric drops on the 1:50 Security and Access Plan are fifty times their blank-page sizes"),
    masters: &[MasterScale::of("camera").us_size(Box(457.2, 304.8)), hundredfold("wire_connecter")],
    ..symbols("video-surveillance")
};

const ALARM_ACCESS_CONTROL: StencilScale =
    StencilScale { masters: &[MasterScale::of("card_access").us_size(Box(304.8, 304.8))], ..symbols("alarm-access-control") };

const INITIATION_ANNUNCIATION: StencilScale =
    StencilScale { masters: &[MasterScale::of("multiplex_panel").us_size(Box(304.8, 304.8))], ..symbols("initiation-annunciation") };

const HVAC_EQUIPMENT: StencilScale =
    StencilScale { masters: &[MasterScale::of("rotary_pump").us_size(Box(457.2, 457.2))], ..symbols("hvac-equipment") };

const PIPES_1: StencilScale = StencilScale { masters: &[MasterScale::of("crossings").us_size(Line(1219.2))], ..symbols("pipes-1") };

const PIPES_2: StencilScale = StencilScale { masters: &[MasterScale::of("butt_welds").us_size(Line(1219.2))], ..symbols("pipes-2") };

const VALVES_1: StencilScale = StencilScale { masters: &[MasterScale::of("in_line_valves").us_size(Box(609.6, 304.8))], ..symbols("valves-1") };

const VALVES_2: StencilScale = StencilScale { masters: &[MasterScale::of("in_line_valves").us_size(Box(609.6, 304.8))], ..symbols("valves-2") };

// Sources: M5, M20.

const POINTS_OF_INTEREST: StencilScale = StencilScale {
    metric: UnitScale::one(Rule, "1:1 provisionally for Points of Interest"),
    us: UnitScale::one(Observed, "the US You are here keeps its size on paper at 1:48, 1:50 and 1:120"),
    masters: &[MasterScale::of("you_are_here").us_size(Box(12.7, 20.066)), MasterScale::of("telephone").us_size(Box(12.7, 20.066))],
    also: &["points-of-interest-classic"],
    ..symbols("points-of-interest")
};

/// An unscaled control-logic stencil.
const CONTROL_LOGIC: UnitScale =
    UnitScale::one(Rule, "opened only by the 1:1 HVAC Control Logic Diagram; its unscaled drops identify no intrinsic scale");

const HVAC_CONTROLS: StencilScale = StencilScale { metric: CONTROL_LOGIC, us: CONTROL_LOGIC, ..symbols("hvac-controls") };

const HVAC_CONTROLS_EQUIPMENT: StencilScale = StencilScale {
    metric: CONTROL_LOGIC,
    us: CONTROL_LOGIC,
    masters: &[MasterScale::of("duct").us_size(Line(101.6))],
    ..symbols("hvac-controls-equipment")
};

// ---- Drawing aids -------------------------------------------------------------------------------------------------------------------------------------

// Sources.

const DIMENSIONING_ARCHITECTURAL: StencilScale = StencilScale {
    masters: &[
        MasterScale::of("horizontal-baseline").us_size(Width(25.4)),
        MasterScale::of("centerline").us_size(Box(0.0, 0.0)),
        MasterScale::of("room-measure").us_size(Box(50.0, 50.0)),
    ],
    ..aids("dimensioning-architectural")
};

const DIMENSIONING_ENGINEERING: StencilScale = StencilScale {
    masters: &[MasterScale::of("room-measure").metric_size(Box(50.0, 50.0)).us_size(Box(50.8, 50.8))],
    ..aids("dimensioning-engineering")
};

/// The rack's two dimension lines are 1:1, not its stencil's 1:20: 25 by 7 mm on an unscaled page, and 500 by 140 mm still on the 1:20 Rack Diagram.
const RACK_DIMENSION_LINE: UnitScale = UnitScale::one(Rule, "drawn at 1:1: its catalogued drop size on an unscaled page");

const RACK_EQUIPMENT: StencilScale = StencilScale {
    stencil: "rack-equipment",
    metric: UnitScale::paper(
        Ratio::metric(20.0),
        Lists,
        "drawn at 1:20 (its Height and OneUHeight rows give the real size); all 19 measured on the metric 1:20 Rack Diagram",
    ),
    us: us_unknown(Ratio::metric(20.0)),
    masters: &[
        MasterScale::of("dimensioning-horizontal").metric(RACK_DIMENSION_LINE).us(RACK_DIMENSION_LINE),
        MasterScale::of("dimensioning-vertical").metric(RACK_DIMENSION_LINE).us(RACK_DIMENSION_LINE),
    ],
    ..BASE
};

// ---- Part and Assembly Drawing ------------------------------------------------------------------------------------------------------------------------

/// An assembly stencil no source gives a scale for: 1:1, as before.
const ASSEMBLY: UnitScale = UnitScale::one(Unknown, "the template passes read no master scale; 1:1 as before");

/// The one master of an assembly stencil that keeps its drawing size on the blank page at 1:1 and on the 1:10 page: any scale from 1:1.25 to 1:8 does, 1:4 provisionally.
const KEPT_ON_BOTH: UnitScale = UnitScale::drawing(
    Ratio::metric(4.0),
    Rule,
    "the same drawing size on the blank page (1:1) and the metric 1:10 page; any scale within eight of both (1:1.25 to 1:8) does, 1:4 provisionally",
);

const ASSEMBLY_US: UnitScale = UnitScale::one(Rule, "the US size in drawing units on the 1:4 page, within the range of a 1:1 master");
// Sources.

/// A US master that the blank page and the 1:4 page both show at its size on paper: antiscaled on both, which takes a scale past 1:32.
const PAPER_SIZED_US: UnitScale =
    UnitScale::drawing(EIGHTH, Observed, "its size on paper on the blank US page and on the 1:4 page, which takes a scale past 1:32: 1:96");

const ME_FASTENERS_1: StencilScale = StencilScale {
    masters: &[MasterScale::of("hex-head").metric(KEPT_ON_BOTH).us(ASSEMBLY_US).metric_size(Box(15.0, 5.0)).us_size(inches(0.75, 0.25))],
    ..assembly("me-fasteners-1")
};

const ME_SPRINGS_BEARINGS: StencilScale = StencilScale {
    masters: &[MasterScale::of("helical-spring").metric(KEPT_ON_BOTH).us(ASSEMBLY_US).metric_size(Box(30.0, 40.0)).us_size(inches(1.0, 1.5))],
    ..assembly("me-springs-bearings")
};

const ME_WELDING_SYMBOLS: StencilScale =
    StencilScale { masters: &[MasterScale::of("fillet").us(PAPER_SIZED_US).us_size(inches(24.0, 24.0))], ..assembly("me-welding-symbols") };

const ME_GDT: StencilScale =
    StencilScale { masters: &[MasterScale::of("1-datum-frame").us(PAPER_SIZED_US).us_size(inches(144.0, 24.0))], ..assembly("me-gdt") };

// ---- The table --------------------------------------------------------------------------------------------------------------------------------------

/// Every row, in the order, then the drawing aids, Rack-mounted Equipment and the assembly stencils.
pub(crate) static TABLE: &[StencilScale] = &[
    // Building plan, drawn to scale.
    WALLS_SHELL_STRUCTURE,
    plan_sampled("walls-doors-windows"),
    BUILDING_CORE,
    StencilScale { also: &["office-furniture-classic"], ..plan_sampled("office-furniture") },
    CUBICLES,
    CABINETS,
    StencilScale {
        metric: UnitScale::paper(R1_100, Lists, "1:100 by its lists and a sample (Chair 500 by 500 mm)"),
        also: &["furniture-classic"],
        ..plan_lists("furniture")
    },
    StencilScale { also: &["office-accessories-classic"], ..plan_lists("office-accessories") },
    StencilScale { also: &["appliances-classic"], ..plan_lists("appliances") },
    StencilScale { also: &["bath-kitchen-classic"], ..plan_lists("bath-kitchen") },
    plan_lists("registers-grills-diffusers"),
    StencilScale { also: &["site-accessories-classic"], ..plan_lists("site-accessories") },
    GARDEN_ACCESSORIES,
    StencilScale { metric: UnitScale::paper(R1_100, Lists, "1:100 by its design-scale row"), ..plan_lists("space-plan-resources") },
    StencilScale { also: &["office-equipment-classic"], ..plan_plausible("office-equipment") },
    HVAC_DUCTWORK,
    PLUMBING,
    DWV_FITTINGS,
    StencilScale { also: &["vehicles-classic"], ..plan_plausible("vehicles") },
    StencilScale { also: &["planting-classic"], ..plan_plausible("planting") },
    IRRIGATION,
    plan_plausible("shop-floor-machines"),
    plan_plausible("shop-floor-storage"),
    WAREHOUSE_SHIPPING,
    SPORT_FIELDS,
    PARKING_ROADS,
    CRIME_SCENE_INDOOR,
    CRIME_SCENE_EVIDENCE,
    CRIME_SCENE_OUTDOOR,
    // Plan symbols.
    ELECTRICAL_TELECOM,
    HVAC_EQUIPMENT,
    HVAC_CONTROLS,
    HVAC_CONTROLS_EQUIPMENT,
    PIPES_1,
    PIPES_2,
    VALVES_1,
    VALVES_2,
    ALARM_ACCESS_CONTROL,
    INITIATION_ANNUNCIATION,
    VIDEO_SURVEILLANCE,
    POINTS_OF_INTEREST,
    // Map pieces.
    map("road-shapes", UnitScale::one(Sample, "1:1 in a public sample (1 repository)")),
    map("metro-shapes", UnitScale::one(Sample, "1:1 in a public sample (1 repository)")),
    map("landmark-shapes", MAP),
    map("recreation-shapes", MAP),
    map("transportation-shapes", MAP),
    map("directional-map-3d", MAP),
    // Drawing aids.
    aids("annotations"),
    DIMENSIONING_ARCHITECTURAL,
    DIMENSIONING_ENGINEERING,
    aids("drawing-tools"),
    aids("title-blocks"),
    // Rack and assembly.
    RACK_EQUIPMENT,
    ME_FASTENERS_1,
    assembly("me-fasteners-2"),
    ME_SPRINGS_BEARINGS,
    ME_WELDING_SYMBOLS,
    ME_GDT,
];

/// The US scale no source gives: the metric ratio, a size in drawing units, graded unknown.
const fn us_unknown(ratio: Ratio) -> UnitScale {
    UnitScale::drawing(ratio, Unknown, "no source gives the US scale; built at the metric ratio, provisionally")
}

/// A plan stencil of 1:100 by its lists, US unknown.
const fn plan_lists(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: LISTS_100, us: us_unknown(R1_100), ..BASE }
}

/// A plan stencil of 1:100 by plausible sizes, US unknown.
const fn plan_plausible(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: PLAUSIBLE_100, us: us_unknown(R1_100), ..BASE }
}

/// A plan stencil of 1:100 by its lists and 1:96 in a US sample.
const fn plan_sampled(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: LISTS_100, us: US_SAMPLE, ..BASE }
}

/// A symbol stencil at the provisional 1:50 and 1:48.
const fn symbols(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: SYMBOLS_50, us: SYMBOLS_48, ..BASE }
}

/// A stencil of map pieces at 1:1.
const fn map(stencil: &'static str, scale: UnitScale) -> StencilScale {
    StencilScale { stencil, metric: scale, us: scale, ..BASE }
}

/// A drawing aid's stencil at 1:1.
const fn aids(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: AID, us: AID, ..BASE }
}

/// A per-master metric scale the measurements give.
const fn measured_scale(ratio: Ratio, source: &'static str) -> UnitScale {
    UnitScale::paper(ratio, Observed, source)
}

// ---- Building Core, Cabinets, Cubicles ----------------------------------------------------------------------------------------------------------------

// Sources: M5, M20.

/// A master that sizes itself from its data: its size in drawing units at the stencil's scale.
const fn data_sized(ratio: Ratio, source: &'static str) -> UnitScale {
    UnitScale::drawing(ratio, Observed, source)
}

// ---- Garden Accessories -------------------------------------------------------------------------------------------------------------------------------

// Sources: M5, M20.

/// A pathway of Garden Accessories: fifty times its blank-page size on both the 1:50 and the 1:200 pages, a 1:50 master ("half the prior drawing-size estimate").
const fn pathway(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(measured_scale(R1_50, "fifty times the blank-page size on the metric Home Plan (1:50) and Site Plan (1:200)"))
}

/// A spray head of Irrigation: a hundred times its blank-page size on the 1:200 page.
const fn spray_head(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(measured_scale(R1_100, "a hundred times its blank-page size on the metric Site Plan (1:200)"))
}

// Sources: M5. The stalls, strips, lanes, junctions and the straight road lay themselves out from their data:
// the side their data give is the tester's blank-page reading in drawing units, the other side its blank-page paper size at 1:500.

/// A master of Parking and Roads laid out from its data, of `w` by `h` millimetres in drawing units on its master.
const fn parking(master: &'static str, w: f64, h: f64) -> MasterScale {
    MasterScale::of(master)
        .metric(data_sized(Ratio::metric(500.0), "laid out from its stall or road data; the blank-page drop kept the data's size"))
        .metric_size(Box(w, h))
}

// ---- Symbols ----------------------------------------------------------------------------------------------------------------------------------------

// Sources: M5, M20.

/// An Electrical and Telecom master a hundred times its blank-page size on the 1:50 Floor Plan.
const fn hundredfold(master: &'static str) -> MasterScale {
    MasterScale::of(master).metric(measured_scale(R1_100, "a hundred times its blank-page size on the metric Floor Plan (1:50)"))
}

/// A master of the US file only, at its US scale whichever page it is built for.
const fn us_only(master: &'static str, scale: UnitScale) -> MasterScale {
    MasterScale::of(master).metric(scale).us(scale)
}

/// Inches as millimetres.
const fn inches(w: f64, h: f64) -> Extent {
    Box(w * 25.4, h * 25.4)
}

/// An assembly stencil's row.
const fn assembly(stencil: &'static str) -> StencilScale {
    StencilScale { stencil, metric: ASSEMBLY, us: ASSEMBLY, ..BASE }
}
