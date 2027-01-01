//! A part that is spliced: what changed is written, and every other byte is the part's own.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Passthrough, Placed, RawNode, Value};

use super::*;
use crate::ns::NS_2012;

const PART: &str = "/a/page1.xml";

/// The shapes and the connects of a page.
type Lists = (ShapeList, Connects);

/// A shape whose `PinX` is `x`.
fn at(id: u32, x: &str) -> Shape {
    let mut shape = Shape::new(id);
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text(x)));
    shape
}

fn connect(from: u32, to: u32) -> Connect {
    Connect { from_sheet: from, to_sheet: to, ..Connect::default() }
}

fn lists(shapes: &[Shape], connects: &[Connect]) -> Lists {
    (shapes.iter().cloned().map(Arc::new).collect(), connects.iter().cloned().collect())
}

/// The job that takes a page from `base` to `now`.
fn job_of<'r>(base: &'r Lists, now: &'r Lists, rels_made: bool) -> Rewrite<'r> {
    Rewrite {
        part: PART.to_owned(),
        root: "PageContents",
        shapes: (&base.0, &now.0),
        connects: (&base.1, &now.1),
        kept: (None, None),
        rels_made,
        anew: false,
    }
}

/// What the splice of the part `bytes` from `base` to `now` gives.
fn splice_of(bytes: &[u8], base: &Lists, now: &Lists, rels_made: bool) -> R<Option<Vec<u8>>> {
    splice(&job_of(base, now, rels_made), bytes)
}

/// The text of the part `text` spliced from `base` to `now`.
fn spliced(text: &str, base: &Lists, now: &Lists) -> String {
    let out = splice_of(text.as_bytes(), base, now, false).unwrap_or_else(|error| panic!("{error}: {text}"));
    String::from_utf8(out.expect("a part in UTF-8")).unwrap()
}

/// A page part that holds `inside`.
fn page(inside: &str) -> String {
    format!("<PageContents xmlns='{NS_2012}'>{inside}</PageContents>")
}

/// The refusal of a splice.
fn refused(text: &str, base: &Lists, now: &Lists) -> String {
    match splice_of(text.as_bytes(), base, now, false) {
        Err(error @ WriteError::Mismatch(_)) => error.to_string(),
        other => panic!("not a part of another file: {:?}", other.map(|out| out.map(|out| String::from_utf8_lossy(&out).into_owned()))),
    }
}

#[test]
fn a_shape_whose_prefix_is_bound_on_the_root_on_the_list_or_on_itself_is_written_in_that_prefix() {
    let shape = |prefix: &str, own: &str| format!("<{prefix}Shape{own} ID='1'><{prefix}Cell N='PinX' V='1'/></{prefix}Shape>");
    let moved = |prefix: &str, own: &str| format!("<{prefix}Shape{own} ID=\"1\"><{prefix}Cell N=\"PinX\" V=\"9\"/></{prefix}Shape>");
    let on_the_root = |shape: &str| format!("<v:PageContents xmlns:v='{NS_2012}'><v:Shapes>{shape}<v:Shape ID='2'/></v:Shapes></v:PageContents>");
    let on_the_list = |shape: &str| page(&format!("<w:Shapes xmlns:w='{NS_2012}'>{shape}<w:Shape ID='2'/></w:Shapes>"));
    let on_itself = |shape: &str| page(&format!("<Shapes>{shape}<Shape ID='2'/></Shapes>"));
    let (base, now) = (lists(&[at(1, "1"), Shape::new(2)], &[]), lists(&[at(1, "9"), Shape::new(2)], &[]));
    assert_eq!(spliced(&on_the_root(&shape("v:", "")), &base, &now), on_the_root(&moved("v:", "")));
    assert_eq!(spliced(&on_the_list(&shape("w:", "")), &base, &now), on_the_list(&moved("w:", "")));
    let own = |quote: char| format!(" xmlns:x={quote}{NS_2012}{quote}");
    assert_eq!(spliced(&on_itself(&shape("x:", &own('\''))), &base, &now), on_itself(&moved("x:", &own('"'))));
}

