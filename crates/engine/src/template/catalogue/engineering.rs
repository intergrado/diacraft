//! Engineering template variants from the clean engineering specification.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, Spaces, TemplateSpec, US_PAGE, cm, inch, layer, metre, metric, mm, scalar, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "basic_electrical",
        name: nc_!("template", "Basic Electrical"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "Electrical and electronic schematics: fundamental items, qualifying symbols, semiconductors, switches and relays, and transmission paths."
        ),
        first: metric(
            "EEGENR_M",
            &["ee-fundamental-items", "ee-qualifying-symbols", "ee-semiconductors", "ee-switches-relays", "ee-transmission-paths"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, layers: &[layer("Connector")], ..METRIC_PAGE },
        ),
        second: Some(us(
            "EEGENR_U",
            &["ee-fundamental-items", "ee-qualifying-symbols", "ee-semiconductors", "ee-switches-relays", "ee-transmission-paths"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                avenue: (mm(9.525), mm(9.525)),
                margin: mm(6.35),
                layers: &[layer("Connector")],
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "circuits_and_logic",
        name: nc_!("template", "Circuits and Logic"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "Logic and circuit diagrams: analog and digital logic, integrated circuit components, terminals and connectors and the paths between them."
        ),
        first: metric(
            "EECHIP_M",
            &["ee-analog-digital-logic", "ee-ic-components", "ee-terminals-connectors", "ee-transmission-paths"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "EECHIP_U",
            &["ee-analog-digital-logic", "ee-ic-components", "ee-terminals-connectors", "ee-transmission-paths"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "fluid_power",
        name: nc_!("template", "Fluid Power"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "Pneumatic and hydraulic control system diagrams: fluid power equipment, valves and valve assemblies, joined by connectors and annotated."
        ),
        first: metric(
            "FPALL_M",
            &["annotations", "me-fluid-power-equipment", "me-fluid-power-valve-assembly", "me-fluid-power-valves", "connectors"],
            PageSpec { size_type: 5, ..METRIC_PAGE },
        ),
        second: Some(us(
            "FPALL_U",
            &["annotations", "me-fluid-power-equipment", "me-fluid-power-valve-assembly", "me-fluid-power-valves", "connectors"],
            PageSpec { avenue: (inch(0.2953), inch(0.2953)), size_type: 2, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "industrial_control_systems",
        name: nc_!("template", "Industrial Control Systems"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "Control circuits for industrial machines: motors and mechanical functions, switches and relays, transformers, terminals and wiring."
        ),
        first: metric(
            "EEICS_M",
            &[
                "ee-fundamental-items",
                "ee-rotating-mechanical",
                "ee-switches-relays",
                "ee-terminals-connectors",
                "ee-transformers-windings",
                "ee-transmission-paths",
            ],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "EEICS_U",
            &[
                "ee-fundamental-items",
                "ee-rotating-mechanical",
                "ee-switches-relays",
                "ee-terminals-connectors",
                "ee-transformers-windings",
                "ee-transmission-paths",
            ],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, route: 1, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "part_and_assembly_drawing",
        name: nc_!("template", "Part and Assembly Drawing"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "Mechanical part and assembly drawings at a scale: fasteners, springs and bearings, welding and tolerance symbols, dimensions, drawing tools and a title block."
        ),
        first: metric(
            "MEALL_M",
            &[
                "annotations",
                "dimensioning-engineering",
                "drawing-tools",
                "me-fasteners-1",
                "me-fasteners-2",
                "me-gdt",
                "me-springs-bearings",
                "title-blocks",
                "me-welding-symbols",
            ],
            PageSpec {
                extent: (metre(4.2), metre(2.97)),
                size: "a3",
                scale: (cm(10.0), metre(1.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                margin: cm(0.635),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                print_orientation: 1,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "MEALL_U",
            &[
                "annotations",
                "dimensioning-engineering",
                "drawing-tools",
                "me-fasteners-1",
                "me-fasteners-2",
                "me-gdt",
                "me-springs-bearings",
                "title-blocks",
                "me-welding-symbols",
            ],
            PageSpec {
                extent: (inch(68.0), inch(44.0)),
                size: "tabloid",
                scale: (inch(0.25), inch(1.0)),
                avenue: (inch(0.2953), inch(0.2953)),
                spaces: Some(Spaces::inches((0.19685, 0.19685), (0.098425, 0.098425), (0.098425, 0.098425))),
                size_type: 6,
                scale_type: 5,
                resize_type: 2,
                print_orientation: 1,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "piping_and_instrumentation",
        name: nc_!("template", "Piping and Instrumentation Diagram"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "A piping and instrumentation diagram of a process plant: equipment, vessels, pumps, heat exchangers, instruments, valves and the pipelines between them."
        ),
        first: metric(
            "PEPIPE_M",
            &[
                "pe-equipment-general",
                "pe-heat-exchangers",
                "pe-pumps",
                "pe-vessels",
                "pe-instruments",
                "pe-pipelines",
                "pe-annotations",
                "pe-valves-fittings",
            ],
            PageSpec {
                extent: (mm(420.0), mm(297.0)),
                size: "a3",
                route: 1,
                avenue: (mm(6.0), mm(6.0)),
                size_type: 5,
                resize_type: 2,
                print_orientation: 1,
                overrides: &[("XGridDensity", scalar(0.0)), ("YGridDensity", scalar(0.0)), ("XGridSpacing", mm(3.0)), ("YGridSpacing", mm(3.0))],
                spaces: Some(Spaces::mm((6.0, 6.0), (2.0, 2.0), (3.0, 3.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "PEPIPE_U",
            &[
                "pe-equipment-general",
                "pe-heat-exchangers",
                "pe-pumps",
                "pe-vessels",
                "pe-instruments",
                "pe-pipelines",
                "pe-annotations",
                "pe-valves-fittings",
            ],
            PageSpec {
                extent: (inch(17.0), inch(11.0)),
                size: "tabloid",
                route: 1,
                avenue: (inch(0.25), inch(0.25)),
                spaces: Some(Spaces::inches((0.25, 0.25), (0.0833, 0.0833), (0.125, 0.125))),
                size_type: 6,
                resize_type: 2,
                print_orientation: 1,
                overrides: &[
                    ("XGridDensity", scalar(0.0)),
                    ("YGridDensity", scalar(0.0)),
                    ("XGridSpacing", inch(0.125)),
                    ("YGridSpacing", inch(0.125)),
                ],
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "process_flow_diagram",
        name: nc_!("template", "Process Flow Diagram"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "A process flow diagram: the main equipment and flows of a process plant, from the same process engineering stencils as the piping and instrumentation diagram."
        ),
        first: metric(
            "PEDG_M",
            &[
                "pe-equipment-general",
                "pe-heat-exchangers",
                "pe-pumps",
                "pe-vessels",
                "pe-instruments",
                "pe-pipelines",
                "pe-annotations",
                "pe-valves-fittings",
            ],
            PageSpec {
                extent: (mm(420.0), mm(297.0)),
                size: "a3",
                route: 1,
                avenue: (mm(6.0), mm(6.0)),
                spaces: Some(Spaces::mm((6.0, 6.0), (2.0, 2.0), (3.0, 3.0))),
                size_type: 5,
                resize_type: 2,
                print_orientation: 1,
                overrides: &[("XGridDensity", scalar(0.0)), ("YGridDensity", scalar(0.0)), ("XGridSpacing", mm(3.0)), ("YGridSpacing", mm(3.0))],
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "PEDG_U",
            &[
                "pe-equipment-general",
                "pe-heat-exchangers",
                "pe-pumps",
                "pe-vessels",
                "pe-instruments",
                "pe-pipelines",
                "pe-annotations",
                "pe-valves-fittings",
            ],
            PageSpec {
                extent: (inch(17.0), inch(11.0)),
                size: "tabloid",
                route: 1,
                avenue: (inch(0.25), inch(0.25)),
                spaces: Some(Spaces::inches((0.25, 0.25), (0.0833, 0.0833), (0.125, 0.125))),
                size_type: 6,
                resize_type: 2,
                print_orientation: 1,
                overrides: &[
                    ("XGridDensity", scalar(0.0)),
                    ("YGridDensity", scalar(0.0)),
                    ("XGridSpacing", inch(0.125)),
                    ("YGridSpacing", inch(0.125)),
                ],
                ..US_PAGE
            },
        )),
        seed: None,
    },
    // DiaCraft's own: no reference file, a letter or A4 landscape page at 1 to 1.
    TemplateSpec {
        id: "residential_electrical_panel",
        name: nc_!("template", "Residential Electrical Panel"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "A residential electrical panel: an enclosure with numbered spaces, breakers, circuit symbols, named loads and a panel directory."
        ),
        first: metric("", &["residential-equipment"], METRIC_PAGE),
        second: Some(us("", &["residential-equipment"], US_PAGE)),
        seed: None,
    },
    TemplateSpec {
        id: "electrical_systems",
        name: nc_!("template", "Systems"),
        category: nc_!("template", "Engineering"),
        description: nc_!(
            "template",
            "Electrical systems diagrams: composite assemblies, maintenance and telecom symbols, maps and charts, switches, transformers, terminals, transmission paths and radio-frequency parts."
        ),
        first: metric(
            "EESYS_M",
            &[
                "ee-composite-assemblies",
                "ee-maintenance-symbols",
                "ee-maps-charts",
                "ee-switches-relays",
                "ee-telecom",
                "ee-terminals-connectors",
                "ee-transformers-windings",
                "ee-transmission-paths",
                "ee-vhf-uhf-shf",
            ],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "EESYS_U",
            &[
                "ee-composite-assemblies",
                "ee-maintenance-symbols",
                "ee-maps-charts",
                "ee-switches-relays",
                "ee-telecom",
                "ee-terminals-connectors",
                "ee-transformers-windings",
                "ee-transmission-paths",
                "ee-vhf-uhf-shf",
            ],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE },
        )),
        seed: None,
    },
];
