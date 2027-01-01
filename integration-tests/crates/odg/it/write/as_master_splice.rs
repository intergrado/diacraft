//! **A shape of the file whose outline is its master's is edited and saved into the file** (items 7, 8, 10 and 11): what the file says of the outline follows the shape and its master, and a
//! shape that nothing changed keeps its bytes. The files are those of the reader's tests, written by hand. The engine gives the writer the values an edit comes to, so each test sets them itself.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Section, Shape, SharedVec, Text, TextPart, Value};
use diacraft_odg::test_support::stamps;
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, WriteWork, read, write_counted};

use crate::ext::docfile_cost::file_of;
use crate::read::shapes::as_master::{
    FORMULA, LINE, Member, TWO_LINES, VIEW_BOX, assert_the_path_stands, cells_of, drawing, equal, file, first, flat_document, geometry, instance,
    instance_at_the_top, item, master, member, member_at, section, stamp_of, the_masters, warned,
};
use crate::support::drawing::{Drawing, shape};
use crate::write::plan::write_core::{Open, move_by, num_of, open, open_bytes, part, real, set_num, shape_mut};

/// Saves `doc` into the file of `o`. → the file made, with the drawing that goes on.
#[track_caller]
pub(super) fn saved(doc: &Document, o: &Open) -> Open {
    let written = real(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(written.edited, "an edit");
    Open { bytes: written.bytes, index: written.index, doc: doc.clone() }
}

/// The file of `o` opened again, with no word of any item.
#[track_caller]
pub(super) fn reopened(o: &Open) -> Document {
    let (doc, report) = read(&o.bytes, &Limits::default()).unwrap();
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    doc
}

/// The styles of the drawing's shapes as the file has them, by the `ID` of the shape in each.
pub(super) fn styles(bytes: &[u8]) -> BTreeMap<u32, String> {
    let content = part(bytes, "content.xml");
    let of = |style: &str| {
        let id = style.split_once(" diacraft:id=\"")?.1.split_once('"')?.0;
        Some((id.parse().ok()?, style.split_once("</style:style>").map_or(style, |(own, _)| own).to_owned()))
    };
    content.split("<style:style ").skip(1).filter_map(of).collect()
}

/// The value of the attribute `name` of DiaCraft's in a style.
pub(super) fn said<'a>(style: &'a str, name: &str) -> Option<&'a str> {
    style.split_once(&format!(" diacraft:{name}=\""))?.1.split_once('"').map(|(value, _)| value)
}

/// The item of the shape `id`.
fn item_of(o: &Open, id: u32) -> Option<String> {
    said(styles(&o.bytes).get(&id)?, "as-master").map(str::to_owned)
}

/// Changes the member of the group at `at`.
pub(super) fn edit_member(doc: &mut Document, at: usize, change: impl FnOnce(&mut Shape)) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let group = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    change(Arc::make_mut(group.children.get_mut(at).unwrap()));
}

/// Changes the shape of the master that the members stand for.
fn edit_master(doc: &mut Document, change: impl FnOnce(&mut Shape)) {
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let group = Arc::make_mut(master.shapes.get_mut(0).unwrap());
    change(Arc::make_mut(group.children.get_mut(0).unwrap()));
}

pub(super) fn set(shape: &mut Shape, name: &str, value: &str) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
}

/// Gives the `X` of the row at `row` of the outline `ix` this formula and value.
fn set_x(shape: &mut Shape, (ix, row): (u32, usize), formula: &str, value: &str) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let section = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry" && section.ix == Some(ix)).unwrap();
    let row = Arc::make_mut(Arc::make_mut(section).rows.get_mut(row).unwrap());
    row.cells.insert(CellName::new("X"), Cell::read(Some(formula), Some(value), None, None, &mut 1_000));
}

