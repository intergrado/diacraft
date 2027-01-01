//! Schedule template variants from the clean schedule specification.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, Spaces, TemplateSpec, US_PAGE, layer, metric, mm, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "calendar",
        name: nc_!("template", "Calendar"),
        category: nc_!("template", "Schedule"),
        description: nc_!("template", "Day, week, month and year calendars with appointments and events."),
        first: metric(
            "NEW_CALNDR_M",
            &["calendar"],
            PageSpec {
                theme: Some(("fernwood", 0, 0)),
                avenue: (mm(9.525), mm(9.525)),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us("NEW_CALNDR_U", &["calendar"], PageSpec { theme: Some(("fernwood", 0, 0)), ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "gantt_chart",
        name: nc_!("template", "Gantt Chart"),
        category: nc_!("template", "Schedule"),
        description: nc_!("template", "Schedule tasks on a time axis and show their dependencies."),
        first: metric("NEW_GANTT_M", &["gantt"], PageSpec { theme: Some(("fernwood", 0, 0)), layers: &[layer("Gantt")], ..METRIC_PAGE }),
        second: Some(us("NEW_GANTT_U", &["gantt"], PageSpec { theme: Some(("fernwood", 0, 0)), layers: &[layer("Gantt")], ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "pert_chart",
        name: nc_!("template", "PERT Chart"),
        category: nc_!("template", "Schedule"),
        description: nc_!("template", "A PERT chart of tasks and their dependencies, laid out as a tree from left to right."),
        first: metric("PERT_M", &["pert"], PageSpec { theme: Some(("cinderglow", 1, 1)), route: 8, ..METRIC_PAGE }),
        second: Some(us("PERT_U", &["pert"], PageSpec { theme: Some(("cinderglow", 1, 1)), route: 8, ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "timeline",
        name: nc_!("template", "Timeline"),
        category: nc_!("template", "Schedule"),
        description: nc_!("template", "A timeline of milestones, intervals and events over a period."),
        first: metric("TIMELN_M", &["timeline"], PageSpec { theme: Some(("tidepool", 0, 0)), ..METRIC_PAGE }),
        second: Some(us("TIMELN_U", &["timeline"], PageSpec { theme: Some(("tidepool", 0, 0)), ..US_PAGE })),
        seed: None,
    },
];
