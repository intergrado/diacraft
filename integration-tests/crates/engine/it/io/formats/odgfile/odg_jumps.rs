//! A page of another program's `.odg` takes no line jumps, since the program drew none; a page that DiaCraft saved keeps the code it had.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{save_loose, shift};
use crate::support::jump_rows::{connectors_and_jumps, jump_code, jump_places};
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, glued, open_bytes_in, open_drawing, part_of, read_back, rect};
use crate::{blank_session, run};

/// The drawings that 0.2.8 and 0.3.0 saved from the steps of `crossing-steps.jsonl`: two connectors that cross, on a page with no line jump cell.
const SAVED: [(&str, &[u8]); 2] = [
    ("0.2.8", include_bytes!("odg_saved_by_a_release/crossing-saved-by-0.2.8.odg")),
    ("0.3.0", include_bytes!("odg_saved_by_a_release/crossing-saved-by-0.3.0.odg")),
];

/// The `ID`s, in the drawings of [`SAVED`], of the two shapes that the connector down the page joins.
const UP_AND_DOWN: [u32; 2] = [3, 4];

/// Two connectors that cross: from A to B along the page, and from C to D down it.
fn crossing() -> Drawing {
    let shape = |name: &str, id: &str, x: f64, y: f64| {
        rect(name, (x, y, 3.0, 1.5), "").replacen("<draw:custom-shape ", &format!("<draw:custom-shape xml:id=\"{id}\" draw:id=\"{id}\" "), 1)
    };
    let down = concat!(
        r#"<draw:connector draw:style-name="gr2" draw:text-style-name="P1" draw:layer="layout" draw:name="V" draw:start-shape="c" draw:start-glue-point="2" "#,
        r#"draw:end-shape="d" draw:end-glue-point="0" svg:x1="9cm" svg:y1="2.5cm" svg:x2="9cm" svg:y2="12cm" svg:d="M 9000 2500 v 9500" svg:viewBox="0 0 1 9501">"#,
        r#"<text:p/></draw:connector>"#
    );
    Drawing::new().page(
        &[
            shape("A", "a", 1.0, 6.0),
            shape("B", "b", 14.0, 6.0),
            shape("C", "c", 7.5, 1.0),
            shape("D", "d", 7.5, 12.0),
            glued("H", "a", "b", (4.0, 6.75, 14.0, 6.75)),
            down.to_owned(),
        ]
        .concat(),
    )
}

/// What `page.routing` answers in the drawing in the file `name` of `dir`, opened in a new session.
fn code_in(dir: &Dir, name: &str) -> u64 {
    jump_code(&mut opened(&dir.path(name)))
}

#[test]
fn a_connector_of_another_programs_drawing_takes_no_jump_when_it_is_routed_again() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &crossing());
    assert_eq!(jump_code(&mut s), 0);
    assert_eq!(connectors_and_jumps(s.document().unwrap()), (2, 0), "as the file has them");
    shift(&mut s, "A", 0.0, 0.05);
    assert_eq!(connectors_and_jumps(s.document().unwrap()), (2, 0), "a connector routed again");
    save_loose(&mut s);
    assert_eq!(code_in(&dir, "a.odg"), 0, "and it stays so once the drawing is saved");
}

#[test]
fn another_programs_drawing_that_is_only_read_and_saved_is_the_same_bytes() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &crossing());
    let before = dir.read("a.odg");
    let saved: Value = save_loose(&mut s);
    assert_eq!(saved["edited"], false, "{saved}");
    assert_eq!(dir.read("a.odg"), before, "no code is written into a drawing that nobody changed");
}

#[test]
fn the_jumps_turned_on_in_another_programs_drawing_come_back() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &crossing());
    run(&mut s, "connector.line_jumps", json!({ "show": true }));
    // The save keeps the file's path and says that it has no place for the jump.
    save_loose(&mut s);
    assert_eq!(code_in(&dir, "a.odg"), 1);
}

#[test]
fn a_drawing_that_diacraft_saved_keeps_its_jump_code() {
    for (chosen, expected) in [(None, 1), (Some(3), 3), (Some(0), 0)] {
        let dir = Dir::new();
        let mut s: Session = blank_session();
        if let Some(code) = chosen {
            run(&mut s, "connector.line_jumps", json!({ "code": code }));
        }
        run(&mut s, "file.save_as", json!({ "path": dir.path("own.odg") }));
        assert_eq!(code_in(&dir, "own.odg"), expected, "chosen {chosen:?}");
    }
}

/// Moves those two shapes `dx` along the page, so that the line down the page crosses the level one elsewhere, or not at all.
fn move_down_line(s: &mut Session, dx: f64) {
    run(s, "shape.move", json!({ "ids": UP_AND_DOWN, "dx": dx, "dy": 0.0 }));
}

/// Whether the drawing has exactly one jump, `shifted` along the page from the place `from`.
fn jump_shifted(s: &Session, from: f64, shifted: f64) -> bool {
    matches!(jump_places(s.document().unwrap())[..], [x] if (x - from - shifted).abs() < 1e-6)
}

#[test]
fn a_drawing_that_an_earlier_release_saved_as_odg_keeps_its_line_jumps() {
    for (release, bytes) in SAVED {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", bytes);
        assert_eq!(jump_code(&mut s), 1, "{release}: the code of a new page");
        let drawn = jump_places(s.document().unwrap());
        assert_eq!(drawn.len(), 1, "{release}: the jump of the file");
        move_down_line(&mut s, 0.5);
        assert!(jump_shifted(&s, drawn[0], 0.5), "{release}: the jump goes along: {drawn:?}, {:?}", jump_places(s.document().unwrap()));
        move_down_line(&mut s, 4.5);
        assert_eq!(jump_places(s.document().unwrap()), Vec::<f64>::new(), "{release}: no crossing, no jump");
    }
}

