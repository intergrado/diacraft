//! **A save that lets go of the shapes its index holds does what one that reads the whole file does**: it finds the same edits, makes the same bytes and the same notes, and
//! its index says the same of each shape. Where it refuses, it refuses in the same words.
//!
//! Each drawing is saved twice from one model, as every save is made and with the file read whole, and the two are held against each other. A drawing that was saved goes on from the file made, with
//! the index of that save, so that the pages it changed are compared as it had them.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connects, Document, Row, Section, Shape, ShapeList, Value};
use diacraft_odg::test_support::{edits, entries, whole_reads};
use diacraft_odg::{OriginalPackage, WriteError, WriteOptions, Written, write_with};
use diacraft_testkit_base::parts::Part;

use crate::package::flat::Flat;
use crate::read::shapes::read_scopes;
use crate::support::drawing::{Drawing, settings};
use crate::write::package::write_kept_dropped::layered_drawing;
use crate::write::plan::write_core::{Open, custom, drawing_of, open, open_bytes, part};
use crate::write::second_save;
use crate::write::shapes::write_groups::{group, member};
use crate::write::shapes::write_new::{connector, glue_part, push_shape, rectangle};
use crate::write::splice::comments_write;

/// A comment of the file.
const NOTE: &str = concat!(
    r#"<office:annotation svg:x="0.6cm" svg:y="0.3cm" svg:width="0.5cm" svg:height="0.3cm"><dc:creator>Ada Lovelace</dc:creator>"#,
    r#"<dc:date>2031-03-07T20:05:09</dc:date><text:p>First comment</text:p></office:annotation>"#
);

/// Shapes that a save writes back with care: a rectangle with a glue point of its own and a connector that names it, a group with no name, a polygon whose view box cannot be read, two
/// shapes that claim one id and a text box of mixed formatting.
const MIXED_SHAPES: &str = concat!(
    r#"<draw:rect xml:id="s1" draw:id="s1" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:glue-point draw:id="5" svg:x="10%" svg:y="-20%"/></draw:rect>"#,
    r#"<draw:rect draw:id="s2" svg:x="8cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#,
    r#"<draw:connector draw:start-shape="s1" draw:start-glue-point="5" draw:end-shape="s2" draw:end-glue-point="3" svg:x1="5cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm"/>"#,
    r#"<draw:g><draw:rect svg:x="1cm" svg:y="5cm" svg:width="2cm" svg:height="2cm"/><draw:rect svg:x="4cm" svg:y="5cm" svg:width="2cm" svg:height="2cm"/></draw:g>"#,
    r#"<draw:polygon svg:x="1cm" svg:y="9cm" svg:width="4cm" svg:height="2cm" svg:viewBox="0 0 0 100" draw:points="0,0 100,0 50,100"/>"#,
    r#"<draw:rect xml:id="s1" draw:id="s1" svg:x="11cm" svg:y="9cm" svg:width="2cm" svg:height="2cm"/>"#,
    r#"<draw:frame svg:x="1cm" svg:y="13cm" svg:width="8cm" svg:height="4cm"><draw:text-box><text:p>plain <text:span>bold</text:span> end</text:p></draw:text-box></draw:frame>"#
);

/// A change to a drawing that was read.
type Change = fn(&mut Open);

