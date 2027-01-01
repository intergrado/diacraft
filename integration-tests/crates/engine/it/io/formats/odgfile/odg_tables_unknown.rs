//! **What another program wrote among the cells and sections of a table's members.** A `.vsdx` can hold elements DiaCraft does not read, between those of a shape. Each stays after the cell or the section it
//! followed when DiaCraft writes a cell into that shape or takes one out. A new cell is written after the cells the shape holds, so it is what stands after a section that would move.

use diacraft_doc::{RawNode, TableMark};
use diacraft_engine::Session;
use serde_json::json;

use super::odg_tables_apart::{every, frame, members, named, open, save_as, saying};
use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::run;
use crate::support::odg_build::Dir;

/// The part of a `.vsdx` that holds the shapes of its first page.
const PAGE: &str = concat!("vi", "sio", "/pages/page1.xml");

/// Where the elements of the shape `id`, which has no members, stand in `page`: between its tags.
fn shape_of(page: &str, id: u32) -> std::ops::Range<usize> {
    let tag = page.find(&format!("<Shape ID=\"{id}\"")).expect("the shape");
    let start = tag + page[tag..].find('>').expect("the end of the tag") + 1;
    start..start + page[start..].find("</Shape>").expect("the end of the shape")
}

/// The value of the attribute `name` of the element that starts `element`.
fn attribute<'a>(element: &'a str, name: &str) -> &'a str {
    let value = element.split_once(&format!("{name}=\"")).expect("the attribute").1;
    value.split_once('"').expect("its end").0
}

/// `page` with a `Mark` after each cell of the shape `id`, which names that cell, and after each section, which counts the sections before it.
fn marked(page: &str, id: u32) -> String {
    let shape = shape_of(page, id);
    let (mut made, mut sections) = (String::new(), 0);
    for element in page[shape.clone()].split_inclusive('>') {
        made.push_str(element);
        if element.trim_start().starts_with("<Cell ") && sections == 0 {
            made.push_str(&format!("<Mark after=\"{}\"/>", attribute(element, "N")));
        } else if element.ends_with("</Section>") {
            sections += 1;
            made.push_str(&format!("<Mark sections=\"{sections}\"/>"));
        }
    }
    assert!(made.contains("<Mark after") && sections > 0, "the shape has cells and sections to mark");
    format!("{}{made}{}", &page[..shape.start], &page[shape.end..])
}

/// `page` with the shape `id` on no layer of its own, so that it takes a cell it has not had when its table takes a layer.
fn without_layers(page: &str, id: u32) -> String {
    let shape = shape_of(page, id);
    let inside = &page[shape.clone()];
    let Some(at) = inside.find("<Cell N=\"LayerMember\"") else { return page.to_owned() };
    let end = at + inside[at..].find("/>").expect("the end of the cell") + "/>".len();
    format!("{}{}{}", &page[..shape.start + at], &inside[end..], &page[shape.end..])
}

/// The layers of the shape `id`, as its cell says them.
fn layers_of(s: &Session, id: u32) -> Option<String> {
    let shape = every(s).into_iter().find(|shape| shape.id == id)?;
    shape.sheet.cell("LayerMember").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_string())
}

/// For each mark of the shape `id` that follows a section: the sections it names, and the sections that stand before it in the drawing.
fn marks_of_sections(s: &Session, id: u32) -> Vec<(usize, usize)> {
    let shape = every(s).into_iter().find(|shape| shape.id == id).expect("the shape");
    let cells = shape.sheet.cells.len();
    let mark = |placed: &diacraft_doc::Placed| {
        let RawNode::Element(mark) = &placed.node else { return None };
        let after = usize::try_from(placed.after).ok()?;
        Some((mark.attrs.get("sections")?.parse().ok()?, after.saturating_sub(cells)))
    };
    shape.passthrough.iter().filter_map(mark).collect()
}

