//! **A table of an `.odg` with no `draw:name` that another program changed** is no table any more, and the save writes it as a group of shapes with a name of its own (
//! "Names"), by way of a `.vsdx` and of a `.diacraft` file. A new file holds no entry of the group, and one found by its place is refused.

use diacraft_doc::{Shape, ShapeType};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::io::formats::odgfile::odg_file::{assert_new_file_clean, assert_saves_again_as_no_edit};
use crate::io::formats::odgfile::odg_glued_lines::{exported, same_picture};
use crate::io::formats::odgfile::odg_tables_apart::{every, save_as, saying, tables_in, words};
use crate::io::formats::odgfile::odg_tables_elsewhere::widened;
use crate::io::formats::odgfile::odg_unnamed_group_layers::group_of;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, rect};
use crate::{run, share_the_bundled_faces};

const PAGE: &str = concat!("vi", "sio", "/pages/page1.xml");
const ONE: &str = "1 table was changed by another program, and is saved as a group of shapes";
const TWO: &str = "2 tables were changed by another program, and are saved as groups of shapes";

const STYLES: &str = "<style:style style:name=\"col3\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"3cm\"/></style:style>\
<style:style style:name=\"row1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style>\
<style:style style:name=\"cell\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"solid\" draw:fill-color=\"#e6eef5\" fo:padding-left=\"0.1cm\" fo:padding-right=\"0.1cm\" fo:padding-top=\"0.05cm\" fo:padding-bottom=\"0.05cm\"/><style:paragraph-properties fo:border=\"1pt solid #000000\"/></style:style>";

const FIRST: [&str; 4] = ["a1", "b1", "a2", "b2"];
const SECOND: [&str; 4] = ["c1", "d1", "c2", "d2"];
const ROUTES: [Route; 2] = [Route::Vsdx, Route::Diacraft];
/// What the check after a save of an `.odg` may find in a group that was a table, whether it has a name or none.
const OF_A_GROUP_THAT_WAS_A_TABLE: [&str; 2] = ["geometry", "style-content"];

/// How the changed drawing comes to the `.odg`: from the `.vsdx` it was opened from, or through a `.diacraft` file saved of it.
#[derive(Clone, Copy, Debug)]
enum Route {
    Vsdx,
    Diacraft,
}

/// A change another program might make to the cell of a `.vsdx` page that says `word`.
type Change = fn(&str, &str) -> String;

/// The frame of a table of two rows of two cells with the words `cells`, `x` centimetres from the left, with a `draw:name` or with none.
fn table(name: Option<&str>, x: u32, cells: [&str; 4]) -> String {
    let named = name.map_or_else(String::new, |name| format!(" draw:name=\"{name}\""));
    let cell = |word: &str| format!("<table:table-cell table:style-name=\"cell\"><text:p>{word}</text:p></table:table-cell>");
    let row = |a: &str, b: &str| format!("<table:table-row table:style-name=\"row1\">{}{}</table:table-row>", cell(a), cell(b));
    let columns = "<table:table-column table:style-name=\"col3\"/><table:table-column table:style-name=\"col3\"/>";
    let rows = format!("{}{}", row(cells[0], cells[1]), row(cells[2], cells[3]));
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\"{named} svg:width=\"6cm\" svg:height=\"2cm\" svg:x=\"{x}cm\" svg:y=\"9cm\"><table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">{columns}{rows}</table:table></draw:frame>"
    )
}

/// A drawing of the rectangle `A` and `shapes`.
fn drawing(shapes: &str) -> Vec<u8> {
    Drawing::new().common(STYLES).page(&format!("{}{shapes}", rect("A", (12.0, 3.0, 4.0, 2.0), "hello"))).bytes()
}

/// The place of the shape of the page that says `word`, from its start tag to its end tag: a cell holds no shape.
fn cell_of(page: &str, word: &str) -> std::ops::Range<usize> {
    let said = page.match_indices("<Text").map(|(at, _)| at).find(|&at| page[at..].split("</Text>").next().is_some_and(|text| text.contains(word)));
    let said = said.expect("the words of the cell");
    let start = page[..said].rfind("<Shape ").expect("the shape");
    let end = said + page[said..].find("</Shape>").expect("its end") + "</Shape>".len();
    start..end
}

/// `page` with the fill of the cell that says `word` made red.
fn filled(page: &str, word: &str) -> String {
    let cell = cell_of(page, word);
    let mark = "N=\"FillForegnd\" V=\"";
    let value = cell.start + page[cell.clone()].find(mark).expect("the fill of the cell") + mark.len();
    let end = value + page[value..].find('"').expect("the end of the value");
    format!("{}#ff0000{}", &page[..value], &page[end..])
}

/// `page` without the cell that says `word`.
fn taken_out(page: &str, word: &str) -> String {
    let cell = cell_of(page, word);
    format!("{}{}", &page[..cell.start], &page[cell.end..])
}

