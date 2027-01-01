//! How large a garden an `.odg` holds: saved from the stencil's plants, opened, changed and saved again.

use serde_json::json;

use super::curly_endive;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The time and memory of the saves of 500 plants of Curly Endive, the crop with the most outline points, or of as many as `CURLY_ENDIVE` says: every outline is a path, and the check
/// of each save finds nothing, and no save gives a warning: the one after a plant moved reads the places of the parts of that plant back. 1,100 plants are saved so too, and 1,400 are refused.
#[test]
#[ignore = "a measurement: some four minutes and 2 GB"]
fn a_garden_of_500_plants_is_saved_opened_and_saved_again() {
    let plants = std::env::var("CURLY_ENDIVE").ok().and_then(|text| text.parse().ok()).unwrap_or(500);
    let (dir, mut made) = (Dir::new(), curly_endive(plants));
    let path = dir.path("endive.odg");
    let said = run(&mut made, "file.save_as", json!({ "path": path }));
    assert_eq!((&said["warnings"], &said["checked"]["done"], &said["checked"]["classes"]), (&json!([]), &json!(true), &json!([])), "{said}");
    drop(made);
    let mut again = opened(&path);
    let plant = again.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run(&mut again, "shape.move", json!({ "page": 1, "ids": [plant], "dx": 0.0, "dy": 0.25 }));
    let said = run(&mut again, "file.save", json!({}));
    assert_eq!((&said["warnings"], &said["checked"]["done"], &said["checked"]["classes"]), (&json!([]), &json!(true), &json!([])), "{said}");
    eprintln!("GARDEN {plants} plants: saved, opened, one moved and saved, {} bytes", dir.read("endive.odg").len());
}

/// A garden's plants share less than the Tasks of a page do, and hold many more points: what its saves say that they hold is held to what the process holds too.
#[cfg(target_os = "linux")]
mod held {
    use serde_json::json;

    use super::super::curly_endive;
    use crate::io::formats::odgfile::odg_many_tasks::held::{child_that_says, saves_say_what_they_hold};
    use crate::run;

    /// The least that a save of the garden says of what the process holds. A save of 500 plants leaves more than half of the memory that a save may take, so 5 percent under is no risk here, and the test
    /// holds more than the app does: it takes its memory from the system, which gives less of it back than the app's own allocator. A page that comes near that memory says no less than it holds
    /// (`odg_many_tasks/held.rs`).
    const LEAST: f64 = 0.95;

    #[test]
    #[ignore = "a child process of the test below"]
    fn child() {
        child_that_says(
            |plants| curly_endive(u32::try_from(plants).unwrap()),
            |s| {
                let plant = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
                run(s, "shape.move", json!({ "page": 1, "ids": [plant], "dx": 0.0, "dy": 0.25 }));
            },
            LEAST,
        );
    }

    #[test]
    #[ignore = "some four minutes and 2 GB without optimisation"]
    fn the_saves_of_a_garden_of_500_plants_say_what_they_hold() {
        saves_say_what_they_hold("solutions::garden_panel_files::odg_size::held::child", 500);
    }
}
