//! **A shape whose frame has its master's formulas, saved** (items 1, 2, 3, 10, 11 and 12): what the file says of the frame follows the shape and its master, the formulas are in the
//! file once, on the master, and a shape that nothing changed keeps its bytes. The files are those of the reader's tests, written by hand from V207. The engine gives the writer the values an edit comes to, so
//! each test sets them itself.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Shape, ShapeType, Value};
use diacraft_odg::test_support::stamps;
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, WriteWork, read, write_counted, write_with};

use super::as_master_splice::{edit_member, reopened, said, saved, set, styles};
use crate::ext::docfile_cost::file_of;
use crate::read::shapes::frame_as_master::two_members::{self, Form, SEVEN, SIX, TwoMembers, member};
use crate::support::drawing::{Drawing, shape};
use crate::write::plan::write_core::{Open, move_by, num_of, open, open_bytes, part, real, set_num, shape_mut};

const FRAME: [&str; 6] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"];

/// The item of the shape `id`.
fn item_of(o: &Open, id: u32) -> Option<String> {
    said(styles(&o.bytes).get(&id)?, "frame-as-master").map(str::to_owned)
}

/// The formula and the value of a cell; `F="Inh"` for one that inherits.
fn cell_of(shape: &Shape, name: &str) -> (Option<String>, f64) {
    let cell = shape.sheet.cells.get(name).unwrap_or_else(|| panic!("no cell {name}"));
    let formula = match &cell.formula {
        FormulaSlot::Inherit => Some("Inh".to_owned()),
        other => other.text().map(str::to_owned),
    };
    (formula, (cell.value.as_ref().and_then(Value::number).unwrap_or(f64::NAN) * 1e5).round() / 1e5)
}

/// Whether each cell of the frame inherits, with these values.
#[track_caller]
fn assert_inherited(shape: &Shape, values: [f64; 6]) {
    for (name, value) in FRAME.into_iter().zip(values) {
        assert_eq!(cell_of(shape, name), (Some("Inh".to_owned()), value), "{name} of {}", shape.id);
    }
}

/// Gives a cell of the shape this formula, or none, and this value.
fn give(shape: &mut Shape, name: &str, formula: Option<&str>, value: &str) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::read(formula, Some(value), None, None, &mut 1_000));
}

/// Changes the shape of the master at `at`: 0 is shape 6 and 1 is shape 7.
fn edit_master(doc: &mut Document, at: usize, change: impl FnOnce(&mut Shape)) {
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let group = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    change(Arc::make_mut(group.children.get_mut(at).unwrap()));
}

fn two() -> TwoMembers {
    TwoMembers::new()
}

/// The items of the two members of V207.
fn items() -> [String; 2] {
    let members = two().members;
    [members[0].item.clone(), members[1].item.clone()]
}

/// The file of V207 in the writer's own spelling: a save with no edit has nothing to say in it.
fn as_the_writer_has_it() -> Open {
    let by_hand = open(&two().drawing(Form::Item));
    let mut doc = by_hand.doc.clone();
    edit_member(&mut doc, 0, |shape| set(shape, "Comment", "a word"));
    open_bytes(saved(&doc, &by_hand).bytes)
}

/// The file of a new drawing.
#[track_caller]
fn made_new(doc: &Document) -> Open {
    let made = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}"));
    Open { bytes: made.bytes, index: made.index, doc: doc.clone() }
}

/// A new file says each member's frame in one attribute, and has each formula once. The second save of a drawing has the bytes of the first.
#[test]
fn a_new_file_says_which_cells_of_the_frame_are_the_masters() {
    let doc = open(&two().drawing(Form::Item)).doc;
    let made = made_new(&doc);
    let [ten, eleven] = items();
    assert_eq!((item_of(&made, 10), item_of(&made, 11)), (Some(ten), Some(eleven)));
    let content = part(&made.bytes, "content.xml");
    assert!(!content.contains("Sheet.") && !content.contains("GUARD"), "{content}");
    let read = reopened(&made);
    assert_inherited(member(&read, 0), [1.0, 0.5, 1.0, 0.5, 2.0, 1.0]);
    assert_inherited(member(&read, 1), [1.7, 0.7, 0.0, 0.0, 0.2, 0.2]);
    assert_eq!(made_new(&doc).bytes, made.bytes);
    let index = open_bytes(made.bytes.clone()).index;
    let again = real(&read, &made.bytes, &index).unwrap();
    assert!(!again.edited && again.bytes == made.bytes, "a save with no edit");
}