/// The style of the member with the `ID` `id` as a file made before the item has it: with the outline whole, as `own` spells it.
fn with_the_long_form(mut drawing: Drawing, id: u32, own: &str) -> Drawing {
    let (item, fp) = (item("1,0.75", "c.0"), stamps::custom_outline(LINE, VIEW_BOX, "non-primitive"));
    let (before, style) = drawing.auto.split_once(&format!(r#"style:name="gr{id}""#)).unwrap();
    let style = style.replacen(&format!(r#"diacraft:as-master="{item}""#), &format!(r#"diacraft:s-Geometry-0="{own}""#), 1);
    let style = style.replacen(&format!(r#"diacraft:fp-as-master="{fp}""#), &format!(r#"diacraft:fp-s-Geometry-0="{fp}""#), 1);
    drawing.auto = format!(r#"{before}style:name="gr{id}"{style}"#);
    drawing
}

/// The outline of the master with formulas of the shape's own, as such a file spells it.
fn long_form() -> String {
    let cell = |name: &str, value: &str, formula: &str| {
        let formula = if formula.is_empty() { String::new() } else { format!(" F=&quot;{formula}&quot;") };
        format!("&lt;Cell N=&quot;{name}&quot; V=&quot;{value}&quot;{formula}/&gt;")
    };
    let row = |kind: &str, ix: u32, x: String| format!("&lt;Row T=&quot;{kind}&quot; IX=&quot;{ix}&quot;&gt;{x}{}&lt;/Row&gt;", cell("Y", "0", ""));
    format!(
        "&lt;Sheet&gt;&lt;Section N=&quot;Geometry&quot; IX=&quot;0&quot;&gt;{}{}{}&lt;/Section&gt;&lt;/Sheet&gt;",
        cell("NoShow", "0", ""),
        row("MoveTo", 1, cell("X", "0.1", "Width*0.1")),
        row("LineTo", 2, cell("X", "0.9", FORMULA))
    )
}

fn formulas(section: &Section) -> Vec<String> {
    let cells = section.rows.iter().flat_map(|row| row.cells.values());
    cells.filter_map(|cell| if matches!(cell.formula, FormulaSlot::Local(_)) { cell.formula.text().map(str::to_owned) } else { None }).collect()
}

/// A shape that is moved, turned, or given another look or another cell keeps the words of its outline byte for byte, and every other shape its whole style.
#[test]
fn a_move_or_a_restyle_leaves_the_item_byte_for_byte() {
    let top = open(&instance_at_the_top());
    let before = item_of(&top, 10).unwrap();
    type Edit = fn(&mut Document);
    let edits: [(&str, Edit); 3] = [
        ("a move", |doc| move_by(doc, 0, 10, 1.0, 0.5)),
        ("a turn", |doc| set(shape_mut(doc, 0, 10), "Angle", "0.5")),
        ("a look", |doc| set(shape_mut(doc, 0, 10), "LineWeight", "0.05")),
    ];
    for (what, edit) in edits {
        let mut doc = top.doc.clone();
        edit(&mut doc);
        let made = saved(&doc, &top);
        assert_eq!(item_of(&made, 10).as_ref(), Some(&before), "{what}");
        assert_eq!(cells_of(geometry(shape(&reopened(&made), 0, 0), 0).unwrap()), the_masters(), "{what}");
    }
    let members = ["c.0", "i.0", "c.0=,0.15", "c.0"].map(|tokens| member(item("1,0.75", tokens)));
    let group = open(&drawing(&members, &file()));
    let was = styles(&group.bytes);
    for at in 0..3 {
        let mut doc = group.doc.clone();
        edit_member(&mut doc, at, |shape| set(shape, "Comment", "a word"));
        let made = styles(&saved(&doc, &group).bytes);
        for (id, style) in &was {
            if *id == 10 + u32::try_from(at).unwrap() {
                assert_eq!(said(&made[id], "as-master"), said(style, "as-master"), "the edited shape {id}");
                assert!(said(&made[id], "s-Geometry-0").is_none(), "{}", made[id]);
            } else {
                assert_eq!(&made[id], style, "shape {id}");
            }
        }
    }
}

/// The size and the values are the shape's now, and the path, which the frame stretches, stays.
#[test]
fn a_resized_shape_says_its_size_and_its_values() {
    let top = open(&instance_at_the_top());
    let mut doc = top.doc.clone();
    let wide = shape_mut(&mut doc, 0, 10);
    for (cell, by) in [("Width", 1.0), ("LocPinX", 0.5), ("PinX", 0.5)] {
        set_num(wide, cell, num_of(wide, cell) + by);
    }
    set_x(wide, (0, 0), "Inh", "0.2");
    set_x(wide, (0, 1), "Inh", "1.8");
    let made = saved(&doc, &top);
    assert_eq!(item_of(&made, 10).unwrap().split_once(" z=").unwrap().1, "2,0.75 c.0=,0.2,,1.8");
    assert!(part(&made.bytes, "content.xml").contains(&format!(r#"draw:enhanced-path="{LINE}""#)));
    let mut expected = the_masters();
    (expected[1].1, expected[3].1) = (Some("0.2"), Some("1.8"));
    assert_eq!(cells_of(geometry(shape(&reopened(&made), 0, 0), 0).unwrap()), expected);
    // A second save of the drawing that goes on finds nothing to say.
    let again = real(&made.doc, &made.bytes, &made.index).unwrap();
    assert!(!again.edited);
}

/// A formula of the master that comes to another value on the shape, as one that reads the data of its group does, draws another path, though no cell of the shape was edited.
#[test]
fn an_outline_whose_value_moved_is_drawn_anew() {
    let opened = open(&drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "c.0"))], &file()));
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| set_x(shape, (0, 1), "Inh", "0.5"));
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 10).unwrap().split_once(" c.").unwrap().1, "0=,,,0.5");
    let content = part(&made.bytes, "content.xml");
    assert!(content.contains(" 10800 21600") && content.matches(LINE).count() == 1, "{content}");
    let read = reopened(&made);
    assert_eq!(cells_of(geometry(first(&read), 0).unwrap())[3], (Some("Inh"), Some("0.5")));
    assert_eq!(cells_of(geometry(member_at(&read, 1), 0).unwrap()), the_masters());
}

/// The words of the group itself, which its face says in centimetres beside members in inches: the file read again gives the group its lengths in another unit than the model has, and the document file
/// that the model asks for has the bytes it has. The save after the one that wrote the words is no edit. (`odg_write` of the fuzz crate, one text edit of its seed of such a group. The file is first
/// given DiaCraft's own spelling, which the one written by hand has not: the save after that is no edit either.)
#[test]
fn words_given_to_the_group_are_an_edit_once() {
    let say = |doc: &mut Document, words: &str| {
        let text = Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() };
        Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap()).text = Some(Arc::new(text));
    };
    let by_hand = open(&drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "c.0"))], &file()));
    let mut doc = by_hand.doc.clone();
    say(&mut doc, "words");
    let is_saved = |doc: &Document, made: &Open| {
        let again = real(doc, &made.bytes, &made.index).unwrap_or_else(|e| panic!("not saved again: {e}"));
        assert!(!again.edited && again.bytes == made.bytes, "a second save with nothing changed");
    };
    let own = saved(&doc, &by_hand);
    is_saved(&doc, &own);
    say(&mut doc, "other words");
    let made = saved(&doc, &own);
    assert!(part(&made.bytes, "content.xml").contains(">other words<"), "the words are written");
    is_saved(&doc, &made);
}

