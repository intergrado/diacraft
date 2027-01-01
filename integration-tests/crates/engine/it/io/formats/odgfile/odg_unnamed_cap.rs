//! **The ends of a line whose file names no cap are saved as they show**. A read gives flat ends to a line and to a dash of another program that name none, and to nothing else. Older versions of
//! DiaCraft named none for the round ends of what they drew. A shape written anew, as a copy or in the place of another, names its cap where the file read again would show another one.

use diacraft_doc::{CellAddr, Owner, Resolver, ShapeRef, SheetRef, Value as Number};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::native_common::{opened, pinned};
use crate::support::odg_build::{Dir, Drawing, P1, content_of, open_bytes_in, rect_on};

pub(super) const DASH: &str =
    r#"<draw:stroke-dash draw:name="Dash" draw:style="rect" draw:dots1="1" draw:dots1-length="0.2cm" draw:distance="0.2cm"/>"#;
const DASHED: &str = r##"draw:stroke="dash" draw:stroke-dash="Dash" svg:stroke-width="0.05cm" svg:stroke-color="#3465a4""##;
const WHOLE: &str = r##"draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#3465a4""##;
const BUTT: &str = r#"svg:stroke-linecap="butt""#;
const ROUND: &str = r#"draw:stroke-linejoin="round""#;

pub(super) type Step = (&'static str, Value);

/// A box and a line of another program: their own styles say `own`, and the common style above them `above`.
fn foreign(own: &str, above: &str) -> Vec<u8> {
    let mut drawing = Drawing::new().common(&format!(
        r#"{DASH}<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:fill="none" {above}/></style:style>"#
    ));
    drawing.auto = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties {own}/></style:style>{P1}"#
    );
    let line = r#"<draw:line draw:style-name="gr1" draw:layer="layout" svg:x1="2cm" svg:y1="8cm" svg:x2="8cm" svg:y2="8cm"/>"#;
    drawing.page(&format!("{}{line}", rect_on("gr1", "Box", (2.0, 2.0, 4.0, 2.0), ""))).bytes()
}

/// A drawing of DiaCraft's own as an older version wrote it: a shape whose master has a dash, a box and a line, and no word of a cap.
pub(crate) fn of_an_older_version() -> Vec<u8> {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "shape.drop", json!({ "stencil": "uml-class", "master": "uml-class.separator", "page": 1, "x": 3.0, "y": 3.0 }));
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 5.0], [3.0, 6.0]] }));
    run(&mut s, "shape.draw", json!({ "page": 1, "tool": "line", "points": [[1.0, 8.0], [3.0, 8.0]] }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let bytes = dir.read("a.odg");
    let mut content = content_of(&bytes);
    for name in [" svg:stroke-linecap=", " draw:stroke-linejoin=", " diacraft:fp-c-LineCap="] {
        while let Some(at) = content.find(name) {
            let value = at + name.len() + 1;
            let end = value + content[value..].find('"').unwrap();
            content.replace_range(at..=end, "");
        }
    }
    with_content(&bytes, &content)
}

/// The `ID` of each shape and the cap that its line shows, its own or the one of its style: round where none says one, and `None` for a theme's, whose cell holds no number.
fn caps(s: &Session) -> Vec<(u32, Option<f64>)> {
    let document = s.document().unwrap();
    let page = document.pages.get(0).unwrap();
    let resolver = Resolver::new(document);
    let cap = |at: u32| {
        let shape = ShapeRef { owner: Owner::Page(page.id), path: vec![at] };
        let found = resolver.resolve(&SheetRef::Shape(shape), &CellAddr::direct("LineCap"));
        found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).map(Number::number)).unwrap_or(Some(0.0))
    };
    (0..).zip(page.shapes.iter()).map(|(at, shape)| (shape.id, cap(at))).collect()
}