/// Item 3: 13 digits. A size that a program worked out by another sum, whose last bit is another, makes the same file.
#[test]
fn a_size_with_another_last_bit_is_the_same_file() {
    let doc = open(&two().drawing(Form::Item)).doc;
    let mut other = doc.clone();
    edit_member(&mut other, 1, |shape| set_num(shape, "Width", 0.200_000_000_000_000_04));
    edit_member(&mut other, 0, |shape| set_num(shape, "PinX", 1.000_000_000_000_000_2));
    assert_eq!(made_new(&other).bytes, made_new(&doc).bytes);
    // In a save into the file it is no edit either.
    let opened = as_the_writer_has_it();
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| {
        let wider = num_of(shape, "Width") + 0.000_000_000_000_000_03;
        set_num(shape, "Width", wider);
    });
    let again = real(&doc, &opened.bytes, &opened.index).unwrap();
    assert!(!again.edited && again.bytes == opened.bytes);
}

/// The words of a style without the places that the save measured for a member (`member-positions`), which it measures again in each group that moved.
fn but_places(style: &str) -> String {
    let places = said(style, "member-positions").unwrap_or_default();
    style.replace(&format!(r#" diacraft:member-positions="{places}""#), "")
}

/// Item 10: what has nothing to do with the frame of a shape leaves its item byte for byte, and so does a move of the whole group.
#[test]
fn another_edit_leaves_the_item_byte_for_byte() {
    let opened = as_the_writer_has_it();
    let was = styles(&opened.bytes);
    type Edit = fn(&mut Document);
    let edits: [(&str, Edit, Option<u32>); 4] = [
        ("a move of the group", |doc| move_by(doc, 0, 9, 2.54, 0.0), None),
        ("a look", |doc| edit_member(doc, 1, |shape| set(shape, "LineWeight", "0.05")), Some(11)),
        ("a cell", |doc| edit_member(doc, 1, |shape| set(shape, "Comment", "another word")), Some(11)),
        ("a formula that comes to the value", |doc| edit_member(doc, 1, |shape| set_num(shape, "Width", 0.1 + 0.1)), None),
    ];
    for (what, edit, edited) in edits {
        let mut doc = opened.doc.clone();
        edit(&mut doc);
        let made = real(&doc, &opened.bytes, &opened.index).unwrap_or_else(|e| panic!("{what}: {e}"));
        for (id, style) in &was {
            let now = &styles(&made.bytes)[id];
            assert_eq!(said(now, "frame-as-master"), said(style, "frame-as-master"), "{what}: the item of {id}");
            assert!(edited == Some(*id) || but_places(now) == but_places(style), "{what}: the style of {id}: {now}");
        }
    }
}

/// Item 10: a member that is moved in its group and one that is resized, each beside one that nothing touched. A pin that a person moved is a number, and the cells that go on inheriting are named with
/// the values they have.
#[test]
fn a_member_that_is_moved_or_resized_is_said_again_beside_one_that_is_not() {
    let opened = as_the_writer_has_it();
    let was = styles(&opened.bytes);
    // Moved: the pin is the shape's own.
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| give(shape, "PinX", None, "1.2"));
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 11), Some(items()[1].replace(" c.PinX=1.7", "")));
    assert_eq!(styles(&made.bytes)[&10], was[&10]);
    let read = reopened(&made);
    assert_eq!((cell_of(member(&read, 1), "PinX"), cell_of(member(&read, 1), "PinY")), ((None, 1.2), (Some("Inh".to_owned()), 0.7)));
    assert_eq!(cell_of(member(&read, 1), "LocPinX"), (Some("Inh".to_owned()), 0.0));
    // Resized: the size is, and the place that the master works out from it is not.
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| {
        give(shape, "Width", None, "1.5");
        give(shape, "LocPinX", Some("Inh"), "0.75");
    });
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 10), Some(format!("1 m.{SIX} c.PinX=1 c.PinY=0.5 c.LocPinX=0.75 c.LocPinY=0.5 c.Height=1")));
    assert_eq!(but_places(&styles(&made.bytes)[&11]), but_places(&was[&11]));
    let read = reopened(&made);
    let ten = member(&read, 0);
    assert_eq!(
        (cell_of(ten, "Width"), cell_of(ten, "PinX"), cell_of(ten, "Height")),
        ((None, 1.5), (Some("Inh".to_owned()), 1.0), (Some("Inh".to_owned()), 1.0))
    );
}