#[test]
fn a_shape_in_another_namespace_is_no_shape_of_the_page_and_stands_as_it_is() {
    let text = page(
        "<x:Shapes xmlns:x='urn:x'><x:Shape ID='9'/></x:Shapes><Shapes><Shape ID='1'/><x:Shape xmlns:x='urn:x' ID='1'/></Shapes><Shapes ><Shape ID='7'/></Shapes>",
    );
    let out = spliced(&text, &lists(&[Shape::new(1)], &[]), &lists(&[at(1, "2")], &[]));
    assert_eq!(out, text.replace("<Shapes><Shape ID='1'/>", "<Shapes><Shape ID=\"1\"><Cell N=\"PinX\" V=\"2\"/></Shape>"));
}

#[test]
fn a_part_that_lacks_a_list_or_has_it_as_one_tag_gets_the_first_rows_of_it() {
    let (none, both) = (lists(&[], &[]), lists(&[at(4, "1")], &[connect(4, 5)]));
    let shape = "<Shape ID=\"4\"><Cell N=\"PinX\" V=\"1\"/></Shape>";
    let row = "<Connect FromSheet=\"4\" ToSheet=\"5\"/>";
    let root = format!("<PageContents xmlns='{NS_2012}'");
    let made = format!("{root}><Shapes>{shape}</Shapes><Connects>{row}</Connects></PageContents>");
    assert_eq!(spliced(&format!("{root}/>"), &none, &both), made);
    assert_eq!(spliced(&format!("{root}></PageContents>"), &none, &both), made);
    assert_eq!(spliced(&page("<Shapes/><Connects/>"), &none, &both), made);
    let among = |shapes: &str, connects: &str| page(&format!("{shapes}\r\n <!-- a --><x:y xmlns:x='urn:x'/> {connects}"));
    assert_eq!(spliced(&among("", ""), &none, &both), among(&format!("<Shapes>{shape}</Shapes>"), &format!("<Connects>{row}</Connects>")));
    assert_eq!(spliced(&format!("{root}/>"), &none, &none), format!("{root}/>"), "nothing to write opens no tag");
}

#[test]
fn a_new_list_is_written_in_the_prefix_of_the_root() {
    let text = format!("<v:PageContents xmlns:v='{NS_2012}'/>");
    let out = spliced(&text, &lists(&[], &[]), &lists(&[Shape::new(4)], &[connect(4, 5)]));
    let inside = "<v:Shapes><v:Shape ID=\"4\"/></v:Shapes><v:Connects><v:Connect FromSheet=\"4\" ToSheet=\"5\"/></v:Connects>";
    assert_eq!(out, format!("<v:PageContents xmlns:v='{NS_2012}'>{inside}</v:PageContents>"));
}

#[test]
fn the_two_lists_may_stand_in_either_order() {
    let (connects, shapes) = ("<Connects><Connect ToSheet='1' FromSheet='2'/>\n</Connects>", "<Shapes>\n<Shape ID='1'/>\n<Shape ID='2'/></Shapes>");
    let base = lists(&[Shape::new(1), Shape::new(2)], &[connect(2, 1)]);
    let now = lists(&[Shape::new(1), at(2, "3")], &[connect(2, 1), connect(1, 2)]);
    let new_connects = connects.replace("'2'/>", "'2'/><Connect FromSheet=\"1\" ToSheet=\"2\"/>");
    let new_shapes = shapes.replace("<Shape ID='2'/>", "<Shape ID=\"2\"><Cell N=\"PinX\" V=\"3\"/></Shape>");
    assert_eq!(spliced(&page(&format!("{connects} {shapes}")), &base, &now), page(&format!("{new_connects} {new_shapes}")));
    assert_eq!(spliced(&page(&format!("{shapes} {connects}")), &base, &now), page(&format!("{new_shapes} {new_connects}")));
}