/// The files that are saved: the ones the reads by scope are held to, and drawings of more pages, with layers, with a comment and with a scale.
fn samples() -> Vec<(String, Vec<u8>)> {
    let mut out = read_scopes::samples();
    let mut both = |what: &str, drawing: &Drawing| {
        out.push((what.to_owned(), drawing.bytes()));
        out.push((format!("{what}, in a flat file"), Flat::of(drawing).bytes()));
    };
    let of = |names: [&str; 3]| names.iter().enumerate().map(|(at, name)| custom(name, &format!("{}cm", 1 + at * 5))).collect::<String>();
    both("three pages", &Drawing::a4().page(&of(["a", "b", "c"])).page(&of(["d", "e", "f"])).page(&of(["g", "h", "i"])));
    both("layers", &layered_drawing());
    let mut noted = drawing_of(4);
    noted.pages = noted.pages.replace("</draw:page>", &format!("{NOTE}</draw:page>"));
    both("a comment", &noted);
    let mut scaled = drawing_of(4);
    let item = |name: &str, value: u32| format!(r#"<config:config-item config:name="{name}" config:type="int">{value}</config:config-item>"#);
    scaled.settings = Some(settings(&(item("ScaleNumerator", 1) + &item("ScaleDenominator", 50))));
    both("a scale", &scaled);
    out
}

/// Does `change` to each shape at the top level of each page whose place there `which` takes. No other shape is copied, so that the drawing shares it with its index still.
fn each_shape(doc: &mut Document, which: impl Fn(usize) -> bool, change: impl Fn(&mut Shape)) {
    for at in 0..doc.pages.len() {
        let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
        for place in (0..page.shapes.len()).filter(|place| which(*place)) {
            if page.shapes.get(place).is_some_and(|shape| !shape.del) {
                change(Arc::make_mut(page.shapes.get_mut(place).unwrap()));
            }
        }
    }
}

/// Moves the shape by a quarter of an inch each way, where its place is a number.
fn nudge(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in ["PinX", "PinY"] {
        if let Some(cell) = sheet.cells.get_mut(name)
            && let Some(was) = cell.value.as_ref().and_then(Value::number)
        {
            cell.value = Value::from_number(was + 0.25);
        }
    }
}

/// Moves the first member of the shape, when it is a group.
fn nudge_a_member(shape: &mut Shape) {
    if !shape.children.is_empty() {
        shape.edit_members(|members| {
            if let Some(member) = members.get_mut(0) {
                nudge(Arc::make_mut(member));
            }
        });
    }
}

/// Takes the shape at the place that `which` gives for their number off each page, the connections of it too when `with_glue` says so.
fn take_one_away(doc: &mut Document, which: fn(usize) -> usize, with_glue: bool) {
    for at in 0..doc.pages.len() {
        let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
        let Some(gone) = page.shapes.len().checked_sub(1).and_then(|last| page.remove_shape(which(last))) else { continue };
        if with_glue {
            let kept = page.connects.iter().filter(|row| row.from_sheet != gone.id && row.to_sheet != gone.id).cloned().collect();
            page.connects = Connects::from_vec(kept);
        }
    }
}

/// Saves the drawing of `o` as every save is made and with the file read whole, and holds the one to the other: what they gave.
#[track_caller]
fn saved_both_ways(what: &str, o: &Open) -> Result<Written, WriteError> {
    let save = || write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default());
    let (gave, found) = edits::of(save);
    let (wanted, all) = edits::of(|| whole_reads::of(save));
    let refused = |save: &Result<Written, WriteError>| save.as_ref().err().map(ToString::to_string);
    assert_eq!(edits::same(&found, &all), Ok(()), "{what}: the edits (refused: {:?} and {:?})", refused(&gave), refused(&wanted));
    match (gave, wanted) {
        (Ok(gave), Ok(wanted)) => {
            assert!(gave.bytes == wanted.bytes, "{what}: other bytes, {} against {}", gave.bytes.len(), wanted.bytes.len());
            assert_eq!((gave.edited, &gave.notes), (wanted.edited, &wanted.notes), "{what}");
            assert_eq!(entries::same(&gave.index, &wanted.index), Ok(()), "{what}: the index");
            Ok(gave)
        }
        (Err(gave), Err(wanted)) => {
            assert_eq!(gave, wanted, "{what}: the refusal");
            Err(gave)
        }
        (gave, wanted) => panic!("{what}: one save is refused and the other is not: {:?} against {:?}", gave.err(), wanted.err()),
    }
}

/// Makes `change` in the drawing of `o` and saves it both ways, and twice more, each time after other shapes were moved, from the file and the index of the save before. Gives how many of the three
/// saves were made.
#[track_caller]
fn save_after(what: &str, mut o: Open, change: Change) -> usize {
    change(&mut o);
    for save in 1..=3 {
        let Ok(written) = saved_both_ways(&format!("{what}, save {save}"), &o) else { return save - 1 };
        o = Open { bytes: written.bytes, index: written.index, doc: o.doc };
        each_shape(&mut o.doc, |place| place % 3 == save % 3, nudge);
    }
    3
}

/// Saves each of the samples three times ([`save_after`]).
#[track_caller]
fn save_the_samples(what: &str, change: Change) {
    let samples = samples();
    let most = samples.len() * 3;
    let made: usize = samples.into_iter().map(|(sample, bytes)| save_after(&format!("{sample}, {what}"), open_bytes(bytes), change)).sum();
    assert!(made * 2 > most, "{what}: most of the saves are made, and no more than {made} of {most} were");
}

/// Saves the drawing of `o`, which has an edit, both ways, and then as it is: the second save finds no edit and leaves the file as it is.
#[track_caller]
fn saved_and_saved_again(what: &str, o: Open) {
    let first = saved_both_ways(what, &o).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(first.edited, "{what}");
    let o = Open { bytes: first.bytes, index: first.index, doc: o.doc };
    let again = saved_both_ways(&format!("{what}, saved again"), &o).unwrap_or_else(|e| panic!("{what}, saved again: {e}"));
    assert!(!again.edited, "{what}: the second save of the same drawing is no edit");
    assert!(again.bytes == o.bytes, "{what}: the file is as it was");
}

