//! Three moments of a glide in both looks. With `GLIDE_SHOTS` set to a folder the frames are painted there for a person to look at.

use serde_json::json;

use super::*;
use crate::stencils::stencils::save_png;

#[test]
fn three_moments_of_a_layout_can_be_looked_at_in_both_looks() {
    let shots = std::env::var_os("GLIDE_SHOTS").map(std::path::PathBuf::from);
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let mut w = gliding_window([1100.0, 760.0], &textures, |app| app);
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let places = [(1.6, 7.2), (4.6, 6.9), (7.9, 7.3), (8.2, 4.4), (4.9, 4.2), (1.9, 4.6)];
        let colours = ["#4472C4", "#ED7D31", "#A5A5A5", "#FFC000", "#5B9BD5", "#70AD47"];
        let ids: Vec<u32> = places.iter().zip(colours).map(|(at, fill)| drop_box(&mut w, *at, fill)).collect();
        for (id, words) in ids.iter().zip(["Order", "Check", "Pack", "Send", "Bill", "Close"]) {
            run_command(&mut w, "shape.set_text", json!({"page": 1, "id": id, "text": words}));
        }
        for pair in ids.windows(2) {
            run_command(&mut w, "connector.add", json!({"page": 1, "from": {"id": pair[0]}, "to": {"id": pair[1]}}));
        }
        run_command(&mut w, "view.fitPage", json!({}));
        run_and_step(&mut w, "page.relayout", json!({"page": 1, "style": "compact_tree"}));
        for (moment, millis) in [("1-start", 0), ("2-middle", 60), ("3-end", 140)] {
            after(&mut w, millis);
            assert_eq!(gliding(&w), moment != "3-end", "{theme} {moment}");
            assert_eq!(w.state().ui_panics(), 0);
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                save_png(&dir.join(format!("glide-{theme}-{moment}.png")), paint(&w, &textures));
            }
        }
    }
}
