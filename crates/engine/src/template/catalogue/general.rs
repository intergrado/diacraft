//! General template variants from the clean general specification.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, Spaces, TemplateSpec, US_PAGE, inch, layer, metric, mm, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "basic_diagram",
        name: nc_!("template", "Basic Diagram"),
        category: nc_!("template", "General"),
        description: nc_!("template", "A general drawing page with the basic geometric shapes, arrows, decorative shapes and graph and math shapes."),
        first: metric("NEW_BASICD_M", &["basic", "arrows", "decorative", "graph-math"], PageSpec { theme: Some(("fernwood", 0, 0)), ..METRIC_PAGE }),
        second: Some(us(
            "NEW_BASICD_U",
            &["basic", "arrows", "decorative", "graph-math"],
            PageSpec { theme: Some(("fernwood", 0, 0)), route: 1, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "block_diagram",
        name: nc_!("template", "Block Diagram"),
        category: nc_!("template", "General"),
        description: nc_!("template", "Block diagrams of systems and hierarchies: flat and raised blocks, tree and onion structures, and arrows."),
        first: metric(
            "BLOCK_M",
            &["blocks-raised", "blocks"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("tidepool", 0, 0)), route: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "BLOCK_U",
            &["blocks-raised", "blocks"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (inch(0.5), inch(0.5)),
                spaces: Some(Spaces::inches((0.5, 0.5), (0.25, 0.25), (0.25, 0.25))),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "block_diagram_perspective",
        name: nc_!("template", "Block Diagram With Perspective"),
        category: nc_!("template", "General"),
        description: nc_!("template", "Draw blocks in one-point perspective."),
        first: metric(
            "BLOCKP_M",
            &["blocks-perspective"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                layers: &[layer("Vanishing Point")],
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "BLOCKP_U",
            &["blocks-perspective"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                route: 1,
                layers: &[layer("Vanishing point")],
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "cycle_diagram",
        name: nc_!("template", "Cycle Diagram"),
        category: nc_!("template", "General"),
        description: nc_!("template", "Cycle diagrams: stages arranged in a loop, with banners and callouts for their labels."),
        first: metric(
            "CYCLE_DIAGRAM_TEMPLATE_M",
            &["banners", "callouts", "cycle"],
            PageSpec { theme: Some(("inkstone", 0, 0)), overrides: &[("YGridOrigin", mm(197.3)), ("YRulerOrigin", mm(197.3))], ..METRIC_PAGE },
        ),
        second: Some(us(
            "CYCLE_DIAGRAM_TEMPLATE_U",
            &["banners", "callouts", "cycle"],
            PageSpec { extent: (mm(279.4), mm(215.9)), theme: Some(("inkstone", 0, 0)), avenue: (mm(9.525), mm(9.525)), margin: mm(6.35), ..US_PAGE },
        )),
        seed: None,
    },
];
