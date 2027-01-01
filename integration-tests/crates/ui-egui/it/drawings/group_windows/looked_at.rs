//! Pictures of the window of a group for a person to look at. No test of anything: it runs only when it is asked for.

use std::path::PathBuf;

use super::with_other_tools::tagged;
use super::*;
use crate::stencils::stencils::save_png;

/// The window of a group in light and in dark, with its scroll bars and the action tag of a member, alone and beside the window of the page it is on. Written to the folder `GROUP_SHOTS` names.
#[test]
#[ignore = "writes pictures of the window of a group to GROUP_SHOTS, for a person to look at"]
fn a_look_at_the_window_of_a_group() {
    let dir = PathBuf::from(std::env::var_os("GROUP_SHOTS").expect("GROUP_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        // The second square has an action tag.
        let mut p = plan_with(|s, group| {
            let member = id_of(&s.execute("shape.members", &json!({"id": group, "page": 1})).unwrap()["members"][1]);
            tagged(s, member);
        });
        run_command(&mut p.w, "window.theme", json!({"theme": theme}));
        run_command(&mut p.w, "view.grid", json!({"on": true}));
        let shot = |p: &Plan, name: &str| save_png(&dir.join(format!("{name}-{theme}.png")), paint(&p.w, &p.textures));
        shot(&p, "1-the-page");
        p.open();
        shot(&p, "2-the-group");
        run_command(&mut p.w, "edit.select", json!({"ids": [p.squares[0]]}));
        run_command(&mut p.w, "view.zoom", json!({"percent": 100}));
        shot(&p, "3-the-group-at-100");
        run_command(&mut p.w, "window.arrangeAll", json!({}));
        for _ in 0..20 {
            p.w.step();
        }
        p.w.rest();
        shot(&p, "4-side-by-side");
    }
}
