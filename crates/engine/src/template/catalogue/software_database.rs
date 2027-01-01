//! Software and Database template variants from the clean software-database specification.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, Spaces, Start, TemplateSpec, US_PAGE, inch, layer, metric, mm, pt, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "chen_notation",
        name: nc_!("template", "Chen's Database Notation"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Entity-relationship diagrams in Chen's notation: entities, relationships and attributes."),
        first: metric(
            "DBCHEN_M",
            &["chen"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                route: 2,
                avenue: (mm(25.4), mm(25.4)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "DBCHEN_U",
            &["chen"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                route: 2,
                avenue: (inch(1.0), inch(1.0)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "com_and_ole",
        name: nc_!("template", "COM and OLE"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Diagrams of component objects, their interfaces and the references between them."),
        first: metric(
            "NEW_COMOLE_M",
            &["com-ole"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("fernwood", 0, 0)), ..METRIC_PAGE },
        ),
        second: Some(us(
            "NEW_COMOLE_U",
            &["com-ole"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("fernwood", 0, 0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "conceptual_web_site",
        name: nc_!("template", "Conceptual Web Site"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "The plan of a web site before it is built: pages, page parts and the links between them."),
        first: metric(
            "WEBSIT_M",
            &["web-site-map", "conceptual-web-site"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("tidepool", 0, 0)), route: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "WEBSIT_U",
            &["web-site-map", "conceptual-web-site"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("tidepool", 0, 0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "crows_foot",
        name: nc_!("template", "Crow's Foot Database Notation"),
        category: nc_!("template", "Software and Database"),
        description: nc_!(
            "template",
            "Entity-relationship diagrams in crow's foot notation: entities with their attributes and keys, and relationships whose ends show their cardinality."
        ),
        first: metric(
            "DBCROW_M",
            &["crows-foot"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (mm(25.4), mm(25.4)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "DBCROW_U",
            &["crows-foot"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (inch(1.0), inch(1.0)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "data_flow_diagram",
        name: nc_!("template", "Data Flow Diagram"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "How data moves through a system: processes, external interactors, data stores and data flows."),
        first: metric(
            "NEW_DATFLO_M",
            &["arrows", "data-flow"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("fernwood", 0, 0)),
                route: 5,
                avenue: (mm(15.0), mm(15.0)),
                spaces: Some(Spaces::mm((25.0, 25.0), (5.0, 5.0), (5.0, 5.0))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "NEW_DATFLO_U",
            &["arrows", "data-flow"],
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
        id: "gane_sarson",
        name: nc_!("template", "Data Flow Model (Gane-Sarson)"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Data flow models in the Gane-Sarson notation, starting from a top-level process page."),
        first: metric(
            "DATMOD_M",
            &["gane-sarson"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                name: "Top Process",
                print_orientation: 1,
                route: 1,
                avenue: (mm(9.525), mm(9.525)),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "DATMOD_U",
            &["gane-sarson"],
            PageSpec { extent: (inch(8.5), inch(11.0)), name: "Top Process", print_orientation: 1, route: 1, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "database_model_diagram",
        name: nc_!("template", "Database Model Diagram"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "A database model: tables (entities) with their columns, keys and relationships, and views."),
        first: Start {
            dynamic_grid: false,
            ..metric(
                "DBMODL_M",
                &["entity-relationship"],
                PageSpec {
                    extent: (mm(210.0), mm(297.0)),
                    print_orientation: 1,
                    route: 1,
                    avenue: (mm(20.0), mm(20.0)),
                    spaces: Some(Spaces::mm((10.0, 10.0), (5.0, 5.0), (4.0, 4.0))),
                    layers: &[layer("Relationships")],
                    ..METRIC_PAGE
                },
            )
        },
        second: Some(us(
            "DBMODL_U",
            &["entity-relationship"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                route: 1,
                avenue: (inch(0.75), inch(0.75)),
                spaces: Some(Spaces::inches((0.25, 0.25), (0.25, 0.25), (0.15, 0.15))),
                layers: &[layer("Relationships")],
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "enterprise_application",
        name: nc_!("template", "Enterprise Application"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "The parts of an enterprise application: servers, mainframes, workstations, users and the links between them."),
        first: metric(
            "ENTAPP_M",
            &["enterprise-application"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                avenue: (mm(9.525), mm(9.525)),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us("ENTAPP_U", &["enterprise-application"], PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "idef1x_notation",
        name: nc_!("template", "IDEF1X Database Notation"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Data models in the IDEF1X notation: entities, keys, attributes and relationships."),
        first: metric(
            "DBIDEF1X_M",
            &["idef1x"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (mm(25.4), mm(25.4)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "DBIDEF1X_U",
            &["idef1x"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (inch(1.0), inch(1.0)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "program_structure",
        name: nc_!("template", "Program Structure"),
        category: nc_!("template", "Software and Database"),
        description: nc_!(
            "template",
            "The structure of a program: functions and their calls, switches, and memory objects such as stacks, arrays and pointers."
        ),
        first: metric(
            "PSTRCT_M",
            &["memory-objects", "language-level"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "PSTRCT_U",
            &["memory-objects", "language-level"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "uml_activity",
        name: nc_!("template", "UML Activity"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "UML activity diagrams: actions, decisions, forks and joins, object nodes and the flows between them."),
        first: metric(
            "UACTME_M",
            &["uml-activity"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (mm(25.4), mm(25.4)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "UACTME_U",
            &["uml-activity"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (inch(1.0), inch(1.0)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "uml_class",
        name: nc_!("template", "UML Class"),
        category: nc_!("template", "Software and Database"),
        description: nc_!(
            "template",
            "UML 2.5.1 class diagrams: classes, interfaces, packages and their associations, generalizations and dependencies."
        ),
        first: metric(
            "USTRME_M",
            &["uml-class"],
            PageSpec { extent: (inch(11.6929), inch(8.2677)), theme: Some(("tidepool", 0, 0)), avenue: (mm(25.4), mm(25.4)), ..METRIC_PAGE },
        ),
        second: Some(us("USTRME_U", &["uml-class"], PageSpec { theme: Some(("tidepool", 0, 0)), avenue: (inch(1.0), inch(1.0)), ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "uml_communication",
        name: nc_!("template", "UML Communication"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "UML communication diagrams: lifelines joined by links that carry numbered messages."),
        first: metric(
            "UCMNME_M",
            &["uml-communication"],
            PageSpec {
                extent: (inch(11.6929), inch(8.2677)),
                theme: Some(("tidepool", 0, 0)),
                avenue: (mm(25.4), mm(25.4)),
                layers: &[layer("Connector")],
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "UCMNME_U",
            &["uml-communication"],
            PageSpec { theme: Some(("tidepool", 0, 0)), avenue: (inch(1.0), inch(1.0)), layers: &[layer("Connector")], ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "uml_component",
        name: nc_!("template", "UML Component"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "UML component diagrams: components, ports, provided and required interfaces and their dependencies."),
        first: metric(
            "UCOMME_M",
            &["uml-component"],
            PageSpec { extent: (inch(11.6929), inch(8.2677)), theme: Some(("tidepool", 0, 0)), avenue: (mm(25.4), mm(25.4)), ..METRIC_PAGE },
        ),
        second: Some(us("UCOMME_U", &["uml-component"], PageSpec { theme: Some(("tidepool", 0, 0)), avenue: (inch(1.0), inch(1.0)), ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "uml_database_notation",
        name: nc_!("template", "UML Database Notation"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Database models drawn in a UML style: tables as classes with their columns and keys, and relationships."),
        first: metric(
            "DBUML_M",
            &["uml-database"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (mm(25.4), mm(25.4)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "DBUML_U",
            &["uml-database"],
            PageSpec {
                extent: (inch(8.5), inch(11.0)),
                print_orientation: 1,
                theme: Some(("tidepool", 0, 0)),
                avenue: (inch(1.0), inch(1.0)),
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "uml_deployment",
        name: nc_!("template", "UML Deployment"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "UML deployment diagrams: nodes, devices, execution environments and the artifacts deployed on them."),
        first: metric(
            "UDEPME_M",
            &["uml-deployment"],
            PageSpec { extent: (inch(11.6929), inch(8.2677)), theme: Some(("tidepool", 0, 0)), avenue: (mm(25.4), mm(25.4)), ..METRIC_PAGE },
        ),
        second: Some(us("UDEPME_U", &["uml-deployment"], PageSpec { theme: Some(("tidepool", 0, 0)), avenue: (inch(1.0), inch(1.0)), ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "uml_sequence",
        name: nc_!("template", "UML Sequence"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "UML 2.5.1 sequence diagrams: lifelines, activations, messages and combined fragments down the page."),
        first: metric(
            "USEQME_M",
            &["uml-sequence"],
            PageSpec {
                extent: (inch(11.6929), inch(8.2677)),
                theme: Some(("tidepool", 0, 0)),
                route: 2,
                avenue: (mm(25.4), mm(25.4)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "USEQME_U",
            &["uml-sequence"],
            PageSpec { theme: Some(("tidepool", 0, 0)), route: 2, avenue: (inch(1.0), inch(1.0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "uml_state_machine",
        name: nc_!("template", "UML State Machine"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "UML state machine diagrams: states, composite states, pseudostates and transitions."),
        first: metric(
            "USTAME_M",
            &["uml-state"],
            PageSpec { extent: (inch(11.6929), inch(8.2677)), theme: Some(("tidepool", 0, 0)), avenue: (mm(25.4), mm(25.4)), ..METRIC_PAGE },
        ),
        second: None,
        seed: None,
    },
    TemplateSpec {
        id: "uml_use_case",
        name: nc_!("template", "UML Use Case"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "UML 2.5.1 use case diagrams: actors, use cases, the subject that holds them and their relationships."),
        first: metric(
            "UUSEME_M",
            &["uml-usecase"],
            PageSpec {
                extent: (inch(11.6929), inch(8.2677)),
                theme: Some(("tidepool", 0, 0)),
                route: 2,
                avenue: (mm(25.4), mm(25.4)),
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "UUSEME_U",
            &["uml-usecase"],
            PageSpec { theme: Some(("tidepool", 0, 0)), route: 2, avenue: (inch(1.0), inch(1.0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "web_site_map",
        name: nc_!("template", "Web Site Map"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Map the pages and links within a website."),
        first: metric(
            "WEBMAP_M",
            &["web-site-map"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                theme: Some(("inkstone", 1, 1)),
                route: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "WEBMAP_U",
            &["web-site-map"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("inkstone", 1, 1)), route: 4, resize_type: 2, ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "wireframe_mobile",
        name: nc_!("template", "Wireframe - Mobile App"),
        category: nc_!("template", "Software and Database"),
        description: nc_!(
            "template",
            "Wireframes of a mobile app's screens: containers and cards, controls, navigation, text and media, icons and gestures."
        ),
        first: metric(
            "MWFC_M",
            &[
                "wireframe-mobile-cards-and-containers",
                "wireframe-mobile-controls",
                "wireframe-mobile-navigation",
                "wireframe-mobile-text-and-annotations",
                "wireframe-mobile-media",
                "wireframe-web-media-icons",
                "wireframe-common-icons",
                "wireframe-cursors-gestures",
            ],
            PageSpec {
                extent: (pt(595.2756), pt(841.8898)),
                print_orientation: 1,
                avenue: (pt(21.2598), pt(21.2598)),
                margin: pt(0.0),
                size_type: 3,
                ..METRIC_PAGE
            },
        ),
        second: None,
        seed: None,
    },
    TemplateSpec {
        id: "wireframe_website",
        name: nc_!("template", "Wireframe - Website"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Wireframes of a web site's pages: containers, controls, navigation, text and media, icons and cursors."),
        first: metric(
            "WWFC_M",
            &[
                "wireframe-web-containers",
                "wireframe-web-controls",
                "wireframe-web-navigation",
                "wireframe-web-text-and-annotations",
                "wireframe-web-media",
                "wireframe-common-icons",
                "wireframe-web-media-icons",
                "wireframe-cursors-gestures",
            ],
            PageSpec {
                extent: (pt(595.2756), pt(841.8898)),
                print_orientation: 1,
                avenue: (pt(21.2598), pt(21.2598)),
                margin: pt(0.0),
                size_type: 3,
                ..METRIC_PAGE
            },
        ),
        second: None,
        seed: None,
    },
    TemplateSpec {
        id: "wireframe_diagram",
        name: nc_!("template", "Wireframe Diagram"),
        category: nc_!("template", "Software and Database"),
        description: nc_!("template", "Wireframes of desktop program windows: dialogs, toolbars, controls, cursors and icons."),
        first: metric(
            "WFDGM_M",
            &["ui-dialogs", "ui-toolbars", "ui-controls", "ui-cursors", "ui-common-icons", "ui-web-media-icons"],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..METRIC_PAGE },
        ),
        second: Some(us(
            "WFDGM_U",
            &["ui-dialogs", "ui-toolbars", "ui-controls", "ui-cursors", "ui-common-icons", "ui-web-media-icons"],
            PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, theme: Some(("inkstone", 0, 0)), ..US_PAGE },
        )),
        seed: None,
    },
];
