//! Maps and Floor Plans template variants from the clean maps-floor-plans specification.

mod social_distancing;

use self::social_distancing::SOCIAL_DISTANCING;
use super::own_plans::{DRAIN_WASTE_VENT_PLAN, RAISED_BED_GARDEN};
use super::{METRIC_PAGE, PageSpec, TemplateSpec, US_PAGE, cm, foot, inch, layer, metre, metric, mm, nc_, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "crime_scene",
        name: nc_!("template", "Crime Scene Investigation"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!("template", "Draw a scaled plan showing the positions of evidence, furnishings and outdoor features."),
        first: metric(
            "CRIME_SCENE_INVESTIGATION_M",
            &[
                "crime-scene-evidence",
                "crime-scene-indoor",
                "crime-scene-outdoor",
                "annotations",
                "building-core",
                "dimensioning-engineering",
                "drawing-tools",
                "electrical-telecom",
                "points-of-interest",
                "walls-shell-structure",
                "appliances",
            ],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                route: 1,
                layers: &[
                    layer("Building Envelope"),
                    layer("Wall"),
                    layer("Door"),
                    layer("Movable Furnishings"),
                    layer("Furniture"),
                    layer("Equipment"),
                    layer("Electrical Appliance"),
                    layer("Fixtures"),
                    layer("Plumbing Fixture"),
                ],
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "CRIME_SCENE_INVESTIGATION_U",
            &[
                "crime-scene-evidence",
                "crime-scene-indoor",
                "crime-scene-outdoor",
                "annotations",
                "building-core",
                "dimensioning-engineering",
                "drawing-tools",
                "electrical-telecom",
                "points-of-interest",
                "walls-shell-structure",
                "appliances",
            ],
            PageSpec {
                extent: (inch(1655.5118), inch(1169.291)),
                size: "a1",
                scale: (inch(20.0 / 25.4), inch(1000.0 / 25.4)),
                route: 1,
                avenue: (mm(7.5), mm(7.5)),
                layers: &[
                    layer("Building Envelope"),
                    layer("Wall"),
                    layer("Door"),
                    layer("Movable Furnishings"),
                    layer("Furniture"),
                    layer("Equipment"),
                    layer("Electrical Appliance"),
                    layer("Fixtures"),
                    layer("Plumbing Fixture"),
                ],
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "directional_map",
        name: nc_!("template", "Directional Map"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A route map that gives directions: roads, junctions, metro lines, landmarks, recreation and transport symbols."
        ),
        first: metric(
            "MAP_M",
            &["landmark-shapes", "metro-shapes", "road-shapes", "recreation-shapes", "transportation-shapes"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "MAP_U",
            &["landmark-shapes", "metro-shapes", "recreation-shapes", "transportation-shapes", "road-shapes"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "directional_map_3d",
        name: nc_!("template", "Directional Map 3D"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A directional map drawn in a three-dimensional view: roads, buildings, landmarks and vehicles in perspective."
        ),
        first: metric("MAP3D_M", &["directional-map-3d"], PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE }),
        second: Some(us("MAP3D_U", &["directional-map-3d"], PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE })),
        seed: None,
    },
    DRAIN_WASTE_VENT_PLAN,
    TemplateSpec {
        id: "electrical_telecom_plan",
        name: nc_!("template", "Electrical and Telecom Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!("template", "A scaled building plan with the electrical and telecom outlets, switches, lights and wiring over the walls."),
        first: metric(
            "ELETEL_M",
            &["annotations", "drawing-tools", "electrical-telecom", "walls-shell-structure"],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "ELETEL_U",
            &["annotations", "drawing-tools", "electrical-telecom", "walls-shell-structure"],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "floor_plan",
        name: nc_!("template", "Floor Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A scaled floor plan of a building: walls, doors, windows, the building core, electrical symbols, dimensions and annotations."
        ),
        first: metric(
            "FLRPLN_M",
            &[
                "annotations",
                "building-core",
                "dimensioning-engineering",
                "drawing-tools",
                "electrical-telecom",
                "points-of-interest",
                "walls-shell-structure",
            ],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                route: 1,
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "FLRPLN_U",
            &[
                "annotations",
                "building-core",
                "dimensioning-architectural",
                "drawing-tools",
                "electrical-telecom",
                "points-of-interest",
                "walls-shell-structure",
            ],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "home_plan",
        name: nc_!("template", "Home Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A scaled plan of a house and its garden: walls, appliances, bath and kitchen fittings, cabinets, furniture and garden accessories."
        ),
        first: metric(
            "HOMPLN_M",
            &[
                "annotations",
                "appliances",
                "bath-kitchen",
                "building-core",
                "cabinets",
                "dimensioning-engineering",
                "drawing-tools",
                "electrical-telecom",
                "furniture",
                "garden-accessories",
                "walls-shell-structure",
            ],
            PageSpec {
                extent: (mm(42050.0), mm(29700.0)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "HOMPLN_U",
            &[
                "annotations",
                "appliances",
                "bath-kitchen",
                "building-core",
                "cabinets",
                "dimensioning-architectural",
                "drawing-tools",
                "electrical-telecom",
                "furniture",
                "garden-accessories",
                "walls-shell-structure",
            ],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "hvac_control_logic",
        name: nc_!("template", "HVAC Control Logic Diagram"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A control logic diagram of heating, ventilating and air-conditioning controls and the equipment they drive, on a large unscaled sheet."
        ),
        first: metric(
            "CONLOG_M",
            &["annotations", "hvac-controls", "hvac-controls-equipment"],
            PageSpec {
                extent: (mm(841.0), mm(594.0)),
                size: "a1",
                route: 1,
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "CONLOG_U",
            &["annotations", "hvac-controls", "hvac-controls-equipment"],
            PageSpec {
                extent: (inch(36.0), inch(24.0)),
                size: "arch_d",
                route: 1,
                avenue: (foot(0.03), foot(0.03)),
                size_type: 7,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "hvac_plan",
        name: nc_!("template", "HVAC Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A scaled building plan with the heating, ventilating and air-conditioning ductwork, equipment, registers, grills and diffusers."
        ),
        first: metric(
            "HVAC_M",
            &[
                "annotations",
                "building-core",
                "drawing-tools",
                "hvac-ductwork",
                "hvac-equipment",
                "registers-grills-diffusers",
                "walls-shell-structure",
            ],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "HVAC_U",
            &[
                "annotations",
                "building-core",
                "drawing-tools",
                "hvac-ductwork",
                "hvac-equipment",
                "registers-grills-diffusers",
                "walls-shell-structure",
            ],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "office_layout",
        name: nc_!("template", "Office Layout"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A scaled layout of an office: walls, doors and windows, cubicles, office furniture, equipment and accessories."
        ),
        first: metric(
            "OFFLYT_M",
            &["cubicles", "office-accessories", "office-equipment", "office-furniture", "walls-doors-windows"],
            PageSpec {
                extent: (mm(7425.0), mm(5250.0)),
                scale: (cm(4.0), mm(1000.0)),
                route: 1,
                avenue: (metre(0.1875), metre(0.1875)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "OFFLYT_U",
            &["cubicles", "office-accessories", "office-equipment", "office-furniture", "walls-doors-windows"],
            PageSpec {
                extent: (foot(22.0), foot(17.0)),
                scale: (inch(0.5), foot(1.0)),
                avenue: (inch(9.0), inch(9.0)),
                size_type: 2,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "plant_layout",
        name: nc_!("template", "Plant Layout"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A scaled layout of a factory floor: machines, storage and distribution, shipping and receiving, vehicles, walls and services."
        ),
        first: metric(
            "PLTLYT_M",
            &[
                "annotations",
                "building-core",
                "dimensioning-engineering",
                "drawing-tools",
                "electrical-telecom",
                "shop-floor-machines",
                "shop-floor-storage",
                "vehicles",
                "walls-shell-structure",
                "warehouse-shipping",
            ],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "PLTLYT_U",
            &[
                "annotations",
                "building-core",
                "dimensioning-architectural",
                "drawing-tools",
                "electrical-telecom",
                "shop-floor-machines",
                "shop-floor-storage",
                "vehicles",
                "walls-shell-structure",
                "warehouse-shipping",
            ],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "plumbing_piping_plan",
        name: nc_!("template", "Plumbing and Piping Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!("template", "A scaled building plan with the pipes, valves and plumbing fixtures over the walls."),
        first: metric(
            "PLMPIP_M",
            &["annotations", "drawing-tools", "pipes-1", "pipes-2", "valves-1", "valves-2", "plumbing", "walls-shell-structure"],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "PLMPIP_U",
            &["annotations", "drawing-tools", "pipes-1", "pipes-2", "valves-1", "valves-2", "plumbing", "walls-shell-structure"],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    RAISED_BED_GARDEN,
    TemplateSpec {
        id: "reflected_ceiling_plan",
        name: nc_!("template", "Reflected Ceiling Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!("template", "A scaled plan of the ceiling as seen from below: lights, registers and diffusers over the walls."),
        first: metric(
            "CEILPL_M",
            &["annotations", "building-core", "drawing-tools", "electrical-telecom", "registers-grills-diffusers", "walls-shell-structure"],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "CEILPL_U",
            &["annotations", "building-core", "drawing-tools", "electrical-telecom", "registers-grills-diffusers", "walls-shell-structure"],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "security_access_plan",
        name: nc_!("template", "Security and Access Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A scaled building plan with alarms, access control, initiation and annunciation devices and video surveillance."
        ),
        first: metric(
            "SECACC_M",
            &["alarm-access-control", "annotations", "initiation-annunciation", "video-surveillance", "walls-shell-structure"],
            PageSpec {
                extent: (metre(42.05), metre(29.7)),
                size: "a1",
                scale: (cm(2.0), mm(1000.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SECACC_U",
            &["alarm-access-control", "annotations", "initiation-annunciation", "video-surveillance", "walls-shell-structure"],
            PageSpec {
                extent: (foot(144.0), foot(96.0)),
                size: "arch_d",
                scale: (inch(0.25), foot(1.0)),
                avenue: (foot(1.5), foot(1.5)),
                size_type: 7,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "site_plan",
        name: nc_!("template", "Site Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!(
            "template",
            "A scaled plan of a site: parking and roads, planting, irrigation, garden and site accessories, sport fields and vehicles."
        ),
        first: metric(
            "SITPLN_M",
            &[
                "annotations",
                "dimensioning-engineering",
                "drawing-tools",
                "garden-accessories",
                "irrigation",
                "parking-roads",
                "planting",
                "points-of-interest",
                "site-accessories",
                "sport-fields-recreation",
                "vehicles",
            ],
            PageSpec {
                extent: (metre(168.2), metre(118.8)),
                size: "a1",
                scale: (mm(5.0), mm(1000.0)),
                avenue: (metre(1.5), metre(1.5)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SITPLN_U",
            &[
                "annotations",
                "dimensioning-architectural",
                "drawing-tools",
                "garden-accessories",
                "irrigation",
                "parking-roads",
                "planting",
                "points-of-interest",
                "site-accessories",
                "sport-fields-recreation",
                "vehicles",
            ],
            PageSpec {
                extent: (foot(360.0), foot(240.0)),
                size: "arch_d",
                scale: (inch(1.0), foot(10.0)),
                avenue: (mm(9.525), mm(9.525)),
                size_type: 7,
                scale_type: 2,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    SOCIAL_DISTANCING,
    TemplateSpec {
        id: "space_plan",
        name: nc_!("template", "Space Plan"),
        category: nc_!("template", "Maps and Floor Plans"),
        description: nc_!("template", "Plan how rooms and workspaces are used on a scaled floor plan."),
        first: metric(
            "SPCPLN_M",
            &["cubicles", "office-equipment", "office-furniture", "space-plan-resources"],
            PageSpec {
                extent: (metre(29.7), metre(21.0)),
                scale: (cm(1.0), mm(1000.0)),
                route: 1,
                avenue: (metre(0.75), metre(0.75)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SPCPLN_U",
            &["cubicles", "office-equipment", "office-furniture", "space-plan-resources"],
            PageSpec {
                extent: (foot(88.0), foot(68.0)),
                scale: (inch(0.125), foot(1.0)),
                avenue: (foot(3.0), foot(3.0)),
                size_type: 2,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
];
