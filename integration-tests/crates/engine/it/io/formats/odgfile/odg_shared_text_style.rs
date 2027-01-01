//! **The new shapes of an `.odg` file name one paragraph style for their texts.** What a paragraph has of its own is in the style that the paragraph names itself, so the style that the shape names
//! says nothing, and one is enough for all of them. A shape of a file that is opened keeps the style that it names, and a change of one shape's paragraph is that shape's alone.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::connect::conn_points::conn_points_files::with_content;
use crate::draw::shapes::edit::drop_shape;
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};
use crate::support::odg_build::part_of;

/// The names of the paragraph styles that the shapes name, in the order of the file.
fn named(content: &str) -> Vec<String> {
    values(content, " draw:text-style-name=\"")
}

fn values(text: &str, start: &str) -> Vec<String> {
    text.split(start).skip(1).filter_map(|rest| rest.split_once('"')).map(|(value, _)| value.to_owned()).collect()
}

/// The text of the automatic paragraph style `name`.
fn style<'a>(content: &'a str, name: &str) -> &'a str {
    let start = format!("<style:style style:name=\"{name}\" style:family=\"paragraph\"");
    let at = content.find(&start).unwrap_or_else(|| panic!("no style {name}"));
    let rest = &content[at..];
    let tag = rest.find('>').unwrap() + 1;
    if rest[..tag].ends_with("/>") { &rest[..tag] } else { &rest[..rest.find("</style:style>").unwrap()] }
}

/// Drops `count` rectangles, each with words. → their `ID`s.
fn rectangles(s: &mut Session, count: u32) -> Vec<u32> {
    let drop = |at: u32| {
        let id = drop_shape(s, "rectangle", 1.0 + f64::from(at) * 1.5, 8.0);
        run(s, "shape.set_text", json!({ "page": 1, "id": id, "text": format!("Words {at}") }));
        id
    };
    (0..count).map(drop).collect()
}

/// Saves the drawing as `name` with nothing lost. → the content of the file.
fn saved(s: &mut Session, dir: &Dir, name: &str) -> String {
    let said = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    part_of(&dir.read(name), "content.xml")
}

/// The value of the cell `name` of the first paragraph row that the shape shows.
fn paragraph_cell(s: &mut Session, id: u32, name: &str) -> serde_json::Value {
    run(s, "sheet.cell", json!({ "page": 1, "id": id, "cell": format!("Para.{name}") }))["value"].clone()
}

#[test]
fn new_shapes_name_one_paragraph_style_that_says_nothing() {
    let dir = Dir::new();
    let mut s = pinned();
    rectangles(&mut s, 4);
    let content = saved(&mut s, &dir, "new.odg");
    let names = named(&content);
    assert_eq!(names.len(), 4);
    assert!(names.iter().all(|name| *name == names[0]), "{names:?}");
    assert_eq!(style(&content, &names[0]), format!("<style:style style:name=\"{}\" style:family=\"paragraph\"/>", names[0]));
}

/// A file that has a style for each shape, as DiaCraft wrote them before, keeps them when it is edited; the shapes that are added share one.
#[test]
fn the_shapes_of_a_file_keep_their_paragraph_styles_and_the_added_ones_share_one() {
    let dir = Dir::new();
    let mut s = pinned();
    rectangles(&mut s, 2);
    let content = saved(&mut s, &dir, "new.odg");
    // One style for each of the two shapes.
    let names = named(&content);
    let (first, second) = (&names[0], &names[1]);
    let (own, reference) = (style(&content, second).to_owned(), format!(" draw:text-style-name=\"{second}\""));
    let renamed = |text: &str| text.replace(&format!("\"{second}\""), "\"ParaOther\"");
    let at = content.rfind(&reference).unwrap();
    let apart = format!("{}{}{}", &content[..at], renamed(&reference), &content[at + reference.len()..]);
    let apart = apart.replace(&own, &format!("{own}{}", renamed(&own)));
    let styles = [style(&apart, first).to_owned(), renamed(&own)];
    std::fs::write(dir.path("old.odg"), with_content(&dir.read("new.odg"), &apart)).unwrap();
    let mut s = opened(&dir.path("old.odg"));
    rectangles(&mut s, 3);
    let content = saved(&mut s, &dir, "edited.odg");
    let after = named(&content);
    assert_eq!(after[..2], [first.clone(), "ParaOther".to_owned()]);
    assert_eq!([style(&content, first), style(&content, "ParaOther")], [&*styles[0], &*styles[1]]);
    assert_eq!(after.len(), 5);
    assert!(after[2..].iter().all(|added| *added == after[2] && !after[..2].contains(added)), "{after:?}");
}

/// **A person who changes the paragraph of one shape changes no other**, in the session that saved the drawing and in one that opened it, saved twice.
#[test]
fn a_change_of_the_paragraph_of_one_shape_changes_no_other() {
    let dir = Dir::new();
    for (case, reopen) in [("same session", false), ("opened", true)] {
        let mut s = pinned();
        let ids = rectangles(&mut s, 3);
        saved(&mut s, &dir, "new.odg");
        if reopen {
            s = opened(&dir.path("new.odg"));
        }
        let changes = [("HorzAlign", "2", 0), ("SpBefore", "10 pt", 1), ("HorzAlign", "0", 1)];
        let mut expected: Vec<[serde_json::Value; 2]> =
            ids.iter().map(|id| ["HorzAlign", "SpBefore"].map(|name| paragraph_cell(&mut s, *id, name))).collect();
        for (at, (cell, value, shape)) in changes.into_iter().enumerate() {
            run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": ids[shape], "cell": format!("Para.{cell}"), "formula": value }));
            expected[shape][usize::from(cell == "SpBefore")] = paragraph_cell(&mut s, ids[shape], cell);
            let name = format!("edited-{at}.odg");
            let content = saved(&mut s, &dir, &name);
            let mut back = opened(&dir.path(&name));
            let now: Vec<_> = ids.iter().map(|id| ["HorzAlign", "SpBefore"].map(|name| paragraph_cell(&mut back, *id, name))).collect();
            assert_eq!(now, expected, "{case}, {cell} of shape {shape}: {content}");
        }
    }
}
