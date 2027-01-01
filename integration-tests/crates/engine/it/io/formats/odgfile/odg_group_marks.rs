//! **A save of an `.odg` of another program does not touch a group for the mark that routes go by** (`ObjType` 8 or 9). The reader gives the mark from the members and the glue each time it reads,
//! so a group that nobody edits keeps the bytes it had, and one with no name of its own takes none for the mark.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::save;
use crate::io::formats::odgfile::odg_unnamed_group_layers::{group, group_of};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, glued, id_of, open_bytes_in, part_of, rect};

/// A rectangle of 2 by 2 cm that a connector can be glued to, at (`x`, `y`) cm.
fn boxed(name: &str, x: f64, y: f64) -> String {
    rect(name, (x, y, 2.0, 2.0), "").replacen("<draw:custom-shape ", &format!("<draw:custom-shape xml:id=\"{name}\" draw:id=\"{name}\" "), 1)
}

/// Each `draw:g` of the content of the file, from its start tag to its end tag; none of the drawings here has a group inside a group.
fn groups(dir: &Dir) -> Vec<String> {
    let content = part_of(&dir.read("a.odg"), "content.xml");
    let starts = content.match_indices("<draw:g").filter(|(at, tag)| matches!(content.as_bytes().get(at + tag.len()), Some(b' ' | b'>')));
    starts
        .map(|(at, _)| {
            let rest = content.get(at..).unwrap();
            rest.get(..rest.find("</draw:g>").unwrap() + "</draw:g>".len()).unwrap().to_owned()
        })
        .collect()
}

/// The `ObjType` of the group of the first page whose first rectangle is `first`, 0 where it holds none.
fn mark(s: &mut Session, first: &str) -> f64 {
    let id = group_of(s, first);
    let page = s.document().unwrap().pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| u64::from(shape.id) == id).unwrap();
    shape.sheet.cell("ObjType").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

#[test]
fn a_save_after_an_edit_beside_the_groups_writes_no_group_of_the_file_anew() {
    let unnamed = group("", &format!("{}{}", boxed("a", 2.0, 3.0), boxed("b", 5.0, 3.0)));
    let named = group("N", &format!("{}{}", boxed("c", 2.0, 7.0), boxed("d", 5.0, 7.0)));
    let glued_itself = format!("<draw:g xml:id=\"H\" draw:id=\"H\">{}{}</draw:g>", boxed("f", 2.0, 11.0), boxed("h", 5.0, 11.0));
    let lines = [
        glued("K1", "a", "e", (4.0, 4.0, 13.0, 8.0)),
        glued("K2", "c", "e", (4.0, 8.0, 13.0, 8.0)),
        glued("K3", "H", "e", (7.0, 12.0, 13.0, 8.0)),
        glued("K4", "f", "e", (4.0, 12.0, 13.0, 8.0)),
    ]
    .concat();
    let shapes = format!("{unnamed}{named}{glued_itself}{}{}{lines}", boxed("e", 13.0, 7.0), boxed("z", 13.0, 17.0));
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &Drawing::new().page(&shapes).bytes());
    assert_eq!(["a", "c", "f"].map(|first| mark(&mut s, first)), [8.0, 8.0, 9.0]);
    let was = groups(&dir);
    let beside = id_of(s.document().unwrap(), 0, "z");
    run(&mut s, "shape.move", json!({"ids": [beside], "dx": 1.0, "dy": 0.0}));
    let saved: Value = save(&mut s);
    assert_eq!((&saved["edited"], &saved["warnings"], &saved["checked"]["classes"]), (&json!(true), &json!([]), &json!([])), "{saved}");
    assert_eq!(groups(&dir), was);
    let mut back = opened(&dir.path("a.odg"));
    assert_eq!(["a", "c", "f"].map(|first| mark(&mut back, first)), [8.0, 8.0, 9.0]);
}

/// The person glues to a member: the group takes the 8, which its element does not need a name for.
#[test]
fn a_group_with_no_name_that_takes_the_8_of_a_glue_keeps_no_name() {
    let shapes = format!("{}{}", group("", &format!("{}{}", boxed("a", 2.0, 3.0), boxed("b", 5.0, 3.0))), boxed("c", 13.0, 3.0));
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &Drawing::new().page(&shapes).bytes());
    assert_eq!(mark(&mut s, "a"), 0.0);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    // `id_of` looks at the shapes of the page alone; the member `a` is numbered right after its group.
    let a = group_of(&mut s, "a") + 1;
    let c = id_of(s.document().unwrap(), 0, "c");
    run(&mut s, "connector.add", json!({"page": page, "from": {"id": c}, "to": {"id": a}}));
    assert_eq!(mark(&mut s, "a"), 8.0);
    let saved: Value = save(&mut s);
    assert_eq!((&saved["warnings"], &saved["checked"]["classes"]), (&json!([]), &json!([])), "{saved}");
    let tags: Vec<String> = groups(&dir).iter().map(|element| element.split_once('>').unwrap().0.to_owned()).collect();
    assert_eq!(tags, ["<draw:g"]);
    assert_eq!(mark(&mut opened(&dir.path("a.odg")), "a"), 8.0);
}
