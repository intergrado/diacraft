//! A group of the file that stands for a master may have another `Name` than its element says: the rename of the master gives it one. The file has no place for it and says nothing of it. Every other change
//! of what the group stands for is refused, and so is a `Name` of a group that stands for no master.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Shape, Value};
use diacraft_odg::WriteError;

use crate::ext::docfile_cost::file_of;
use crate::support::drawing::Drawing;
use crate::write::shapes::write_groups_new_element::{FILL, NAMED, Opened, UNITS, group_at};

/// A file of one group, `Box`, whose entry of DiaCraft's document file says `links`.
fn linked(links: &str) -> Opened {
    let mut drawing = Drawing::a4().page(&group_at(5.0, NAMED, UNITS[0], false));
    let entry = format!(r#"<diacraft:group page="page1" name="Box" id="9" {links}/>"#);
    drawing.files.push(("DiaCraft/document.xml".to_owned(), file_of(&entry).into_bytes()));
    Opened::new(drawing.bytes())
}

/// The words of the refusal of a save after `change`, which leaves the bytes of the file.
#[track_caller]
fn refused(links: &str, change: impl FnOnce(&mut Shape)) -> &'static str {
    let mut drawing = linked(links);
    let was = drawing.bytes.clone();
    change(drawing.group());
    let said = match drawing.try_save() {
        Err(WriteError::Unsupported(words)) => words,
        other => panic!("{links}: expected a refusal in words: {other:?}"),
    };
    assert!(drawing.bytes == was, "{links}: a refused save writes nothing");
    said
}

/// A `Name` that is changed alone is no edit of the file, and an edit beside it is saved. The file opened again gives the group its `NameU` as its `Name`, and its links.
#[test]
fn a_group_of_a_master_may_have_another_name_than_the_file_says() {
    for links in [r#"master="4""#, r#"master-shape="9""#, r#"master="4" master-shape="9""#] {
        let mut drawing = linked(links);
        let stands_for = (drawing.group().master, drawing.group().master_shape);
        assert!(stands_for != (None, None), "{links}");
        let was = drawing.bytes.clone();
        drawing.group().name = Some(Arc::from("Boss"));
        assert!(!drawing.try_save().expect("the name is no refusal"), "{links}: the file has no place for the name");
        assert!(drawing.bytes == was, "{links}: the bytes of the file stay");
        let fill = Cell::constant(Value::from_text(FILL));
        Arc::make_mut(&mut drawing.group().sheet).cells.insert(CellName::new("FillForegnd"), fill);
        drawing.saves_once(links);
        let mut back = Opened::new(drawing.bytes);
        let group = back.group();
        assert_eq!((group.name.as_deref(), group.name_u.as_deref()), (Some("Box"), Some("Box")), "{links}");
        assert_eq!((group.master, group.master_shape), stands_for, "{links}");
        assert!(group.sheet.cell("FillForegnd").is_some(), "{links}: the edit beside the name");
    }
}

/// Another master, another shape of it, no master any more, and a `Name` taken away are refused, also when the group has another `Name` beside it. So is the `Name` of a group of no master.
#[test]
fn another_link_of_a_group_is_refused_with_and_without_another_name() {
    let both = r#"master="4" master-shape="9""#;
    for name in ["Box", "Boss"] {
        let changes: [fn(&mut Shape); 3] =
            [|group| group.master = Some(5), |group| group.master_shape = Some(8), |group| (group.master, group.master_shape) = (None, None)];
        for change in changes {
            let said = refused(both, |group| {
                group.name = Some(Arc::from(name));
                change(group);
            });
            assert!(said.contains("a change to a group's link to a master"), "{name}: {said}");
        }
    }
    for (links, name) in [(both, None), ("", Some("Boss"))] {
        let said = refused(links, |group| group.name = name.map(Arc::from));
        assert!(said.contains("its name in one language alone"), "{links}, {name:?}: {said}");
    }
}