/// The marks of the shape `id` that no longer follow what they followed, of those whose cell the shape still has, and the number of its marks.
fn strayed(page: &str, id: u32) -> (Vec<String>, usize) {
    let elements: Vec<&str> = page[shape_of(page, id)].split('<').collect();
    let names = |kind: &str, name: &str| elements.iter().filter(|e| e.starts_with(kind)).map(|e| attribute(e, name)).collect::<Vec<_>>();
    let (marked, held) = (names("Mark after", "after"), names("Cell ", "N"));
    let (mut last, mut sections, mut strayed) = ("", 0_usize, Vec::new());
    for element in &elements {
        if element.starts_with("Cell ") && marked.contains(&attribute(element, "N")) {
            last = attribute(element, "N");
        } else if element.starts_with("/Section>") {
            sections += 1;
        } else if element.starts_with("Mark after") {
            let after = attribute(element, "after");
            if held.contains(&after) && after != last {
                strayed.push(format!("{after} follows {last}"));
            }
        } else if element.starts_with("Mark sections") && attribute(element, "sections") != sections.to_string() {
            strayed.push(format!("the mark of section {} follows section {sections}", attribute(element, "sections")));
        }
    }
    (strayed, elements.iter().filter(|e| e.starts_with("Mark ")).count())
}

/// Saves `s` as a `.vsdx`, marks the shapes `ids` as another program might write them, and opens that. → the drawing and the number of marks of each shape.
fn opened_marked(dir: &Dir, s: &mut Session, ids: [u32; 2]) -> (Session, Vec<usize>) {
    save_as(s, dir, "t.vsdx");
    let vsdx = dir.read("t.vsdx");
    let page = ids.iter().fold(entry_text(&vsdx, PAGE), |page, &id| marked(&without_layers(&page, id), id));
    let marks = ids.iter().map(|&id| strayed(&page, id).1).collect();
    std::fs::write(dir.path("w.vsdx"), with_entry(&vsdx, PAGE, page.as_bytes())).expect("written");
    let mut again = crate::blank_session();
    run(&mut again, "file.open", json!({ "path": dir.path("w.vsdx") }));
    assert!(named(&again, "T").ext.get().and_then(|data| TableMark::of(&data.odf)).is_some(), "it is the table still");
    (again, marks)
}

/// Saves `s` as a `.vsdx` and holds the shapes `ids` to their `marks`.
fn assert_in_place(dir: &Dir, s: &mut Session, ids: &[u32], marks: &[usize]) {
    save_as(s, dir, "out.vsdx");
    let page = entry_text(&dir.read("out.vsdx"), PAGE);
    for (&id, &count) in ids.iter().zip(marks) {
        assert_eq!(strayed(&page, id), (Vec::new(), count), "shape {id}: {}", &page[shape_of(&page, id)]);
    }
}

/// The table of two cells, the first with a line and the second without, and the `ID`s of the first cell and of its lines.
fn two_cells(dir: &Dir) -> (Session, u32, [u32; 2]) {
    let (s, table) = open(dir, &frame(&[&[("black", "a1"), ("none", "b1")]]));
    let cell = saying(&s, "a1").id;
    let lines = members(&s, table).0.first().expect("the lines").id;
    (s, table, [cell, lines])
}

#[test]
fn what_stands_among_the_cells_and_sections_stays_in_its_place_when_the_table_takes_a_layer() {
    let dir = Dir::new();
    let (mut s, table, ids) = two_cells(&dir);
    let (mut again, marks) = opened_marked(&dir, &mut s, ids);
    run(&mut again, "layer.add", json!({ "name": "Notes" }));
    run(&mut again, "layer.assign", json!({ "ids": [table], "layers": ["Notes"] }));
    let of_table = layers_of(&again, table);
    assert!(of_table.is_some(), "the table took the layer");
    assert_eq!(ids.map(|id| layers_of(&again, id)), [of_table.clone(), of_table], "and its members with it");
    // A `.vsdx` saved over the one that was opened keeps its own places: the drawing's are what a copy and a `.diacraft` take.
    for id in ids {
        let marks = marks_of_sections(&again, id);
        assert!(!marks.is_empty() && marks.iter().all(|(named, stands)| named == stands), "shape {id}: {marks:?}");
    }
    assert_in_place(&dir, &mut again, &ids, &marks);
}
