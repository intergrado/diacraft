//! Flowchart template variants from the clean flowchart specification.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, Seed, Spaces, Start, TemplateSpec, US_PAGE, inch, layer, metric, mm, us};

/// The page of BPMN Diagram and of every finished BPMN process, in metric units and in US units: they differ in the page's name alone.
const BPMN_METRIC: PageSpec = PageSpec {
    theme: Some(("inkstone", 0, 0)),
    route: 6,
    avenue: (mm(15.0), mm(15.0)),
    margin: mm(10.0),
    spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
    layers: &[layer("Connector")],
    ..METRIC_PAGE
};
const BPMN_US: PageSpec = PageSpec { theme: Some(("inkstone", 0, 0)), route: 6, ..US_PAGE };

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "basic_flowchart",
        name: nc_!("template", "Basic Flowchart"),
        category: nc_!("template", "Flowchart"),
        description: nc_!(
            "template",
            "A flowchart of a process: steps, decisions, documents and data, joined by connectors that route left to right."
        ),
        first: metric(
            "NEW_BASFLO_M",
            &["flowchart", "cross-functional"],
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
            "NEW_BASFLO_U",
            &["flowchart", "cross-functional"],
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
        id: "bpmn_diagram",
        name: nc_!("template", "BPMN Diagram"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "Draw business processes based on BPMN 2.0.2 with events, activities, gateways, flows, pools and lanes."),
        first: metric("BPMN_M", &["bpmn"], BPMN_METRIC),
        second: Some(us("BPMN_U", &["bpmn"], BPMN_US)),
        seed: Some(Seed::Pool),
    },
    bpmn_process(
        "bpmn_purchase_request",
        nc_!("template.bpmn_purchase_request", "Purchase Request"),
        nc_!(
            "template.bpmn_purchase_request",
            "A BPMN process with four lanes: an employee asks for an item, a manager decides, purchasing orders it and finance pays the invoice."
        ),
    ),
    bpmn_process(
        "bpmn_employee_onboarding",
        nc_!("template.bpmn_employee_onboarding", "Employee Onboarding"),
        nc_!(
            "template.bpmn_employee_onboarding",
            "A BPMN process for a new employee: contract, computer, payroll and first week are prepared, and the first month is reviewed after 30 days."
        ),
    ),
    bpmn_process(
        "bpmn_help_desk_ticket",
        nc_!("template.bpmn_help_desk_ticket", "Help Desk Ticket"),
        nc_!(
            "template.bpmn_help_desk_ticket",
            "A BPMN process for IT support: a problem becomes a ticket, a known fix is looked up, and a specialist takes over when there is none."
        ),
    ),
    bpmn_process(
        "bpmn_leave_request",
        nc_!("template.bpmn_leave_request", "Leave Request"),
        nc_!(
            "template.bpmn_leave_request",
            "A BPMN process with two pools: an employee asks for days off, the manager answers, and HR decides when no answer comes in 3 days."
        ),
    ),
    bpmn_process(
        "bpmn_customer_complaint",
        nc_!("template.bpmn_customer_complaint", "Customer Complaint"),
        nc_!(
            "template.bpmn_customer_complaint",
            "A BPMN process for a complaint: the item is inspected, a solution is agreed, and the customer gets a refund, a new item or both."
        ),
    ),
    TemplateSpec {
        id: "cross_functional_flowchart",
        name: nc_!("template", "Cross-Functional Flowchart"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "Arrange process steps in swimlanes to show who performs each step."),
        first: metric(
            "NEW_XFUNC_M",
            &["flowchart", "cross-functional"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 6,
                avenue: (mm(15.0), mm(15.0)),
                margin: mm(10.0),
                spaces: Some(Spaces::mm((25.0, 15.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_XFUNC_U",
            &["flowchart", "cross-functional"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                route: 6,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 0.75), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: Some(Seed::Swimlanes { lanes: 2, phases: 1, metric_thickness: mm(30.0), us_thickness: inch(1.25) }),
    },
    TemplateSpec {
        id: "idef0_diagram",
        name: nc_!("template", "IDEF0 Diagram"),
        category: nc_!("template", "Flowchart"),
        description: nc_!(
            "template",
            "Function models in the IDEF0 notation: activity boxes with their inputs, controls, outputs and mechanisms, and a title block."
        ),
        first: metric(
            "IDEF0_M",
            &["idef0"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("inkstone", 0, 0)),
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((25.0, 25.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "IDEF0_U",
            &["idef0"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("inkstone", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "workflow_actions_conditions",
        name: nc_!("template", "Workflow Diagram (actions and conditions)"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "Describe a workflow using actions, branching conditions and terminators."),
        first: metric(
            "SPW_M",
            &["workflow-actions-classic", "workflow-conditions-classic", "workflow-terminators-classic"],
            PageSpec {
                theme: Some(("plumline", 2, 2)),
                route: 6,
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SPW_U",
            &["workflow-actions-classic", "workflow-conditions-classic", "workflow-terminators-classic"],
            PageSpec {
                theme: Some(("plumline", 2, 2)),
                route: 6,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((0.375, 0.375), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "workflow_stages",
        name: nc_!("template", "Workflow Diagram (stages)"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "Organize actions and decisions into stages and steps."),
        first: metric(
            "SPW2_M",
            &["workflow-actions", "workflow-conditions", "workflow-stages-steps"],
            PageSpec {
                theme: Some(("plumline", 0, 0)),
                route: 6,
                avenue: (mm(15.0), mm(15.0)),
                layers: &[layer("Flowchart"), layer("Container"), layer("Connector")],
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SPW2_U",
            &["workflow-actions", "workflow-conditions", "workflow-stages-steps"],
            PageSpec {
                theme: Some(("plumline", 0, 0)),
                route: 6,
                avenue: (inch(0.5), inch(0.5)),
                layers: &[layer("Flowchart"), layer("Container"), layer("Connector")],
                spaces: Some(Spaces::inches((0.375, 0.375), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "pin_marking",
        name: nc_!("template", "Pin Marking"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "Place pins and dots on a grid."),
        first: Start {
            grid: true,
            ..metric(
                "PIN_MARKING_TEMPLATE_M",
                &["pin-marking"],
                PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE },
            )
        },
        second: Some(Start {
            grid: true,
            ..us(
                "PIN_MARKING_TEMPLATE_U",
                &["pin-marking"],
                PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..US_PAGE },
            )
        }),
        seed: None,
    },
    TemplateSpec {
        id: "process_steps",
        name: nc_!("template", "Process Steps"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "A row of styled process steps (numbered stages and arrows) for presenting a process at a glance."),
        first: metric("PROCESS_STEPS_M", &["arrows", "basic", "process-steps"], PageSpec { theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE }),
        second: Some(us("PROCESS_STEPS_U", &["basic", "arrows", "process-steps"], PageSpec { theme: Some(("inkstone", 0, 0)), ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "sdl_diagram",
        name: nc_!("template", "SDL Diagram"),
        category: nc_!("template", "Flowchart"),
        description: nc_!(
            "template",
            "Specification and Description Language diagrams of communicating systems: states, inputs, outputs, decisions and procedures."
        ),
        first: metric(
            "SDL_M",
            &["sdl"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("plumline", 0, 0)),
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((25.0, 25.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "SDL_U",
            &["sdl"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("plumline", 0, 0)),
                route: 1,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "work_flow_diagram",
        name: nc_!("template", "Work Flow Diagram"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "A picture of how work moves between departments: department, object and step pictures joined by arrows."),
        first: metric(
            "WRKFME_M",
            &["arrows", "workflow-departments", "workflow-objects", "workflow-steps"],
            PageSpec {
                theme: Some(("tidepool", 0, 0)),
                route: 5,
                avenue: (mm(10.0), mm(10.0)),
                spaces: Some(Spaces::mm((30.0, 30.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "WRKFME_U",
            &["arrows", "workflow-departments", "workflow-objects", "workflow-steps"],
            PageSpec {
                theme: Some(("tidepool", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "work_flow_diagram_3d",
        name: nc_!("template", "Work Flow Diagram - 3D"),
        category: nc_!("template", "Flowchart"),
        description: nc_!("template", "The work flow diagram with three-dimensional pictures of the departments, objects and steps."),
        first: metric(
            "WRKFLO_M",
            &["arrows", "workflow-departments-3d", "workflow-objects-3d", "workflow-steps-3d"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("cinderglow", 0, 0)),
                route: 5,
                avenue: (mm(10.0), mm(10.0)),
                spaces: Some(Spaces::mm((30.0, 30.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "WRKFLO_U",
            &["arrows", "workflow-departments-3d", "workflow-objects-3d", "workflow-steps-3d"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("cinderglow", 0, 0)),
                route: 5,
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((1.0, 1.0), (0.125, 0.125), (0.125, 0.125))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
];

/// A finished BPMN process as a template: the page and the stencil of BPMN Diagram, the page named for the template. Its content is drawn by commands (`template/starters.rs`), so it has no seed,
/// and no template of another program stands behind it, so it has no import key.
const fn bpmn_process(id: &'static str, name: &'static str, description: &'static str) -> TemplateSpec {
    TemplateSpec {
        id,
        name,
        category: nc_!("template", "Flowchart"),
        description,
        first: metric("", &["bpmn"], PageSpec { name, ..BPMN_METRIC }),
        second: Some(us("", &["bpmn"], PageSpec { name, ..BPMN_US })),
        seed: None,
    }
}
