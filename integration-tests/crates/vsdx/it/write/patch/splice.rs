//! **A save into a file writes the shapes that changed and copies the bytes of the rest**: the vectors, each rule of the order of a list on its
//! own, the files that must be refused, and what a page whose every shape changed holds.
//!
//! Each save is made a second time with the page patched in one tree of it ([`save_into`]), and the two hold the same. Every input is built in code.

use std::cell::Cell as Counter;
#[cfg(target_os = "linux")]
use std::process::Command;
use std::sync::Arc;

use diacraft_doc::{Cell, Document, Shape, ShapeList, ShapeType, Value};
use diacraft_testkit::package::{NS_2012, NS_R, PageSpec, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteError, WriteOptions, work, write_with};

use crate::read_ok;
use crate::support::spliced::save_into;
use crate::write::model::model_writer::{PAGE1, page_cell, text_of};

/// The second shape of the page of V61: single quotes, a line feed as a reference and an empty cell with two tags.
const SECOND: &str = "<Shape ID='2' NameU='Two'><Cell N='PinX' V='1.50'/><Cell N='Comment' V='a&#xA;b'></Cell></Shape>";

/// How a child makes the page: `splice`, or `tree`.
const WAY: &str = "DIACRAFT_VSDX_SPLICE_WAY";

thread_local! {
    /// The most bytes in use beside the text of the part while a save on this thread had a piece of it in hand.
    static MOST_IN_USE: Counter<usize> = const { Counter::new(0) };
}

/// The page part of V61: three shapes in a spelling that no writer of ours makes, a comment after the first, an element of another namespace after the second, odd line ends.
fn odd_page() -> String {
    let first =
        "<Shape  ID='1'\tNameU='One' ><Cell N='PinX' V='1.50'/>\r\n<Cell N='A'></Cell><Text>one &#x26; <!-- in it --><![CDATA[two]]></Text></Shape >";
    let third = "<Shape ID='3' Type='Group'><Cell V='7' N='PinX'/><Shapes>\n<Shape ID='4'/></Shapes></Shape>";
    let list = format!(
        "\r\n\t<Shapes>\r\n  {first}\n\n<!-- between 1 and 2 -->\r\n  {SECOND}\r\n<x:note b='2' a=\"1\">kept <x:b></x:b></x:note>\t{third}\r</Shapes>\r\n"
    );
    let root = format!("<PageContents xmlns='{NS_2012}' xmlns:r='{NS_R}' xmlns:x='urn:x' xml:space='preserve'>");
    format!("<?xml version='1.0' encoding='utf-8' ?>\r\n<!-- a page -->{root}{list}<!-- after -->\r\n</PageContents>\n<!-- the end -->\r\n")
}

/// A page part whose `Shapes` holds `list`.
fn page_of(list: &str) -> String {
    format!("<PageContents xmlns='{NS_2012}' xmlns:x='urn:x'><Shapes>{list}</Shapes></PageContents>")
}

/// A file whose one page has the part `part`.
fn file_of(part: &str) -> Vec<u8> {
    VsdxBuilder::new().page(PageSpec::new(1, "P").part(part)).build()
}

/// The page part `part` once the shapes of its page are what `edit` makes of them.
fn edited(part: &str, edit: impl FnOnce(&mut Vec<Arc<Shape>>)) -> String {
    let original = file_of(part);
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
    edit(&mut shapes);
    page.shapes = ShapeList::from_vec(shapes);
    let written = save_into(&doc, &OriginalBytes { bytes: &original, baseline: Some(&base) }, &WriteOptions::default());
    text_of(&written.unwrap_or_else(|e| panic!("the save refused: {e}")).bytes, PAGE1)
}

/// The list of `ids`: each shape on a line of its own, and a comment that names it behind it.
fn list_of(ids: &[u32]) -> String {
    ids.iter().map(|id| format!("{}{}", line(*id), note(*id))).collect::<String>() + "\n"
}

/// The shape `id` with the white space before it.
fn line(id: u32) -> String {
    format!("\n  {}", bare(id))
}

fn bare(id: u32) -> String {
    format!("<Shape ID='{id}'/>")
}

/// What stands behind the shape `id`.
fn note(id: u32) -> String {
    format!("<!-- after {id} -->")
}

/// The shape `id`, new to the page, as the writer spells it.
fn made(id: u32) -> String {
    format!("<Shape ID=\"{id}\"/>")
}

fn new(id: u32) -> Arc<Shape> {
    Arc::new(Shape::new(id))
}