#[test]
fn an_earlier_releases_odg_that_is_only_opened_and_saved_is_the_same_bytes() {
    for (release, bytes) in SAVED {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", bytes);
        let saved = save_loose(&mut s);
        assert_eq!(saved["edited"], false, "{release}: {saved}");
        assert_eq!(dir.read("a.odg"), bytes, "{release}: an open and a save writes the file's own bytes");
    }
}

#[test]
fn an_earlier_releases_odg_saved_again_by_this_version_keeps_its_jumps() {
    for (release, bytes) in SAVED {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", bytes);
        let drawn = jump_places(s.document().unwrap());
        move_down_line(&mut s, 0.5);
        run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
        assert_eq!(code_in(&dir, "b.odg"), 1, "{release}: saved once");
        move_down_line(&mut s, -0.25);
        save_loose(&mut s);
        let mut again = opened(&dir.path("b.odg"));
        assert_eq!(jump_code(&mut again), 1, "{release}: saved twice");
        move_down_line(&mut again, -0.25);
        assert!(jump_shifted(&again, drawn[0], 0.0), "{release}: routed again after the reopen: {:?}", jump_places(again.document().unwrap()));
    }
}

#[test]
fn the_jumps_a_person_turned_off_or_on_come_back_after_each_save() {
    let own = Dir::new();
    let mut s = open_bytes_in(&own, "a.odg", SAVED[1].1);
    run(&mut s, "connector.line_jumps", json!({ "code": 0 }));
    for (save, dx) in [("the first save", 0.5), ("the second save", -0.25)] {
        move_down_line(&mut s, dx);
        save_loose(&mut s);
        assert_eq!(code_in(&own, "a.odg"), 0, "turned off in DiaCraft's drawing, {save}");
    }
    let other = Dir::new();
    let mut s = open_drawing(&other, &crossing());
    for (chosen, code) in [(true, 1), (false, 0)] {
        run(&mut s, "connector.line_jumps", json!({ "show": chosen }));
        for (save, dy) in [("the first save", 0.05), ("the second save", -0.05)] {
            shift(&mut s, "A", 0.0, dy);
            save_loose(&mut s);
            assert_eq!(code_in(&other, "a.odg"), code, "turned {chosen} in another program's drawing, {save}");
        }
    }
}

/// What `page.routing` answers for each page of the drawing in the file `name` of `dir`, opened in a new session.
fn codes_in(dir: &Dir, name: &str) -> Vec<u64> {
    codes(&mut opened(&dir.path(name)))
}

/// The `LineJumpCode` of each page of the drawing, as `page.routing` answers it.
fn codes(s: &mut Session) -> Vec<u64> {
    let pages: Vec<u32> = s.document().unwrap().pages.iter().map(|page| page.id).collect();
    pages.into_iter().map(|id| run(s, "page.routing", json!({ "page": id }))["line_jumps"]["code"].as_u64().expect("a code")).collect()
}

#[test]
fn another_programs_drawing_keeps_no_jumps_when_a_save_first_gives_its_page_data() {
    let two = || crossing().page(&rect("Untouched", (1.0, 1.0, 3.0, 1.5), ""));
    for (drawing, pages) in [(crossing(), 1), (two(), 2)] {
        for save_as in [false, true] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing);
            let first = s.document().unwrap().pages.get(0).unwrap().id;
            run(&mut s, "sheet.set_cell", json!({ "page": first, "cell": "RouteStyle", "formula": "2" }));
            let name = if save_as { "b.odg" } else { "a.odg" };
            if save_as {
                run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            } else {
                save_loose(&mut s);
            }
            assert!(part_of(&dir.read(name), "DiaCraft/document.xml").contains("<diacraft:page "), "the page has data now");
            assert_eq!(codes_in(&dir, name), vec![0; pages], "{pages} page(s), Save As {save_as}");
        }
    }
}

/// The crossing drawing, with a second page, holding `entry` as DiaCraft's data of its first page.
fn with_data(entry: &str) -> Vec<u8> {
    let root = r#"<diacraft:document xmlns:diacraft="urn:app.diacraft:extension" version="2">"#;
    let data = format!(r#"<?xml version="1.0" encoding="UTF-8"?>{root}{entry}</diacraft:document>"#);
    crossing().page("").file("DiaCraft/document.xml", data.as_bytes()).bytes()
}

#[test]
fn a_page_with_data_of_diacraft_that_says_no_code_takes_the_jumps_of_a_new_page() {
    let entries = [
        (
            "as 0.3.0 wrote it",
            r#"<diacraft:page name="page1"><diacraft:sheet><diacraft:Cell N="RouteStyle" V="2"/></diacraft:sheet></diacraft:page>"#,
        ),
        ("with nothing in it", r#"<diacraft:page name="page1"/>"#),
        ("saying the cell is gone", r#"<diacraft:page name="page1" gone="c.LineJumpCode"/>"#),
    ];
    for (what, entry) in entries {
        let bytes = with_data(entry);
        let (_, report) = read_back(&bytes);
        assert_eq!(report.warnings, Vec::<String>::new(), "{what}");
        let dir = Dir::new();
        assert_eq!(codes(&mut open_bytes_in(&dir, "a.odg", &bytes)), [1, 0], "{what}: the page with data, and the one without");
    }
}
