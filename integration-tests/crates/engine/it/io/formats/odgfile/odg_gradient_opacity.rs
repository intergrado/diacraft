//! A drawing of DiaCraft's own with a see-through gradient, saved as `.odg`: the file says the opacity of the fill where every stop has the same transparency, so that
//! another program sees it, and DiaCraft opens the file with the same stops.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, open_bytes_in, part_of, without_ours};

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The gradient of shape `id` on the page `page`, as `shape.formatting` says it.
fn gradient_of(s: &mut Session, id: u64, page: u64) -> Value {
    run(s, "shape.formatting", json!({ "ids": [id], "page": page }))["shapes"][0]["gradient"].clone()
}

fn first_page(s: &Session) -> u64 {
    u64::from(s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id)
}

/// A rectangle with a gradient whose stops have the transparency `first` and `second` in percent, saved as `a.odg`. → the folder, the shape's ID, what it showed, and
/// the content of the file.
fn saved(first: u32, second: u32, format: Option<Value>) -> (Dir, u64, Value, String) {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = first_page(&s);
    let id = run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 3.0]] }))["id"].as_u64().unwrap();
    let stops = json!([{ "position": 0, "color": "#FF0000", "transparency": first }, { "position": 1, "color": "#0000FF", "transparency": second }]);
    run(&mut s, "shape.gradient", json!({ "ids": [id], "page": page, "stops": stops }));
    if let Some(cells) = format {
        run(&mut s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": cells["cell"], "formula": cells["formula"] }));
    }
    let before = gradient_of(&mut s, id, page);
    let path = dir.path("a.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let content = part_of(&dir.read("a.odg"), "content.xml");
    let mut back = reopened(&path);
    let at = first_page(&back);
    assert_eq!(gradient_of(&mut back, id, at), before, "the gradient of the opened file");
    (dir, id, before, content)
}

/// The transparency of the first stop that a program reading the markup alone, without DiaCraft's own parts, shows on shape `id`.
fn another_program_shows(dir: &Dir, id: u64) -> f64 {
    let mut plain = open_bytes_in(dir, "plain.odg", &without_ours(&dir.read("a.odg")));
    let page = first_page(&plain);
    gradient_of(&mut plain, id, page)["stops"][0]["transparency"].as_f64().unwrap()
}

#[test]
fn stops_that_are_all_alike_are_the_opacity_of_the_first_save() {
    let (dir, id, _, content) = saved(50, 50, None);
    assert!(content.contains(r#"draw:opacity="50%""#), "{content}");
    assert_eq!(another_program_shows(&dir, id), 50.0);
}

#[test]
fn stops_of_different_shares_and_stops_that_let_nothing_through_say_no_see_through() {
    let (_, _, _, content) = saved(30, 70, None);
    assert!(!content.contains("draw:opacity="), "{content}");
    let (dir, id, _, content) = saved(0, 0, Some(json!({ "cell": "FillForegndTrans", "formula": "0.5" })));
    assert!(!content.contains(r#"draw:opacity="50%""#), "a gradient that hides what is under it: {content}");
    assert_eq!(another_program_shows(&dir, id), 0.0);
}