/// A section that is given a formula of its own is carried whole, and the other stays in the words. Once it is the master's again, the words say both, in the session that goes on and in one that
/// opened the file between.
#[test]
fn a_section_that_stops_being_the_masters_is_carried_until_it_is_again() {
    let of_two = file_of(&(master(&(section(0, FORMULA) + &section(1, FORMULA))) + &instance(1)));
    let two = Member { path: TWO_LINES, written: TWO_LINES, ..member(format!("1 m.{} z=1,0.75 c.0 c.1", stamp_of(&of_two))) };
    let opened = open(&drawing(&[two], &of_two));
    let whole = item_of(&opened, 10).unwrap();
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| set_x(shape, (1, 1), "Width*0.3", "0.3"));
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 10).unwrap(), whole.replace(" c.1", ""));
    let style = styles(&made.bytes)[&10].clone();
    assert!(said(&style, "s-Geometry-1").is_some_and(|own| own.contains("Width*0.3")) && said(&style, "s-Geometry-0").is_none(), "{style}");
    let read = reopened(&made);
    assert_eq!(formulas(geometry(first(&read), 1).unwrap()), ["Width*0.3"]);
    for o in [Open { bytes: made.bytes.clone(), index: made.index.clone(), doc: made.doc.clone() }, open_bytes(made.bytes.clone())] {
        let mut doc = o.doc.clone();
        edit_member(&mut doc, 0, |shape| set_x(shape, (1, 1), "Inh", "0.9"));
        let back = saved(&doc, &o);
        assert_eq!(item_of(&back, 10).unwrap(), whole);
        assert!(!part(&back.bytes, "content.xml").contains("diacraft:s-Geometry-"));
        assert_eq!(cells_of(geometry(first(&reopened(&back)), 1).unwrap()), the_masters());
    }
}

