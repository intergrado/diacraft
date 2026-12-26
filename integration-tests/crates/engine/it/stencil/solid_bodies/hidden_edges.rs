//! Where two parts of a built-in shape lie over each other, the part in front hides the edges of the part behind it (`stencil/master_parts/fronts.rs`): the page has the fill of the shape there, with a theme and
//! with none, and no line runs through the part in front.

use serde_json::json;

use super::{CROSSED, colour, on_blue};
use crate::run;

/// The shapes with a part in front, each with places on the hidden edges, clear of the edges that are seen, in shares of its box.
const HIDDEN: [(&str, &[(f64, f64)]); 30] = [
    ("banners.double-folded-ribbon", &[(0.180, 0.550), (0.820, 0.550)]),
    ("banners.single-folded-ribbon", &[(0.700, 0.554)]),
    ("banners.up-ribbon", &[(0.193, 0.500), (0.807, 0.500)]),
    ("calendar.celebration", &[(0.617, 0.706), (0.620, 0.659)]),
    ("com-ole.open-folder", &[(0.900, 0.465)]),
    ("data-flow.oval-process-offset", &[(0.200, 0.614)]),
    ("detailed-network.smart-card-reader", &[(0.728, 0.316)]),
    ("directional-map-3d.factory", &[(0.710, 0.750)]),
    ("directional-map-3d.petrol-station-1", &[(0.240, 0.400), (0.760, 0.400)]),
    ("directional-map-3d.petrol-station-2", &[(0.500, 0.400)]),
    ("enterprise-application.component", &[(0.206, 0.250), (0.206, 0.750)]),
    ("epc.component", &[(0.100, 0.325), (0.100, 0.675)]),
    ("epc.process-path", &[(0.551, 0.323)]),
    ("network-symbols.data", &[(0.730, 0.649), (0.804, 0.716)]),
    ("orgchart-raised.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-round.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-shaded.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-side-bar.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-spacious.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-split.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-stack.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-tab.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart-underline.multiple-shapes", &[(0.717, 0.360), (0.860, 0.348)]),
    ("orgchart.multiple-shapes", &[(0.719, 0.360), (0.860, 0.356)]),
    ("ui-toolbars.copy", &[(0.650, 0.399)]),
    ("ui-toolbars.open", &[(0.850, 0.477)]),
    ("ui-toolbars.paste", &[(0.398, 0.880)]),
    ("ui-toolbars.print", &[(0.652, 0.250)]),
    ("wireframe-common-icons.unread-message", &[(0.805, 0.799)]),
    ("workflow-objects.document-collection", &[(0.732, 0.204)]),
];

/// The shapes that are too small for a place clear of their lines: they are drawn 2 in wide and high.
const SMALL: [&str; 5] = ["ui-toolbars.copy", "ui-toolbars.open", "ui-toolbars.paste", "ui-toolbars.print", "wireframe-common-icons.unread-message"];

#[test]
fn the_part_in_front_hides_the_edges_of_the_part_behind_it() {
    let mut seen = Vec::new();
    for theme in [None, Some("tidepool")] {
        for (master, places) in HIDDEN {
            let (mut s, id) = on_blue(master, theme);
            if SMALL.contains(&master) {
                run(&mut s, "shape.size", json!({"ids": [id], "width": 2.0, "height": 2.0, "page": 1}));
            }
            let (_, inside) = CROSSED.iter().find(|(crossed, _)| *crossed == master).expect("its filled parts cross");
            let fill = colour(&s, id, *inside);
            seen.extend(
                places
                    .iter()
                    .map(|at| (at, colour(&s, id, *at)))
                    .filter(|(_, found)| *found != fill)
                    .map(|(at, found)| format!("{master} under {theme:?} at {at:?}: {found:?}, and its fill is {fill:?}")),
            );
        }
    }
    assert!(seen.is_empty(), "{} hidden edges are drawn:\n{}", seen.len(), seen.join("\n"));
}