/// The members of a group that was made wider follow it: the values are written again, and the formulas stay the master's.
#[test]
fn the_members_of_a_resized_group_are_said_with_their_new_values() {
    let opened = as_the_writer_has_it();
    let mut doc = opened.doc.clone();
    let group = shape_mut(&mut doc, 0, 9);
    for (name, value) in [("Width", 3.0), ("LocPinX", 1.5)] {
        set_num(group, name, value);
    }
    edit_member(&mut doc, 0, |shape| {
        for (name, value) in [("Width", 3.0), ("LocPinX", 1.5), ("PinX", 1.5)] {
            set_num(shape, name, value);
        }
    });
    edit_member(&mut doc, 1, |shape| set_num(shape, "PinX", 2.7));
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 10), Some(format!("1 m.{SIX} c.PinX=1.5 c.PinY=0.5 c.LocPinX=1.5 c.LocPinY=0.5 c.Width=3 c.Height=1")));
    assert_eq!(item_of(&made, 11), Some(items()[1].replace("1.7", "2.7")));
    let read = reopened(&made);
    assert_inherited(member(&read, 0), [1.5, 0.5, 1.5, 0.5, 3.0, 1.0]);
    assert_inherited(member(&read, 1), [2.7, 0.7, 0.0, 0.0, 0.2, 0.2]);
    let again = real(&made.doc, &made.bytes, &made.index).unwrap();
    assert!(!again.edited, "the drawing that goes on has nothing more to say");
}

/// A formula that a person typed is the shape's own, though its text is the master's, and so is a number.
#[test]
fn a_formula_of_the_shapes_own_is_no_token() {
    let opened = as_the_writer_has_it();
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| {
        give(shape, "Width", Some("GUARD(0.2)"), "0.2");
        give(shape, "Height", None, "0.25");
    });
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 11), Some(format!("1 m.{SEVEN} c.PinX=1.7 c.PinY=0.7 c.LocPinX=0 c.LocPinY=0")));
    assert!(said(&styles(&made.bytes)[&11], "cells").is_some_and(|cells| cells.contains("GUARD(0.2)")));
    let new = made_new(&doc);
    assert_eq!(item_of(&new, 11), item_of(&made, 11));
    for made in [made, new] {
        let mut read = reopened(&made);
        let eleven = member(&read, 1);
        assert_eq!((cell_of(eleven, "Width"), cell_of(eleven, "Height")), ((Some("GUARD(0.2)".to_owned()), 0.2), (None, 0.25)));
        // The cells are the master's again, in the session that opened the file.
        let opened = open_bytes(made.bytes);
        edit_member(&mut read, 1, |shape| {
            give(shape, "Width", Some("Inh"), "0.2");
            give(shape, "Height", Some("Inh"), "0.2");
        });
        assert_eq!(item_of(&saved(&read, &opened), 11), Some(items()[1].clone()));
    }
}