/// A size that the program worked out by another sum is the size that the file has: a shape that has its master's outline again is given the words it had.
#[test]
fn a_size_with_another_last_digit_is_said_as_it_was() {
    let opened = open(&drawing(&[member(item("1,0.75", "c.0"))], &file()));
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| set_x(shape, (0, 1), "Width*0.3", "0.3"));
    let own = saved(&doc, &opened);
    assert_eq!(item_of(&own, 10), None);
    let mut doc = own.doc.clone();
    edit_member(&mut doc, 0, |shape| {
        set_x(shape, (0, 1), "Inh", "0.9");
        set_num(shape, "Height", 0.750_000_000_000_000_1);
    });
    assert_eq!(item_of(&saved(&doc, &own), 10), Some(item("1,0.75", "c.0")));
}

/// A resize of a shape with an outline of its own, one flag of which a formula gives and one row of which reads more than its size, draws another path and leaves the flag as it was. The row is
/// an edit of the outline by itself, which goes to the data, and the new path asks for the outline once more. The data has it once.
#[test]
fn an_outline_of_the_shapes_own_is_carried_once_after_a_resize() {
    let opened = open(&drawing(&[member(item("1,0.75", "c.0"))], &file()));
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| {
        set_x(shape, (0, 1), "Width-0.1+PinX*0", "0.9");
        let section = Arc::make_mut(Arc::make_mut(&mut shape.sheet).sections.iter_mut().find(|section| section.ix == Some(0)).unwrap());
        section.cells.insert(CellName::new("NoShow"), Cell::read(Some("Width>9"), Some("0"), None, None, &mut 1_000));
    });
    let own = saved(&doc, &opened);
    let mut doc = own.doc.clone();
    edit_member(&mut doc, 0, |shape| {
        set_num(shape, "Width", 2.0);
        set_x(shape, (0, 0), "Inh", "0.2");
        set_x(shape, (0, 1), "Width-0.1+PinX*0", "1.9");
    });
    let made = saved(&doc, &own);
    let content = part(&made.bytes, "content.xml");
    assert!(content.contains(" 20520 21600") && !content.contains(LINE), "{content}");
    let read = reopened(&made);
    let outlines = first(&read).sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").count();
    assert_eq!((outlines, formulas(geometry(first(&read), 0).unwrap())), (1, vec!["Width-0.1+PinX*0".to_owned()]));
}