/// The shapes of a part that are given other numbers are all taken out and written anew: a new shape 5 is not written into the element of the one that had the number, whose `Data1` it has not.
#[test]
fn a_shape_with_the_number_that_another_had_gets_no_part_of_the_others_element() {
    let text = page("<Shapes>\n<Shape ID='1'/>\n<Shape ID='5'><Data1>kept</Data1></Shape><!-- c -->\n</Shapes><Connects/>");
    let named = |id: u32| Shape { data1: Some(Arc::from("kept")), ..Shape::new(id) };
    let (base, now) = (lists(&[Shape::new(1), named(5)], &[]), lists(&[Shape::new(5), named(9)], &[]));
    let job = Rewrite { anew: true, ..job_of(&base, &now, false) };
    let out = String::from_utf8(splice(&job, text.as_bytes()).unwrap().unwrap()).unwrap();
    let made = "<Shape ID=\"5\"/><Shape ID=\"9\"><Data1>kept</Data1></Shape>";
    assert_eq!(out, page(&format!("<Shapes><!-- c -->\n{made}</Shapes><Connects/>")));
    assert!(splice_of(text.as_bytes(), &base, &now, false).is_err(), "by its number it is changed as another shape, and Data1 is not written");
}

#[test]
fn a_connect_that_is_gone_takes_the_white_space_before_it_and_one_the_reader_skips_stays() {
    let text = page(
        "<Connects>\n <Connect FromSheet='1' ToSheet='2'/>\n <Connect FromSheet='x' ToSheet='2'/>\n <Connect FromSheet='3' ToSheet='2'/>\n</Connects>",
    );
    let out = spliced(&text, &lists(&[], &[connect(1, 2), connect(3, 2)]), &lists(&[], &[connect(1, 2)]));
    assert_eq!(out, text.replace("\n <Connect FromSheet='3' ToSheet='2'/>", ""));
}

#[test]
fn a_record_from_a_handle_that_the_open_dropped_goes_and_one_the_model_holds_stays() {
    let record = |from: u32, point: &str| format!("\n <Connect FromSheet='{from}' FromCell='controls.Row_1' ToSheet='1' ToCell='{point}'/>");
    let held = Connect { from_cell: Some("controls.Row_1".into()), to_cell: Some("Connections.X11".into()), ..connect(2, 1) };
    let (first, kept, last) = (record(3, "Connections.X11"), record(2, "Connections.X11"), record(2, "Connections.X12"));
    let unread = "\n <Connect FromSheet='x' FromCell='Controls.Row_1' ToSheet='1'/>";
    let part = |rows: &str| page(&format!("<Shapes><Shape ID='1'/></Shapes><Connects>{rows}\n</Connects>"));
    let moved = |text: &str| text.replace("<Shape ID='1'/>", "<Shape ID=\"1\"><Cell N=\"PinX\" V=\"2\"/></Shape>");
    let (base, now) = (lists(&[Shape::new(1)], std::slice::from_ref(&held)), lists(&[at(1, "2")], std::slice::from_ref(&held)));
    let whole = part(&format!("{first}{kept}{unread}{last}"));
    assert_eq!(spliced(&whole, &base, &now), moved(&part(&format!("{kept}{unread}"))));
    let (none, now) = (lists(&[Shape::new(1)], &[]), lists(&[at(1, "2")], &[]));
    assert_eq!(spliced(&part(&format!("{first}{last}")), &none, &now), moved(&part("")), "a model with no record at all");
    let after_both = lists(&[at(1, "2")], &[connect(4, 5)]);
    let made = "<Connect FromSheet=\"4\" ToSheet=\"5\"/>";
    let whole = part(&format!("{first}{last}"));
    assert_eq!(spliced(&whole, &none, &after_both), moved(&whole).replace(&format!("{first}{last}\n"), &format!("\n{made}")));
}

#[test]
fn the_root_is_given_the_binding_that_a_new_row_needs_and_keeps_the_rest_of_its_tag() {
    let base = lists(&[], &[]);
    let give = |text: &str| String::from_utf8(splice_of(text.as_bytes(), &base, &base, true).unwrap().unwrap()).unwrap();
    let r = format!(" xmlns:r=\"{NS_REL}\"");
    assert_eq!(give(&format!("<PageContents  xmlns='{NS_2012}' a='>'\n/>")), format!("<PageContents  xmlns='{NS_2012}' a='>'\n{r}/>"));
    assert_eq!(
        give(&format!("<PageContents xmlns='{NS_2012}' >\t</PageContents>")),
        format!("<PageContents xmlns='{NS_2012}' {r}>\t</PageContents>")
    );
    for bound in [NS_REL, "urn:another"] {
        let text = format!("<PageContents xmlns='{NS_2012}' xmlns:r='{bound}'/>");
        assert_eq!(give(&text), text, "a root that binds `r` keeps its tag");
    }
}