/// Takes the shape at the place `at` out and puts `shape` in its place.
fn put(shapes: &mut [Arc<Shape>], at: usize, shape: Shape) {
    *shapes.get_mut(at).unwrap() = Arc::new(shape);
}

// ------------------------------------------------------------------------------------------------------------------------- the vectors

#[test]
fn one_move_leaves_the_bytes_of_every_other_shape() {
    let part = odd_page();
    let original = file_of(&part);
    let (base, _) = read_ok(&original);
    let mut doc = base.clone();
    page_cell(&mut doc, 1, 1, "PinX", "9");
    let written = save_into(&doc, &OriginalBytes { bytes: &original, baseline: Some(&base) }, &WriteOptions::default()).unwrap();
    let out = text_of(&written.bytes, PAGE1);
    let (before, after) = part.split_once(SECOND).unwrap();
    let moved =
        out.strip_prefix(before).and_then(|rest| rest.strip_suffix(after)).unwrap_or_else(|| panic!("a byte outside the shape changed:\n{out}"));
    assert_eq!(moved, "<Shape ID=\"2\" NameU=\"Two\"><Cell N=\"PinX\" V=\"9\"/><Cell N=\"Comment\" V=\"a&#10;b\"/></Shape>");
    assert!(written.rewritten.iter().any(|name| name == PAGE1), "{:?}", written.rewritten);
    assert_eq!(read_ok(&written.bytes).0.pages.get(0).unwrap().shapes, doc.pages.get(0).unwrap().shapes);
}

#[test]
fn a_shape_that_is_gone_takes_its_white_space_and_a_new_one_goes_ahead_of_what_stood_behind_the_one_before_it() {
    let part = odd_page();
    let out = edited(&part, |shapes| {
        shapes.remove(1);
        shapes.insert(1, new(9));
    });
    let expected =
        part.replace(&format!("\r\n  {SECOND}"), "").replace("</Shape >\n\n<!-- between", &format!("</Shape >{}\n\n<!-- between", made(9)));
    assert_eq!(out, expected);
}

// -------------------------------------------------------------------------------------------------------------- the order of the list

#[test]
fn the_first_shape_gone_leaves_what_stood_behind_it_at_the_start() {
    let out = edited(&page_of(&list_of(&[1, 2, 3])), |shapes| drop(shapes.remove(0)));
    assert_eq!(out, page_of(&format!("{}{}", note(1), list_of(&[2, 3]))));
}

#[test]
fn the_last_shape_gone_leaves_what_stood_behind_it_with_the_one_before() {
    let out = edited(&page_of(&list_of(&[1, 2, 3])), |shapes| drop(shapes.pop()));
    assert_eq!(out, page_of(&format!("{}{}{}{}{}\n", line(1), note(1), line(2), note(2), note(3))));
}

#[test]
fn two_shapes_gone_one_after_the_other_leave_what_stood_behind_each() {
    let out = edited(&page_of(&list_of(&[1, 2, 3, 4])), |shapes| drop(shapes.drain(1..3)));
    assert_eq!(out, page_of(&format!("{}{}{}{}{}", line(1), note(1), note(2), note(3), list_of(&[4]))));
}

#[test]
fn all_shapes_gone_leave_what_stood_behind_them() {
    let out = edited(&page_of(&list_of(&[1, 2, 3])), Vec::clear);
    assert_eq!(out, page_of(&format!("{}{}{}\n", note(1), note(2), note(3))));
    assert_eq!(edited(&page_of(&bare(1)), Vec::clear), page_of(""));
}

#[test]
fn a_new_shape_before_all_others_goes_right_before_the_first() {
    let out = edited(&page_of(&list_of(&[1, 2])), |shapes| shapes.insert(0, new(9)));
    assert_eq!(out, page_of(&format!("\n  {}{}{}{}", made(9), bare(1), note(1), list_of(&[2]))));
}

#[test]
fn a_new_shape_between_two_goes_right_behind_the_first_of_them() {
    let out = edited(&page_of(&list_of(&[1, 2])), |shapes| shapes.insert(1, new(9)));
    assert_eq!(out, page_of(&format!("{}{}{}{}", line(1), made(9), note(1), list_of(&[2]))));
}

#[test]
fn new_shapes_after_all_others_go_right_behind_the_last_in_their_order() {
    let out = edited(&page_of(&list_of(&[1, 2])), |shapes| shapes.extend([new(9), new(8)]));
    assert_eq!(out, page_of(&format!("{}{}{}{}{}{}\n", line(1), note(1), line(2), made(9), made(8), note(2))));
}