/// An edit of the master that moves no point leaves every shape and every path as it was. The stamp of the master is another, so the words of every shape that stands for it are written again: with the old
/// ones, a reader would take the path with plain numbers.
#[test]
fn an_edit_of_the_master_writes_the_item_of_every_shape_again() {
    let members = ["c.0", "i.0", "c.0=,0.15"].map(|tokens| member(item("1,0.75", tokens)));
    let opened = open(&drawing(&members, &file()));
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, |shape| set_x(shape, (0, 1), "Width*0.45*2", "0.9"));
    let made = saved(&doc, &opened);
    let read = reopened(&made);
    let stamp = stamps::master_geometry(read.masters.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap());
    assert_ne!(stamp, stamp_of(&file()));
    for (id, tokens) in [(10, "c.0"), (11, "i.0"), (12, "c.0=,0.15")] {
        assert_eq!(item_of(&made, id), Some(format!("1 m.{stamp} z=1,0.75 {tokens}")));
    }
    assert_eq!(cells_of(geometry(first(&read), 0).unwrap()), the_masters());
    assert!(geometry(member_at(&read, 1), 0).is_none());
    assert_eq!(cells_of(geometry(member_at(&read, 2), 0).unwrap())[1], (Some("Inh"), Some("0.15")));
    // Another look of the master is no other outline.
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, |shape| set(shape, "LineWeight", "0.05"));
    assert_eq!(styles(&saved(&doc, &opened).bytes), styles(&opened.bytes));
}

/// With the master gone, and for a member that is no longer one, nothing gives a formula: the sections that the shapes hold are carried as they are, and one that held none is said to hold none.
#[test]
fn a_shape_whose_master_goes_carries_what_it_holds() {
    let opened = open(&drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "i.0"))], &file()));
    let mut doc = opened.doc.clone();
    doc.masters = SharedVec::new();
    let made = saved(&doc, &opened);
    let content = part(&made.bytes, "content.xml");
    assert!(!content.contains("diacraft:as-master=") && content.matches("diacraft:s-Geometry-0=").count() == 1, "{content}");
    let read = reopened(&made);
    assert_eq!(cells_of(geometry(first(&read), 0).unwrap()), the_masters());
    assert!(geometry(member_at(&read, 1), 0).is_none());
    // Convert to Group and its like break the link, and give the shape the formulas as its own.
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| {
        shape.master_shape = None;
        set_x(shape, (0, 0), "Width*0.1", "0.1");
        set_x(shape, (0, 1), FORMULA, "0.9");
    });
    let made = saved(&doc, &opened);
    let style = styles(&made.bytes)[&10].clone();
    assert!(said(&style, "as-master").is_none() && said(&style, "master-shape").is_none(), "{style}");
    let read = reopened(&made);
    assert_eq!(first(&read).master_shape, None);
    assert_eq!(formulas(geometry(first(&read), 0).unwrap()), ["Width*0.1", FORMULA]);
    assert_eq!(item_of(&made, 11), item_of(&opened, 11));
}

/// A file made before the item says the outline whole, with formulas of the shape's own. It stays so whatever is edited, and a shape that nothing changed keeps its bytes.
#[test]
fn the_long_form_of_an_older_file_stays() {
    let two = drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "c.0"))], &file());
    let opened = open(&with_the_long_form(with_the_long_form(two, 10, &long_form()), 11, &long_form()));
    assert_eq!(formulas(geometry(first(&opened.doc), 0).unwrap()), ["Width*0.1", FORMULA]);
    let was = styles(&opened.bytes);
    assert!(was.values().all(|style| said(style, "as-master").is_none()));
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| set(shape, "LineWeight", "0.05"));
    let made = saved(&doc, &opened);
    let now = styles(&made.bytes);
    assert_eq!((now[&11].as_str(), said(&now[&10], "as-master")), (was[&11].as_str(), None));
    assert!(said(&now[&10], "s-Geometry-0").is_some_and(|own| own.contains(FORMULA) && !own.contains("Inh")), "{}", now[&10]);
    // The writer's own spelling of the same, which an edit of the master leaves alone: the formulas are the shape's.
    let made = open_bytes(made.bytes);
    let was = styles(&made.bytes);
    let mut doc = made.doc.clone();
    edit_master(&mut doc, |shape| set_x(shape, (0, 1), "Width*0.8", "0.8"));
    let made = saved(&doc, &made);
    assert_eq!(styles(&made.bytes)[&10], was[&10]);
    assert!(!part(&made.bytes, "content.xml").contains("diacraft:as-master="));
    assert_eq!(formulas(geometry(first(&reopened(&made)), 0).unwrap()), ["Width*0.1", FORMULA]);
}