/// A drawing in centimetres with a new group of two rectangles, and the `ID`s of the group and of its first member.
fn with_a_new_group() -> (Open, u32, u32) {
    let mut o = open(&drawing_of(2));
    let first = o.index.next_id(0).unwrap();
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut made = group(first + 2, (10.0, 12.0, 18.0, 18.0), members);
    made.name = Some(Arc::from("boxes"));
    made.name_u = made.name.clone();
    push_shape(&mut o.doc, made);
    (o, first + 2, first)
}

/// Does `change` to the shape with the `ID` `id` of the first page's last group: the group, or one of its members.
fn in_the_group(doc: &mut Document, id: u32, change: impl Fn(&mut Shape)) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let last = page.shapes.len() - 1;
    let group = Arc::make_mut(page.shapes.get_mut(last).unwrap());
    if group.id == id {
        return change(group);
    }
    group.edit_members(|members| {
        let at = members.iter().position(|member| member.id == id).unwrap();
        change(Arc::make_mut(members.get_mut(at).unwrap()));
    });
}

/// Shows the lengths of the shape's own cells in inches.
fn in_inches(shape: &mut Shape) {
    for cell in Arc::make_mut(&mut shape.sheet).cells.values_mut() {
        if cell.unit.as_deref() == Some("CM") {
            cell.unit = Some(Arc::from("IN"));
        }
    }
}

/// Gives the shape a `User` section of one row, which holds `value`.
fn with_a_row(shape: &mut Shape, value: Cell) {
    let cells = [(CellName::new("Value"), value)].into_iter().collect();
    let rows = [Arc::new(Row { name: Some(Arc::from("Span")), cells, ..Row::default() })].into_iter().collect();
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.insert_section(sheet.sections.len(), Arc::new(Section { rows, ..Section::new("User", None) }));
}

/// The page's elements are written in centimetres, and the entry of the group says the inches of the group.
#[test]
fn a_group_in_another_unit_than_its_page_saved_again_is_no_edit() {
    let (mut o, group, member) = with_a_new_group();
    for id in [group, member, member + 1] {
        in_the_group(&mut o.doc, id, in_inches);
    }
    saved_and_saved_again("a group in inches", o);
}

/// The entry of the group says the `ID` that a formula of its member names, wherever the formula is.
#[test]
fn a_group_that_a_formula_of_its_member_names_saved_again_is_no_edit() {
    let naming = |group: u32| Cell::read(Some(&format!("Sheet.{group}!Width")), Some("3"), None, None, &mut 1_000);
    let (mut o, group, member) = with_a_new_group();
    in_the_group(&mut o.doc, member, |shape| {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Ref"), naming(group));
    });
    saved_and_saved_again("named by a cell", o);
    let (mut o, group, member) = with_a_new_group();
    in_the_group(&mut o.doc, member, |shape| with_a_row(shape, naming(group)));
    saved_and_saved_again("named by a row", o);
}

/// A form control holds no outline, and the group is measured in the inches of its cells, since the page is written in centimetres. The group has a row of its own, so that the file has an entry for it.
#[test]
fn a_group_whose_first_member_is_a_form_control_in_inches_saved_again_is_no_edit() {
    let filled = "<style:style style:name=\"gr9\" style:family=\"graphic\"><style:graphic-properties draw:fill=\"bitmap\" draw:fill-image-name=\"none\"/></style:style>";
    let control = r#"<draw:control draw:style-name="gr9" draw:control="c1" svg:x="1in" svg:y="4in" svg:width="2in" svg:height="1in"/>"#;
    let page = custom("a", "1cm") + &format!("<draw:g draw:name=\"both\">{control}{}</draw:g>", custom("b", "5cm"));
    let mut o = open(&Drawing::a4().auto(filled).page(&page));
    let group = o.doc.pages.get(0).unwrap().shapes.get(1).unwrap().id;
    in_the_group(&mut o.doc, group, |shape| with_a_row(shape, Cell::read(None, Some("3"), None, None, &mut 1_000)));
    saved_and_saved_again("a control in inches", o);
}