/// The ends, the dashes and the weight of each line that is drawn, in the order they are drawn.
pub(super) fn lines_shown(s: &mut Session) -> Vec<String> {
    let dir = Dir::new();
    run(s, "file.export", json!({ "path": dir.path("page.svg") }));
    let svg = String::from_utf8(dir.read("page.svg")).unwrap();
    let value = |tag: &str, name: &str| Some(tag.split_once(&format!(" {name}=\""))?.1.split('"').next()?.to_owned());
    let of_line = |tag: &str| ["stroke-linecap", "stroke-dasharray", "stroke-width"].map(|name| value(tag, name).unwrap_or_default()).join(", ");
    svg.split('<').filter(|tag| tag.contains(" stroke-width=\"")).map(of_line).collect()
}

pub(super) fn ids_in(bytes: &[u8]) -> Vec<u32> {
    caps(&open_bytes_in(&Dir::new(), "a.odg", bytes)).into_iter().map(|(id, _)| id).collect()
}

/// Opens `bytes`, runs `steps`, saves, and opens the file: each line has the ends that the drawing shows, and is drawn as before. The file, and the drawing read from it. `None` where no step has anything to change.
#[track_caller]
pub(super) fn saved_if_changed(bytes: &[u8], steps: &[Step]) -> Option<(Vec<u8>, Session)> {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", bytes);
    if steps.iter().filter(|(command, params)| s.execute(command, params).is_ok()).count() == 0 {
        return None;
    }
    save(&mut s);
    let bytes = dir.read("a.odg");
    let mut read = open_bytes_in(&dir, "b.odg", &bytes);
    // (Another program's shape has no `ID` in the file, and can get another one when another shape was written anew.)
    // The cell of a theme's cap comes to a number where the file says it.
    let (ends, shown) = (caps(&read), caps(&s));
    assert_eq!(ends.len(), shown.len(), "{steps:?}");
    assert!(ends.iter().zip(&shown).all(|((_, end), (_, shown))| shown.is_none() || end == shown), "{steps:?}: {shown:?}, and in the file {ends:?}");
    assert_eq!(lines_shown(&mut read), lines_shown(&mut s), "{steps:?}");
    Some((bytes, read))
}

#[track_caller]
fn saved(bytes: &[u8], steps: &[Step]) -> (Vec<u8>, Session) {
    saved_if_changed(bytes, steps).unwrap()
}

pub(super) fn copies(ids: &[u32]) -> Step {
    ("shape.duplicate", json!({ "ids": ids }))
}

fn theme(name: &str) -> Step {
    ("theme.apply", json!({ "theme": name }))
}

fn pattern(ids: &[u32], pattern: u32) -> Step {
    ("shape.format", json!({ "ids": ids, "pattern": pattern }))
}

pub(super) fn ellipse(id: u32) -> Step {
    ("shape.change", json!({ "ids": [id], "stencil": "basic", "master": "ellipse" }))
}

