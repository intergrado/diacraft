//! A group of the file that is given a name, another name or none is an edit like any other: its element says the new name, DiaCraft's data of the group is found by it, and nothing else of it is changed.

mod master_name;

use std::sync::Arc;

use diacraft_doc::{Shape, Value};

use super::write_groups_new_element::{FILL, GR1, NAMED, Opened, STYLED, UNITS, file, group_at, reads_as_the_drawing};
use crate::package::flat::Flat;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{has_part, part};

/// The entry of DiaCraft's document file for the group `name`, and none for a package that has none.
fn entry<'x>(document: &'x str, name: &str) -> Option<&'x str> {
    let at = document.find(&format!(r#"name="{name}""#))?;
    let start = document[..at].rfind("<diacraft:group ")?;
    document[start..].split_once('>').map(|(entry, _)| entry)
}

/// The document file of the package `bytes`, empty where it has none.
fn document(bytes: &[u8]) -> String {
    if has_part(bytes, "DiaCraft/document.xml") { part(bytes, "DiaCraft/document.xml") } else { String::new() }
}

/// Gives the group both its names, as the command that renames a shape does.
fn name(shape: &mut Shape, to: Option<&str>) {
    let to: Option<Arc<str>> = to.map(Arc::from);
    (shape.name, shape.name_u) = (to.clone(), to);
}

/// The color of the fill of a group's own.
fn fill(group: &Shape) -> Option<String> {
    group.sheet.cell("FillForegnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_uppercase())
}

/// What the first element of a group in `content` says of its name.
fn drawn_as(bytes: &[u8]) -> Option<String> {
    let content = if bytes.starts_with(b"PK") { part(bytes, "content.xml") } else { String::from_utf8(bytes.to_vec()).expect("text") };
    let tag = content.split_once("<draw:g").expect("a group").1.split_once('<').expect("a tag").0;
    tag.split_once(r#"draw:name=""#).map(|(_, rest)| rest.split_once('"').expect("a value").0.to_owned())
}

/// **A group of another program is given a name, another one and none**, in a package and in a flat drawing: its fill, its title and its glue point stay with it at each save.
#[test]
fn a_group_of_another_program_takes_a_new_name() {
    for unit in UNITS {
        for (attrs, points) in [("", false), (STYLED, true), (NAMED, true), (r#" draw:name="Box" draw:style-name="gr1""#, true)] {
            let drawing = Drawing::a4().auto(GR1).page(&group_at(5.0, attrs, unit, points));
            for (bytes, form) in [(drawing.bytes(), "package"), (Flat::of(&drawing).bytes(), "flat")] {
                let mut drawing = Opened::new(bytes);
                for (turn, to) in [Some("Pump"), Some("A & B <1>"), None, Some("Pump")].into_iter().enumerate() {
                    let what = format!("{form}, members in {}, attributes {attrs:?}, name {turn}, {to:?}", unit.0);
                    name(drawing.group(), to);
                    // The look of a group that had a name stands in its entry. Without a name it has no place there, and the writer leaves none out.
                    let was = drawing.bytes.clone();
                    if to.is_none()
                        && let Err(e) = drawing.try_save()
                    {
                        assert!(!attrs.is_empty() && drawing.bytes == was, "{what}: {e}");
                        continue;
                    } else if to.is_some() {
                        drawing.saves_once(&what);
                    }
                    let mut back = reads_as_the_drawing(&mut drawing, &what);
                    let group = back.group();
                    assert_eq!((group.name.as_deref(), group.name_u.as_deref()), (to, to), "{what}");
                    assert_eq!(drawn_as(&drawing.bytes).is_some(), to.is_some(), "{what}");
                }
            }
        }
    }
}

/// **DiaCraft's data of a group goes with it to its new name**, and none is left under the old one, whether the file is opened between or not.
#[test]
fn the_data_of_a_group_is_found_by_its_new_name() {
    for opened in [false, true] {
        let what = format!("opened again {opened}");
        let mut drawing = Opened::new(file(NAMED, UNITS[1], true));
        drawing.set("FillForegnd", Value::from_text(FILL));
        drawing.type_words("A pump");
        drawing.saves_once(&what);
        assert!(entry(&document(&drawing.bytes), "Box").is_some(), "{what}: the fill is in the entry of the group");
        if opened {
            drawing = Opened::new(drawing.bytes);
        }
        for to in ["Pump", "Box"] {
            name(drawing.group(), Some(to));
            drawing.saves_once(&what);
            let document = document(&drawing.bytes);
            let other = if to == "Pump" { "Box" } else { "Pump" };
            assert!(entry(&document, to).is_some() && entry(&document, other).is_none(), "{what}: {document}");
            let mut back = reads_as_the_drawing(&mut drawing, &what);
            assert_eq!((fill(back.group()).as_deref(), back.group().name_u.as_deref()), (Some(FILL), Some(to)), "{what}");
        }
    }
}

/// **The advice of the refusal holds**: a group with no name that is given data is refused, and once it has a name the same save is made. The name may come in the same save as the data.
#[test]
fn data_of_a_group_with_no_name_is_saved_once_it_has_one() {
    let fill = ("FillForegnd", Value::from_text(FILL));
    let lock = ("LockWidth", Value::from_number(1.0).expect("a number"));
    for (attrs, (cell, value)) in [("", &fill), (STYLED, &fill), ("", &lock), (STYLED, &lock)] {
        let mut drawing = Opened::new(file(attrs, UNITS[1], true));
        drawing.set(cell, value.clone());
        let said = drawing.try_save().map_err(|e| e.to_string()).unwrap_err();
        assert!(said.contains("Name it") || said.contains("a group with no name"), "{attrs}: {said}");
        name(drawing.group(), Some("Pump"));
        drawing.saves_once(attrs);
        let mut back = reads_as_the_drawing(&mut drawing, attrs);
        assert_eq!(back.group().name_u.as_deref(), Some("Pump"));
        // Without its name again, the data is what the markup of the group says, or it has no place: it is written or the save is refused, and never left out.
        name(drawing.group(), None);
        let was = drawing.bytes.clone();
        if drawing.try_save().is_ok() {
            let mut back = reads_as_the_drawing(&mut drawing, attrs);
            let read = back.group().sheet.cell(cell).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_uppercase());
            assert_eq!(read.as_deref(), Some(value.text()), "{attrs}, {cell}");
        } else {
            assert!(drawing.bytes == was, "{attrs}: a refused save writes nothing");
        }
    }
}

/// **Two groups of one name are told apart by a new name of either**, and each keeps what it had: the one that is alone under its name then can hold data.
#[test]
fn one_of_two_groups_of_a_name_takes_another() {
    for renamed in [0, 1] {
        let what = format!("the group {renamed} is renamed");
        let page = format!("{}{}", group_at(5.0, r#" draw:name="Box" draw:style-name="gr1""#, UNITS[1], true), group_at(12.0, NAMED, UNITS[0], true));
        let mut drawing = Opened::new(Drawing::a4().auto(GR1).page(&page).bytes());
        name(Arc::make_mut(drawing.page().shapes.get_mut(renamed).expect("the group")), Some("Pump"));
        drawing.saves_once(&what);
        reads_as_the_drawing(&mut drawing, &what);
        for at in [0, 1] {
            let group = Arc::make_mut(drawing.page().shapes.get_mut(at).expect("the group"));
            let cell = diacraft_doc::Cell::constant(Value::from_text(FILL));
            Arc::make_mut(&mut group.sheet).cells.insert(diacraft_doc::CellName::new("FillForegnd"), cell);
        }
        drawing.saves_once(&what);
        let back = reads_as_the_drawing(&mut drawing, &what);
        let names: Vec<_> =
            back.doc.pages.get(0).expect("the page").shapes.iter().map(|shape| shape.name_u.as_deref().unwrap_or_default().to_owned()).collect();
        assert_eq!(names, if renamed == 0 { ["Pump", "Box"] } else { ["Box", "Pump"] }, "{what}");
    }
}

/// A group in a group takes a new name too, and the group round it, whose data is stamped by the names of its members, keeps its data.
#[test]
fn a_group_in_a_group_takes_a_new_name() {
    let inside = format!(r#"<draw:g draw:name="Outer">{}{}</draw:g>"#, group_at(5.0, NAMED, UNITS[1], true), group_at(12.0, "", UNITS[1], false));
    let mut drawing = Opened::new(Drawing::a4().auto(GR1).page(&inside).bytes());
    drawing.set("FillForegnd", Value::from_text(FILL));
    drawing.saves_once("a fill of the outer group");
    for (at, to) in [(0, "Pump"), (1, "Valve")] {
        name(Arc::make_mut(drawing.group().children.get_mut(at).expect("the member")), Some(to));
        drawing.saves_once(to);
        let mut back = reads_as_the_drawing(&mut drawing, to);
        assert_eq!(back.group().children.get(at).and_then(|member| member.name_u.as_deref()), Some(to));
        assert!(back.group().sheet.cell("FillForegnd").is_some(), "{to}: the outer group keeps its fill");
    }
}
