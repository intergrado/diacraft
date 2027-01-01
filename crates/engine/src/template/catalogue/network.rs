//! Network template variants from the clean network specification.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, Spaces, TemplateSpec, US_PAGE, cm, foot, inch, metre, metric, mm, us};

pub(super) const TEMPLATES: &[TemplateSpec] = &[
    TemplateSpec {
        id: "cloud_architecture",
        name: nc_!("template", "Cloud Architecture Diagram"),
        category: nc_!("template", "Network"),
        description: nc_!("template", "Map cloud services, storage, networks and application groups."),
        first: metric(
            "AWSDIAGRAMS_M",
            &[
                "cloud-groups",
                "cloud",
                "cloud-compute",
                "cloud-containers",
                "cloud-storage",
                "cloud-databases",
                "cloud-networking",
                "cloud-analytics",
                "cloud-ai",
                "cloud-integration",
                "cloud-security",
                "cloud-management",
                "cloud-devtools",
                "cloud-iot",
                "cloud-apps-media",
                "cloud-migration",
                "cloud-specialised",
            ],
            PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, ..METRIC_PAGE },
        ),
        second: Some(us(
            "AWSDIAGRAMS_U",
            &[
                "cloud-groups",
                "cloud",
                "cloud-compute",
                "cloud-containers",
                "cloud-storage",
                "cloud-databases",
                "cloud-networking",
                "cloud-analytics",
                "cloud-ai",
                "cloud-integration",
                "cloud-security",
                "cloud-management",
                "cloud-devtools",
                "cloud-iot",
                "cloud-apps-media",
                "cloud-migration",
                "cloud-specialised",
            ],
            PageSpec { theme: Some(("fernwood", 0, 0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "basic_network",
        name: nc_!("template", "Basic Network Diagram"),
        category: nc_!("template", "Network"),
        description: nc_!("template", "A simple network: computers and monitors, network devices and peripherals joined by links."),
        first: metric(
            "NETWME_M",
            &["computers", "network"],
            PageSpec { extent: (inch(11.6929), inch(8.2677)), theme: Some(("tidepool", 0, 0)), avenue: (mm(25.4), mm(25.4)), ..METRIC_PAGE },
        ),
        second: Some(us(
            "NETWME_U",
            &["computers", "network"],
            PageSpec { theme: Some(("tidepool", 0, 0)), avenue: (inch(1.0), inch(1.0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "basic_network_3d",
        name: nc_!("template", "Basic Network Diagram - 3D"),
        category: nc_!("template", "Network"),
        description: nc_!("template", "The basic network diagram with three-dimensional pictures of the computers and network devices."),
        first: metric("NETW_M", &["computers-3d", "network-3d"], PageSpec { route: 1, ..METRIC_PAGE }),
        second: Some(us("NETW_U", &["computers-3d", "network-3d"], PageSpec { route: 1, ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "detailed_network",
        name: nc_!("template", "Detailed Network Diagram"),
        category: nc_!("template", "Network"),
        description: nc_!(
            "template",
            "A detailed logical or physical network: computers, network devices, locations, symbols, servers and rack-mounted servers."
        ),
        first: metric(
            "DTLNME_M",
            &["computers", "detailed-network", "network", "network-locations", "network-symbols", "servers", "rack-servers"],
            PageSpec { extent: (inch(11.6929), inch(8.2677)), theme: Some(("tidepool", 0, 0)), avenue: (mm(25.4), mm(25.4)), ..METRIC_PAGE },
        ),
        second: Some(us(
            "DTLNME_U",
            &["computers", "detailed-network", "network", "network-locations", "network-symbols", "servers", "rack-servers"],
            PageSpec { theme: Some(("tidepool", 0, 0)), avenue: (inch(1.0), inch(1.0)), ..US_PAGE },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "detailed_network_3d",
        name: nc_!("template", "Detailed Network Diagram - 3D"),
        category: nc_!("template", "Network"),
        description: nc_!("template", "The detailed network diagram with three-dimensional pictures, and annotations."),
        first: metric(
            "DTLNET_M",
            &[
                "annotations",
                "computers-3d",
                "detailed-network-3d",
                "network-3d",
                "network-locations-3d",
                "network-symbols-3d",
                "servers-3d",
                "rack-servers-3d",
            ],
            PageSpec { route: 1, size_type: 5, ..METRIC_PAGE },
        ),
        second: Some(us(
            "DTLNET_U",
            &[
                "annotations",
                "computers-3d",
                "detailed-network-3d",
                "network-3d",
                "network-locations-3d",
                "network-symbols-3d",
                "servers-3d",
                "rack-servers-3d",
            ],
            PageSpec {
                route: 1,
                avenue: (inch(0.2953), inch(0.2953)),
                spaces: Some(Spaces::inches((0.19685, 0.19685), (0.098425, 0.098425), (0.098425, 0.098425))),
                size_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
    TemplateSpec {
        id: "ldap_directory",
        name: nc_!("template", "LDAP Directory"),
        category: nc_!("template", "Network"),
        description: nc_!("template", "A directory tree drawn with the object classes of the LDAP standard."),
        first: metric(
            "LDAPDR_M",
            &["ldap"],
            PageSpec {
                extent: (mm(210.0), mm(297.0)),
                print_orientation: 1,
                avenue: (mm(9.525), mm(9.525)),
                spaces: Some(Spaces::mm((6.35, 6.35), (3.175, 3.175), (3.175, 3.175))),
                ..METRIC_PAGE
            },
        ),
        second: Some(us("LDAPDR_U", &["ldap"], PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, ..US_PAGE })),
        seed: None,
    },
    TemplateSpec {
        id: "rack_diagram",
        name: nc_!("template", "Rack Diagram"),
        category: nc_!("template", "Network"),
        description: nc_!(
            "template",
            "A front view of equipment racks at a scale: racks and cabinets, rack-mounted and free-standing equipment, room elements and annotations."
        ),
        first: metric(
            "RACK_M",
            &["annotations", "free-standing-equipment", "network-room", "rack-equipment"],
            PageSpec {
                extent: (metre(5.94), metre(4.2)),
                scale: (cm(5.0), metre(1.0)),
                theme: Some(("inkstone", 0, 0)),
                route: 1,
                avenue: (metre(0.15), metre(0.15)),
                size_type: 5,
                scale_type: 4,
                resize_type: 2,
                ..METRIC_PAGE
            },
        ),
        second: Some(us(
            "RACK_U",
            &["annotations", "free-standing-equipment", "network-room", "rack-equipment"],
            PageSpec {
                extent: (foot(11.0), foot(8.5)),
                scale: (inch(1.0), foot(1.0)),
                theme: Some(("inkstone", 0, 0)),
                route: 1,
                avenue: (inch(0.2953), inch(0.2953)),
                spaces: Some(Spaces::inches((0.19685, 0.19685), (0.098425, 0.098425), (0.098425, 0.098425))),
                size_type: 2,
                scale_type: 1,
                resize_type: 2,
                ..US_PAGE
            },
        )),
        seed: None,
    },
];