/// An edit of the master's formula is said on every shape that stands for it, though nothing of the shape changed: with the old stamp a reader would take the frame in numbers.
#[test]
fn an_edit_of_the_master_writes_the_item_of_every_shape_again() {
    let mut twice = two();
    let mut second = twice.members[1].clone();
    (second.id, second.at[1], second.written) = (12, 7.62, Some((1.8, 0.4)));
    second.item = second.item.replace("0.7", "0.3");
    second.own = r#"<Cell N="PinY" V="0.3" U="CM"/>"#.to_owned();
    twice.members.push(second);
    let by_hand = open(&twice.drawing(Form::Item));
    let mut doc = by_hand.doc.clone();
    edit_member(&mut doc, 0, |shape| set(shape, "Comment", "a word"));
    let opened = open_bytes(saved(&doc, &by_hand).bytes);
    let was = styles(&opened.bytes);
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, 1, |shape| give(shape, "Width", Some("GUARD(0.3)"), "0.3"));
    // (The engine works out the frames of the shapes of the page. The one of 12 is typed as it was.)
    edit_member(&mut doc, 1, |shape| set_num(shape, "Width", 0.3));
    edit_member(&mut doc, 2, |shape| set_num(shape, "Width", 0.3));
    let made = saved(&doc, &opened);
    let of_eleven = items()[1].replace(SEVEN, "ebac13041634cb8f").replace("c.Width=0.2", "c.Width=0.3");
    assert_eq!(item_of(&made, 11), Some(of_eleven.clone()));
    assert_eq!(item_of(&made, 12), Some(of_eleven.replace(" c.PinY=0.7", "")));
    assert_eq!(styles(&made.bytes)[&10], was[&10]);
    let read = reopened(&made);
    assert_inherited(member(&read, 1), [1.7, 0.7, 0.0, 0.0, 0.3, 0.2]);
    assert_eq!(cell_of(member(&read, 2), "Width"), (Some("Inh".to_owned()), 0.3));
    // A formula that comes to the values that the shapes have: nothing of them changed, and their items are written again.
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, 1, |shape| give(shape, "Width", Some("GUARD(0.1+0.1)"), "0.2"));
    let made = saved(&doc, &opened);
    let stamp = stamps::master_frame(doc.masters.get(0).unwrap().shapes.get(0).unwrap().children.get(1).unwrap());
    assert_eq!(item_of(&made, 11), Some(items()[1].replace(SEVEN, &stamp)));
    assert_eq!(styles(&made.bytes)[&10], was[&10]);
    assert_inherited(member(&reopened(&made), 1), [1.7, 0.7, 0.0, 0.0, 0.2, 0.2]);
    // Another value, or another look, of the master is no other formula.
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, 1, |shape| {
        give(shape, "Width", Some("GUARD(0.2)"), "0.7");
        set(shape, "LineWeight", "0.05");
    });
    assert_eq!(styles(&saved(&doc, &opened).bytes), was);
}

/// Item 10: the item goes when no cell is the master's any more, and when the shape has no master.
#[test]
fn a_shape_with_no_cell_of_its_masters_has_no_item() {
    let opened = as_the_writer_has_it();
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| {
        for (name, value) in FRAME.into_iter().zip(["1.7", "0.7", "0", "0", "0.3", "0.25"]) {
            give(shape, name, None, value);
        }
    });
    let made = saved(&doc, &opened);
    assert_eq!((item_of(&made, 11), item_of(&made, 10)), (None, item_of(&opened, 10)));
    let read = reopened(&made);
    assert_eq!((cell_of(member(&read, 1), "Width"), cell_of(member(&read, 1), "LocPinX")), ((None, 0.3), (None, 0.0)));
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| {
        shape.master_shape = None;
        for (name, formula, value) in [
            ("PinX", "Sheet.10!Width-0.3", "1.7"),
            ("PinY", "Sheet.9!Height-0.3", "0.7"),
            ("LocPinX", "Width*0", "0"),
            ("LocPinY", "Height*0", "0"),
            ("Width", "GUARD(0.2)", "0.2"),
            ("Height", "GUARD(0.2)", "0.2"),
        ] {
            give(shape, name, Some(formula), value);
        }
    });
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 11), None);
    let read = reopened(&made);
    assert_eq!(member(&read, 1).master_shape, None);
    assert_eq!(cell_of(member(&read, 1), "PinX"), (Some("Sheet.10!Width-0.3".to_owned()), 1.7));
}

