//! A group of a flat drawing that comes back with the style of its own: a flat file has no other place for the look of a group than its style.

use super::*;
use crate::support::odg_build::{Drawing, read_back, rect};

/// The style of the group. No cell of DiaCraft's says the last of its properties.
const OF_THE_GROUP: &str = r##"<style:style style:name="gr5" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#cc0000" draw:stroke="solid" svg:stroke-width="0.1cm" svg:stroke-color="#00aa00" draw:fit-to-size="false"/></style:style>"##;

/// A flat drawing of a box and of a group of two boxes, whose start tag holds `name`.
fn flat(name: &str) -> Vec<u8> {
    let members = rect("B", (3.0, 4.0, 4.0, 2.0), "") + &rect("C", (9.0, 4.0, 4.0, 2.0), "");
    let mut drawing = Drawing::new();
    drawing.auto += OF_THE_GROUP;
    drawing.page(&format!(r#"<draw:g draw:style-name="gr5"{name}>{members}</draw:g>{}"#, rect("A", (3.0, 12.0, 4.0, 2.0), ""))).flat_bytes()
}

/// What the style of each group of `file` says, in the order of the file.
fn looks(file: &[u8]) -> Vec<Vec<(String, String)>> {
    let root = parse(file).unwrap();
    let styles: Vec<&El> = outermost(&root, "style:style");
    let look = |group: &El| {
        let name = attr(group, "draw:style-name");
        let style = styles.iter().find(|style| attr(style, "style:name") == name).unwrap_or_else(|| panic!("no style {name:?}"));
        let mut says: Vec<(String, String)> = style.elements().flat_map(|el| el.attrs.iter().cloned()).collect();
        says.retain(|(name, _)| !name.starts_with("diacraft") && !name.starts_with("xmlns"));
        says.sort();
        says
    };
    outermost(&root, "draw:g").into_iter().map(look).collect()
}

/// What the cells of the look of each group say.
fn cells(doc: &diacraft_doc::Document) -> Vec<Vec<Option<String>>> {
    let groups = doc.pages.get(0).unwrap().shapes.iter().filter(|shape| !shape.children.is_empty());
    let of = |shape: &std::sync::Arc<diacraft_doc::Shape>| {
        let cell = |name: &&str| shape.sheet.cell(name).map(|cell| format!("{:?} {:?}", cell.value, cell.formula));
        ["FillForegnd", "FillPattern", "LineColor", "LineWeight", "LinePattern"].iter().map(cell).collect()
    };
    groups.map(of).collect()
}

#[test]
fn a_group_of_a_flat_drawing_comes_back_with_the_style_of_its_own() {
    for name in [r#" draw:name="G""#, ""] {
        let file = flat(name);
        let (look, shown) = (looks(&file), cells(&read_back(&file).0));
        assert_eq!(look.len(), 1);
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", &file);
        let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| !shape.children.is_empty()).unwrap().id;
        run(&mut s, "shape.delete", json!({ "ids": [group] }));
        save(&mut s);
        assert!(!part_of_flat(&dir).contains("gr5"), "the style goes with the group");
        for turn in ["the undo", "the redo", "the undo of the redo"] {
            let is_back = turn != "the redo";
            run(&mut s, if is_back { "edit.undo" } else { "edit.redo" }, json!({}));
            assert_eq!(save(&mut s)["warnings"], json!([]), "{name}, {turn}");
            let bytes = dir.read("a.fodg");
            if is_back {
                assert_eq!(looks(&bytes), look, "{name}, {turn}");
                assert_eq!(cells(&read_back(&bytes).0), shown, "{name}, {turn}");
            } else {
                assert!(looks(&bytes).is_empty(), "{name}, {turn}");
            }
            assert_saves_again_as_no_edit(&dir, &mut s, "a.fodg");
        }
    }
}

/// A copy of such a group is no less than what it is a copy of.
#[test]
fn a_copy_of_a_group_of_a_flat_drawing_has_the_style_too() {
    let file = flat(r#" draw:name="G""#);
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &file);
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| !shape.children.is_empty()).unwrap().id;
    run(&mut s, "shape.duplicate", json!({ "ids": [group] }));
    assert_eq!(save(&mut s)["warnings"], json!([]));
    let look = looks(&file).concat();
    assert_eq!(looks(&dir.read("a.fodg")), [look.clone(), look]);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.fodg");
}

fn part_of_flat(dir: &Dir) -> String {
    String::from_utf8(dir.read("a.fodg")).unwrap()
}