/// Saves `s` as a `.vsdx`, makes `changes` to the cells by their words, as another program might, and opens what results, by `route`.
fn changed_of(dir: &Dir, s: &mut Session, changes: &[(Change, &str)], route: Route) -> Session {
    save_as(s, dir, "t.vsdx");
    let vsdx = dir.read("t.vsdx");
    let page = changes.iter().fold(entry_text(&vsdx, PAGE), |page, &(change, word)| change(&page, word));
    let path = dir.write("w.vsdx", &with_entry(&vsdx, PAGE, page.as_bytes()));
    let mut again = opened(&path);
    match route {
        Route::Vsdx => again,
        Route::Diacraft => {
            save_as(&mut again, dir, "w.diacraft");
            opened(&dir.path("w.diacraft"))
        }
    }
}

/// [`changed_of`] the drawing of `shapes`, opened from an `.odg`.
fn changed(dir: &Dir, shapes: &str, changes: &[(Change, &str)], route: Route) -> Session {
    share_the_bundled_faces();
    let mut s = open_bytes_in(dir, "t.odg", &drawing(shapes));
    changed_of(dir, &mut s, changes, route)
}

/// The group that holds the cell that says `word`, the innermost.
fn group_holding(s: &Session, word: &str) -> Shape {
    let holds = |shape: &Shape| shape.kind == ShapeType::Group && shape.children.iter().any(|member| words(member) == word);
    every(s).into_iter().find(holds).expect("the group of the cell")
}

/// The name of the group that holds the cell that says `word`.
fn name_of(s: &Session, word: &str) -> String {
    group_holding(s, word).name_u.as_deref().unwrap_or_default().to_owned()
}

/// Saves `s` as `back.odg` and holds it to what a save of a changed table makes: the message `said` of it, `tables_left` tables, the same picture and the words when it is opened again, and the
/// same bytes from a second save. → the drawing opened again.
#[track_caller]
fn saved_as_a_group(dir: &Dir, s: &mut Session, said: &str, tables_left: usize, cell_words: &[&str]) -> Session {
    let before = exported(dir, s);
    let saved = save_as(s, dir, "back.odg");
    let warnings = saved["warnings"].as_array().expect("the warnings");
    let of_tables: Vec<&str> = warnings.iter().filter_map(|w| w.as_str()).filter(|w| w.contains("table")).collect();
    assert_eq!(of_tables, [said], "{saved}");
    let found = saved["checked"]["classes"].as_array().expect("the classes of the check");
    assert_eq!(saved["checked"]["done"], json!(true), "{saved}");
    assert!(found.iter().all(|one| OF_A_GROUP_THAT_WAS_A_TABLE.iter().any(|known| one["class"] == json!(known))), "{saved}");
    assert_eq!(tables_in(&dir.read("back.odg")), tables_left, "the tables of the file");
    assert_saves_again_as_no_edit(dir, s, "back.odg");
    let mut back = opened(&dir.path("back.odg"));
    if let Err(why) = same_picture(&before, &exported(dir, &mut back), 0.02) {
        panic!("{why}");
    }
    for word in cell_words {
        assert_eq!(words(&saying(&back, word)), *word);
    }
    assert_saves_again_as_no_edit(dir, &mut back, "back.odg");
    back
}

/// A table with no name, one cell changed by `change`, is saved by each route as a group with a name of its own, which holds `left` words.
fn is_saved_as_a_group(change: Change, left: &[&str]) {
    for route in ROUTES {
        let dir = Dir::new();
        let mut s = changed(&dir, &table(None, 2, FIRST), &[(change, "a1")], route);
        let back = saved_as_a_group(&dir, &mut s, ONE, 0, left);
        let name = name_of(&back, "b2");
        assert!(name.starts_with("Group_"), "{route:?}: {name}");
    }
}

#[test]
fn a_table_with_no_name_whose_fill_another_program_changed_is_saved_as_a_group() {
    is_saved_as_a_group(filled, &FIRST);
}

#[test]
fn a_table_with_no_name_whose_cell_another_program_widened_is_saved_as_a_group() {
    is_saved_as_a_group(widened, &FIRST);
}

#[test]
fn a_table_with_no_name_that_another_program_took_a_cell_out_of_is_saved_as_a_group() {
    is_saved_as_a_group(taken_out, &FIRST[1..]);
}

#[test]
fn a_table_with_a_name_that_another_program_changed_is_saved_as_a_group_of_that_name() {
    for route in ROUTES {
        let dir = Dir::new();
        let mut s = changed(&dir, &table(Some("T"), 2, FIRST), &[(filled, "a1")], route);
        let back = saved_as_a_group(&dir, &mut s, ONE, 0, &FIRST);
        assert_eq!(name_of(&back, "b2"), "T", "{route:?}");
    }
}