#[test]
fn two_shapes_that_change_places_take_what_stood_behind_them_along() {
    let out = edited(&page_of(&list_of(&[1, 2, 3])), |shapes| shapes.swap(1, 2));
    assert_eq!(out, page_of(&format!("{}{}\n  {}{}\n{}{}\n  ", line(1), note(1), bare(3), note(3), bare(2), note(2))));
}

#[test]
fn a_shape_gone_and_another_added_under_its_id_is_not_that_shape_edited() {
    let group = "<Shape ID='2' Type='Group'/>";
    let part = page_of(&format!("{}{}\n  {group}{}{}", line(1), note(1), note(2), list_of(&[3])));
    let out = edited(&part, |shapes| put(shapes, 1, Shape { kind: ShapeType::Shape, ..Shape::new(2) }));
    let new = "<Shape ID=\"2\" Type=\"Shape\"/>";
    assert_eq!(out, page_of(&format!("{}{new}{}{}{}", line(1), note(1), note(2), list_of(&[3]))));
}

#[test]
fn an_element_of_another_program_stays_when_the_shape_before_or_after_it_goes() {
    let theirs = "<x:mark  a='1'></x:mark>";
    let part = page_of(&format!("{} {theirs} {}", bare(1), bare(2)));
    assert_eq!(edited(&part, |shapes| drop(shapes.remove(0))), page_of(&format!(" {theirs} {}", bare(2))));
    assert_eq!(edited(&part, |shapes| drop(shapes.remove(1))), page_of(&format!("{} {theirs}", bare(1))));
    assert_eq!(edited(&part, Vec::clear), page_of(&format!(" {theirs}")));
}

#[test]
fn a_text_between_two_shapes_is_no_white_space_and_stays() {
    let part = page_of(&format!("{} a text {}", bare(1), bare(2)));
    assert_eq!(edited(&part, |shapes| drop(shapes.remove(1))), page_of(&format!("{} a text ", bare(1))));
}