/// Each of the samples saved after an edit, and once more as it is then.
#[test]
fn a_drawing_saved_again_as_it_is_is_told_the_same_both_ways() {
    let mut made = 0usize;
    for (what, bytes) in samples() {
        let mut o = open_bytes(bytes);
        each_shape(&mut o.doc, |place| place == 0, nudge);
        if let Ok(written) = saved_both_ways(&what, &o) {
            let o = Open { bytes: written.bytes, index: written.index, doc: o.doc };
            made += usize::from(saved_both_ways(&format!("{what}, saved again"), &o).is_ok());
        }
    }
    assert!(made > 0, "some of the drawings are saved twice");
}

#[test]
fn a_drawing_that_is_as_it_was_read_is_no_edit_and_goes_on_as_any_other() {
    save_the_samples("nothing changed", |_| {});
}

#[test]
fn one_shape_of_each_page_moved_is_the_same_edit() {
    save_the_samples("the first shape moved", |o| each_shape(&mut o.doc, |place| place == 0, nudge));
}

#[test]
fn every_shape_moved_is_the_same_edits() {
    save_the_samples("every shape moved", |o| each_shape(&mut o.doc, |_| true, nudge));
}

/// A group is written by what the file's markup gives it, the markup it keeps and the figure it draws of itself among it.
#[test]
fn a_member_of_each_group_moved_is_the_same_edit() {
    save_the_samples("a member of each group moved", |o| each_shape(&mut o.doc, |_| true, nudge_a_member));
}