#[test]
fn of_two_tables_with_no_name_the_changed_one_is_a_group_and_the_other_stays_a_table_until_it_is_changed_too() {
    let shapes = format!("{}{}", table(None, 2, FIRST), table(None, 10, SECOND));
    let all = [FIRST, SECOND].concat();
    for route in ROUTES {
        let dir = Dir::new();
        let mut s = changed(&dir, &shapes, &[(filled, "a1")], route);
        let mut back = saved_as_a_group(&dir, &mut s, ONE, 1, &all);
        assert!(name_of(&back, "b2").starts_with("Group_"), "{route:?}");
        // The other table of the file that came of it is changed in turn.
        let mut s = changed_of(&dir, &mut back, &[(widened, "c1")], route);
        let again = saved_as_a_group(&dir, &mut s, ONE, 0, &all);
        let names = [name_of(&again, "b2"), name_of(&again, "d2")];
        assert!(names.iter().all(|name| name.starts_with("Group_")) && names[0] != names[1], "{route:?}: {names:?}");
    }
}

#[test]
fn two_tables_with_no_name_both_changed_are_groups_with_names_of_their_own() {
    let shapes = format!("{}{}", table(None, 2, FIRST), table(None, 10, SECOND));
    for route in ROUTES {
        let dir = Dir::new();
        let mut s = changed(&dir, &shapes, &[(filled, "a1"), (taken_out, "c1")], route);
        let back = saved_as_a_group(&dir, &mut s, TWO, 0, &[FIRST.as_slice(), &SECOND[1..]].concat());
        let names = [name_of(&back, "b2"), name_of(&back, "d2")];
        assert!(names.iter().all(|name| name.starts_with("Group_")) && names[0] != names[1], "{route:?}: {names:?}");
    }
}

#[test]
fn two_tables_of_one_name_that_another_program_changed_are_groups_that_keep_it() {
    let shapes = format!("{}{}", table(Some("T"), 2, FIRST), table(Some("T"), 10, SECOND));
    let all = [FIRST, SECOND].concat();
    for route in ROUTES {
        let dir = Dir::new();
        let mut s = changed(&dir, &shapes, &[(filled, "a1")], route);
        saved_as_a_group(&dir, &mut s, ONE, 1, &all);
        let dir = Dir::new();
        let mut s = changed(&dir, &shapes, &[(filled, "a1"), (widened, "c1")], route);
        let back = saved_as_a_group(&dir, &mut s, TWO, 0, &all);
        assert_eq!([name_of(&back, "b2"), name_of(&back, "d2")], ["T", "T"], "{route:?}");
    }
}

#[test]
fn a_table_with_no_name_inside_a_group_with_no_name_is_saved_as_a_group_inside_it() {
    let shapes = format!("<draw:g>{}{}</draw:g>", table(None, 2, FIRST), rect("R", (9.0, 9.0, 2.0, 2.0), "r"));
    for route in ROUTES {
        let dir = Dir::new();
        let mut s = changed(&dir, &shapes, &[(filled, "a1")], route);
        let back = saved_as_a_group(&dir, &mut s, ONE, 0, &FIRST);
        let name = name_of(&back, "b2");
        assert!(name.starts_with("Group_"), "{route:?}: {name}");
        let inner = group_holding(&back, "b2").id;
        let round = every(&back).into_iter().find(|shape| shape.children.iter().any(|member| member.id == inner));
        assert!(round.is_some_and(|group| group.kind == ShapeType::Group), "{route:?}: the group round the table is there");
    }
}

#[test]
fn a_group_with_no_name_of_an_odg_that_takes_a_layer_is_saved_from_a_diacraft_file_of_it() {
    let dir = Dir::new();
    let members = format!("{}{}", rect("a", (2.0, 3.0, 2.0, 2.0), ""), rect("b", (5.0, 3.0, 2.0, 2.0), ""));
    let shapes = format!("<draw:g draw:style-name=\"gr1\">{members}</draw:g>");
    let mut s = open_bytes_in(&dir, "g.odg", &Drawing::new().page(&shapes).bytes());
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let group = group_of(&mut s, "a");
    run(&mut s, "layer.add", json!({ "name": "Mine", "page": page }));
    run(&mut s, "layer.assign", json!({ "ids": [group], "layers": ["Mine"], "page": page }));
    save_as(&mut s, &dir, "g.diacraft");
    let mut native = opened(&dir.path("g.diacraft"));
    let saved = save_as(&mut native, &dir, "h.odg");
    assert_new_file_clean(&saved, "a save of a group with a layer");
    let name = format!("Group_{group}");
    let content = content_of(&dir.read("h.odg"));
    assert!(content.contains(&format!("draw:name=\"{name}\"")), "{content}");
    let back = opened(&dir.path("h.odg"));
    assert!(every(&back).iter().any(|shape| shape.name_u.as_deref() == Some(name.as_str())), "the group is found by its name");
}