/// A file made before the item has the formulas as the shapes' own, and keeps them so whatever is edited.
#[test]
fn an_older_file_keeps_its_formulas_in_the_cells() {
    let opened = open(&two().drawing(Form::Long));
    let was = styles(&opened.bytes);
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| set(shape, "LineWeight", "0.05"));
    let made = saved(&doc, &opened);
    assert_eq!(styles(&made.bytes)[&10], was[&10]);
    let eleven = styles(&made.bytes)[&11].clone();
    assert!(said(&eleven, "cells").is_some_and(|cells| cells.contains("Sheet.10!Width-0.3") && !cells.contains("Inh")), "{eleven}");
    assert!(!part(&made.bytes, "content.xml").contains("frame-as-master"));
    let opened = open_bytes(made.bytes);
    let was = styles(&opened.bytes);
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, 1, |shape| give(shape, "Width", Some("GUARD(0.3)"), "0.3"));
    assert_eq!(styles(&saved(&doc, &opened).bytes), was);
}

/// A shape at the top of the page whose master puts the pin elsewhere than in the middle. One whose pin is in the middle has nothing to say.
#[test]
fn a_shape_of_the_page_says_a_pin_that_is_not_in_the_middle() {
    let instance = |x: &str, y: &str| {
        let cells = [
            two_members::cell("Width", "2", "2"),
            two_members::cell("Height", "1", "1"),
            two_members::cell("LocPinX", "2", x),
            two_members::cell("LocPinY", "0", y),
        ];
        let master = format!(
            r#"<diacraft:master id="1" name="Box"><diacraft:shape id="5" type="Shape"><diacraft:sheet>{}</diacraft:sheet></diacraft:shape></diacraft:master>"#,
            cells.concat()
        );
        let mut drawing = Drawing::a4().page(r#"<draw:custom-shape draw:name="s" svg:x="2cm" svg:y="3cm" svg:width="5.08cm" svg:height="2.54cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#);
        drawing.files.push(("DiaCraft/document.xml".to_owned(), file_of(&master).into_bytes()));
        open(&drawing).doc
    };
    let linked = |mut doc: Document, pin: [&str; 2]| {
        let id = shape(&doc, 0, 0).id;
        let one = shape_mut(&mut doc, 0, id);
        one.master = Some(1);
        for (name, value) in [("PinX", "5"), ("PinY", "3")] {
            give(one, name, None, value);
        }
        for (name, value) in ["LocPinX", "LocPinY"].into_iter().zip(pin) {
            give(one, name, Some("Inh"), value);
        }
        let made = made_new(&doc);
        (item_of(&made, id), reopened(&made))
    };
    let (item, read) = linked(instance("Width*1", "Height*0"), ["2", "0"]);
    assert_eq!(item.as_deref(), Some("1 m.82b5197b8dfb51db c.LocPinX=2 c.LocPinY=0"));
    let one = shape(&read, 0, 0);
    assert_eq!((cell_of(one, "LocPinX"), cell_of(one, "PinX")), ((Some("Inh".to_owned()), 2.0), (None, 5.0)));
    let (item, read) = linked(instance("Width*0.5", "Height*0.5"), ["1", "0.5"]);
    assert_eq!((item, cell_of(shape(&read, 0, 0), "PinX")), (None, (None, 5.0)));
}

/// Item 3: in a group that is turned, the item has the turn as the page shows it, and the pin as it is in the frame of the group. The file read again gives what it had.
#[test]
fn a_turned_group_gives_its_members_their_turns_on_the_page() {
    let mut doc = open(&two().drawing(Form::Item)).doc;
    edit_master(&mut doc, 1, |shape| give(shape, "Angle", Some("GUARD(0.4 rad)"), "0.4"));
    set(shape_mut(&mut doc, 0, 9), "Angle", "0.25");
    edit_member(&mut doc, 1, |shape| give(shape, "Angle", Some("Inh"), "0.4"));
    let made = made_new(&doc);
    let item = item_of(&made, 11).unwrap();
    let turn: f64 = item.split_once(" c.Angle=").unwrap().1.parse().unwrap();
    assert!((turn - 0.65).abs() < 1e-9 && item.contains(" c.PinX=1.7 c.PinY=0.7 "), "{item}");
    let read = reopened(&made);
    assert_eq!(cell_of(member(&read, 1), "Angle"), (Some("Inh".to_owned()), 0.4));
    assert_eq!(cell_of(member(&read, 1), "PinX"), (Some("Inh".to_owned()), 1.7));
    // The same in a save into the file, after the group is turned further.
    let opened = open_bytes(made.bytes);
    let mut doc = opened.doc.clone();
    set(shape_mut(&mut doc, 0, 9), "Angle", "0.75");
    let read = reopened(&saved(&doc, &opened));
    assert_eq!(cell_of(member(&read, 1), "Angle"), (Some("Inh".to_owned()), 0.4));
    assert_eq!(cell_of(member(&read, 1), "PinX"), (Some("Inh".to_owned()), 1.7));
}

/// Item 2: a group and a line have no item. What they have from their masters is where it was.
#[test]
fn a_group_and_a_line_have_no_item() {
    let mut doc = open(&two().drawing(Form::Item)).doc;
    let mut line = Shape::new(20);
    line.kind = ShapeType::Shape;
    line.master = Some(1);
    for (name, value) in [
        ("BeginX", "1"),
        ("BeginY", "1"),
        ("EndX", "3"),
        ("EndY", "1"),
        ("PinX", "2"),
        ("PinY", "1"),
        ("Width", "2"),
        ("Height", "0"),
        ("LocPinX", "1"),
        ("LocPinY", "0"),
        ("Angle", "0"),
    ] {
        set(&mut line, name, value);
    }
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(line));
    let made = made_new(&doc);
    assert_eq!(part(&made.bytes, "content.xml").matches("frame-as-master=").count(), 2);
    assert!(!part(&made.bytes, "DiaCraft/document.xml").contains("frame-as-master"));
}