/// A group's entry may mark the element of a member that no master shows, as the group names none: the drawing has no shape for it. A save that writes the entries again keeps the mark, so that the next
/// read makes no member of the element, and the next save finds the file its index says.
#[test]
fn the_mark_of_a_member_that_no_master_shows_stays_in_the_file() {
    let (what, bytes) = read_scopes::samples().into_iter().find(|(what, _)| what == "groups told by the document file").expect("the sample");
    let mut o = open_bytes(bytes);
    each_shape(&mut o.doc, |place| place == 0, nudge);
    for save in 1..=2 {
        let written = saved_both_ways(&format!("{what}, save {save}"), &o).unwrap_or_else(|e| panic!("save {save}: {e}"));
        assert!(part(&written.bytes, "DiaCraft/document.xml").contains(r#"<diacraft:from-master place="1"/>"#), "save {save}");
        let members = |doc: &Document| doc.pages.get(0).unwrap().shapes.iter().map(|shape| shape.children.len()).collect::<Vec<_>>();
        assert_eq!(members(&open_bytes(written.bytes.clone()).doc), members(&o.doc), "save {save}: the members of each group");
        o = Open { bytes: written.bytes, index: written.index, doc: o.doc };
        each_shape(&mut o.doc, |place| place == 0, nudge);
    }
}

/// The connector's element still says the glue, and the row for it may stay behind the shape that is gone.
#[test]
fn a_shape_taken_away_is_the_same_edit_whether_or_not_its_connections_go_with_it() {
    save_the_samples("the first shape taken away", |o| take_one_away(&mut o.doc, |_| 0, false));
    save_the_samples("the first shape taken away with its connections", |o| take_one_away(&mut o.doc, |_| 0, true));
    save_the_samples("the last shape taken away with its connections", |o| take_one_away(&mut o.doc, |last| last, true));
}

#[test]
fn the_shapes_put_in_the_other_order_are_the_same_edits() {
    save_the_samples("the other order", |o| {
        for at in 0..o.doc.pages.len() {
            let page = Arc::make_mut(o.doc.pages.get_mut(at).unwrap());
            let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
            shapes.reverse();
            page.shapes = ShapeList::from_vec(shapes);
        }
    });
}

#[test]
fn a_shape_added_to_each_page_is_the_same_edit() {
    save_the_samples("a shape added", |o| {
        for at in 0..o.doc.pages.len() {
            let id = o.index.next_id(at).unwrap();
            Arc::make_mut(o.doc.pages.get_mut(at).unwrap()).push_shape(Arc::new(rectangle(id, "added", (3.0, 3.0, 2.0, 1.0))));
        }
    });
}

/// Every shape of the file stands at another distance from the top of its page then.
#[test]
fn a_page_made_taller_and_named_anew_is_the_same_edit() {
    save_the_samples("the pages taller", |o| {
        for at in 0..o.doc.pages.len() {
            let page = Arc::make_mut(o.doc.pages.get_mut(at).unwrap());
            page.name = Arc::from(format!("renamed {at}"));
            if let Some(cell) = Arc::make_mut(&mut page.sheet).cells.get_mut("PageHeight") {
                cell.value = cell.value.as_ref().and_then(Value::number).and_then(|was| Value::from_number(was + 1.0));
            }
        }
    });
}

/// A package is saved so. A flat drawing keeps the pages it has: its save is refused, in the same words both ways.
#[test]
fn a_page_taken_away_and_the_others_turned_round_are_the_same_edits() {
    let drawing = |name: &str| custom(name, "1cm") + &custom("other", "9cm");
    let pages = Drawing::a4().page(&drawing("a")).page(&drawing("b")).page(&drawing("c"));
    for (what, bytes, saves) in [("a package", pages.bytes(), 3), ("a flat file", Flat::of(&pages).bytes(), 0)] {
        let made = save_after(what, open_bytes(bytes), |o| {
            let last = o.doc.pages.remove(2).unwrap();
            o.doc.pages.remove(1);
            o.doc.pages.insert(0, last).unwrap();
        });
        assert_eq!(made, saves, "{what}");
    }
}

#[test]
fn a_comment_added_is_the_same_edit() {
    save_the_samples("a comment added", |o| {
        let page = o.doc.pages.get(0).unwrap();
        let (page, shape) = (page.id, page.shapes.iter().find(|shape| !shape.del).map(|shape| shape.id));
        comments_write::add(&mut o.doc, page, shape, None, "Ann", "look at this");
    });
}

/// The edits of the tests that save a large drawing, a group made of two of its shapes among them, one edit in each part so that they run beside each other.
fn the_edits_of_a_large_drawing_are_the_same(share: Part) {
    for (what, edit) in share.of(second_save::EDITS) {
        assert_eq!(save_after(what, open(&second_save::outlines()), edit), 3, "{what}");
    }
}
diacraft_testkit_base::in_parts!(the_edits_of_a_large_drawing_are_the_same: part_1, part_2, part_3, part_4, part_5);

/// A page of plain shapes that a save made is held without where they stand. A group made of two of them after that save, a line glued to them and a formula that names one are the same edits in the next.
#[test]
fn what_ties_the_shapes_of_a_page_saved_before_is_the_same_edit() {
    let group_two = second_save::EDITS.iter().find(|(what, _)| what.contains("group")).unwrap().1;
    let glued: Change = |o| {
        let id = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, connector(id, (3.0, 3.0, 8.0, 6.0)));
        glue_part(&mut o.doc, id, true, 1, 3);
        glue_part(&mut o.doc, id, false, 3, 3);
    };
    let named: Change = |o| {
        let naming = Cell::read(Some("Sheet.1!Width"), Some("1"), None, None, &mut 1_000);
        each_shape(
            &mut o.doc,
            |place| place == 2,
            |shape| {
                Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Ref"), naming.clone());
            },
        );
    };
    for (what, change) in [("a group of two", group_two), ("a glued line", glued), ("a formula", named)] {
        for (kind, bytes) in [("a package", drawing_of(5).bytes()), ("a flat file", Flat::of(&drawing_of(5)).bytes())] {
            let mut o = open_bytes(bytes);
            each_shape(&mut o.doc, |_| true, nudge);
            let first = saved_both_ways(&format!("{what}, {kind}, the save before"), &o).unwrap();
            let o = Open { bytes: first.bytes, index: first.index, doc: o.doc };
            assert_eq!(save_after(&format!("{what}, {kind}"), o, change), 3, "{what}, {kind}");
        }
    }
}

/// The next save counts the memory it holds from what this one says the file costs, so a read that let go of the shapes says what they cost all the same.
#[test]
fn the_index_of_a_save_says_what_a_whole_read_of_the_file_costs() {
    let mut others = Vec::new();
    for (what, bytes) in samples() {
        let mut o = open_bytes(bytes);
        each_shape(&mut o.doc, |place| place == 0, nudge);
        let save = || write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default());
        if let (Ok(gave), Ok(wanted)) = (save(), whole_reads::of(save))
            && gave.index.read_cost() != wanted.index.read_cost()
        {
            others.push(format!("{what}: {:?} and not {:?}", gave.index.read_cost(), wanted.index.read_cost()));
        }
    }
    assert!(others.is_empty(), "{}", others.join("\n"));
}

/// Several kinds of edit at once on a small drawing of such shapes, saved as every save is made and with the file read whole, over three saves: the same bytes, the same edits and the
/// same index each time.
#[test]
fn a_small_drawing_with_several_edits_is_saved_the_same_read_whole_or_not() {
    let change: Change = |o| {
        take_one_away(&mut o.doc, |_| 1, true);
        each_shape(&mut o.doc, |place| place % 2 == 0, nudge);
        Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).name = "renamed".into();
    };
    let o = open(&Drawing::a4().page(MIXED_SHAPES));
    assert_eq!(save_after("a small drawing", o, change), 3);
}