/// The automatic style in the file of the shape that stands at `at` on the page.
fn style_of(content: &str, at: usize) -> &str {
    let page = &content[content.find("<draw:page ").unwrap()..];
    let shapes = &page[page.find('>').unwrap()..];
    let named = shapes.split(" draw:style-name=\"").nth(at + 1).unwrap().split('"').next().unwrap();
    content[content.find(&format!(r#"<style:style style:name="{named}""#)).unwrap()..].split("</style:style>").next().unwrap()
}

/// **A dash that a shape takes from its master goes with a theme that draws the line whole.** The stamp of the dash knows that the cell is the master's, and not its value.
#[test]
fn a_copy_is_saved_once_a_theme_has_taken_its_master_s_dash_away() {
    let whole = || -> Step { ("theme.apply", json!({ "theme": "fernwood", "variant": 1 })) };
    let (bytes, _) = saved(&of_an_older_version(), &[whole(), copies(&[1])]);
    let content = content_of(&bytes);
    let copy = style_of(&content, 3);
    assert!(copy.contains(r#"draw:stroke="solid""#) && copy.contains(r#"svg:stroke-linecap="butt""#), "{copy}");
    let (between, _) = saved(&of_an_older_version(), &[whole()]);
    let (bytes, _) = saved(&between, &[copies(&[1])]);
    assert_eq!(ids_in(&bytes).len(), 4);
}

/// A shape that names no cap and is given a dash shows round ends, and a copy of it says so.
#[test]
fn a_copy_of_a_shape_that_is_given_a_dash_keeps_its_round_ends() {
    for (start, the_box) in [(of_an_older_version(), 2), (foreign("", WHOLE), 1)] {
        let (bytes, _) = saved(&start, &[pattern(&[the_box], 2), copies(&[the_box])]);
        let content = content_of(&bytes);
        let copy = style_of(&content, ids_in(&bytes).len() - 1);
        assert!(copy.contains(r#"draw:stroke="dash""#) && copy.contains(r#"svg:stroke-linecap="round""#), "{copy}");
        let (between, _) = saved(&start, &[pattern(&[the_box], 2)]);
        saved(&between, &[copies(&[the_box])]);
    }
}

/// Flat ends that a read gave to a dash are the shape's own once it has another master, and the file says them of a line that is whole. A dash that an older version of DiaCraft drew has round ones.
#[test]
fn a_shape_in_the_place_of_a_dashed_one_keeps_its_flat_ends() {
    for (start, cap) in [(of_an_older_version(), 0.0), (foreign(DASHED, ""), 1.0), (foreign("", DASHED), 1.0)] {
        let (_, read) = saved(&start, &[ellipse(1)]);
        let shapes = &read.document().unwrap().pages.get(0).unwrap().shapes;
        // (The others are drawn by hand, or another program's.)
        let changed = shapes.iter().find(|shape| shape.master.is_some()).unwrap().id;
        assert!(caps(&read).contains(&(changed, Some(cap))), "{:?}", caps(&read));
    }
}

/// Where the file names no cap, a copy of a line or of a dash names none either, and keeps the form of the corners that the file named.
#[test]
fn a_copy_of_a_line_and_of_a_dash_names_no_cap_as_the_file_named_none() {
    for corners in ["", r#" draw:stroke-linejoin="bevel""#] {
        let (bytes, _) = saved(&foreign(&format!("{DASHED}{corners}"), ""), &[copies(&[1, 2])]);
        let content = content_of(&bytes);
        assert_eq!(ids_in(&bytes).len(), 4);
        assert!(!content.contains("stroke-linecap"), "{content}");
        for at in 0..4 {
            assert_eq!(style_of(&content, at).contains("stroke-linejoin"), !corners.is_empty(), "{at}: {content}");
        }
    }
}

/// The drawing `bytes` after `steps`, kept as a `.diacraft` file and saved from that as an `.odg`, which is written whole.
fn written_whole(bytes: &[u8], steps: &[Step]) -> Vec<u8> {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", bytes);
    for (command, params) in steps {
        run(&mut s, command, params.clone());
    }
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    run(&mut opened(&dir.path("b.diacraft")), "file.save_as", json!({ "path": dir.path("c.odg") }));
    dir.read("c.odg")
}

/// **Another dash leaves the corners of an outline as the file has them**: the round ones that its own style or the one above it names, and those of a cap that the style above names. The style then says no other
/// corner, and no cap that it has from above.
#[test]
fn another_dash_leaves_the_corners_that_a_style_of_the_file_names() {
    let both = format!("{BUTT} {ROUND}");
    for (own, above) in [(&*both, ""), ("", &*both), (ROUND, ""), ("", ROUND), ("", BUTT), (ROUND, BUTT)] {
        for line in [WHOLE, DASHED] {
            let start = foreign(&format!("{line} {own}"), above);
            for new in [3, 1] {
                let edit = [pattern(&[1], new)];
                // (An edit that changes nothing, a whole line drawn whole, leaves the file as it is.)
                let into = saved_if_changed(&start, &edit).map_or_else(|| start.clone(), |(bytes, _)| bytes);
                for (how, bytes) in [("saved into the file", into), ("written whole", written_whole(&start, &edit))] {
                    let what = format!("{own:?} under {above:?}, {line}, then {new}, {how}");
                    let content = content_of(&bytes);
                    let style = style_of(&content, 0);
                    let corners: Vec<&str> = style.split(" draw:stroke-linejoin=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
                    // (A round corner written beside a round cap is what a file that names none draws.)
                    assert!(corners.iter().all(|corner| *corner == "round"), "{what}: {style}");
                    assert!(own != ROUND || corners == ["round"], "{what}: {style}");
                    assert!(!above.contains(BUTT) || !style.contains("stroke-linecap"), "{what}: {style}");
                }
            }
        }
    }
}

/// Where no style names a cap or a corner, a dash that has flat ends says both, as before: DiaCraft draws the corners of a flat cap sharp.
#[test]
fn a_dash_with_no_cap_and_no_corner_named_says_the_flat_cap_with_its_corners() {
    let (bytes, _) = saved(&foreign(DASHED, ""), &[pattern(&[1], 3)]);
    let content = content_of(&bytes);
    let style = style_of(&content, 0);
    assert!(style.contains(BUTT) && style.contains(r#"draw:stroke-linejoin="miter""#), "{style}");
}

/// **A style sheet whose cap is in DiaCraft's data alone names none in the markup**: a shape that is given a dash under it names the cap itself, or another program draws other ends than a read of the file finds.
#[test]
fn a_cap_that_the_theme_style_has_in_diacrafts_data_alone_is_said_by_the_shape() {
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({ "theme": "fernwood", "scope": "all" }));
    run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 6.0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let start = dir.read("a.odg");
    let (bytes, _) = saved(&start, &[pattern(&[1], 3)]);
    let content = content_of(&bytes);
    assert!(style_of(&content, 0).contains(BUTT), "{content}");
}

/// Each edit of the line 1 in the file `start`, the file `at` of the test below, and an edit after it. → How many of them changed the drawing.
fn edited_and_edited_again(at: usize, start: &[u8]) -> usize {
    let mut edited = 0;
    let shapes = ids_in(start);
    let cap = |cap: &str| -> Step { ("sheet.set_cell", json!({ "id": 1, "cell": "LineCap", "formula": cap })) };
    let quick_style: Step = ("shape.quick_style", json!({ "ids": shapes, "row": 4, "column": 3 }));
    let edits = [
        vec![pattern(&shapes, 1)],
        vec![pattern(&shapes, 3)],
        vec![pattern(&shapes, 0)],
        vec![pattern(&shapes, 1), pattern(&shapes, 10)],
        vec![cap("0")],
        vec![cap("2")],
        vec![theme("fernwood")],
        vec![theme("fernwood"), quick_style],
        vec![theme("fernwood"), theme("none")],
        vec![("theme.apply", json!({ "theme": "fernwood", "variant": 1 }))],
        vec![ellipse(1)],
    ];
    for edit in edits {
        println!("file {at}: {edit:?}");
        let Some((between, _)) = saved_if_changed(start, &edit) else { continue };
        edited += 1;
        let after = ids_in(&between);
        for next in [copies(&after), pattern(&after, 1), pattern(&after, 3)] {
            println!("file {at}: {edit:?}, then after a save and at once {next:?}");
            saved_if_changed(&between, std::slice::from_ref(&next));
            saved(start, &[edit.clone(), vec![next]].concat());
        }
    }
    edited
}

/// Every edit of a line's look, then a copy of each shape, a dash or a whole line, with a save between them and without one, in files that say the dash and the cap in the shape's own style, in the one above it,
/// or in a master.
#[test]
fn the_ends_are_the_ones_shown_after_every_edit_of_a_line() {
    let capped = |look: &str, cap: &str| format!(r#"{look} svg:stroke-linecap="{cap}""#);
    let starts = [
        of_an_older_version(),
        foreign(DASHED, ""),
        foreign("", DASHED),
        foreign(DASHED, &capped(DASHED, "round")),
        foreign(DASHED, &capped(DASHED, "square")),
        foreign("", &capped(DASHED, "butt")),
        foreign(&capped(DASHED, "round"), DASHED),
        foreign("", &capped(WHOLE, "round")),
    ];
    // (Each file is worked through on a thread of its own: one after the other takes two minutes on a busy machine.)
    let edited: usize = std::thread::scope(|scope| {
        let files: Vec<_> = starts.iter().enumerate().map(|(at, start)| scope.spawn(move || edited_and_edited_again(at, start))).collect();
        files.into_iter().map(|file| file.join().unwrap()).sum()
    });
    assert!(edited > 70, "{edited}");
}