/// Item 11: a flat file holds no masters. An item in one is not good, and an edit of its shape takes it out.
#[test]
fn a_save_of_a_flat_drawing_writes_no_item() {
    let flat = crate::read::shapes::as_master::flat_document(&two().drawing(Form::Item));
    let opened = open_bytes(flat.into_bytes());
    assert_eq!(cell_of(member(&opened.doc, 1), "PinX"), (None, 1.7));
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| set(shape, "LineWeight", "0.05"));
    let original = OriginalPackage { bytes: &opened.bytes, index: &opened.index };
    let made = write_counted(&doc, Some(&original), &WriteOptions::default(), &mut WriteWork::default());
    let made = String::from_utf8(made.unwrap_or_else(|e| panic!("not saved: {e}")).bytes).unwrap();
    assert_eq!(made.matches("diacraft:frame-as-master=").count(), 1, "that of the shape that nothing changed: {made}");
    let (doc, _) = read(made.as_bytes(), &Limits::default()).unwrap();
    assert_eq!((cell_of(member(&doc, 1), "PinX"), cell_of(member(&doc, 1), "LocPinX")), ((None, 1.7), (None, 0.0)));
}

/// The steps of a save of a new file, and of one after an edit of the master's formula, of `n` members of one master's shape.
fn steps(n: usize) -> [u64; 2] {
    let opened = open(&crate::read::shapes::frame_as_master::many(n));
    let mut new = WriteWork::default();
    write_counted(&opened.doc, None, &WriteOptions::default(), &mut new).unwrap_or_else(|e| panic!("not saved: {e}"));
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, 1, |shape| give(shape, "Width", Some("GUARD(0.1+0.1)"), "0.2"));
    let mut edited = WriteWork::default();
    let original = OriginalPackage { bytes: &opened.bytes, index: &opened.index };
    let made = write_counted(&doc, Some(&original), &WriteOptions::default(), &mut edited).unwrap_or_else(|e| panic!("not saved: {e}"));
    let items = styles(&made.bytes);
    assert_eq!(items.values().filter(|style| said(style, "frame-as-master").is_some_and(|item| !item.contains(SEVEN))).count(), n + 1);
    [new.steps_used(), edited.steps_used()]
}

/// However many shapes of a file name one shape of a master, a save is work for each of them once.
#[test]
fn a_save_is_work_for_each_shape_once() {
    let (few, many) = (steps(500), steps(2_000));
    for (few, many) in few.into_iter().zip(many) {
        assert!(many < few * 5, "{many} steps for 2,000 shapes, {few} for 500");
    }
}