#[test]
fn what_stands_before_and_after_the_root_is_copied_and_no_declaration_is_made() {
    let text = page("<Shapes><Shape ID='1'/></Shapes>");
    let (base, now) = (lists(&[Shape::new(1)], &[]), lists(&[], &[]));
    let emptied = page("<Shapes></Shapes>");
    assert_eq!(spliced(&text, &base, &now), emptied);
    let (before, after) = ("\u{FEFF}<?xml version='1.0' encoding='utf-8'?>\r\n<!-- a -->\r\n", "\r\n<?a b?>\r\n<!-- z -->\r\n");
    assert_eq!(spliced(&format!("{before}{text}{after}"), &base, &now), format!("{before}{emptied}{after}"));
}

#[test]
fn a_part_in_utf_16_has_no_places_to_copy_from() {
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(page("<Shapes/>").encode_utf16().flat_map(u16::to_le_bytes));
    let base = lists(&[], &[]);
    assert!(splice_of(&bytes, &base, &lists(&[Shape::new(1)], &[]), false).unwrap().is_none());
}

#[test]
fn models_that_differ_in_what_no_element_says_leave_the_bytes_of_the_shape() {
    let with_a_note = |after: u32| {
        let note = Placed { after, node: RawNode::Comment(Arc::from("a note")) };
        Shape { passthrough: Passthrough::from_nodes(vec![note]), ..Shape::new(1) }
    };
    let (base, now) = (lists(&[with_a_note(0)], &[]), lists(&[with_a_note(3)], &[]));
    assert!(base.0 != now.0, "the models differ");
    let text = page("<Shapes><Shape ID='1' ><!--a note--></Shape ></Shapes>");
    assert_eq!(spliced(&text, &base, &now), text);
}

#[test]
fn a_part_that_is_not_the_one_the_model_was_read_from_is_refused() {
    let one = lists(&[Shape::new(1)], &[connect(1, 2)]);
    let whole = page("<Shapes><Shape ID='1'/></Shapes><Connects><Connect FromSheet='1' ToSheet='2'/></Connects>");
    assert_eq!(spliced(&whole, &one, &one), whole);
    for (what, text, words) in [
        ("another shape", whole.replace("ID='1'", "ID='3'"), "does not hold the items"),
        ("one shape more", whole.replace("</Shapes>", "<Shape ID='2'/></Shapes>"), "does not hold the items"),
        ("no shape", whole.replace("<Shape ID='1'/>", ""), "does not hold the items"),
        ("another connect", whole.replace("FromSheet='1'", "FromSheet='3'"), "does not hold the items"),
        ("no connects", page("<Shapes><Shape ID='1'/></Shapes>"), "lacks the connects"),
        ("no shapes", page("<Connects><Connect FromSheet='1' ToSheet='2'/></Connects>"), "lacks the shapes"),
        ("another root", whole.replace("PageContents", "MasterContents"), "another root"),
        ("a root in another namespace", whole.replace(NS_2012, "urn:x"), "another root"),
    ] {
        let refusal = refused(&text, &one, &one);
        assert!(refusal.contains(words), "{what}: {refusal}");
    }
}

#[test]
fn a_fault_anywhere_in_the_part_is_the_refusal_that_its_tree_gives() {
    let one = lists(&[Shape::new(1)], &[]);
    let whole = page("<Shapes><Shape ID='1'/></Shapes>");
    for text in [
        whole.replace("<Shape ID='1'/>", "<Shape ID='1'>"),
        whole.replace("<Shape ID='1'/>", "<Shape ID='1' ID='1'/>"),
        whole.replace("</PageContents>", "&nbsp;</PageContents>"),
        format!("{whole}<a/>"),
        whole.replace("</PageContents>", ""),
        String::new(),
        "\u{0}".to_owned(),
    ] {
        let Err(of_a_tree) = crate::write::trees::parts::Tree::parse(PART, text.as_bytes()) else { panic!("no fault: {text}") };
        let refusal = splice_of(text.as_bytes(), &one, &one, false).expect_err("a fault");
        assert!(matches!(refusal, WriteError::Original(_)), "{refusal}");
        assert_eq!(refusal.to_string(), of_a_tree.to_string(), "{text}");
    }
}
