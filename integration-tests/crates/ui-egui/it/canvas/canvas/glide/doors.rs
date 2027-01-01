//! The ways a person moves shapes by a layout, each through its own door: the Align Shapes dialog, Distribute with its guides, Repeat and the Org Chart tab.

use diacraft_engine::doc::ShapeType;
use serde_json::json;

use super::*;
use crate::support::press;

fn guides(w: &Window) -> usize {
    let doc = w.state().session().document().unwrap();
    doc.page(1).unwrap().shapes.iter().filter(|shape| shape.kind == ShapeType::Guide).count()
}

#[test]
fn the_align_shapes_dialog_glides_with_its_guide_too() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    w.state_mut().select(&ids);
    run_command(&mut w, "window.alignShapes", json!({}));
    press(&mut w, "alignshapes.horizontal.left");
    press(&mut w, "alignshapes.guide");
    press(&mut w, "alignshapes.ok");
    assert_eq!((pin_of(&w, ids[1]), guides(&w)), ((2.0, 3.0), 1), "the shape is at its place, and a guide was made");
    assert!(gliding(&w));
    assert_red_at(&w, &textures, (6.0, 3.0), "at the start");
    after(&mut w, 100);
    assert_red_at(&w, &textures, (2.5, 3.0), "in the middle");
    after(&mut w, 100);
    assert!(!gliding(&w));
    assert_red_at(&w, &textures, (2.0, 3.0), "at the end");
}

#[test]
fn distribute_glides_with_its_guides_too() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = [((2.0, 5.0), "#0000FF"), ((3.4, 4.0), "#FF0000"), ((8.0, 3.0), "#0000FF")].map(|(at, fill)| drop_box(&mut w, at, fill));
    w.state_mut().select(&ids);
    run_and_step(&mut w, "arrange.distribute", json!({"how": "center", "guides": true}));
    assert_eq!((pin_of(&w, ids[1]), guides(&w)), ((5.0, 4.0), 3));
    assert!(gliding(&w));
    assert_red_at(&w, &textures, (3.4, 4.0), "at the start");
    after(&mut w, 200);
    assert_red_at(&w, &textures, (5.0, 4.0), "at the end");
}

#[test]
fn a_repeated_align_glides_too() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let ids = blue_and_red(&mut w);
    let green = drop_box(&mut w, (7.0, 5.0), "#00FF00");
    w.state_mut().select(&ids);
    run_and_step(&mut w, "arrange.align", json!({"how": "left"}));
    after(&mut w, 200);
    assert!(!gliding(&w));
    w.state_mut().select(&[ids[0], green]);
    run_and_step(&mut w, "edit.repeat", json!({}));
    assert_eq!(pin_of(&w, green), (2.0, 5.0));
    assert!(gliding(&w));
}

#[test]
fn the_layouts_of_the_org_chart_tab_glide() {
    let textures = Textures::default();
    let mut w = gliding_window([1280.0, 900.0], &textures, |app| app);
    let [boss, one, two] =
        [("orgchart.executive", 5.0, 7.0), ("orgchart.manager", 3.0, 4.0), ("orgchart.manager", 7.0, 4.0)].map(|(master, x, y)| {
            let made = w.state_mut().execute("shape.drop", &json!({"master": master, "page": 1, "x": x, "y": y})).unwrap();
            u32::try_from(made["id"].as_u64().unwrap()).unwrap()
        });
    for report in [one, two] {
        run_command(&mut w, "orgchart.link", json!({"page": 1, "id": report, "manager": boss}));
    }
    run_command(&mut w, "view.fitPage", json!({}));
    let places = |w: &Window| [boss, one, two].map(|id| pin_of(w, id));
    let glides = |w: &mut Window, params: serde_json::Value| {
        let was = places(w);
        run_and_step(w, "window.orgChartDo", params.clone());
        assert_ne!(places(w), was, "{params} moves a position");
        assert!(gliding(w), "{params} glides");
        after(w, 200);
        assert!(!gliding(w), "{params}");
        w.rest();
    };
    glides(&mut w, json!({"op": "layout", "value": "left_to_right"}));
    run_command(&mut w, "shape.move", json!({"page": 1, "ids": [two], "dx": 0.7, "dy": 0.4}));
    glides(&mut w, json!({"op": "relayout"}));
    glides(&mut w, json!({"op": "layout", "value": "top_to_bottom"}));
    w.state_mut().select(&[boss]);
    w.rest();
    glides(&mut w, json!({"op": "arrange", "value": "vertical_right"}));
}
