//! A drag in both looks. With `DRAG_SHOTS` set to a folder the frames are painted there for a person to look at.

use super::*;
use crate::stencils::stencils::save_png;

/// What is on the page, what of it is dragged, and from where to where.
type Scene = fn(&mut Window) -> (Vec<u32>, (f64, f64), (f64, f64));

fn worded(w: &mut Window, place: (f64, f64), fill: &str, words: &str) -> u32 {
    let id = id_of(&execute(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": place.0, "y": place.1})));
    execute(w, "shape.format", json!({"page": 1, "ids": [id], "fill": fill}));
    execute(w, "shape.set_text", json!({"page": 1, "id": id, "text": words}));
    id
}

fn one(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    (vec![worded(w, (3.0, 5.5), "#5B9BD5", "Order")], (3.0, 5.5), (6.0, 3.5))
}

fn thirty(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    let ids = (0..30).map(|i| square(w, (1.0 + f64::from(i % 6) * 1.2, 7.5 - f64::from(i / 6) * 1.2), "#ED7D31")).collect();
    (ids, (1.0, 7.5), (3.4, 6.3))
}

fn group(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    let ids = [worded(w, (2.5, 5.5), "#70AD47", "Check"), worded(w, (4.5, 6.5), "#FFC000", "Pack")];
    let group = id_of(&execute(w, "shape.group", json!({"page": 1, "ids": ids})));
    (vec![group], (2.5, 5.5), (5.0, 3.0))
}

fn turned(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    let id = worded(w, (3.0, 5.5), "#5B9BD5", "Turned");
    execute(w, "shape.rotate", json!({"page": 1, "ids": [id], "angle": 30}));
    (vec![id], (3.0, 5.5), (6.0, 3.5))
}

fn pulled(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    let ids = [worded(w, (2.5, 6.0), "#5B9BD5", "Order"), worded(w, (7.5, 6.0), "#A5A5A5", "Send")];
    joined(w, ids[0], ids[1], "right_angle");
    (vec![ids[1]], (7.5, 6.0), (8.5, 2.5))
}

fn along(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    let ids = [worded(w, (2.5, 6.0), "#5B9BD5", "Order"), worded(w, (6.5, 6.5), "#A5A5A5", "Send")];
    joined(w, ids[0], ids[1], "right_angle");
    (ids.to_vec(), (2.5, 6.0), (4.0, 3.0))
}

fn with_members(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    let (holder, _) = container(w);
    let grip = grip_of(w, holder);
    (vec![holder], grip, (grip.0 + 0.3, grip.1 - 3.0))
}

fn over_a_color(w: &mut Window) -> (Vec<u32>, (f64, f64), (f64, f64)) {
    boxed(w, [[5.0, 2.0], [9.0, 5.0]], "#7030A0");
    (vec![worded(w, (2.5, 6.0), "#FFC000", "Pack")], (2.5, 6.0), (5.5, 4.5))
}

#[test]
fn drags_can_be_looked_at_in_both_looks() {
    let shots = std::env::var_os("DRAG_SHOTS").map(std::path::PathBuf::from);
    let scenes: [(&str, Scene); 8] = [
        ("one", one),
        ("thirty", thirty),
        ("group", group),
        ("turned", turned),
        ("connector-at-one-end", pulled),
        ("connector-at-both-ends", along),
        ("over-a-color", over_a_color),
        ("container", with_members),
    ];
    for theme in ["light", "dark"] {
        for (name, scene) in scenes {
            let textures = Textures::default();
            let mut w = drag_window(&textures, |app| app);
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            let (ids, from, to) = scene(&mut w);
            hold_at(&mut w, &ids, from, to);
            assert_eq!((ghosts(&w).len(), w.state().ui_panics()), (0, 0), "{theme} {name}");
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                save_png(&dir.join(format!("drag-{theme}-{name}.png")), paint(&w, &textures));
            }
        }
    }
}
