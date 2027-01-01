use std::ffi::OsString;

use diacraft_engine::stencil::contact_sheet::{self, SheetOptions};
use diacraft_help::sheet::{SCALE, STEPS, first_step, size};

use super::*;

/// The width and height of the PNG `bytes`, from its first chunk.
fn dimensions(bytes: &[u8]) -> (u32, u32) {
    let number = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    (number(16), number(20))
}

fn words(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

/// The masters the Shapes window shows of the stencil `id`, by their ids.
fn listed(id: &str) -> Vec<String> {
    with_provider(&Provider::Tables, || {
        let mut session = diacraft_engine::Session::new();
        session.execute("stencil.open", &serde_json::json!({ "id": id })).unwrap();
        let listing = session.execute("stencil.list", &serde_json::json!({})).unwrap();
        let entry = listing["stencils"].as_array().unwrap().iter().find(|s| s["id"] == id).unwrap().clone();
        let masters = entry["masters"].as_array().unwrap().iter();
        masters.filter(|m| m["hidden"] != true).map(|m| m["id"].as_str().unwrap().to_owned()).collect()
    })
}

/// One picture as the run makes it, with its tiles.
fn picture_of(id: &str) -> (Vec<u8>, Vec<String>, usize) {
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::use_bundled_fonts());
    with_provider(&Provider::Tables, || {
        let shapes = draw::shapes(id).unwrap();
        let fitted = fit::within(shapes, MAX_BYTES, |step| draw::drawing(id, step, &mut renderer)).unwrap();
        (fitted.png, fitted.drawing.tiles, shapes)
    })
}

#[test]
fn a_sheet_has_a_tile_for_each_shown_master() {
    // One master of this stencil does not show.
    let id = "workflow-conditions";
    let (png, tiles, shapes) = picture_of(id);
    assert_eq!(tiles, listed(id));
    assert_eq!(tiles.len(), shapes);
    assert_eq!(dimensions(&png), size(shapes, STEPS[first_step(shapes)]));
    assert!(png.len() <= MAX_BYTES, "{} bytes", png.len());
}

#[test]
fn two_runs_write_the_same_bytes_and_leave_only_the_chosen_pictures() {
    let dir = std::env::temp_dir().join(format!("diacraft-sheets-{}", std::process::id()));
    let out = dir.join("out");
    let args = |only: &str| words(&["--out", out.to_str().unwrap(), "--only", only]);
    run(&args("workflow-conditions")).unwrap();
    let first = std::fs::read(out.join("workflow-conditions.png")).unwrap();
    run(&args("workflow-conditions,uml-component")).unwrap();
    assert_eq!(std::fs::read(out.join("workflow-conditions.png")).unwrap(), first);
    assert!(out.join("uml-component.png").is_file());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_run_of_every_stencil_takes_away_the_pictures_it_does_not_make() {
    let dir = std::env::temp_dir().join(format!("diacraft-sheets-stale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("gone.png"), b"x").unwrap();
    std::fs::write(dir.join("kept.txt"), b"x").unwrap();
    let made = [Made { stencil: "a".to_owned(), png: vec![1], shapes: 1, smaller: false, skipped: Vec::new() }];
    put(&dir, &made, true).unwrap();
    assert!(!dir.join("gone.png").exists() && dir.join("kept.txt").is_file() && dir.join("a.png").is_file());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_stencil_the_program_does_not_hold_is_refused_and_so_are_arguments_that_say_no_folder() {
    let all = ["a", "b", "c"];
    assert_eq!(chosen(&all, Some(&["c".to_owned(), "a".to_owned()])).unwrap(), ["a", "c"]);
    assert_eq!(chosen(&all, None).unwrap(), all);
    assert_eq!(chosen(&all, Some(&["d".to_owned()])).unwrap_err(), "no stencil `d`");
    for args in [&["--only", "a"][..], &["--out"], &["--out", "x", "--out", "y"], &["--out", "x", "--sheet", "y"]] {
        assert_eq!(parse_args(&words(args)).unwrap_err(), USAGE, "{args:?}");
    }
}

#[test]
fn pictures_past_the_cap_together_are_refused_and_the_largest_is_named() {
    let made =
        |stencil: &str, bytes: usize| Made { stencil: stencil.to_owned(), png: vec![0; bytes], shapes: 1, smaller: false, skipped: Vec::new() };
    let two = [made("small", 2), made("large", 3)];
    assert!(within_cap(&two, 5).is_ok());
    let refused = within_cap(&two, 4).unwrap_err();
    assert!(refused.contains("5 bytes") && refused.contains("large, 3 bytes"), "{refused}");
}

#[test]
fn a_way_of_drawing_gives_a_picture_of_the_size_the_page_works_out() {
    for step in STEPS {
        for shapes in [1, 5, 21, 103] {
            let options = SheetOptions { columns: step.columns, tile: step.tile, scale: f64::from(SCALE), ..SheetOptions::default() };
            assert_eq!(contact_sheet::size_for(shapes, &options), size(shapes, step), "{step:?} {shapes}");
        }
    }
}
