//! Business template variants from the clean business specification.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, Seed, Spaces, Start, TemplateSpec, US_PAGE, inch, layer, metric, mm, scalar, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "audit_diagram",
        name: nc_!("template", "Audit Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "A flowchart for documenting and checking a business process, such as a run of financial transactions or a stock count, with audit symbols for documents, storage, checks and references beside compliance marks."
        ),
        first: metric(
            "NEW_AUDIT_M",
            &["arrows", "audit", "compliance"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("fernwood", 0, 0)),
                route: 1,
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((25.0, 25.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_AUDIT_U",
            &["arrows", "audit", "compliance"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("fernwood", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "brainstorming_diagram",
        name: nc_!("template", "Brainstorming Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "A mind map: a main topic with branches of topics and sub-topics, and a legend of markers to tag them."),
        first: metric(
            "BSTORM_M",
            &["brainstorming", "legend"],
            PageSpec {
                theme: Some(("plumline", 0, 0)),
                route: 1,
                avenue: (mm(9.525), mm(9.525)),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us("BSTORM_U", &["brainstorming", "legend"], PageSpec { theme: Some(("plumline", 0, 0)), route: 1, ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "business_frameworks",
        name: nc_!("template", "Business Frameworks"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "A portrait page, with the grid shown, for strategy frameworks: the grids and matrices of planning workshops, from the Business Frameworks stencil."
        ),
        first: Start {
            grid: true,
            ..metric(
                "BUSINESS_FRAMEWORKS_TEMPLATE_M",
                &["business-frameworks"],
                PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE },
            )
        },
        second: Some(Start {
            grid: true,
            ..us(
                "BUSINESS_FRAMEWORKS_TEMPLATE_U",
                &["business-frameworks"],
                PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..US_PAGE },
            )
        }),
        seed: None,
    },
    TemplateSpec {
        id: "cause_and_effect_diagram",
        name: nc_!("template", "Cause and Effect Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Trace a problem from its effect back to categories of possible causes."),
        first: metric(
            "CAUSEF_M",
            &["arrows", "cause-effect"],
            PageSpec { theme: Some(("tidepool", 0, 0)), layers: &[layer("Flowchart")], ..METRIC_PAGE },
        ),
        second: Some(us(
            "CAUSEF_U",
            &["arrows", "cause-effect"],
            PageSpec {
                theme: Some(("tidepool", 0, 0)),
                route: 1,
                avenue: (inch(0.5), inch(0.5)),
                layers: &[layer("Flowchart")],
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "charts_and_graphs",
        name: nc_!("template", "Charts and Graphs"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "Bar graphs, line graphs, pie charts and their axes and labels, drawn as shapes for presentations and reports."
        ),
        first: metric(
            "NEW_CHART_M",
            &["charting"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("fernwood", 0, 0)), route: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "NEW_CHART_U",
            &["charting"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("fernwood", 0, 0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "epc_diagram",
        name: nc_!("template", "EPC Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "An event-driven process chain: events and functions joined by logical connectors, for business process modeling."
        ),
        first: metric(
            "EPC_M",
            &["arrows", "epc"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                route: 5,
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((25.0, 25.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "EPC_U",
            &["arrows", "epc"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "fault_tree_analysis",
        name: nc_!("template", "Fault Tree Analysis Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "A fault tree: an undesired top event broken down through logic gates into the lower events that can cause it."
        ),
        first: metric(
            "NEW_FAULT_M",
            &["arrows", "fault-tree"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 5,
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((25.0, 25.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_FAULT_U",
            &["arrows", "fault-tree"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "it_service_management",
        name: nc_!("template", "IT Service Management Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "Diagrams of IT service management processes (service desk, incident, change and release flows), with flowchart, computer and server shapes beside the service management symbols."
        ),
        first: metric(
            "NEW_ITIL_M",
            &["flowchart", "computers-3d", "it-service", "servers-3d"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 5,
                avenue: (mm(9.525), mm(9.525)),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_ITIL_U",
            &["flowchart", "computers-3d", "it-service", "servers-3d"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((0.375, 0.375), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "marketing_charts",
        name: nc_!("template", "Marketing Charts and Diagrams"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Marketing figures such as pyramids, matrices and the marketing mix, beside the charting shapes."),
        first: metric(
            "MRKTDG_M",
            &["charting", "marketing"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, route: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "MRKTDG_U",
            &["charting", "marketing"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, route: 1, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "organization_chart",
        name: nc_!("template", "Organization Chart"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Who reports to whom: positions dropped on their managers and laid out as a tree."),
        first: metric(
            "NEW_ORGCH_M",
            &["orgchart"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 3,
                avenue: (mm(6.0), mm(7.6)),
                scale_type: 3,
                overrides: &[("XGridDensity", scalar(0.0)), ("YGridDensity", scalar(0.0)), ("XGridSpacing", mm(3.0)), ("YGridSpacing", mm(3.0))],
                spaces: Some(Spaces::mm((3.0, 3.0), (2.0, 2.0), (2.0, 2.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_ORGCH_U",
            &["orgchart"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 3,
                avenue: (inch(0.25), inch(0.3)),
                overrides: &[
                    ("XGridDensity", scalar(0.0)),
                    ("YGridDensity", scalar(0.0)),
                    ("XGridSpacing", inch(0.125)),
                    ("YGridSpacing", inch(0.125)),
                ],
                spaces: Some(Spaces::inches((0.125, 0.125), (0.0833, 0.0833), (0.0833, 0.0833))),
                ..US_PAGE
            },
        )),
        seed: Some(Seed::OrgChart),
    },
    TemplateSpec {
        id: "organization_chart_wizard",
        name: nc_!("template", "Organization Chart Wizard"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Create an organization chart from employee and reporting data."),
        first: metric(
            "NEW_ORGWIZ_M",
            &["orgchart"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 3,
                avenue: (mm(6.0), mm(7.6)),
                scale_type: 3,
                overrides: &[("XGridDensity", scalar(0.0)), ("YGridDensity", scalar(0.0)), ("XGridSpacing", mm(3.0)), ("YGridSpacing", mm(3.0))],
                spaces: Some(Spaces::mm((3.0, 3.0), (2.0, 2.0), (2.0, 2.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_ORGWIZ_U",
            &["orgchart"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 3,
                avenue: (inch(0.25), inch(0.3)),
                overrides: &[
                    ("XGridDensity", scalar(0.0)),
                    ("YGridDensity", scalar(0.0)),
                    ("XGridSpacing", inch(0.125)),
                    ("YGridSpacing", inch(0.125)),
                ],
                spaces: Some(Spaces::inches((0.125, 0.125), (0.0833, 0.0833), (0.0833, 0.0833))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "drill_down_diagram",
        name: nc_!("template", "Drill-down Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Break down a total by category and compare its components."),
        first: metric(
            "DRILLD_M",
            &["drill-down", "workflow-objects-3d", "workflow-departments-3d"],
            PageSpec { theme: Some(("cinderglow", 0, 0)), route: 3, avenue: (mm(9.5), mm(9.5)), ..METRIC_PAGE },
        ),
        second: Some(us(
            "DRILLD_U",
            &["drill-down", "workflow-objects-3d", "workflow-departments-3d"],
            PageSpec {
                theme: Some(("cinderglow", 0, 0)),
                route: 3,
                spaces: Some(Spaces::inches((0.19685, 0.19685), (0.098425, 0.098425), (0.098425, 0.098425))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "remote_work",
        name: nc_!("template", "Remote Work"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Organize team notes for planning sessions and retrospectives."),
        first: metric("REMOTE_WORK_M", &["sticky-notes"], PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE }),
        second: Some(us(
            "REMOTE_WORK_U",
            &["sticky-notes"],
            PageSpec {
                layers: &[layer("Connector"), layer("Flowchart")],
                overrides: &[("XGridOrigin", inch(63.0)), ("YGridOrigin", inch(64.0)), ("XRulerOrigin", inch(63.0)), ("YRulerOrigin", inch(64.0))],
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "process_improvement_diagram",
        name: nc_!("template", "Process Improvement Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "Process improvement flowcharts and a house of quality (a matrix that relates customer needs to design features), with swimlanes."
        ),
        first: metric(
            "NEW_SIXSIG_M",
            &["process-improvement", "cross-functional", "house-of-quality"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 6,
                avenue: (mm(15.0), mm(15.0)),
                margin: mm(10.0),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_SIXSIG_U",
            &["process-improvement", "cross-functional", "house-of-quality"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 6,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((0.375, 0.375), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "step_infographics",
        name: nc_!("template", "Step Infographics"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Infographics of numbered steps: a sequence of stages drawn as styled steps with text."),
        first: metric("step_infographics_m", &["step-infographic"], PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE }),
        second: Some(Start {
            grid: true,
            ..us("step_infographics_u", &["step-infographic"], PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE })
        }),
        seed: None,
    },
    TemplateSpec {
        id: "to_do_list",
        name: nc_!("template", "To-Do List"),
        category: nc_!("template", "Business"),
        description: nc_!("template", "Task lists with check boxes that grow as tasks are dropped into them."),
        first: Start {
            grid: true,
            ..metric(
                "to_do_list_template_m",
                &["todo-list"],
                PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE },
            )
        },
        second: Some(Start {
            grid: true,
            ..us(
                "to_do_list_template_u",
                &["todo-list"],
                PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..US_PAGE },
            )
        }),
        seed: None,
    },
    TemplateSpec {
        id: "tqm_diagram",
        name: nc_!("template", "TQM Diagram"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "Total quality management and process analysis flowcharts: process, decision, inspection and storage symbols for quality work."
        ),
        first: metric(
            "TQM_M",
            &["arrows", "tqm"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("inkstone", 0, 0)),
                route: 1,
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((25.0, 25.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "TQM_U",
            &["arrows", "tqm"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("inkstone", 0, 0)),
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "value_stream_map",
        name: nc_!("template", "Value Stream Map"),
        category: nc_!("template", "Business"),
        description: nc_!(
            "template",
            "A lean value stream map: the flow of material and information through a production process, with process boxes, inventory, push and pull arrows and a timeline."
        ),
        first: metric("VSM_M", &["value-stream"], PageSpec { theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE }),
        second: Some(us("VSM_U", &["value-stream"], PageSpec { theme: Some(("inkstone", 0, 0)), ..US_PAGE })),
        seed: None,
    },
];
