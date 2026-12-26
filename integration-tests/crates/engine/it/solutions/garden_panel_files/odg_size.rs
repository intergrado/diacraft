//! How large a garden an `.odg` holds: saved from the stencil's plants, opened, changed and saved again.

use serde_json::json;

use super::curly_endive;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The time and memory of the saves of 500 plants of Curly Endive, the crop with the most outline points, or of as many as `CURLY_ENDIVE` says: every outline is a path, and the check
/// of each save finds nothing. The first gives no warning. The one after a plant moved may say one thing above 400 plants: it holds the drawing beside the file, and too little memory is left to read the
/// places of the parts of that plant back. 600 plants are refused.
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
    assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
    let warnings: Vec<&str> = said["warnings"].as_array().unwrap().iter().map(|words| words.as_str().unwrap()).collect();
    let of_places = |words: &&str| words.starts_with("the places of the parts of grouped shapes were not recorded");
    assert!(warnings.iter().all(of_places) && warnings.len() <= usize::from(plants > 400), "{said}");
    eprintln!("GARDEN {plants} plants: saved, opened, one moved and saved, {} bytes, {} warnings", dir.read("endive.odg").len(), warnings.len());
}

/// A garden's plants share less than the Tasks of a page do, and hold many more points: what its saves say that they hold is no less than what the process holds either.
#[cfg(target_os = "linux")]
mod held {
    use serde_json::json;

    use super::super::curly_endive;
    use crate::io::formats::odgfile::odg_many_tasks::held::{child_of_a_page, saves_say_what_they_hold};
    use crate::run;

    #[test]
    #[ignore = "a child process of the test below"]
    fn child() {
        child_of_a_page(
            |plants| curly_endive(u32::try_from(plants).unwrap()),
            |s| {
                let plant = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
                run(s, "shape.move", json!({ "page": 1, "ids": [plant], "dx": 0.0, "dy": 0.25 }));
            },
        );
    }

    #[test]
    #[ignore = "some four minutes and 2 GB without optimisation"]
    fn the_saves_of_a_garden_of_500_plants_say_what_they_hold() {
        saves_say_what_they_hold("solutions::garden_panel_files::odg_size::held::child", 500);
    }
}