/// A flat file holds no masters. An item in one is not good, and an edit of its shape takes it out: no save writes one there.
#[test]
fn a_save_of_a_flat_drawing_writes_no_item() {
    let flat = flat_document(&drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "c.0"))], &file()));
    let opened = open_bytes(flat.into_bytes());
    assert_the_path_stands(first(&opened.doc), 0.9);
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 0, |shape| set(shape, "LineWeight", "0.05"));
    let made = write_counted(
        &doc,
        Some(&OriginalPackage { bytes: &opened.bytes, index: &opened.index }),
        &WriteOptions::default(),
        &mut WriteWork::default(),
    );
    let made = String::from_utf8(made.unwrap_or_else(|e| panic!("not saved: {e}")).bytes).unwrap();
    assert_eq!(made.matches("diacraft:as-master=").count(), 1, "that of the shape that nothing changed: {made}");
    let (doc, _) = read(made.as_bytes(), &Limits::default()).unwrap();
    assert_the_path_stands(first(&doc), 0.9);
}

/// A copy that another program made of a shape holds none of its data. An edit gives it data of its own, with its own `ID` and no item: it stands for no master's shape.
#[test]
fn a_copy_of_a_shape_is_given_no_item() {
    let mut twins = drawing(&[member(item("1,0.75", "c.0")), member(item("1,0.75", "c.0"))], &file());
    twins.auto = twins.auto.replace(r#"diacraft:id="11""#, r#"diacraft:id="10""#);
    let opened = open(&twins);
    let copy = member_at(&opened.doc, 1).id;
    let mut doc = opened.doc.clone();
    edit_member(&mut doc, 1, |shape| set(shape, "Comment", "kept"));
    let made = saved(&doc, &opened);
    assert_eq!(item_of(&made, 10), Some(item("1,0.75", "c.0")));
    assert_eq!((item_of(&made, copy), styles(&made.bytes).contains_key(&copy)), (None, true));
    let read = reopened(&made);
    assert_eq!(cells_of(geometry(first(&read), 0).unwrap()), the_masters());
    assert_the_path_stands(member_at(&read, 1), 0.9);
}

/// The steps of a save of `n` members of one master's shape, whose formula was edited, and the file made.
fn steps_of_a_changed_master(n: usize) -> (u64, Vec<u8>) {
    let opened = open(&equal(n));
    let mut doc = opened.doc.clone();
    edit_master(&mut doc, |shape| set_x(shape, (0, 1), "Width*0.45*2", "0.9"));
    let mut work = WriteWork::default();
    let original = OriginalPackage { bytes: &opened.bytes, index: &opened.index };
    let made = write_counted(&doc, Some(&original), &WriteOptions::default(), &mut work).unwrap_or_else(|e| panic!("not saved: {e}"));
    (work.steps_used(), made.bytes)
}

/// However many shapes of a file name one shape of a master, an edit of it is work for each of them once.
#[test]
fn a_changed_master_is_work_for_each_of_its_shapes_once() {
    let ((few, _), (many, made)) = (steps_of_a_changed_master(500), steps_of_a_changed_master(2_000));
    assert!(many < few * 5, "{many} steps for 2,000 shapes, {few} for 500");
    let items = styles(&made);
    let first = said(&items[&10], "as-master").unwrap();
    assert!(!first.contains(&stamp_of(&file())) && items.values().filter(|style| said(style, "as-master") == Some(first)).count() == 2_000);
}

/// The same for as many shapes as a hostile file may well hold.
#[test]
#[ignore = "60,000 shapes are read, saved and read again: longer than the suite allows"]
fn sixty_thousand_shapes_of_a_changed_master_are_saved() {
    let ((few, _), (many, made)) = (steps_of_a_changed_master(6_000), steps_of_a_changed_master(60_000));
    assert!(many < few * 12, "{many} steps for 60,000 shapes, {few} for 6,000");
    let (doc, report) = read(&made, &Limits::default()).unwrap();
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
    assert_eq!(cells_of(geometry(member_at(&doc, 59_999), 0).unwrap()), the_masters());
}
