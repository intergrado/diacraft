//! A connector on a page with a drawing scale is made, moved and edited as on a page with none: the same drawing on paper has the same path on paper.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::stencil_box::stencil_box;
use crate::{blank_session, run};

/// The rectangles of the drawing, in inches on paper: A and B one above the other, C and D to their right, and one in the way between A and C.
const BOXES: [[[f64; 2]; 2]; 5] =
    [[[1.0, 1.0], [2.0, 2.0]], [[1.0, 4.0], [2.0, 5.0]], [[5.0, 1.0], [6.0, 2.0]], [[5.0, 4.0], [6.0, 5.0]], [[3.0, 1.0], [4.0, 2.0]]];

/// A blank US drawing whose page is at 1 to `scale`, with its routing spacings and the boxes: shapes 1 to 5.
fn drawing(scale: f64) -> Session {
    let mut s = blank_session();
    if scale > 1.0 {
        run(&mut s, "page.scale", json!({"paper": 1, "drawing": scale, "paper_unit": "in", "drawing_unit": "in"}));
    }
    run(&mut s, "page.set_routing", json!({"connector_to_shape": {"x": 0.125, "y": 0.125}, "between_shapes": {"x": 0.375, "y": 0.375}}));
    for corners in BOXES {
        stencil_box(&mut s, corners);
    }
    s
}

/// The path of connector `id`, in inches on paper.
fn path(s: &mut Session, id: u32) -> Vec<[f64; 2]> {
    serde_json::from_value(run(s, "connector.path", json!({"id": id}))["points"].clone()).unwrap()
}

#[test]
fn every_connector_command_gives_the_same_path_on_paper_at_1_to_48_as_at_1_to_1() {
    let steps: Vec<(&str, Value)> = vec![
        ("connector.add", json!({"from": {"id": 1, "point": 1}, "to": {"id": 2, "point": 1}})),
        ("connector.add", json!({"from": {"id": 1, "point": 1}, "to": {"id": 3, "point": 3}})),
        ("connector.add", json!({"from": {"id": 2, "point": 1}, "to": {"id": 4, "point": 3}})),
        ("connector.edit_path", json!({"id": 8, "leg": 0, "to": 6.0})),
        ("shape.move", json!({"ids": [4], "dx": 0.0, "dy": -0.5})),
        ("connector.reset", json!({"ids": [8]})),
        ("connector.style", json!({"style": "straight", "ids": [7]})),
        ("connector.style", json!({"style": "right_angle", "ids": [7]})),
        ("shape.move", json!({"ids": [5], "dx": 0.0, "dy": 1.5})),
        ("connector.reconnect", json!({"id": 8, "end": "end", "target": {"id": 1, "point": 3}})),
    ];
    let (mut plain, mut scaled) = (drawing(1.0), drawing(48.0));
    let mut connectors = 0_u32;
    for (command, params) in steps {
        for s in [&mut plain, &mut scaled] {
            run(s, command, params.clone());
        }
        connectors += u32::from(command == "connector.add");
        for id in 6..6 + connectors {
            let (on_paper, at_scale) = (path(&mut plain, id), path(&mut scaled, id));
            let same = on_paper.len() == at_scale.len()
                && on_paper.iter().zip(&at_scale).all(|(a, b)| (a[0] - b[0]).abs() < 1.0e-6 && (a[1] - b[1]).abs() < 1.0e-6);
            assert!(same, "{command} {params}: connector {id} runs {on_paper:?} on a page of scale 1 and {at_scale:?} at 1 to 48");
        }
    }
}