#[test]
fn a_group_that_gains_or_loses_a_member_is_written_and_its_neighbours_are_not() {
    let group = "<Shape ID='5' Type='Group'><Shapes><Shape ID='6'/>\n<Shape ID='7'/></Shapes></Shape>";
    let part = page_of(&format!("{}{group}{}", list_of(&[1]), list_of(&[2])));
    let (before, after) = part.split_once(group).unwrap();
    for (what, members) in [("gains", vec![6, 7, 8]), ("loses", vec![7])] {
        let out = edited(&part, |shapes| {
            let mut now = Shape::clone(shapes.get(1).unwrap());
            now.children = members.iter().map(|id| now.children.iter().find(|held| held.id == *id).cloned().unwrap_or_else(|| new(*id))).collect();
            put(shapes, 1, now);
        });
        let inside =
            out.strip_prefix(before).and_then(|rest| rest.strip_suffix(after)).unwrap_or_else(|| panic!("{what}: a neighbour changed: {out}"));
        assert!(inside.starts_with("<Shape ID=\"5\" Type=\"Group\"><Shapes>"), "{what}: {inside}");
        let ids: Vec<u32> = read_ok(&file_of(&out)).0.pages.get(0).unwrap().shapes.get(1).unwrap().children.iter().map(|member| member.id).collect();
        assert_eq!(ids, members, "{what}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------ hostile files

/// The refusal of the save of a page of the shapes 1 to 8, the last one moved, into the file `original`.
fn refusal(original: &[u8]) -> WriteError {
    let (base, _) = read_ok(&file_of(&page_of(&list_of(&[1, 2, 3, 4, 5, 6, 7, 8]))));
    let mut doc = base.clone();
    page_cell(&mut doc, 1, 7, "PinX", "9");
    save_into(&doc, &OriginalBytes { bytes: original, baseline: Some(&base) }, &WriteOptions::default()).expect_err("a file that must be refused")
}

#[test]
fn a_file_that_holds_an_id_of_the_drawing_twice_is_not_the_one_that_was_read() {
    let refused = refusal(&file_of(&page_of(&list_of(&[1, 2, 3, 3, 5, 6, 7, 8]))));
    assert!(matches!(refused, WriteError::Mismatch(_)), "{refused}");
    let refused = refusal(&file_of(&page_of(&list_of(&[1, 2, 3, 3, 4, 5, 6, 7, 8]))));
    assert!(matches!(refused, WriteError::Mismatch(_)), "{refused}");
}

#[test]
fn of_two_shapes_with_one_id_the_one_that_changed_is_written() {
    let part = page_of(&format!("{}{}", list_of(&[1, 1]), list_of(&[2])));
    let out = edited(&part, |shapes| {
        let mut now = Shape::clone(shapes.get(1).unwrap());
        Arc::make_mut(&mut now.sheet).cells.put("PinX", Cell::constant(Value::from_text("9")));
        put(shapes, 1, now);
    });
    let moved = "<Shape ID=\"1\"><Cell N=\"PinX\" V=\"9\"/></Shape>";
    assert_eq!(out, page_of(&format!("{}{}\n  {moved}{}\n{}", line(1), note(1), note(1), list_of(&[2]))));
}

#[test]
fn a_file_damaged_at_a_shape_that_nothing_changed_is_refused_and_nothing_is_written() {
    let whole = page_of(&list_of(&[1, 2, 3, 4, 5, 6, 7, 8]));
    for (what, damaged) in [
        ("never closed", whole.replace(&bare(5), "<Shape ID='5'>")),
        ("closed twice", whole.replace(&bare(5), "<Shape ID='5'/></Shape>")),
        ("an entity", whole.replace(&bare(5), "<Shape ID='&five;'/>")),
        ("cut short", whole.split_once(&bare(5)).unwrap().0.to_owned()),
    ] {
        let refused = refusal(&file_of(&damaged));
        assert!(matches!(refused, WriteError::Original(_)), "{what}: {refused}");
    }
}

// ------------------------------------------------------------------------------------------------------------------- what a save holds

/// Notes the bytes in use beside the `held` bytes that the text of the part has taken.
fn note_in_use(held: usize) {
    MOST_IN_USE.set(MOST_IN_USE.get().max(in_use().saturating_sub(held)));
}

fn in_use() -> usize {
    let stats = crate::GLOBAL.stats();
    stats.bytes_allocated.saturating_sub(stats.bytes_deallocated)
}

/// `doc` with every shape of its first page moved.
fn all_moved(doc: &Document) -> Document {
    let mut doc = doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    page.shapes = page
        .shapes
        .iter()
        .map(|held| {
            let mut now = Shape::clone(held);
            Arc::make_mut(&mut now.sheet).cells.put("PinX", Cell::constant(Value::from_text("9")));
            Arc::new(now)
        })
        .collect();
    doc
}

#[test]
#[ignore = "run by the test below in a process of its own; alone it needs a way in the environment"]
fn child() {
    let way = std::env::var(WAY).expect("the way");
    let cells = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].map(|name| cell(name, "1")).concat();
    let shapes: String = (1..=30_000).map(|id| shape(id, &cells)).collect();
    let original = VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).build();
    let (base, _) = read_ok(&original);
    let doc = all_moved(&base);
    let before = in_use();
    let into = OriginalBytes { bytes: &original, baseline: Some(&base) };
    let save = || work::watching_parts(note_in_use, || write_with(&doc, Some(&into), &WriteOptions::default()));
    let written = if way == "tree" { work::from_trees(save) } else { save() }.unwrap();
    let page = written.document.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 30_000);
    assert!(page.shapes == doc.pages.get(0).unwrap().shapes, "a shape was not written as it was changed");
    println!("\nHELD {} for a page of {} bytes", MOST_IN_USE.get().saturating_sub(before), text_of(&written.bytes, PAGE1).len());
}

/// The most bytes that a child had in use beside the models, the file and the text of a page of 30,000 shapes that all changed while it made the page `way`.
#[cfg(target_os = "linux")]
fn held(way: &str) -> usize {
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "write::patch::splice::child", "--ignored", "--nocapture", "--test-threads=1"])
        .env(WAY, way)
        .output()
        .unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success(), "{way}: {text}");
    let held = text.lines().find_map(|line| line.strip_prefix("HELD ")).and_then(|line| line.split(' ').next()).and_then(|bytes| bytes.parse().ok());
    held.unwrap_or_else(|| panic!("{way}: {text}"))
}

/// Each shape is parsed, changed, written and let go of on its own: what the save holds beside the text is the inflated file and the places of the shapes, and never the tree of the page.
#[test]
#[cfg(target_os = "linux")]
fn a_page_whose_every_shape_changed_holds_the_tree_of_one() {
    let (splice, tree) = (held("splice"), held("tree"));
    eprintln!("[splice] a page of 30,000 changed shapes: {splice} bytes held as a splice, {tree} as a tree");
    assert!(splice.saturating_mul(3) < tree, "{splice} bytes are held as a splice, and {tree} with the tree of the page");
}
